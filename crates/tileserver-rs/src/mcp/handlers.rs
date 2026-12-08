//! MCP tool handlers — Tier A introspection + Tier B data query.
//!
//! All tools are namespaced with the `tileserver_` prefix per Anthropic's
//! [MCP naming convention](https://www.anthropic.com/engineering/writing-tools-for-agents),
//! and every backend failure is mapped to a tool-execution error via
//! [`crate::mcp::error::tile_error_to_call_result`] (never JSON-RPC).
//!
//! State propagation: the handler owns an `Arc<AppState>` and is `Clone` so
//! `StreamableHttpService` can mint a fresh handler per session while still
//! sharing the underlying source / style / renderer pools.

#![allow(clippy::needless_pass_by_value)] // rmcp tool macro requires owned Parameters<T>

use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use rmcp::ErrorData as McpError;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{
    CallToolResult, ContentBlock, GetPromptRequestParams, GetPromptResponse, ListPromptsResult,
    ListResourceTemplatesResult, PaginatedRequestParams, ProtocolVersion,
    ReadResourceRequestParams, ReadResourceResponse, ServerCapabilities, ServerConfig,
};
use rmcp::service::{NotificationContext, RequestContext, RoleServer};
use rmcp::{ServerHandler, tool, tool_handler, tool_router};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::mcp::error::{tile_error_to_call_result, tool_error};
use crate::mcp::prompts::{get_prompt, list_prompts};
use crate::mcp::read_tools::{
    self, GetCompositeTilejsonArgs, GetTileGeojsonArgs, GetWmtsCapabilitiesArgs, InspectTileArgs,
    SourceArgs,
};
use crate::mcp::resources::{list_resource_templates, read_resource};
use crate::reload::AppState;
use crate::render::{ImageFormat, RenderOptions, StaticQueryParams, StaticType};

/// Soft upper bound on rendered image dimensions (per axis, in CSS pixels).
///
/// Anthropic's MCP image content limit is 5 MB base64; WebP at Q75 stays
/// comfortably under that at 2048x2048. The hard limit in [`crate::render`]
/// is 4096 — we stop earlier here to leave headroom for the base64 encoding
/// step (≈ 1.33× expansion).
const MAX_RENDER_DIMENSION: u32 = 2048;

/// Soft byte cap on rendered image payloads (1.5 MB), well below the 5 MB
/// hard limit on the Anthropic side.
const MAX_RENDER_BYTES: usize = 1_572_864;

/// Default tile size used by [`McpHandler::tileserver_query_features_at_point`]
/// when computing the bbox around the click coordinate.
const POINT_QUERY_DEFAULT_LIMIT: i64 = 10;

/// Default `limit` for paginated STAC item search.
#[cfg(feature = "stac")]
const STAC_SEARCH_DEFAULT_LIMIT: i64 = 10;

/// Default `limit` for CQL2 feature query.
#[cfg(feature = "postgres")]
const CQL2_QUERY_DEFAULT_LIMIT: i64 = 50;

/// Empty-input wrapper used by tools that take no parameters but still need
/// a `Parameters<T>` extractor (rmcp 1.7 requires it for argument schema
/// emission even when the schema is empty).
#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
pub struct EmptyArgs {}

/// Input parameters for `McpHandler::tileserver_get_source_tilejson`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct GetSourceTilejsonArgs {
    /// Source id as registered in `[[sources]]` configuration. Must match
    /// one of the ids returned by `tileserver_list_sources`.
    pub source_id: String,
}

/// Input parameters for `McpHandler::tileserver_get_style`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct GetStyleArgs {
    /// Style id as registered in `[[styles]]` configuration. Must match
    /// one of the ids returned by `tileserver_list_styles`.
    pub style_id: String,
}

/// Input parameters for `McpHandler::tileserver_get_tile_metadata`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct GetTileMetadataArgs {
    /// Source id whose `TileMetadata` (bounds, zoom range, format) to return.
    pub source_id: String,
}

/// Input parameters for `McpHandler::tileserver_render_static_map`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct RenderStaticMapArgs {
    /// Style id used to render the map (must exist in `[[styles]]`).
    pub style_id: String,
    /// Longitude of the map center (WGS84 decimal degrees).
    pub lon: f64,
    /// Latitude of the map center (WGS84 decimal degrees).
    pub lat: f64,
    /// Zoom level (0-22). Higher values show more detail.
    pub zoom: f64,
    /// Image width in CSS pixels (1-2048).
    pub width: u32,
    /// Image height in CSS pixels (1-2048).
    pub height: u32,
    /// Optional camera bearing in degrees (default 0).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bearing: Option<f64>,
    /// Optional camera pitch in degrees (default 0).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pitch: Option<f64>,
}

/// Input parameters for `McpHandler::tileserver_get_tile`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct GetTileArgs {
    /// Source id whose tile to fetch.
    pub source_id: String,
    /// Zoom level (0-22).
    pub z: u8,
    /// Tile column index (XYZ scheme).
    pub x: u32,
    /// Tile row index (XYZ scheme, top-down).
    pub y: u32,
}

/// Input parameters for `McpHandler::tileserver_query_features_at_point`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct QueryFeaturesAtPointArgs {
    /// Source id (must be a PostgreSQL table source in v1).
    pub source_id: String,
    /// Longitude in WGS84 decimal degrees.
    pub lon: f64,
    /// Latitude in WGS84 decimal degrees.
    pub lat: f64,
    /// Optional half-side of the bbox built around the click point, in
    /// decimal degrees. Defaults to ~0.0001° (~10m at the equator).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius_deg: Option<f64>,
    /// Maximum number of features to return (default 10).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

/// Input parameters for `McpHandler::tileserver_query_features_cql2`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct QueryFeaturesCql2Args {
    /// PostgreSQL table source id.
    pub source_id: String,
    /// CQL2-text expression (e.g. `name = 'Berlin' AND population > 1000000`).
    pub cql2: String,
    /// Optional `[west, south, east, north]` bbox to combine with the filter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bbox: Option<[f64; 4]>,
    /// Maximum number of features to return (default 50).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

/// Input parameters for `McpHandler::tileserver_search_stac_items`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct SearchStacItemsArgs {
    /// STAC source id (must be a `type = "stac"` source).
    pub source_id: String,
    /// Optional `[west, south, east, north]` bbox in WGS84 degrees. With a
    /// bbox, a `dynamic` source searches its catalogue live. Without one, the
    /// result is the list of items found at server start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bbox: Option<[f64; 4]>,
    /// Optional capture time. For a live search: an RFC 3339 instant, or an
    /// interval `start/end` with `..` for an open end, for example
    /// `2024-06-01T00:00:00Z/2024-06-30T23:59:59Z`. It is sent to the
    /// catalogue. For the startup list: a prefix of the item datetime, for
    /// example `2024-06`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub datetime: Option<String>,
    /// Maximum number of items to return (default 10, maximum 1000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

/// Server info payload returned by `tileserver_get_server_info` — mirrors the
/// `/ping` admin endpoint so MCP clients can introspect runtime state without
/// hitting HTTP.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ServerInfoPayload {
    /// Crate version (matches `Cargo.toml` `package.version`).
    pub version: &'static str,
    /// Hash of the loaded TOML configuration.
    pub config_hash: String,
    /// Number of tile sources successfully loaded.
    pub loaded_sources: usize,
    /// Number of map styles successfully loaded.
    pub loaded_styles: usize,
    /// Whether the native MapLibre renderer pool is initialized.
    pub renderer_enabled: bool,
    /// Whether the in-process tile cache is active.
    pub cache_enabled: bool,
    /// Public base URL used for tile URL templates in TileJSON responses.
    pub base_url: String,
}

/// MCP server handler — holds a clone of the live [`AppState`] and dispatches
/// MCP tool calls to the underlying tile / style / render subsystems.
#[derive(Clone)]
pub struct McpHandler {
    state: Arc<AppState>,
}

impl McpHandler {
    /// Build a new handler bound to the given application state snapshot.
    ///
    /// The handler holds an `Arc<AppState>` rather than a `SharedState`
    /// reload handle: an MCP session sees a stable view for its entire
    /// lifetime, which is the conservative choice. To pick up reloads,
    /// re-construct the handler factory in [`crate::mcp::transport`].
    #[must_use]
    pub fn new(state: Arc<AppState>) -> Self {
        Self { state }
    }

    fn tilejson_for(&self, source_id: &str) -> Option<crate::sources::TileJson> {
        self.state
            .sources
            .get(source_id)
            .map(|src| src.metadata().to_tilejson(&self.state.base_url))
    }

    /// `tileserver_render_static_map`. `Err` carries the tool-error result.
    async fn render_static_map(
        &self,
        args: RenderStaticMapArgs,
    ) -> Result<CallToolResult, ToolFailure> {
        let renderer = self.state.renderer.as_ref().ok_or_else(|| {
            fail(tool_error(
                "native renderer is disabled; rebuild with --features raster and set render.pool_size > 0",
            ))
        })?;
        check_render_dimensions(args.width, args.height)?;
        let style = self.state.styles.get(&args.style_id).ok_or_else(|| {
            fail(tile_error_to_call_result(
                crate::error::TileServerError::StyleNotFound(args.style_id.clone()),
            ))
        })?;
        let style_json = self.render_style_json(&style.style_json)?;
        let render_options = RenderOptions::for_static(
            style.id.clone(),
            style_json,
            StaticType::Center {
                lon: args.lon,
                lat: args.lat,
                zoom: args.zoom,
                bearing: args.bearing,
                pitch: args.pitch,
            },
            args.width,
            args.height,
            1,
            ImageFormat::Webp,
            StaticQueryParams::default(),
        )
        .map_err(|e| fail(tool_error(format!("invalid render options: {e}"))))?;
        let bytes = renderer
            .render_static(render_options)
            .await
            .map_err(|e| fail(tile_error_to_call_result(e)))?;
        webp_image_result(&bytes)
    }

    /// The style with tile URLs pointing at this server, as JSON text.
    fn render_style_json(&self, style: &serde_json::Value) -> Result<String, ToolFailure> {
        let value = crate::styles::rewrite_style_for_api(
            style,
            &self.state.render_base_url,
            &crate::styles::UrlQueryParams::default(),
            &self.state.sources,
        );
        if !(value.is_object() || value.is_array()) {
            return Err(fail(tool_error(
                "rewritten style is neither an object nor an array",
            )));
        }
        serde_json::to_string(&value).map_err(|e| {
            fail(tile_error_to_call_result(
                crate::error::TileServerError::Internal(anyhow::anyhow!(
                    "failed to serialize rewritten style: {e}"
                )),
            ))
        })
    }
}

/// A tool-level failure, boxed: `CallToolResult` is too large to return by
/// value in an `Err`.
pub(super) type ToolFailure = Box<CallToolResult>;

pub(super) fn fail(result: CallToolResult) -> ToolFailure {
    Box::new(result)
}

/// Both sides in `1..=MAX_RENDER_DIMENSION`.
fn check_render_dimensions(width: u32, height: u32) -> Result<(), ToolFailure> {
    if width == 0 || height == 0 {
        return Err(fail(tool_error(
            "width and height must be greater than zero",
        )));
    }
    if width > MAX_RENDER_DIMENSION || height > MAX_RENDER_DIMENSION {
        return Err(fail(tool_error(format!(
            "image dimensions exceed MCP cap (max {MAX_RENDER_DIMENSION}x{MAX_RENDER_DIMENSION}); got {width}x{height}"
        ))));
    }
    Ok(())
}

/// Base64 WebP image content, refused above [`MAX_RENDER_BYTES`].
fn webp_image_result(bytes: &[u8]) -> Result<CallToolResult, ToolFailure> {
    if bytes.len() > MAX_RENDER_BYTES {
        return Err(fail(tool_error(format!(
            "rendered image is {} bytes; exceeds MCP soft cap of {MAX_RENDER_BYTES} bytes \u{2014} request smaller dimensions",
            bytes.len()
        ))));
    }
    Ok(CallToolResult::success(vec![ContentBlock::image(
        BASE64_STANDARD.encode(bytes),
        "image/webp",
    )]))
}

#[tool_router]
impl McpHandler {
    #[tool(
        name = "tileserver_list_sources",
        description = "List all registered tile sources with their TileJSON metadata. Use this to discover what data is available before calling tileserver_get_tile or tileserver_get_source_tilejson."
    )]
    async fn tileserver_list_sources(
        &self,
        _params: Parameters<EmptyArgs>,
    ) -> Result<CallToolResult, McpError> {
        let ids = self.state.sources.ids();
        let mut tilejsons: Vec<crate::sources::TileJson> = Vec::with_capacity(ids.len());
        for id in ids {
            if let Some(tj) = self.tilejson_for(id) {
                tilejsons.push(tj);
            }
        }
        match ContentBlock::json(&tilejsons) {
            Ok(content) => Ok(CallToolResult::success(vec![content])),
            Err(err) => Ok(tile_error_to_call_result(
                crate::error::TileServerError::Internal(anyhow::anyhow!(
                    "failed to serialize source list: {err}"
                )),
            )),
        }
    }

    #[tool(
        name = "tileserver_get_source_tilejson",
        description = "Return the TileJSON 3.0 metadata for a single tile source (bounds, zoom range, tile URL template, vector layers)."
    )]
    async fn tileserver_get_source_tilejson(
        &self,
        params: Parameters<GetSourceTilejsonArgs>,
    ) -> Result<CallToolResult, McpError> {
        let Parameters(GetSourceTilejsonArgs { source_id }) = params;
        let Some(tj) = self.tilejson_for(&source_id) else {
            return Ok(tile_error_to_call_result(
                crate::error::TileServerError::SourceNotFound(source_id),
            ));
        };
        match ContentBlock::json(&tj) {
            Ok(c) => Ok(CallToolResult::success(vec![c])),
            Err(e) => Ok(tile_error_to_call_result(
                crate::error::TileServerError::Internal(anyhow::anyhow!(
                    "failed to serialize TileJSON: {e}"
                )),
            )),
        }
    }

    #[tool(
        name = "tileserver_list_styles",
        description = "List all registered map styles with their ids, names, and URLs."
    )]
    async fn tileserver_list_styles(
        &self,
        _params: Parameters<EmptyArgs>,
    ) -> Result<CallToolResult, McpError> {
        let infos = self.state.styles.all_infos(&self.state.base_url);
        match ContentBlock::json(&infos) {
            Ok(c) => Ok(CallToolResult::success(vec![c])),
            Err(e) => Ok(tile_error_to_call_result(
                crate::error::TileServerError::Internal(anyhow::anyhow!(
                    "failed to serialize style list: {e}"
                )),
            )),
        }
    }

    #[tool(
        name = "tileserver_get_style",
        description = "Return the full MapLibre style JSON for a registered style. The style is returned verbatim — URLs may be relative."
    )]
    async fn tileserver_get_style(
        &self,
        params: Parameters<GetStyleArgs>,
    ) -> Result<CallToolResult, McpError> {
        let Parameters(GetStyleArgs { style_id }) = params;
        let Some(style) = self.state.styles.get(&style_id) else {
            return Ok(tile_error_to_call_result(
                crate::error::TileServerError::StyleNotFound(style_id),
            ));
        };
        match ContentBlock::json(&style.style_json) {
            Ok(c) => Ok(CallToolResult::success(vec![c])),
            Err(e) => Ok(tile_error_to_call_result(
                crate::error::TileServerError::Internal(anyhow::anyhow!(
                    "failed to serialize style JSON: {e}"
                )),
            )),
        }
    }

    #[tool(
        name = "tileserver_get_tile_metadata",
        description = "Return the raw TileMetadata (bounds, minzoom, maxzoom, format, vector_layers) for a source. Lower-level than tileserver_get_source_tilejson. For a STAC source the result also has a `stac` object: collection, asset_role, dynamic, datetime, max_items, max_total_items, mosaic_max_assets, search_bbox_pad, mosaic_seam_fill and pixel_selection."
    )]
    async fn tileserver_get_tile_metadata(
        &self,
        params: Parameters<GetTileMetadataArgs>,
    ) -> Result<CallToolResult, McpError> {
        let Parameters(GetTileMetadataArgs { source_id }) = params;
        let Some(source) = self.state.sources.get(&source_id) else {
            return Ok(tile_error_to_call_result(
                crate::error::TileServerError::SourceNotFound(source_id),
            ));
        };
        Ok(json_result(&tile_metadata(source.as_ref()), "TileMetadata"))
    }

    #[tool(
        name = "tileserver_get_server_info",
        description = "Return version, config hash, loaded source/style counts, and runtime feature flags for the tileserver-rs process."
    )]
    async fn tileserver_get_server_info(
        &self,
        _params: Parameters<EmptyArgs>,
    ) -> Result<CallToolResult, McpError> {
        let payload = ServerInfoPayload {
            version: env!("CARGO_PKG_VERSION"),
            config_hash: "unavailable-from-mcp".to_string(),
            loaded_sources: self.state.sources.len(),
            loaded_styles: self.state.styles.len(),
            renderer_enabled: self.state.renderer.is_some(),
            cache_enabled: self.state.sources.cache().is_some(),
            base_url: self.state.base_url.clone(),
        };
        match ContentBlock::json(&payload) {
            Ok(c) => Ok(CallToolResult::success(vec![c])),
            Err(e) => Ok(tile_error_to_call_result(
                crate::error::TileServerError::Internal(anyhow::anyhow!(
                    "failed to serialize ServerInfo: {e}"
                )),
            )),
        }
    }

    #[tool(
        name = "tileserver_render_static_map",
        description = "Render a static map image (WebP, base64-encoded) at the given center, zoom, and dimensions. Requires the native renderer to be enabled. Max dimensions: 2048x2048."
    )]
    async fn tileserver_render_static_map(
        &self,
        params: Parameters<RenderStaticMapArgs>,
    ) -> Result<CallToolResult, McpError> {
        let Parameters(args) = params;
        Ok(self
            .render_static_map(args)
            .await
            .unwrap_or_else(|failure| *failure))
    }

    #[tool(
        name = "tileserver_get_tile",
        description = "Fetch the raw bytes of a vector or raster tile at z/x/y. Returns base64-encoded bytes with the source's content type."
    )]
    async fn tileserver_get_tile(
        &self,
        params: Parameters<GetTileArgs>,
    ) -> Result<CallToolResult, McpError> {
        let Parameters(GetTileArgs { source_id, z, x, y }) = params;

        let tile = match self.state.sources.get_tile(&source_id, z, x, y).await {
            Ok(Some(t)) => t,
            Ok(None) => {
                return Ok(tile_error_to_call_result(
                    crate::error::TileServerError::TileNotFound { z, x, y },
                ));
            }
            Err(e) => return Ok(tile_error_to_call_result(e)),
        };

        let mime = tile.format.content_type();
        let encoded = BASE64_STANDARD.encode(&tile.data);

        let summary = serde_json::json!({
            "source_id": source_id,
            "z": z,
            "x": x,
            "y": y,
            "format": tile.format.extension(),
            "size_bytes": tile.data.len(),
            "mime_type": mime,
            "data_base64": encoded,
        });
        match ContentBlock::json(&summary) {
            Ok(c) => Ok(CallToolResult::success(vec![c])),
            Err(e) => Ok(tile_error_to_call_result(
                crate::error::TileServerError::Internal(anyhow::anyhow!(
                    "failed to serialize tile payload: {e}"
                )),
            )),
        }
    }

    #[tool(
        name = "tileserver_query_features_at_point",
        description = "Query features intersecting a click point on a PostgreSQL table source. Only PostgreSQL-backed sources are supported in v1; other source types return an error result."
    )]
    async fn tileserver_query_features_at_point(
        &self,
        params: Parameters<QueryFeaturesAtPointArgs>,
    ) -> Result<CallToolResult, McpError> {
        let Parameters(args) = params;
        let _ = args.lon;
        let _ = args.lat;
        let _ = args.radius_deg;
        let _ = args.limit.unwrap_or(POINT_QUERY_DEFAULT_LIMIT);

        #[cfg(not(feature = "postgres"))]
        {
            let _ = args.source_id;
            return Ok(tool_error(
                "feature query at point requires the `postgres` feature; this binary was built without it",
            ));
        }

        #[cfg(feature = "postgres")]
        {
            point_query_postgres(&self.state, &args).await
        }
    }

    #[tool(
        name = "tileserver_query_features_cql2",
        description = "Run a CQL2-text filter against a PostgreSQL feature source. Returns a GeoJSON FeatureCollection. Requires the `postgres` feature."
    )]
    async fn tileserver_query_features_cql2(
        &self,
        params: Parameters<QueryFeaturesCql2Args>,
    ) -> Result<CallToolResult, McpError> {
        let Parameters(args) = params;
        let _ = args;
        #[cfg(not(feature = "postgres"))]
        {
            return Ok(tool_error(
                "tileserver_query_features_cql2 requires the `postgres` feature; this binary was built without it",
            ));
        }
        #[cfg(feature = "postgres")]
        {
            cql2_query_postgres(&self.state, &args).await
        }
    }

    #[tool(
        name = "tileserver_search_stac_items",
        description = "Search the items of a STAC source. With a `bbox`, a `dynamic` source searches its catalogue live, with the same collection, asset role, item limits and cache as its tiles; `search` is then `live` and `complete` says if the catalogue has no more items for the bbox. Otherwise the result is the list of items found at server start (`search` is `startup`). Returns a GeoJSON FeatureCollection with id, bbox, datetime, cloud_cover, grid_code and href per item. Requires the `stac` feature."
    )]
    async fn tileserver_search_stac_items(
        &self,
        params: Parameters<SearchStacItemsArgs>,
    ) -> Result<CallToolResult, McpError> {
        let Parameters(args) = params;
        let _ = args;
        #[cfg(not(feature = "stac"))]
        {
            return Ok(tool_error(
                "tileserver_search_stac_items requires the `stac` feature; this binary was built without it",
            ));
        }
        #[cfg(feature = "stac")]
        {
            Ok(stac_search(&self.state, &args)
                .await
                .unwrap_or_else(|failure| *failure))
        }
    }

    #[tool(
        name = "tileserver_get_tile_geojson",
        description = "Return the features of one vector tile as a GeoJSON FeatureCollection with WGS84 longitude and latitude. Each feature has its layer in the `_layer` property. `layers` gives the feature count of every layer of the tile. Use `layer` and `limit` to get less. When `truncated` is true, call again with `offset` set to `next_offset` for the next features. Works for vector (PBF) sources."
    )]
    async fn tileserver_get_tile_geojson(
        &self,
        params: Parameters<GetTileGeojsonArgs>,
    ) -> Result<CallToolResult, McpError> {
        let Parameters(args) = params;
        Ok(read_tools::tile_geojson(&self.state, args)
            .await
            .unwrap_or_else(|failure| *failure))
    }

    #[tool(
        name = "tileserver_get_source_schema",
        description = "Return the layers of a source with the name and type of each field, plus the zoom range, bounds and layer count. Use it to learn the layer and field names before you write a filter or a style."
    )]
    async fn tileserver_get_source_schema(
        &self,
        params: Parameters<SourceArgs>,
    ) -> Result<CallToolResult, McpError> {
        let Parameters(args) = params;
        Ok(read_tools::source_schema(&self.state, &args).unwrap_or_else(|failure| *failure))
    }

    #[tool(
        name = "tileserver_inspect_tile",
        description = "Inspect one stored tile: its stored and decompressed size and, for a vector tile, the feature count, geometry types and property keys of each layer. Use it to find where a tile is heavy or which properties a layer really has. `found` is false when the source has no tile at the address."
    )]
    async fn tileserver_inspect_tile(
        &self,
        params: Parameters<InspectTileArgs>,
    ) -> Result<CallToolResult, McpError> {
        let Parameters(args) = params;
        Ok(read_tools::inspect_tile(&self.state, &args)
            .await
            .unwrap_or_else(|failure| *failure))
    }

    #[tool(
        name = "tileserver_get_composite_tilejson",
        description = "Return the TileJSON of two to eight vector sources merged into one tile set: the layers of all members, the zoom range that all members have, and the tile URL `/data/{a+b}/{z}/{x}/{y}.pbf`."
    )]
    async fn tileserver_get_composite_tilejson(
        &self,
        params: Parameters<GetCompositeTilejsonArgs>,
    ) -> Result<CallToolResult, McpError> {
        let Parameters(args) = params;
        Ok(read_tools::composite_tilejson(&self.state, &args).unwrap_or_else(|failure| *failure))
    }

    #[tool(
        name = "tileserver_list_fonts",
        description = "List the font stacks of the server and the glyph URL template. A style must use these names in `text-font`."
    )]
    async fn tileserver_list_fonts(
        &self,
        _params: Parameters<EmptyArgs>,
    ) -> Result<CallToolResult, McpError> {
        Ok(read_tools::list_fonts(&self.state).await)
    }

    #[tool(
        name = "tileserver_get_wmts_capabilities",
        description = "Return the WMTS capabilities XML of a style, for desktop GIS clients such as QGIS and ArcGIS."
    )]
    async fn tileserver_get_wmts_capabilities(
        &self,
        params: Parameters<GetWmtsCapabilitiesArgs>,
    ) -> Result<CallToolResult, McpError> {
        let Parameters(args) = params;
        Ok(read_tools::wmts_capabilities(&self.state, &args).unwrap_or_else(|failure| *failure))
    }

    #[tool(
        name = "tileserver_get_queryables",
        description = "Return the columns of a PostgreSQL table source: the JSON Schema type of each column, whether a CQL2 filter can use it (`filterable`) and whether results can be sorted by it (`sortable`), plus the geometry column, geometry type, SRID and id column. Call it before tileserver_query_features_cql2. Requires the `postgres` feature."
    )]
    async fn tileserver_get_queryables(
        &self,
        params: Parameters<SourceArgs>,
    ) -> Result<CallToolResult, McpError> {
        let Parameters(args) = params;
        let _ = args;
        #[cfg(not(feature = "postgres"))]
        {
            return Ok(tool_error(
                "tileserver_get_queryables requires the `postgres` feature; this binary was built without it",
            ));
        }
        #[cfg(feature = "postgres")]
        {
            Ok(read_tools::queryables(&self.state, &args)
                .await
                .unwrap_or_else(|failure| *failure))
        }
    }
}

#[tool_handler]
impl ServerHandler for McpHandler {
    fn get_info(&self) -> ServerConfig {
        let capabilities = ServerCapabilities::builder()
            .enable_tools()
            .enable_resources()
            .enable_prompts()
            .build();
        ServerConfig::new(capabilities)
            .with_protocol_version(ProtocolVersion::default())
            .with_server_info(
                rmcp::model::Implementation::new("tileserver-rs", env!("CARGO_PKG_VERSION"))
                    .with_title("tileserver-rs MCP"),
            )
            .with_instructions(
                "tileserver-rs exposes vector tile sources, map styles, and a native renderer. \
                 Use tileserver_list_sources and tileserver_list_styles to discover content. \
                 Use tileserver_get_source_schema for the layers and fields of a source, \
                 tileserver_get_tile_geojson to read the features of a tile, and \
                 tileserver_get_queryables before a CQL2 query. \
                 Use tileserver_render_static_map to produce preview images. \
                 Resources at tileserver://styles/{id} and tileserver://data/{id}.json mirror \
                 the introspection tools as read-only handles. \
                 Prompts (describe_style, suggest_cql2_filter, render_location_preview, \
                 explain_tile_metadata) provide reusable scaffolds for common workflows.",
            )
    }

    async fn list_resource_templates(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourceTemplatesResult, McpError> {
        Ok(list_resource_templates())
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, McpError> {
        Ok(read_resource(&request.uri, &self.state)?.into())
    }

    async fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListPromptsResult, McpError> {
        Ok(list_prompts())
    }

    async fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<GetPromptResponse, McpError> {
        Ok(get_prompt(&request)?.into())
    }

    async fn on_cancelled(
        &self,
        _notification: rmcp::model::CancelledNotificationParam,
        _context: NotificationContext<RoleServer>,
    ) {
    }
}

#[cfg(feature = "postgres")]
async fn point_query_postgres(
    state: &Arc<AppState>,
    args: &QueryFeaturesAtPointArgs,
) -> Result<CallToolResult, McpError> {
    let table = match postgres_table(
        state,
        &args.source_id,
        "; feature query at point is only supported for PostgreSQL table sources currently",
    ) {
        Ok(t) => t,
        Err(failure) => return Ok(*failure),
    };
    let radius = args.radius_deg.unwrap_or(0.0001).abs();
    let bbox = [
        args.lon - radius,
        args.lat - radius,
        args.lon + radius,
        args.lat + radius,
    ];
    let limit = args
        .limit
        .unwrap_or(POINT_QUERY_DEFAULT_LIMIT)
        .clamp(1, 1000);
    Ok(
        match table
            .query_features_geojson(Some(bbox), 4326, 4326, None, None, limit, 0)
            .await
        {
            Ok((features, _)) => feature_collection_result(&features, None),
            Err(e) => tile_error_to_call_result(e),
        },
    )
}

#[cfg(feature = "postgres")]
async fn cql2_query_postgres(
    state: &Arc<AppState>,
    args: &QueryFeaturesCql2Args,
) -> Result<CallToolResult, McpError> {
    let table = match postgres_table(state, &args.source_id, "") {
        Ok(t) => t,
        Err(failure) => return Ok(*failure),
    };
    // The same gate as the OGC `filter=` parameter: only the table's own
    // columns, and the expression must survive a parse/print round trip.
    // Translating the raw CQL2 instead would let a caller put any SQL
    // function call (for example `pg_sleep(10) = 1`) or any column into the
    // WHERE clause.
    let sql = match crate::routes::ogc_filter::translate_filter_to_sql(
        args.cql2.trim(),
        Some("cql2-text"),
        &table.table_info().properties,
    ) {
        Ok(sql) => sql,
        Err(e) => return Ok(tool_error(format!("invalid CQL2 filter: {e}"))),
    };
    let limit = args
        .limit
        .unwrap_or(CQL2_QUERY_DEFAULT_LIMIT)
        .clamp(1, 1000);
    Ok(
        match table
            .query_features_geojson(args.bbox, 4326, 4326, Some(&sql), Some(4326), limit, 0)
            .await
        {
            Ok((features, matched)) => feature_collection_result(&features, Some(matched)),
            Err(e) => tile_error_to_call_result(e),
        },
    )
}

/// The PostgreSQL table source `source_id`, or the tool error to return.
#[cfg(feature = "postgres")]
pub(super) fn postgres_table<'a>(
    state: &'a AppState,
    source_id: &str,
    not_a_table_hint: &str,
) -> Result<&'a crate::sources::postgres::PostgresTableSource, ToolFailure> {
    let source = state.sources.get(source_id).ok_or_else(|| {
        fail(tile_error_to_call_result(
            crate::error::TileServerError::SourceNotFound(source_id.to_string()),
        ))
    })?;
    source
        .as_any()
        .downcast_ref::<crate::sources::postgres::PostgresTableSource>()
        .ok_or_else(|| {
            fail(tool_error(format!(
                "source '{source_id}' is not a PostgreSQL table source{not_a_table_hint}"
            )))
        })
}

/// A GeoJSON FeatureCollection as JSON tool content. `numberMatched` is
/// included when known.
#[cfg(feature = "postgres")]
fn feature_collection_result(
    features: &[serde_json::Value],
    matched: Option<i64>,
) -> CallToolResult {
    let mut fc = serde_json::json!({
        "type": "FeatureCollection",
        "features": features,
        "numberReturned": features.len(),
    });
    if let Some(matched) = matched {
        fc["numberMatched"] = matched.into();
    }
    match ContentBlock::json(&fc) {
        Ok(c) => CallToolResult::success(vec![c]),
        Err(e) => tile_error_to_call_result(crate::error::TileServerError::Internal(
            anyhow::anyhow!("failed to serialize FeatureCollection: {e}"),
        )),
    }
}

/// The `TileMetadata` of `source` as JSON. A STAC source also gets a `stac`
/// object with the settings that decide what its tiles show.
fn tile_metadata(source: &dyn crate::sources::TileSource) -> serde_json::Value {
    let mut metadata = serde_json::json!(source.metadata());
    #[cfg(feature = "stac")]
    if let Some(stac) = source
        .as_any()
        .downcast_ref::<crate::sources::stac::StacSource>()
    {
        metadata["stac"] = serde_json::json!(stac.settings());
    }
    metadata
}

/// `value` as JSON tool content. `what` names the payload in the error for a
/// value that cannot be serialized.
fn json_result<T: Serialize>(value: &T, what: &str) -> CallToolResult {
    match ContentBlock::json(value) {
        Ok(c) => CallToolResult::success(vec![c]),
        Err(e) => tile_error_to_call_result(crate::error::TileServerError::Internal(
            anyhow::anyhow!("failed to serialize {what}: {e}"),
        )),
    }
}

/// `tileserver_search_stac_items`. `Err` carries the tool-error result.
#[cfg(feature = "stac")]
async fn stac_search(
    state: &Arc<AppState>,
    args: &SearchStacItemsArgs,
) -> Result<CallToolResult, ToolFailure> {
    use crate::sources::stac::StacSource;

    let source = state.sources.get(&args.source_id).ok_or_else(|| {
        fail(tile_error_to_call_result(
            crate::error::TileServerError::SourceNotFound(args.source_id.clone()),
        ))
    })?;
    let stac_source = source
        .as_any()
        .downcast_ref::<StacSource>()
        .ok_or_else(|| {
            fail(tool_error(format!(
                "source '{}' is not a STAC source",
                args.source_id
            )))
        })?;
    if let Some(bbox) = args.bbox {
        check_search_bbox(bbox)?;
    }
    let limit = args
        .limit
        .unwrap_or(STAC_SEARCH_DEFAULT_LIMIT)
        .clamp(1, 1000) as usize;
    let datetime = args.datetime.as_deref().map(str::trim);

    let live = match args.bbox {
        Some(bbox) => live_stac_items(stac_source, bbox, datetime).await?,
        None => None,
    };
    let found = match live {
        Some(found) => found,
        None => startup_stac_items(stac_source, args.bbox, datetime)?,
    };
    Ok(json_result(
        &found.feature_collection(limit),
        "STAC FeatureCollection",
    ))
}

/// The items of one `tileserver_search_stac_items` call, before `limit`.
#[cfg(feature = "stac")]
struct StacItems {
    assets: Vec<crate::sources::stac::StacAsset>,
    /// `Some` for a live search: does the catalogue have no more items?
    complete: Option<bool>,
}

#[cfg(feature = "stac")]
impl StacItems {
    fn feature_collection(&self, limit: usize) -> serde_json::Value {
        let features: Vec<_> = self
            .assets
            .iter()
            .take(limit)
            .map(|asset| {
                serde_json::json!({
                    "type": "Feature",
                    "id": asset.id,
                    "bbox": asset.bbox,
                    "properties": {
                        "title": asset.title,
                        "datetime": asset.datetime,
                        "cloud_cover": asset.cloud_cover,
                        "grid_code": asset.grid_code,
                        "href": asset.href,
                    },
                    "geometry": null,
                })
            })
            .collect();
        let mut collection = serde_json::json!({
            "type": "FeatureCollection",
            "numberMatched": self.assets.len(),
            "numberReturned": features.len(),
            "features": features,
            "search": if self.complete.is_some() { "live" } else { "startup" },
        });
        if let Some(complete) = self.complete {
            collection["complete"] = complete.into();
        }
        collection
    }
}

/// A `[west, south, east, north]` box inside the WGS84 range, with
/// `south <= north`. `west > east` is valid: the box crosses the antimeridian.
#[cfg(feature = "stac")]
fn check_search_bbox(bbox: [f64; 4]) -> Result<(), ToolFailure> {
    let [west, south, east, north] = bbox;
    let lon_ok = |lon: f64| (-180.0..=180.0).contains(&lon);
    let lat_ok = |lat: f64| (-90.0..=90.0).contains(&lat);
    if lon_ok(west) && lon_ok(east) && lat_ok(south) && lat_ok(north) && south <= north {
        return Ok(());
    }
    Err(fail(tool_error(format!(
        "invalid bbox {bbox:?}; expected [west, south, east, north] in WGS84 degrees with south <= north"
    ))))
}

/// Search the catalogue of a dynamic source for `bbox`. `None` for a source
/// that is not dynamic: it has only its startup items.
#[cfg(feature = "stac")]
async fn live_stac_items(
    source: &crate::sources::stac::StacSource,
    bbox: [f64; 4],
    datetime: Option<&str>,
) -> Result<Option<StacItems>, ToolFailure> {
    if !source.settings().dynamic {
        return Ok(None);
    }
    let datetime = datetime
        .map(crate::config::validate_datetime_filter)
        .transpose()
        .map_err(|reason| fail(tool_error(reason)))?;
    let found = source
        .search_live(bbox, datetime.as_deref())
        .await
        .map_err(|e| fail(tile_error_to_call_result(e)))?;
    Ok(found.map(|found| StacItems {
        assets: found.assets,
        complete: Some(found.complete),
    }))
}

/// The items found at server start, filtered by `bbox` and by a prefix of the
/// item datetime.
#[cfg(feature = "stac")]
fn startup_stac_items(
    source: &crate::sources::stac::StacSource,
    bbox: Option<[f64; 4]>,
    datetime: Option<&str>,
) -> Result<StacItems, ToolFailure> {
    if datetime.is_some_and(|prefix| prefix.contains('/')) {
        return Err(fail(tool_error(
            "a datetime interval needs a live search: a `dynamic` STAC source and a `bbox`",
        )));
    }
    let assets = source
        .discovered_assets()
        .iter()
        .filter(|asset| {
            bbox.is_none_or(|bbox| crate::sources::stac::bbox_touches(asset.bbox, bbox))
        })
        .filter(|asset| match (datetime, asset.datetime.as_deref()) {
            (None, _) => true,
            (Some(_), None) => false,
            (Some(prefix), Some(asset_datetime)) => asset_datetime.starts_with(prefix),
        })
        .cloned()
        .collect();
    Ok(StacItems {
        assets,
        complete: None,
    })
}

#[cfg(test)]
mod render_static_tests {
    use super::*;

    fn text(result: &CallToolResult) -> String {
        serde_json::to_string(result).unwrap()
    }

    #[test]
    fn dimensions_must_be_positive_and_within_the_cap() {
        assert!(check_render_dimensions(1, MAX_RENDER_DIMENSION).is_ok());
        let zero = check_render_dimensions(0, 10).unwrap_err();
        assert_eq!(zero.is_error, Some(true));
        assert!(text(&zero).contains("greater than zero"));
        let big = check_render_dimensions(MAX_RENDER_DIMENSION + 1, 10).unwrap_err();
        assert!(text(&big).contains(&format!("got {}x10", MAX_RENDER_DIMENSION + 1)));
    }

    #[test]
    fn webp_result_is_base64_image_and_refuses_oversize() {
        let ok = webp_image_result(&[1, 2, 3]).unwrap();
        let json = text(&ok);
        assert!(
            json.contains("image/webp") && json.contains("AQID"),
            "{json}"
        );
        let err = webp_image_result(&vec![0; MAX_RENDER_BYTES + 1]).unwrap_err();
        assert_eq!(err.is_error, Some(true));
        assert!(text(&err).contains("soft cap"));
    }
}

/// `tileserver_search_stac_items` and the `stac` object of
/// `tileserver_get_tile_metadata`, against a local mock STAC API.
#[cfg(all(test, feature = "stac"))]
mod stac_tests {
    use super::*;
    use std::sync::Mutex;

    type Requests = Arc<Mutex<Vec<serde_json::Value>>>;

    /// Item `a` covers lon -122.5..-122.3, item `b` covers -122.3..-122.1.
    /// Both cover lat 37.7..37.9 and were captured on 2024-01-01.
    fn item(id: &str, west: f64) -> serde_json::Value {
        let cog = format!(
            "{}/../../data/raster/test-rgb.cog.tif",
            env!("CARGO_MANIFEST_DIR")
        );
        serde_json::json!({
            "type": "Feature", "stac_version": "1.0.0", "id": id,
            "geometry": null, "bbox": [west, 37.7, west + 0.2, 37.9],
            "properties": { "datetime": "2024-01-01T00:00:00Z", "grid:code": format!("MGRS-{id}") },
            "links": [],
            "assets": { "visual": { "href": cog, "roles": ["visual"] } }
        })
    }

    /// A STAC API whose `/search` answers with items `a` and `b`, and records
    /// each request body.
    async fn mock_api() -> (String, Requests) {
        use axum::{Json, Router, routing::post};
        let requests: Requests = Arc::default();
        let log = requests.clone();
        let app = Router::new().route(
            "/search",
            post(move |Json(body): Json<serde_json::Value>| {
                // The catalogue is "down" for every search of the year 1999.
                let down = body["datetime"]
                    .as_str()
                    .is_some_and(|datetime| datetime.starts_with("1999"));
                log.lock().unwrap().push(body);
                async move {
                    if down {
                        return Err(axum::http::StatusCode::BAD_GATEWAY);
                    }
                    Ok(Json(serde_json::json!({
                        "type": "FeatureCollection",
                        "features": [item("a", -122.5), item("b", -122.3)]
                    })))
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        (base, requests)
    }

    /// App state with the STAC source `s2` (and the vector-free PNG source
    /// that `StacSource` is), `dynamic` as given.
    async fn state(api: &str, dynamic: bool) -> Arc<AppState> {
        let config: crate::config::SourceConfig = toml::from_str(&format!(
            "id = \"s2\"\ntype = \"stac\"\npath = \"{api}\"\ncollection = \"sentinel\"\n\
             max_items = 7\ndynamic = {dynamic}\n[options]\nallow_local_hrefs = \"true\"\n"
        ))
        .unwrap();
        let mut sources = crate::sources::SourceManager::new();
        sources.load_source(&config).await.unwrap();
        Arc::new(AppState {
            sources: Arc::new(sources),
            styles: Arc::new(crate::styles::StyleManager::new()),
            renderer: None,
            base_url: "http://localhost:8080".into(),
            render_base_url: "http://127.0.0.1:8080".into(),
            ui_enabled: false,
            fonts_dir: None,
            files_dir: None,
            upload_dir: None,
        })
    }

    fn args(value: serde_json::Value) -> SearchStacItemsArgs {
        serde_json::from_value(value).unwrap()
    }

    /// The tool result: `Ok` with the FeatureCollection, `Err` with the text
    /// of a tool error.
    async fn search(
        state: &Arc<AppState>,
        value: serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        let result = stac_search(state, &args(value))
            .await
            .unwrap_or_else(|failure| *failure);
        let text = serde_json::to_value(&result).unwrap()["content"][0]["text"]
            .as_str()
            .unwrap()
            .to_string();
        if result.is_error == Some(true) {
            Err(text)
        } else {
            Ok(serde_json::from_str(&text).unwrap())
        }
    }

    fn ids(collection: &serde_json::Value) -> Vec<&str> {
        collection["features"]
            .as_array()
            .unwrap()
            .iter()
            .map(|feature| feature["id"].as_str().unwrap())
            .collect()
    }

    /// A box 0.1 degree wide, inside item `b` only.
    const IN_B: [f64; 4] = [-122.25, 37.75, -122.15, 37.85];

    #[tokio::test]
    async fn dynamic_source_with_a_bbox_searches_the_catalogue() {
        let (api, requests) = mock_api().await;
        let state = state(&api, true).await;
        let at_start = requests.lock().unwrap().len();

        let found = search(
            &state,
            serde_json::json!({ "source_id": "s2", "bbox": IN_B }),
        )
        .await
        .unwrap();

        assert_eq!(found["search"], "live");
        assert_eq!(
            found["complete"], true,
            "2 items are fewer than max_items = 7"
        );
        assert_eq!(found["numberMatched"], 2);
        assert_eq!(
            ids(&found),
            ["a", "b"],
            "the catalogue decides what matches"
        );
        assert_eq!(found["features"][0]["properties"]["grid_code"], "MGRS-a");
        assert_eq!(
            found["features"][0]["properties"]["datetime"], "2024-01-01T00:00:00+00:00",
            "the `stac` crate writes the UTC offset as +00:00"
        );

        let sent = requests.lock().unwrap()[at_start..].to_vec();
        assert_eq!(sent.len(), 1, "one search request");
        assert_eq!(sent[0]["bbox"], serde_json::json!(IN_B));
        assert_eq!(sent[0]["collections"], serde_json::json!(["sentinel"]));
        assert_eq!(sent[0]["limit"], 7);
        assert!(sent[0].get("datetime").is_none());

        // The same search again is answered from the search cache.
        search(
            &state,
            serde_json::json!({ "source_id": "s2", "bbox": IN_B }),
        )
        .await
        .unwrap();
        assert_eq!(requests.lock().unwrap().len(), at_start + 1);
    }

    #[tokio::test]
    async fn live_search_sends_a_datetime_interval_to_the_catalogue() {
        let (api, requests) = mock_api().await;
        let state = state(&api, true).await;
        let interval = "2024-06-01T00:00:00Z/2024-06-30T23:59:59Z";

        let found = search(
            &state,
            serde_json::json!({ "source_id": "s2", "bbox": IN_B, "datetime": interval, "limit": 1 }),
        )
        .await
        .unwrap();

        assert_eq!(found["numberMatched"], 2);
        assert_eq!(found["numberReturned"], 1);
        assert_eq!(ids(&found), ["a"]);
        let sent = requests.lock().unwrap().last().cloned().unwrap();
        assert_eq!(sent["datetime"], interval);
    }

    #[tokio::test]
    async fn live_search_refuses_a_datetime_that_is_not_a_stac_datetime() {
        let (api, requests) = mock_api().await;
        let state = state(&api, true).await;
        let at_start = requests.lock().unwrap().len();

        let err = search(
            &state,
            serde_json::json!({ "source_id": "s2", "bbox": IN_B, "datetime": "2024-06" }),
        )
        .await
        .unwrap_err();

        assert!(err.contains("is not an RFC 3339 instant"), "{err}");
        assert_eq!(
            requests.lock().unwrap().len(),
            at_start,
            "no request is sent"
        );
    }

    #[tokio::test]
    async fn live_search_reports_a_catalogue_that_does_not_answer() {
        let (api, _) = mock_api().await;
        let state = state(&api, true).await;

        let err = search(
            &state,
            serde_json::json!({
                "source_id": "s2", "bbox": IN_B, "datetime": "1999-01-01T00:00:00Z"
            }),
        )
        .await
        .unwrap_err();

        assert!(
            err.contains("502"),
            "the error names the HTTP status: {err}"
        );
    }

    #[tokio::test]
    async fn a_source_that_is_not_stac_is_refused() {
        let (api, _) = mock_api().await;
        let stac = state(&api, false).await;
        let pmtiles: crate::config::SourceConfig = toml::from_str(&format!(
            "id = \"vector\"\ntype = \"pmtiles\"\npath = \"{}/../../data/tiles/protomaps-sample.pmtiles\"\n",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let mut sources = crate::sources::SourceManager::new();
        sources.load_source(&pmtiles).await.unwrap();
        let state = Arc::new(AppState {
            sources: Arc::new(sources),
            styles: stac.styles.clone(),
            renderer: None,
            base_url: stac.base_url.clone(),
            render_base_url: stac.render_base_url.clone(),
            ui_enabled: false,
            fonts_dir: None,
            files_dir: None,
            upload_dir: None,
        });

        let err = search(&state, serde_json::json!({ "source_id": "vector" }))
            .await
            .unwrap_err();
        assert_eq!(err, "source 'vector' is not a STAC source");

        let metadata = tile_metadata(state.sources.get("vector").unwrap().as_ref());
        assert!(
            metadata.get("stac").is_none(),
            "only a STAC source has `stac`"
        );
    }

    #[tokio::test]
    async fn bbox_outside_wgs84_is_refused() {
        let (api, _) = mock_api().await;
        let state = state(&api, true).await;
        let err = search(
            &state,
            serde_json::json!({ "source_id": "s2", "bbox": [-200.0, 0.0, 10.0, 10.0] }),
        )
        .await
        .unwrap_err();
        assert!(err.contains("invalid bbox"), "{err}");
    }

    #[tokio::test]
    async fn dynamic_source_without_a_bbox_lists_the_startup_items() {
        let (api, requests) = mock_api().await;
        let state = state(&api, true).await;
        let at_start = requests.lock().unwrap().len();

        let found = search(&state, serde_json::json!({ "source_id": "s2" }))
            .await
            .unwrap();

        assert_eq!(found["search"], "startup");
        assert!(found.get("complete").is_none());
        assert_eq!(ids(&found), ["a", "b"]);
        assert_eq!(requests.lock().unwrap().len(), at_start);
    }

    #[tokio::test]
    async fn static_source_filters_the_startup_items_by_bbox_and_datetime_prefix() {
        let (api, requests) = mock_api().await;
        let state = state(&api, false).await;
        let at_start = requests.lock().unwrap().len();

        let in_b = search(
            &state,
            serde_json::json!({ "source_id": "s2", "bbox": IN_B }),
        )
        .await
        .unwrap();
        assert_eq!(in_b["search"], "startup");
        assert_eq!(ids(&in_b), ["b"]);

        let january = search(
            &state,
            serde_json::json!({ "source_id": "s2", "datetime": "2024-01" }),
        )
        .await
        .unwrap();
        assert_eq!(ids(&january), ["a", "b"]);

        let other_year = search(
            &state,
            serde_json::json!({ "source_id": "s2", "datetime": "2023" }),
        )
        .await
        .unwrap();
        assert_eq!(other_year["numberMatched"], 0);

        let interval = search(
            &state,
            serde_json::json!({ "source_id": "s2", "datetime": "2024-01-01T00:00:00Z/.." }),
        )
        .await
        .unwrap_err();
        assert!(interval.contains("needs a live search"), "{interval}");
        assert_eq!(
            requests.lock().unwrap().len(),
            at_start,
            "no search is sent"
        );
    }

    #[tokio::test]
    async fn tile_metadata_of_a_stac_source_has_its_settings() {
        let (api, _) = mock_api().await;
        let state = state(&api, true).await;
        let metadata = tile_metadata(state.sources.get("s2").unwrap().as_ref());

        assert_eq!(metadata["id"], "s2");
        assert_eq!(
            metadata["stac"],
            serde_json::json!({
                "collection": "sentinel",
                "asset_role": "visual",
                "dynamic": true,
                "max_items": 7,
                "max_total_items": 7,
                "mosaic_max_assets": 0,
                "search_bbox_pad": 0.0,
                "mosaic_seam_fill": false,
                "pixel_selection": "first"
            })
        );
        assert!(
            !metadata.to_string().contains(&api),
            "the catalogue URL is not in the result"
        );
    }

    #[test]
    fn search_bbox_must_be_inside_wgs84_with_south_below_north() {
        assert!(check_search_bbox([-10.0, -5.0, 10.0, 5.0]).is_ok());
        assert!(
            check_search_bbox([170.0, -5.0, -170.0, 5.0]).is_ok(),
            "west > east crosses the antimeridian"
        );
        assert!(check_search_bbox([-10.0, 5.0, 10.0, -5.0]).is_err());
        assert!(check_search_bbox([-181.0, -5.0, 10.0, 5.0]).is_err());
        assert!(check_search_bbox([-10.0, -5.0, 10.0, 91.0]).is_err());
        assert!(check_search_bbox([f64::NAN, -5.0, 10.0, 5.0]).is_err());
    }
}

/// MCP feature queries against a live PostGIS (`DATABASE_URL`, loaded with
/// `benchmarks/postgres/init.sql`).
#[cfg(all(test, feature = "postgres-integration"))]
mod postgis_tests {
    use super::*;

    async fn state() -> Arc<AppState> {
        let url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgresql://tileserver:tileserver@localhost:5432/tiles".into());
        let config: crate::config::PostgresConfig = toml::from_str(&format!(
            r#"
connection_string = "{url}"
[[tables]]
id = "cities"
table = "cities"
geometry_column = "geom"
id_column = "id"
srid = 4326
"#
        ))
        .unwrap();
        let sources = crate::sources::SourceManager::from_configs_with_postgres(&[], Some(&config))
            .await
            .expect("PostGIS must be reachable: set DATABASE_URL");
        Arc::new(AppState {
            sources: Arc::new(sources),
            styles: Arc::new(crate::styles::StyleManager::new()),
            renderer: None,
            base_url: "http://localhost:8080".into(),
            render_base_url: "http://127.0.0.1:8080".into(),
            ui_enabled: false,
            fonts_dir: None,
            files_dir: None,
            upload_dir: None,
        })
    }

    fn body(result: &CallToolResult) -> serde_json::Value {
        serde_json::to_value(result).unwrap()
    }

    fn cql2(source_id: &str, cql2: &str) -> QueryFeaturesCql2Args {
        serde_json::from_value(serde_json::json!({
            "source_id": source_id, "cql2": cql2, "limit": 5
        }))
        .unwrap()
    }

    #[tokio::test]
    async fn cql2_query_filters_on_table_columns() {
        let state = state().await;
        let result = cql2_query_postgres(&state, &cql2("cities", "population > 1000000"))
            .await
            .unwrap();
        assert_ne!(result.is_error, Some(true), "{:?}", body(&result));
        let fc: serde_json::Value =
            serde_json::from_str(body(&result)["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(fc["type"], "FeatureCollection");
        assert!(fc["numberMatched"].as_i64().unwrap() > 0);
        assert!(fc["numberReturned"].as_u64().unwrap() <= 5);
    }

    #[tokio::test]
    async fn cql2_query_rejects_sql_functions_and_unknown_columns() {
        let state = state().await;
        for injection in ["pg_sleep(1) = 1", "password = 'x'"] {
            let result = cql2_query_postgres(&state, &cql2("cities", injection))
                .await
                .unwrap();
            assert_eq!(result.is_error, Some(true), "{injection} must be refused");
            assert!(
                body(&result).to_string().contains("invalid CQL2 filter"),
                "{}",
                body(&result)
            );
        }
    }

    #[tokio::test]
    async fn point_query_returns_features_near_a_city() {
        let state = state().await;
        let args: QueryFeaturesAtPointArgs = serde_json::from_value(serde_json::json!({
            "source_id": "cities", "lon": 0.0, "lat": 0.0, "radius_deg": 180.0, "limit": 3
        }))
        .unwrap();
        let result = point_query_postgres(&state, &args).await.unwrap();
        let fc: serde_json::Value =
            serde_json::from_str(body(&result)["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(fc["numberReturned"], 3);
        assert!(fc.get("numberMatched").is_none());
        let missing: QueryFeaturesAtPointArgs = serde_json::from_value(serde_json::json!({
            "source_id": "nope", "lon": 0.0, "lat": 0.0
        }))
        .unwrap();
        assert_eq!(
            point_query_postgres(&state, &missing)
                .await
                .unwrap()
                .is_error,
            Some(true)
        );
    }
}

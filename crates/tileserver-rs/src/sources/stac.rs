//! STAC catalog-driven COG discovery and tile serving.
//!
//! This module implements a tile source that discovers Cloud-Optimized GeoTIFF
//! (COG) assets from STAC API catalogs and serves them as raster tiles.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::config::SourceConfig;
use crate::error::{Result, TileServerError};
use crate::sources::cog::CogSource;
use crate::sources::search_cache::{self, SearchCache, SearchKey, SearchOutcome, SearchScope};
use crate::sources::{TileData, TileFormat, TileMetadata, TileSource};

/// MIME type for Cloud-Optimized GeoTIFF files.
const COG_MIME_TYPE: &str = "image/tiff; application=geotiff; profile=cloud-optimized";

/// MIME type prefix for standard GeoTIFF files.
const GEOTIFF_MIME_TYPE: &str = "image/tiff";

/// Attempts for a bbox search, including the first.
const STAC_SEARCH_MAX_ATTEMPTS: u32 = 3;
/// Base backoff between search attempts; doubles per retry.
const STAC_SEARCH_BACKOFF_MS: u64 = 100;

/// A discovered COG asset from a STAC catalog item.
///
/// The priority metadata (`datetime`, `cloud_cover`) drives pixel-selection
/// strategies such as `lowest_cloud_cover` and `most_recent`; both are
/// optional because STAC items are not required to provide them.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StacAsset {
    /// Unique identifier from the STAC item.
    pub id: String,
    /// URL to the COG file.
    pub href: String,
    /// Bounding box as `[west, south, east, north]`.
    pub bbox: [f64; 4],
    /// Human-readable title of the asset.
    pub title: String,
    /// RFC 3339 capture timestamp from `properties.datetime`, when present.
    /// Used by the `most_recent` pixel-selection method.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub datetime: Option<String>,
    /// Cloud cover percentage `[0.0, 100.0]` from `properties.eo:cloud_cover`,
    /// when present. Used by the `lowest_cloud_cover` pixel-selection method.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cloud_cover: Option<f64>,
    /// The provider's own spatial tile identifier for this item, when it
    /// publishes one (`grid:code` on Earth Search, or `s2:mgrs_tile`).
    ///
    /// A bbox is NOT a stable identity for a footprint. Measured on Earth
    /// Search Sentinel-2 L2A (2024-06, 12 items over Prague): 12 items,
    /// **7 distinct exact bboxes**, **1 MGRS tile**, with pairwise bbox
    /// deltas up to **0.2°** (~22 km). Items over one MGRS tile therefore
    /// declare visibly different, overlapping bboxes, so neither exact
    /// equality nor a small float tolerance can group them. The grid code
    /// can — which is what makes the one-item-per-footprint check fire on a
    /// time-series collection instead of silently passing it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grid_code: Option<String>,
}

/// The settings of a STAC source that decide what its tiles show.
///
/// The catalogue URL and the source `options` are not part of it: they can
/// hold credentials.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StacSettings {
    /// Collection id that every search is limited to.
    pub collection: String,
    /// Asset role picked from each item.
    pub asset_role: String,
    /// `true` when each tile searches the catalogue for its own bbox.
    pub dynamic: bool,
    /// The instant every search is limited to, when the source is pinned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub datetime: Option<String>,
    /// Page size of one search request.
    pub max_items: usize,
    /// Upper bound on items across all pages of one search.
    pub max_total_items: usize,
    /// Cap on assets rendered per tile (`0` = no cap).
    pub mosaic_max_assets: usize,
    /// Degrees added to each side of the tile bbox for the search.
    pub search_bbox_pad: f64,
    /// `true` when 1-pixel seams between assets are filled.
    pub mosaic_seam_fill: bool,
    /// How overlapping assets are combined.
    pub pixel_selection: crate::config::PixelSelectionMethod,
}

/// The result of [`StacSource::search_live`].
#[derive(Debug, Clone)]
pub struct LiveSearch {
    /// The assets that touch the bbox, in catalogue order.
    pub assets: Vec<StacAsset>,
    /// `true` when the catalogue has no more items for the bbox. `false`
    /// when the item limit, the page limit or the time budget cut the search.
    pub complete: bool,
}

/// A tile source backed by STAC API catalog discovery.
///
/// Queries a STAC API for items in a collection, extracts COG asset URLs,
/// and delegates tile serving to either the first-asset [`CogSource`] (Phase 1)
/// or a dynamic per-tile bbox-search path (Phase 2/3, when `dynamic=true`).
pub struct StacSource {
    id: String,
    metadata: TileMetadata,
    cog_source: Option<Arc<CogSource>>,
    discovered_assets: Vec<StacAsset>,
    settings: StacSettings,
    /// Phase 2/3: dynamic per-tile discovery config (populated when
    /// `dynamic=true` in [`SourceConfig`]).
    dynamic: Option<DynamicConfig>,
}

/// Configuration needed to re-query STAC for each incoming tile (Phase 2+).
#[derive(Clone)]
struct DynamicConfig {
    /// The catalogue query without the bbox: API root, collection, asset
    /// role, page size (`max_items`) and the cap on items across all pages
    /// (`max_total_items`).
    ///
    /// Built once here and cloned into a cache key per tile. Its strings are
    /// `Arc<str>`, so that clone copies no text.
    scope: SearchScope,
    /// Hard cap on assets opened and rendered per tile (0 = unlimited).
    mosaic_max_assets: usize,
    /// Degrees added to each side of the tile bbox for the search (0 = none).
    search_bbox_pad: f64,
    /// Base SourceConfig cloned into each ad-hoc [`CogSource`].
    template: SourceConfig,
}

impl StacSource {
    /// Create a new STAC source from configuration.
    ///
    /// Discovers COG assets from the configured STAC API endpoint and
    /// initializes a [`CogSource`] for the first discovered asset.
    ///
    /// # Errors
    ///
    /// Returns [`TileServerError::StacError`] if:
    /// - The `collection` field is missing from config
    /// - The STAC API request fails or returns invalid JSON
    /// - No features are found in the STAC response
    pub async fn new(config: &SourceConfig) -> Result<Self> {
        let api_url = &config.path;
        let collection = config.collection.as_deref().ok_or_else(|| {
            TileServerError::StacError("'collection' is required for stac sources".to_string())
        })?;
        let asset_role = &config.asset_role;
        let max_items = config.max_items;

        // Validate the configured instant locally (shape only). Everything
        // semantic — does it match anything, is it inside the collection's
        // temporal extent, is the result one item per footprint — is answered
        // by the STAC API itself on the startup search below.
        //
        // Deliberately no date library: a `chrono` direct dependency and an
        // `extent.temporal.interval` envelope check were both dropped in favour
        // of letting the API be the oracle. It already rejects a bare year with
        // HTTP 400, and an instant that matches nothing comes back as an empty
        // result set, which the startup search sees directly. The cost is that
        // a typo'd instant is not *rejected* here — so a pinned source that
        // discovers zero items logs a `warn` (below), not an `info`. That
        // warning is the compensating control; it must stay loud.
        // `DatetimeInstant` is only constructible from a valid RFC 3339
        // instant, so serde already rejected intervals and bare years at
        // config load. Nothing left to check here: this is just the wire form.
        let datetime = config.datetime.as_ref().map(|d| d.as_str().to_string());

        let assets = discover_assets(
            api_url,
            collection,
            asset_role,
            max_items,
            config.stac_bbox,
            datetime.as_deref(),
        )
        .await?;

        // More than one item per footprint never stops the source. The check
        // runs here, once per source at startup, so it logs one warning and
        // nothing per tile. See `validate_single_item_per_footprint`.
        if let FootprintReport::Duplicates { message } =
            validate_single_item_per_footprint(&assets, collection, datetime.as_deref())
        {
            tracing::warn!(source = %config.id, "{message}");
        }

        if assets.is_empty() {
            // A pinned source that matches nothing is a configuration smell:
            // a typo'd instant, or one outside the collection's temporal
            // extent, serves voids everywhere and looks like "the server went
            // down". Without an envelope check this warning is the only signal
            // at startup, so it is `warn` — and it names the knob to check.
            if let Some(dt) = datetime.as_deref() {
                tracing::warn!(
                    source = %config.id,
                    collection,
                    datetime = dt,
                    "stac source discovered no items for this datetime; every tile will be a \
                     void — check the instant is inside the collection's temporal extent"
                );
            } else {
                tracing::info!(
                    source = %config.id,
                    collection,
                    "stac source discovered no items; its tiles will be voids"
                );
            }
        }

        let bounds = config.stac_bbox.or_else(|| compute_merged_bounds(&assets));
        let name = config
            .name
            .clone()
            .unwrap_or_else(|| format!("STAC: {collection}"));

        let cog_source = match assets.first() {
            Some(first) => first_asset_source(config, &first.href).await,
            None => None,
        };

        let dynamic = if config.dynamic {
            Some(DynamicConfig {
                scope: SearchScope::new(
                    api_url,
                    collection,
                    asset_role,
                    max_items,
                    // Unset means "one request": the cap is the page size.
                    // Only a user who raises `max_total_items` above
                    // `max_items` opts into pagination.
                    config.max_total_items.unwrap_or(max_items),
                )
                .pinned_to(datetime.as_deref()),
                mosaic_max_assets: config.mosaic_max_assets,
                search_bbox_pad: config.search_bbox_pad,
                template: config.clone(),
            })
        } else {
            None
        };

        let metadata = TileMetadata {
            id: config.id.clone(),
            name,
            description: config.description.clone(),
            attribution: config.attribution.clone(),
            format: TileFormat::Png,
            minzoom: config.minzoom.unwrap_or(0),
            maxzoom: config.maxzoom.unwrap_or(18),
            bounds,
            center: bounds.map(|b| [(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0, 10.0]),
            vector_layers: None,
        };

        let settings = StacSettings {
            collection: collection.to_string(),
            asset_role: asset_role.clone(),
            dynamic: config.dynamic,
            datetime,
            max_items,
            max_total_items: config.max_total_items.unwrap_or(max_items),
            mosaic_max_assets: config.mosaic_max_assets,
            search_bbox_pad: config.search_bbox_pad,
            mosaic_seam_fill: config.mosaic_seam_fill,
            pixel_selection: config.pixel_selection,
        };

        Ok(Self {
            id: config.id.clone(),
            metadata,
            cog_source,
            discovered_assets: assets,
            settings,
            dynamic,
        })
    }

    /// Returns the list of discovered STAC assets.
    #[must_use]
    pub fn discovered_assets(&self) -> &[StacAsset] {
        &self.discovered_assets
    }

    /// Returns the source identifier.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The settings that decide what the tiles of this source show.
    #[must_use]
    pub fn settings(&self) -> &StacSettings {
        &self.settings
    }

    /// Search the catalogue for the assets that touch `bbox`
    /// (`[west, south, east, north]`), as a tile request does.
    ///
    /// The search uses the collection, asset role and item limits of the
    /// source, and the same cache as the tile route, so a repeated search
    /// sends no request. `datetime` replaces the instant of a pinned source
    /// for this search. It goes to the catalogue as it is, so it must be a
    /// valid STAC `datetime`; see
    /// [`validate_datetime_filter`](crate::config::validate_datetime_filter).
    ///
    /// Returns `None` for a source that is not `dynamic`: it holds only the
    /// assets found at startup, see [`StacSource::discovered_assets`].
    ///
    /// # Errors
    ///
    /// [`TileServerError::StacError`] when the catalogue cannot be reached or
    /// its first page is not an item collection.
    pub async fn search_live(
        &self,
        bbox: [f64; 4],
        datetime: Option<&str>,
    ) -> Result<Option<LiveSearch>> {
        let Some(cfg) = self.dynamic.as_ref() else {
            return Ok(None);
        };
        let scope = match datetime {
            Some(datetime) => cfg.scope.clone().pinned_to(Some(datetime)),
            None => cfg.scope.clone(),
        };
        let found = search_for_tile(search_cache::global(), &scope, bbox)
            .await
            .map_err(|e| TileServerError::StacError(e.to_string()))?;
        Ok(Some(LiveSearch {
            assets: found.assets_for(bbox).into_iter().cloned().collect(),
            complete: found.outcome.complete,
        }))
    }
}

/// True when two `[west, south, east, north]` boxes share a point. Used for
/// the assets found at startup, with the same rule as a live search.
#[must_use]
pub fn bbox_touches(asset: [f64; 4], query: [f64; 4]) -> bool {
    bboxes_touch(asset, query)
}

#[async_trait]
impl TileSource for StacSource {
    async fn get_tile(&self, z: u8, x: u32, y: u32) -> Result<Option<TileData>> {
        if let Some(ref dyn_cfg) = self.dynamic {
            return self.get_tile_dynamic(dyn_cfg, z, x, y).await;
        }
        match self.cog_source.as_ref() {
            Some(cog) => cog.get_tile(z, x, y).await,
            None => Ok(None),
        }
    }

    fn metadata(&self) -> &TileMetadata {
        &self.metadata
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl StacSource {
    /// Phase 2/3: resolve a single tile via dynamic STAC bbox-search.
    ///
    /// 1. Convert XYZ to a WGS-84 bbox.
    /// 2. POST `/search` with `bbox` + `collections` + `limit` to find
    ///    items whose footprints intersect the tile.
    /// 3. If the result set contains exactly one item, render directly
    ///    from its COG (Phase 2).
    /// 4. Otherwise composite the top-N candidates into a single tile
    ///    by rendering each and painting them in order (Phase 3 mosaic).
    async fn get_tile_dynamic(
        &self,
        cfg: &DynamicConfig,
        z: u8,
        x: u32,
        y: u32,
    ) -> Result<Option<TileData>> {
        // Honour the source's declared zoom window. Without this guard `minzoom`
        // is TileJSON-advisory only on the dynamic path and a non-conforming
        // client can drive a z0 request into a full continental fan-out the
        // config never promised to serve.
        //
        // Placed before discovery so a rejected zoom issues no upstream
        // `/search` at all.
        if z < self.metadata.minzoom || z > self.metadata.maxzoom {
            return Ok(None);
        }

        let bbox = tile_to_wgs84_bbox(z, x, y);
        // Search a box that is `search_bbox_pad` degrees wider than the tile on
        // each side. The pad is 0 unless the source sets it. Rendering and
        // the mosaic cap below still use the true `bbox`.
        let search_bbox = pad_search_bbox(bbox, cfg.search_bbox_pad);
        let found = match search_for_tile(search_cache::global(), &cfg.scope, search_bbox).await {
            Ok(found) => found,
            Err(e) => {
                tracing::warn!(error = %e, z, x, y, "STAC bbox search failed; returning empty tile");
                return Ok(None);
            }
        };
        // The search result is shared with other tiles, so this borrows from
        // it. No asset is cloned on this path.
        let assets = found.assets_for(search_bbox);

        if assets.is_empty() {
            tracing::debug!(
                z,
                x,
                y,
                datetime = cfg.scope.datetime().unwrap_or("-"),
                "no stac assets for tile (void — expected where no item covers this bbox/datetime)"
            );
            return Ok(None);
        }

        // Bound how many assets this tile opens and renders at once. Any
        // positive value below the fan-out keeps live COG handles (and the
        // one-shot fallbacks past the byte budget) from scaling with the
        // match count; `0` disables the cap. See
        // [`SourceConfig::mosaic_max_assets`].
        if cfg.mosaic_max_assets > 0 && assets.len() > cfg.mosaic_max_assets {
            let kept = select_assets_for_cap(&assets, bbox, cfg.mosaic_max_assets);
            tracing::debug!(
                z,
                x,
                y,
                candidates = assets.len(),
                kept = kept.len(),
                cap = cfg.mosaic_max_assets,
                "mosaic fan-out capped"
            );
            if kept.len() == 1 {
                return render_single_asset(assets[kept[0]], &cfg.template, z, x, y).await;
            }
            // Ranking yields indices, so neither this path nor `composite_mosaic`
            // has to clone the kept assets.
            let capped: Vec<&StacAsset> = kept.iter().map(|&i| assets[i]).collect();
            return composite_mosaic(&capped, &cfg.template, z, x, y).await;
        }

        if assets.len() == 1 {
            return render_single_asset(assets[0], &cfg.template, z, x, y).await;
        }

        composite_mosaic(&assets, &cfg.template, z, x, y).await
    }
}

/// Expand a search bbox by `pad` degrees on each side, clamped to valid
/// WGS-84. A pad that is zero, negative or not finite changes nothing.
///
/// See [`SourceConfig::search_bbox_pad`] for when a source needs this.
#[must_use]
fn pad_search_bbox(bbox: [f64; 4], pad: f64) -> [f64; 4] {
    if !pad.is_finite() || pad <= 0.0 {
        return bbox;
    }
    [
        (bbox[0] - pad).max(-180.0),
        (bbox[1] - pad).max(-90.0),
        (bbox[2] + pad).min(180.0),
        (bbox[3] + pad).min(90.0),
    ]
}

/// Discover COG assets from a STAC API catalog.
///
/// Sends a POST search request to the STAC API and extracts COG assets
/// from the returned item collection.
///
/// # Errors
///
/// Returns [`TileServerError::StacError`] if the HTTP request fails,
/// the response status is non-2xx, or the response JSON is malformed.
pub async fn discover_assets(
    api_url: &str,
    collection: &str,
    asset_role: &str,
    max_items: usize,
    bbox: Option<[f64; 4]>,
    datetime: Option<&str>,
) -> Result<Vec<StacAsset>> {
    let mut search_body = serde_json::json!({
        "collections": [collection],
        "limit": max_items
    });
    if let Some(b) = bbox {
        search_body["bbox"] = serde_json::json!(b);
    }
    if let Some(dt) = datetime {
        search_body["datetime"] = serde_json::json!(dt);
    }
    search_assets(api_url, &search_body, asset_role).await
}

/// Send a search request. Send it again after a failure that can pass.
///
/// A tile needs an answer from a remote STAC API. Without a second try, one
/// 502, 503 or 504 or one dropped connection leaves the tile empty.
///
/// The request goes out at most [`STAC_SEARCH_MAX_ATTEMPTS`] times, with a
/// pause that doubles between attempts, and never after `deadline`. These
/// results are final and are returned at once:
///
/// - a 4xx status other than 408 and 429, because the same request gets the
///   same answer;
/// - a timeout, because the catalogue already used the full time of one
///   request and a second one would hold the tile for that long again.
///
/// The caller gets the last response, also when its status is still an error.
async fn send_with_retry(
    request: reqwest::RequestBuilder,
    deadline: std::time::Instant,
) -> std::result::Result<reqwest::Response, reqwest::Error> {
    let mut attempt: u32 = 1;
    loop {
        // A request with a streamed body cannot be sent twice. A search
        // carries JSON, so the copy always exists; if not, send once.
        let Some(this_try) = request.try_clone() else {
            return request.send().await;
        };
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        let this_try = if attempt == 1 {
            this_try
        } else {
            this_try.timeout(left.min(STAC_REQUEST_TIMEOUT))
        };
        let result = this_try.send().await;

        let can_pass = match &result {
            Ok(response) => retryable_status(response.status()),
            Err(e) => (e.is_connect() || e.is_request()) && !e.is_timeout(),
        };
        let pause = std::time::Duration::from_millis(STAC_SEARCH_BACKOFF_MS << (attempt - 1));
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        if !can_pass || attempt >= STAC_SEARCH_MAX_ATTEMPTS || left <= pause {
            return result;
        }
        match &result {
            Ok(response) => tracing::warn!(
                attempt,
                max = STAC_SEARCH_MAX_ATTEMPTS,
                status = %response.status(),
                "stac search returned a status that can pass; trying again"
            ),
            Err(e) => tracing::warn!(
                attempt,
                max = STAC_SEARCH_MAX_ATTEMPTS,
                error = %e,
                "stac search request failed; trying again"
            ),
        }
        tokio::time::sleep(pause).await;
        attempt += 1;
    }
}

/// True for HTTP statuses worth retrying: timeouts, rate limits, and 5xx.
#[must_use]
fn retryable_status(status: reqwest::StatusCode) -> bool {
    status == reqwest::StatusCode::REQUEST_TIMEOUT
        || status == reqwest::StatusCode::TOO_MANY_REQUESTS
        || status.is_server_error()
}

/// POST `body` to the API's `/search` and pick each item's COG asset.
async fn search_assets(
    api_url: &str,
    body: &serde_json::Value,
    asset_role: &str,
) -> Result<Vec<StacAsset>> {
    let request = stac_client()?.post(build_search_url(api_url)).json(body);
    let deadline = std::time::Instant::now() + STAC_SEARCH_BUDGET;
    let response = send_with_retry(request, deadline)
        .await
        .map_err(|e| TileServerError::StacError(format!("stac api search failed: {e}")))?;
    if !response.status().is_success() {
        return Err(TileServerError::StacError(format!(
            "stac api returned status {}",
            response.status()
        )));
    }
    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|e| TileServerError::StacError(format!("failed to parse stac response: {e}")))?;
    extract_assets_from_item_collection(&body, asset_role)
}

/// Shared HTTP client for STAC searches.
///
/// Built once, on first use. Constructing a client per search forced a fresh
/// TLS handshake on every tile, which the dynamic path paid for each time.
///
/// The `timeout` bounds a stuck upstream: without it a hung catalogue could
/// hold a tile request open indefinitely. It is a whole-request timeout, so it
/// covers connect, TLS and body read together.
static STAC_CLIENT: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();

/// Upper bound on a single STAC HTTP request.
const STAC_REQUEST_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

/// Get the process-wide STAC client, building it on first call.
fn stac_client() -> Result<&'static reqwest::Client> {
    if let Some(client) = STAC_CLIENT.get() {
        return Ok(client);
    }
    let built = reqwest::Client::builder()
        .user_agent("tileserver-rs/stac")
        .timeout(STAC_REQUEST_TIMEOUT)
        .build()
        .map_err(|e| TileServerError::StacError(format!("failed to create HTTP client: {e}")))?;
    // A concurrent first call may win the race; `get_or_init` keeps whichever
    // lands first and drops the other. Both are equivalent.
    Ok(STAC_CLIENT.get_or_init(|| built))
}

/// Build the STAC API search endpoint URL from a base API URL.
#[must_use]
pub fn build_search_url(api_url: &str) -> String {
    let base = api_url.trim_end_matches('/');
    format!("{base}/search")
}

/// Extract COG assets from a STAC item collection JSON response.
///
/// Deserialises the body as a [`stac::ItemCollection`] (community-maintained
/// spec types from the `stac` crate), then walks each [`stac::Item`] and
/// picks the best COG [`stac::Asset`] — first by matching `asset_role`,
/// falling back to the first asset whose `type` is a COG/GeoTIFF MIME type.
///
/// The crate deserialiser is intentionally lenient (unknown top-level
/// keys land in `additional_fields`), so we gate on the presence of at
/// least one of the STAC discriminators (`type: "FeatureCollection"` or
/// a `features` array) before accepting the payload. This protects
/// against configuration errors where a non-STAC endpoint silently
/// deserialises as an empty catalogue.
///
/// # Errors
///
/// Returns [`TileServerError::StacError`] if the body fails either the
/// STAC-shape check or [`stac::ItemCollection`] deserialisation.
pub fn extract_assets_from_item_collection(
    body: &serde_json::Value,
    asset_role: &str,
) -> Result<Vec<StacAsset>> {
    let looks_like_feature_collection = body.get("type").and_then(|v| v.as_str())
        == Some("FeatureCollection")
        || body.get("features").is_some();
    if !looks_like_feature_collection {
        return Err(TileServerError::StacError(
            "stac response is missing both 'type: FeatureCollection' and 'features'".to_string(),
        ));
    }

    let collection: stac::ItemCollection = serde_json::from_value(body.clone()).map_err(|e| {
        TileServerError::StacError(format!("stac response is not a valid ItemCollection: {e}"))
    })?;

    let assets = collection
        .items
        .iter()
        .filter_map(|item| extract_cog_asset_from_item(item, asset_role))
        .collect();

    Ok(assets)
}

/// Canonicalise an S3 asset href to a single host form.
///
/// The same object is frequently reachable under two equivalent S3 URL
/// shapes: the *virtual-hosted* form
/// (`https://<bucket>.s3.<region>.amazonaws.com/<key>`) and the *path-style*
/// form (`https://s3.<region>.amazonaws.com/<bucket>/<key>`). A STAC API may
/// return either form for the same asset, and the same COG can appear under
/// both across a catalogue.
///
/// Downstream the href is used as a cache key (dataset cache, tile cache), so
/// two spellings of one object become two cache entries: double the open
/// handles for one COG, and no reuse between them. Canonicalising the href the
/// moment it enters a [`StacAsset`] guarantees the same COG always maps to the
/// same key, on every tile, in every viewport, across sessions.
///
/// The rewrite is deterministic and targeted: only path-style S3 HTTPS URLs
/// whose host is exactly `s3[.<region>].amazonaws.com` are converted to the
/// virtual-hosted form. Every other URL — including virtual-hosted S3 URLs and
/// non-S3 hosts — is returned unchanged, so this is a no-op for catalogues
/// that already use one consistent form.
///
/// A URL is also left unchanged when the rewrite would stop it from working:
///
/// - The bucket name is not a single DNS label (it has a dot, an upper-case
///   letter or an underscore). The S3 wildcard certificate covers one label
///   only, so `my.bucket.s3.<region>.amazonaws.com` fails TLS verification.
/// - The URL is presigned. The signature covers the host, so a new host makes
///   S3 reject the request.
/// - The URL has a port or user info, which the virtual-hosted form built here
///   does not carry.
#[must_use]
pub(crate) fn canonicalize_asset_href(href: &str) -> String {
    // This runs once per asset per tile. Almost no href is a path-style S3
    // URL, so reject the common case before paying for a URL parse.
    if !href.starts_with("https://s3.") {
        return href.to_string();
    }
    let Ok(url) = url::Url::parse(href) else {
        return href.to_string();
    };
    if url.port().is_some() || !url.username().is_empty() || url.password().is_some() {
        return href.to_string();
    }
    if url.query_pairs().any(|(name, _)| is_signature_param(&name)) {
        return href.to_string();
    }
    let Some(host) = url.host_str() else {
        return href.to_string();
    };
    // Only `s3.amazonaws.com` / `s3.<region>.amazonaws.com` are path-style hosts.
    let is_path_style_s3 =
        host == "s3.amazonaws.com" || (host.starts_with("s3.") && host.ends_with(".amazonaws.com"));
    if !is_path_style_s3 {
        return href.to_string();
    }
    // Split the first path segment (the bucket) from the object key. An empty
    // bucket or key means the URL is not a well-formed path-style S3 URL, so
    // leave it untouched rather than mangling it.
    let path = url.path().trim_start_matches('/');
    let Some((bucket, key)) = path.split_once('/') else {
        return href.to_string();
    };
    if key.is_empty() || !is_virtual_hostable_bucket(bucket) {
        return href.to_string();
    }
    // `s3.<region>.amazonaws.com` -> `<bucket>.s3.<region>.amazonaws.com`.
    // For the region-less `s3.amazonaws.com`, keep it region-less:
    // `<bucket>.s3.amazonaws.com`.
    let suffix = host.strip_prefix("s3.").unwrap_or(host);
    let mut out = format!("https://{bucket}.s3.{suffix}/{key}");
    // `url.path()` drops the query and fragment, so re-attach them: a signed
    // or versioned URL must keep them or the rewrite would corrupt it.
    if let Some(query) = url.query() {
        out.push('?');
        out.push_str(query);
    }
    if let Some(fragment) = url.fragment() {
        out.push('#');
        out.push_str(fragment);
    }
    out
}

/// Whether `bucket` can be the first label of a virtual-hosted S3 host.
///
/// It must be one DNS label: 3 to 63 characters from `a-z`, `0-9` and `-`,
/// with a letter or digit at each end. A dot is the important exclusion: the
/// S3 certificate is `*.s3.<region>.amazonaws.com`, and a wildcard matches one
/// label, so a dotted bucket fails TLS verification in the virtual-hosted form
/// while its path-style URL works.
fn is_virtual_hostable_bucket(bucket: &str) -> bool {
    let bytes = bucket.as_bytes();
    let is_alnum = |b: &u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    (3..=63).contains(&bytes.len())
        && bytes.first().is_some_and(is_alnum)
        && bytes.last().is_some_and(is_alnum)
        && bytes.iter().all(|b| is_alnum(b) || *b == b'-')
}

/// Whether a query parameter marks a presigned S3 URL (SigV4 or SigV2).
fn is_signature_param(name: &str) -> bool {
    name.eq_ignore_ascii_case("X-Amz-Signature") || name == "Signature"
}

/// Extract a single COG asset from a typed [`stac::Item`], first by
/// `asset_role`, then by COG/GeoTIFF MIME type.
///
/// Populates priority metadata (`datetime`, `cloud_cover`) from the
/// item's `properties` map when the corresponding STAC fields are
/// present.  Missing fields are preserved as `None` so mosaic methods
/// that depend on them can degrade gracefully (e.g.
/// `lowest_cloud_cover` treats `None` as worst cloud cover).
#[must_use]
pub fn extract_cog_asset_from_item(item: &stac::Item, asset_role: &str) -> Option<StacAsset> {
    let bbox = item.bbox.as_ref().map(bbox_to_2d)?;

    let (asset_key, asset) = find_asset_by_role(item.assets.iter(), asset_role)
        .or_else(|| find_asset_by_cog_mime(item.assets.iter()))?;

    Some(StacAsset {
        id: item.id.clone(),
        href: canonicalize_asset_href(&asset.href),
        bbox,
        title: asset.title.clone().unwrap_or_else(|| {
            if item.id.is_empty() {
                asset_key.clone()
            } else {
                item.id.clone()
            }
        }),
        datetime: extract_datetime(item),
        cloud_cover: extract_cloud_cover(item),
        grid_code: extract_grid_code(item),
    })
}

fn extract_datetime(item: &stac::Item) -> Option<String> {
    item.properties
        .datetime
        .map(|dt| dt.to_rfc3339())
        .or_else(|| {
            item.properties
                .additional_fields
                .get("datetime")
                .and_then(|v| v.as_str())
                .map(str::to_owned)
        })
}

fn extract_cloud_cover(item: &stac::Item) -> Option<f64> {
    item.properties
        .additional_fields
        .get("eo:cloud_cover")
        .and_then(serde_json::Value::as_f64)
}

/// The provider's own spatial tile id for this item, if it publishes one.
///
/// `grid:code` is the STAC `grid` extension field Earth Search uses
/// (`"MGRS-33UVR"`); `s2:mgrs_tile` is the Sentinel-2 alternative.
fn extract_grid_code(item: &stac::Item) -> Option<String> {
    ["grid:code", "s2:mgrs_tile", "mgrs:grid_square"]
        .iter()
        .find_map(|k| {
            item.properties
                .additional_fields
                .get(*k)
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        })
}

fn find_asset_by_role<'a, I>(assets: I, role: &str) -> Option<(&'a String, &'a stac::Asset)>
where
    I: IntoIterator<Item = (&'a String, &'a stac::Asset)> + Clone,
{
    assets
        .clone()
        .into_iter()
        .find(|(_, a)| a.roles.iter().any(|r| r == role))
        .or_else(|| assets.into_iter().find(|(k, _)| k.as_str() == role))
}

fn find_asset_by_cog_mime<'a, I>(assets: I) -> Option<(&'a String, &'a stac::Asset)>
where
    I: IntoIterator<Item = (&'a String, &'a stac::Asset)>,
{
    assets
        .into_iter()
        .find(|(_, a)| a.r#type.as_deref().is_some_and(is_cog_mime_type))
}

/// Convert a [`stac::Bbox`] to the 2D WGS-84 footprint `[west, south, east, north]`.
///
/// Per STAC spec §7.9.3 a bbox is either 4 or 6 numbers; the 6-element
/// form is `[west, south, min_elev, east, north, max_elev]` and indices
/// 0, 1, 3, 4 carry the 2D footprint. `stac::Bbox` encodes this as a
/// two-variant enum, so we access corners via its accessors instead of
/// index arithmetic (which previously caused a 3D-bbox truncation bug
/// where `bbox[2]` was mistakenly treated as `east`).
fn bbox_to_2d(bbox: &stac::Bbox) -> [f64; 4] {
    [bbox.xmin(), bbox.ymin(), bbox.xmax(), bbox.ymax()]
}

/// Compute the merged bounding box across all assets.
#[must_use]
pub fn compute_merged_bounds(assets: &[StacAsset]) -> Option<[f64; 4]> {
    if assets.is_empty() {
        return None;
    }

    let mut merged = assets[0].bbox;
    for asset in &assets[1..] {
        merged[0] = merged[0].min(asset.bbox[0]);
        merged[1] = merged[1].min(asset.bbox[1]);
        merged[2] = merged[2].max(asset.bbox[2]);
        merged[3] = merged[3].max(asset.bbox[3]);
    }

    Some(merged)
}

/// Grid cells are quantized to this many degrees when an item publishes no
/// grid code. `1e-3` deg is ~111 m at the equator — far below any real
/// footprint, and coarse enough to absorb the float noise two independent
/// providers produce for the same scene.
const BBOX_QUANTUM_DEG: f64 = 1e-3;

/// Identity of a footprint, as best it can be established.
///
/// Ordered by trustworthiness: the provider's own grid cell id when it
/// publishes one, otherwise a quantized bbox. Preferring the grid code is not
/// a stylistic choice — a bbox is not an identity. Measured on Earth Search
/// Sentinel-2 L2A (2024-06, Prague): 12 items, 7 distinct exact bboxes, **1**
/// MGRS tile, with pairwise bbox deltas up to 0.2°. Bits or an epsilon both
/// fail there; the grid code cannot.
#[derive(Debug, PartialEq, Eq, Hash)]
enum FootprintId {
    /// Provider-native spatial tile id, normalized for case.
    Grid(String),
    /// Quantized `[west, south, east, north]` in units of `BBOX_QUANTUM_DEG`.
    QuantizedBbox([i64; 4]),
}

impl std::fmt::Display for FootprintId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Grid(code) => write!(f, "grid {code}"),
            Self::QuantizedBbox(q) => {
                let d = |v: i64| (v as f64) * BBOX_QUANTUM_DEG;
                write!(
                    f,
                    "bbox [{:.3}, {:.3}, {:.3}, {:.3}]",
                    d(q[0]),
                    d(q[1]),
                    d(q[2]),
                    d(q[3])
                )
            }
        }
    }
}

/// Quantize one coordinate. A non-finite value gives `0`. A finite value is
/// clamped to +/-360 degrees first, so the quotient is always in the range of
/// `i64`. A malformed bbox must not stop the startup path; it only gives a
/// footprint that matches no real one.
fn quantize_deg(v: f64) -> i64 {
    if !v.is_finite() {
        return 0;
    }
    (v.clamp(-360.0, 360.0) / BBOX_QUANTUM_DEG).round() as i64
}

/// The footprint a given asset belongs to, preferring the provider's grid id.
fn footprint_id(asset: &StacAsset) -> FootprintId {
    match asset.grid_code.as_deref().map(str::trim) {
        // An empty `grid:code` carries no identity at all; fall through rather
        // than grouping every such item into one bogus cell.
        Some(code) if !code.is_empty() => FootprintId::Grid(code.to_ascii_uppercase()),
        _ => FootprintId::QuantizedBbox(asset.bbox.map(quantize_deg)),
    }
}

/// Outcome of the one-item-per-footprint check.
enum FootprintReport {
    /// The query returns at most one item per footprint.
    Clean,
    /// Some footprint has more than one item. The caller logs the message.
    Duplicates { message: String },
}

/// Check whether the query returns more than one item for one footprint.
///
/// Duplicates never stop a source. The source composites every item the
/// catalogue returns, in catalogue order, as rio-tiler, titiler-pgstac and
/// cogeo-mosaic do. Dropping the extra items is not safe: Sentinel-2
/// publishes split granules for one MGRS tile at one instant, and each
/// granule holds a different part of the tile, so the first item alone
/// leaves holes.
///
/// The report says what the duplicates mean:
///
/// - **Unpinned** (no `datetime`): a collection with one item per time step.
///   The source serves the newest `max_items` of them, and the message says
///   to set `datetime`. `data/configs/dev-postgres.toml`'s `sentinel2` source
///   is this case: 25 Earth Search items across 17 MGRS tiles.
/// - **Pinned** (`datetime` set): the provider publishes more than one item
///   for the instant, for example split granules.
///
/// Footprints are identified by [`footprint_id`]: the provider's grid code
/// when published, else a quantized bbox. Exact bbox equality does not work.
/// See the measurements on [`FootprintId`].
fn validate_single_item_per_footprint(
    assets: &[StacAsset],
    collection: &str,
    datetime: Option<&str>,
) -> FootprintReport {
    let mut counts: std::collections::HashMap<FootprintId, usize> =
        std::collections::HashMap::with_capacity(assets.len());
    for asset in assets {
        *counts.entry(footprint_id(asset)).or_insert(0) += 1;
    }

    // The footprint with the most items, so the message does not depend on
    // the map's iteration order.
    let Some((id, n)) = counts.iter().filter(|(_, n)| **n > 1).max_by(|a, b| {
        a.1.cmp(b.1)
            .then_with(|| b.0.to_string().cmp(&a.0.to_string()))
    }) else {
        return FootprintReport::Clean;
    };

    let message = match datetime {
        None => format!(
            "query returns {n} items for one footprint ({id}); this looks like a \
             time-series collection (collection '{collection}'). The source serves the \
             newest items of every time step together; set `datetime` to an instant to pin it"
        ),
        Some(dt) => format!(
            "query returns {n} items for one footprint ({id}) at datetime={dt} \
             (collection '{collection}'): the provider publishes more than one item for \
             this instant. All of them are composited, in catalogue order"
        ),
    };
    FootprintReport::Duplicates { message }
}

#[must_use]
fn rank_assets_for_tile<A: std::borrow::Borrow<StacAsset>>(
    assets: &[A],
    tile_bbox: [f64; 4],
    max: usize,
) -> Vec<usize> {
    let mut scored: Vec<(f64, usize)> = assets
        .iter()
        .enumerate()
        .map(|(i, a)| (bbox_intersection_area(a.borrow().bbox, tile_bbox), i))
        .filter(|(area, _)| *area > 0.0)
        .collect();

    if scored.is_empty() {
        return (0..assets.len().min(max)).collect();
    }

    // Sort by area desc, then by original index asc (stable priority order).
    // `total_cmp` is a total order, so there is no "incomparable" case to fall
    // back on. (A NaN area cannot reach here: the `> 0.0` filter above drops
    // it, since `NaN > 0.0` is false.)
    scored.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));

    scored.into_iter().take(max).map(|(_, i)| i).collect()
}

/// Pick at most `max` assets by tile overlap, returned in **input order**.
///
/// `rank_assets_for_tile` decides *which* assets survive the cap, best overlap
/// first. The composite must not inherit that order: with
/// `pixel_selection = "first"` the order of the slice IS the paint priority, so
/// handing back area-ranked assets would silently change which scene wins an
/// overlap. Restoring input order keeps `first` behaving exactly as it did
/// before the cap existed.
fn select_assets_for_cap<A: std::borrow::Borrow<StacAsset>>(
    assets: &[A],
    tile_bbox: [f64; 4],
    max: usize,
) -> Vec<usize> {
    let mut kept = rank_assets_for_tile(assets, tile_bbox, max);
    kept.sort_unstable();
    kept
}

/// Area of the intersection of two WGS-84 bboxes, in square degrees.
///
/// Returns `0.0` for disjoint (or merely touching) boxes, so callers can use
/// `> 0.0` as an overlap test.
fn bbox_intersection_area(a: [f64; 4], b: [f64; 4]) -> f64 {
    let west = a[0].max(b[0]);
    let south = a[1].max(b[1]);
    let east = a[2].min(b[2]);
    let north = a[3].min(b[3]);
    let w = (east - west).max(0.0);
    let h = (north - south).max(0.0);
    w * h
}

/// Returns `true` if the MIME type indicates a COG or GeoTIFF file.
#[must_use]
pub fn is_cog_mime_type(mime: &str) -> bool {
    mime == COG_MIME_TYPE || mime.starts_with(GEOTIFF_MIME_TYPE)
}

/// Returns `true` if the URL uses an HTTP(S) scheme (likely a STAC API endpoint).
#[must_use]
pub fn is_stac_api_url(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

/// Convert an XYZ tile to its WGS-84 bounding box `[west, south, east, north]`.
///
/// Uses the standard Web Mercator tile→lonlat conversion. The result is the
/// geographic extent covered by a single tile, suitable for STAC bbox search
/// which expects WGS-84.
#[must_use]
pub fn tile_to_wgs84_bbox(z: u8, x: u32, y: u32) -> [f64; 4] {
    let n = 2f64.powi(i32::from(z));
    let lon_west = f64::from(x) / n * 360.0 - 180.0;
    let lon_east = f64::from(x + 1) / n * 360.0 - 180.0;
    let lat_north = (std::f64::consts::PI * (1.0 - 2.0 * f64::from(y) / n))
        .sinh()
        .atan()
        .to_degrees();
    let lat_south = (std::f64::consts::PI * (1.0 - 2.0 * f64::from(y + 1) / n))
        .sinh()
        .atan()
        .to_degrees();
    [lon_west, lat_south, lon_east, lat_north]
}

/// Phase 2: search the STAC API for items intersecting a bbox.
///
/// Same wire format as [`discover_assets`] but injects `bbox` and paginates
/// the result set.
///
/// # Why pagination matters
///
/// A STAC `/search` response is a **single page**: the API returns at most
/// `limit` items plus a `links[rel="next"]` entry describing how to fetch the
/// following page. Dense spatial-grid collections (e.g. many small per-tile
/// COGs) routinely match far more items than one page holds — a low-zoom tile
/// can intersect hundreds of them. Fetching only the first page renders a
/// sparse scatter of footprints with transparent gaps that grow as the tile
/// covers more items.
///
/// The `next` link is followed as the spec defines it: a link carrying a
/// `body` is POSTed back (merged onto the original request when `merge` is
/// `true`), otherwise its `href` is requested with the link's `method` (GET by
/// default). Catalogues spell the cursor differently — Earth Search puts it at
/// `body.next` — and none of that matters here, because the whole link is
/// treated as the next request rather than inspected for a particular key.
///
/// This function therefore follows `next` links until either the collection
/// is exhausted for this bbox or `max_total_items` is reached, whichever
/// comes first. `max_items` is the **page size** (each request's `limit`);
/// `max_total_items` bounds the total fetched so a single tile cannot spawn
/// an unbounded number of remote COG opens.
///
/// This function sends the search for exactly `bbox` and does not use the
/// search cache. The per-tile path goes through [`search_for_tile`], which
/// shares searches between tiles.
///
/// # Errors
///
/// Returns [`TileServerError::StacError`] on HTTP or JSON failure.
pub async fn discover_assets_by_bbox(
    api_url: &str,
    collection: &str,
    asset_role: &str,
    max_items: usize,
    max_total_items: usize,
    bbox: [f64; 4],
    datetime: Option<&str>,
) -> Result<Vec<StacAsset>> {
    let scope = SearchScope::new(api_url, collection, asset_role, max_items, max_total_items)
        .pinned_to(datetime);
    search_pages(&scope, bbox, STAC_SEARCH_BUDGET)
        .await
        .map(|outcome| outcome.assets)
}

/// The search result one tile reads its assets from.
struct TileSearch {
    /// Shared with every tile that used the same search.
    outcome: Arc<SearchOutcome>,
    /// `true` when the search covered a whole grid cell, so it can hold
    /// assets that do not touch this tile.
    covers_cell: bool,
}

impl TileSearch {
    /// The assets for the tile with bbox `tile_bbox`, in catalogue order.
    fn assets_for(&self, tile_bbox: [f64; 4]) -> Vec<&StacAsset> {
        self.outcome
            .assets
            .iter()
            .filter(|asset| !self.covers_cell || bboxes_touch(asset.bbox, tile_bbox))
            .collect()
    }
}

/// Find the catalogue items for one tile, sharing searches between tiles.
///
/// A tile at least one grid cell wide searches its exact bbox. A smaller tile
/// shares a cell with its neighbours, and what happens depends on what the
/// cache knows about the source's cells:
///
/// - **Complete**: the tile searches the whole cell. Its neighbours reuse the
///   result, so a viewport of small tiles costs a few upstream requests, not
///   one per tile. Each tile keeps the assets that touch it.
/// - **Cut off**: a cell result that the item limit cut off can miss the items
///   a tile needs, so the tile searches its exact bbox, as it does without
///   the cache.
/// - **Not known**: the tile searches its exact bbox and does not wait for
///   anything else. A cell search runs in the background to find out which of
///   the two cases the source is.
///
/// If a source that was complete returns a cut-off cell, that one tile makes
/// a second search for its exact bbox and the source changes to cut off.
///
/// A tile never gets fewer assets this way than from a search of its own
/// bbox. It can get more: the cell result is filtered by each asset's bbox,
/// and a catalogue matches on the item geometry, which can be smaller.
async fn search_for_tile(
    cache: &SearchCache,
    scope: &SearchScope,
    bbox: [f64; 4],
) -> std::result::Result<TileSearch, Arc<TileServerError>> {
    if !search_cache::shares_a_grid_cell(bbox) {
        return exact_search(cache, scope, bbox).await;
    }
    let cell = search_cache::grid_aligned_bbox(bbox);
    match cache.cells_are_complete(scope).await {
        Some(true) => {
            let outcome = cached_search(cache, scope, cell).await?;
            if outcome.complete {
                return Ok(TileSearch {
                    outcome,
                    covers_cell: true,
                });
            }
            cache.record_cell_search(scope, false).await;
        }
        Some(false) => {}
        None => {
            let (cache, scope) = (cache.clone(), scope.clone());
            tokio::spawn(async move {
                if let Ok(outcome) = cached_search(&cache, &scope, cell).await {
                    cache.record_cell_search(&scope, outcome.complete).await;
                }
            });
        }
    }
    exact_search(cache, scope, bbox).await
}

/// Search exactly the tile's bbox. Every asset of the result is for the tile.
async fn exact_search(
    cache: &SearchCache,
    scope: &SearchScope,
    bbox: [f64; 4],
) -> std::result::Result<TileSearch, Arc<TileServerError>> {
    Ok(TileSearch {
        outcome: cached_search(cache, scope, bbox).await?,
        covers_cell: false,
    })
}

/// Search exactly `bbox`, through the cache.
async fn cached_search(
    cache: &SearchCache,
    scope: &SearchScope,
    bbox: [f64; 4],
) -> std::result::Result<Arc<SearchOutcome>, Arc<TileServerError>> {
    cache
        .get_or_search(SearchKey::new(scope, bbox), || {
            search_pages(scope, bbox, STAC_SEARCH_BUDGET)
        })
        .await
}

/// Whether two WGS-84 bboxes overlap or share an edge.
///
/// This is the test a catalogue applies to a bbox search, so it keeps an asset
/// that only touches the tile edge. An asset bbox that crosses the
/// antimeridian has its west edge greater than its east edge. A bbox with a
/// non-finite value cannot be tested, so the asset is kept.
fn bboxes_touch(asset: [f64; 4], tile: [f64; 4]) -> bool {
    if !asset.iter().chain(tile.iter()).all(|v| v.is_finite()) {
        return true;
    }
    let lat = asset[1] <= tile[3] && asset[3] >= tile[1];
    let lon = if asset[0] <= asset[2] {
        asset[0] <= tile[2] && asset[2] >= tile[0]
    } else {
        tile[2] >= asset[0] || tile[0] <= asset[2]
    };
    lat && lon
}

/// Upper bound on the time one bbox search may take, all pages included.
///
/// Each request has its own timeout ([`STAC_REQUEST_TIMEOUT`]), but a search
/// that follows `next` links makes up to [`MAX_PAGES`] requests one after the
/// other. Without a bound on the whole search, a slow catalogue could hold one
/// tile for many minutes. When the budget runs out, the pages already fetched
/// are used.
const STAC_SEARCH_BUDGET: std::time::Duration = std::time::Duration::from_secs(60);

/// Run one bbox search against the catalogue, following `next` links.
///
/// The outcome is `complete` only when the catalogue shows that it has no
/// more items for the bbox: the last page is shorter than the page size and
/// has no `next` link. A full last page, the item cap, the page limit, the
/// time budget and a failed page all leave it incomplete.
async fn search_pages(
    scope: &SearchScope,
    bbox: [f64; 4],
    budget: std::time::Duration,
) -> Result<SearchOutcome> {
    let (collection, asset_role) = (scope.collection(), scope.asset_role());
    let (max_items, max_total_items) = (scope.max_items(), scope.max_total_items());
    let started = std::time::Instant::now();
    let mut complete = false;
    let search_url = build_search_url(scope.api_url());
    let client = stac_client()?;

    // Page size: at least 1, never more than the total cap.
    let page_size = max_items.max(1).min(max_total_items.max(1));

    // The body of the first request. It is also the base a `merge: true` next
    // link is merged onto, and the body resent for POST `next` links that
    // carry an href but no body of their own.
    let mut initial_body = serde_json::json!({
        "collections": [collection],
        "bbox": bbox,
        "limit": page_size
    });
    if let Some(datetime) = scope.datetime() {
        initial_body["datetime"] = serde_json::json!(datetime);
    }

    let mut assets: Vec<StacAsset> = Vec::new();
    // `None` = first request; `Some(_)` = follow the previous `next` link.
    let mut next: Option<NextPage> = None;
    let mut pages = 0usize;
    // Items the catalogue returned so far, before the asset-role filter.
    let mut fetched = 0usize;
    // Guards against a `next` link that points back at a request already made
    // (some APIs echo an unchanged link). Any real cursor changes the payload.
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();

    loop {
        // Hard stop, so a malformed catalogue cannot spin forever even when
        // every page looks distinct.
        if pages >= MAX_PAGES {
            tracing::warn!(
                pages,
                "stac pagination hit the page limit; using partial result set"
            );
            break;
        }

        // The first request always runs. Later pages run only while the
        // budget for the whole search has time left.
        let remaining = budget.saturating_sub(started.elapsed());
        if pages > 0 && remaining.is_zero() {
            tracing::warn!(
                pages,
                budget_secs = budget.as_secs(),
                "stac pagination ran out of time; using partial result set"
            );
            break;
        }
        let request_timeout = if pages == 0 {
            STAC_REQUEST_TIMEOUT
        } else {
            remaining.min(STAC_REQUEST_TIMEOUT)
        };

        let request = page_request(client, &search_url, &initial_body, next.as_ref())
            .header(
                reqwest::header::ACCEPT,
                "application/geo+json, application/json",
            )
            .timeout(request_timeout);

        let response = match send_with_retry(request, started + budget).await {
            Ok(response) => response,
            // Same rule as a bad status below: the first page is fatal, a
            // later page keeps what the search already has.
            Err(e) if pages > 0 => {
                tracing::warn!(
                    error = %e,
                    pages,
                    "stac pagination request failed; using partial result set"
                );
                break;
            }
            Err(e) => {
                return Err(TileServerError::StacError(format!(
                    "stac bbox search failed: {e}"
                )));
            }
        };

        if !response.status().is_success() {
            // A failure on the FIRST page is fatal; a failure mid-pagination
            // keeps what we already have rather than blanking the tile.
            if pages == 0 {
                return Err(TileServerError::StacError(format!(
                    "stac api returned status {}",
                    response.status()
                )));
            }
            tracing::warn!(
                status = %response.status(),
                pages,
                "stac pagination stopped early; using partial result set"
            );
            break;
        }

        let (body, page_assets) = match read_page(response, asset_role).await {
            Ok(page) => page,
            // Same rule again: a first page that is not an item collection is
            // fatal, a later one keeps what the search already has.
            Err(e) if pages > 0 => {
                tracing::warn!(
                    error = %e,
                    pages,
                    "stac pagination got a page it cannot read; using partial result set"
                );
                break;
            }
            Err(e) => return Err(e),
        };
        // Compare the RAW feature count to the page size. Counting assets after
        // the role filter makes a full page look short whenever some items lack
        // the requested `asset_role`, which would stop paging early.
        let raw_features = body
            .get("features")
            .and_then(|f| f.as_array())
            .map_or(0, Vec::len);
        assets.extend(page_assets);
        pages += 1;
        fetched += raw_features;

        // Stop when the total cap is reached. The cap counts the items the
        // catalogue returned, not the assets kept after the role filter. If it
        // counted assets, a full page with one item that lacks the role would
        // start a second request although `max_total_items` was never raised.
        let upcoming = next_page_request(&body);
        // The catalogue has no more items for this bbox when the page is
        // short and names no next page.
        let exhausted = raw_features < page_size && upcoming.is_none();
        if fetched >= max_total_items {
            complete = exhausted && assets.len() <= max_total_items;
            assets.truncate(max_total_items);
            break;
        }
        // A short page ends the search.
        if raw_features < page_size {
            complete = exhausted;
            break;
        }

        let Some(upcoming) = upcoming else {
            break;
        };
        // Refuse to repeat a request already sent: a `next` link that loops
        // back to the same href or body would otherwise never terminate.
        if !seen.insert(upcoming.signature()) {
            tracing::debug!(pages, "stac pagination repeated a request; stopping");
            break;
        }
        next = Some(upcoming);
    }

    Ok(SearchOutcome { assets, complete })
}

/// Build the request for one page: the first search when `next` is `None`,
/// else the request that the previous page's `next` link describes.
fn page_request(
    client: &reqwest::Client,
    search_url: &str,
    initial_body: &serde_json::Value,
    next: Option<&NextPage>,
) -> reqwest::RequestBuilder {
    match next {
        None => client.post(search_url).json(initial_body),
        // Post where the link says to; fall back to the catalog's `/search`
        // when it carries no href.
        Some(NextPage::Body { href, body, merge }) => {
            let request = client.post(href.as_deref().unwrap_or(search_url));
            if *merge {
                request.json(&merge_bodies(initial_body, body))
            } else {
                request.json(body)
            }
        }
        // A POST `next` link with an href but no body still needs a body:
        // resend the search that produced it.
        Some(NextPage::Href { href, method }) if *method == reqwest::Method::POST => {
            client.post(href.as_str()).json(initial_body)
        }
        Some(NextPage::Href { href, method }) => client.request(method.clone(), href.as_str()),
    }
}

/// Read one search response: the JSON body and the assets of its items.
async fn read_page(
    response: reqwest::Response,
    asset_role: &str,
) -> Result<(serde_json::Value, Vec<StacAsset>)> {
    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|e| TileServerError::StacError(format!("failed to parse stac response: {e}")))?;
    let assets = extract_assets_from_item_collection(&body, asset_role)?;
    Ok((body, assets))
}

/// Upper bound on pages followed per tile, so a misbehaving catalogue cannot
/// keep one request alive indefinitely.
const MAX_PAGES: usize = 32;

/// How to fetch the page after the one just received.
///
/// The STAC API spec models continuation as a link: the client either POSTs the
/// link's `body` (`merge: true` joins it onto the original request, `false`
/// replaces it) or follows `href` with `method` (GET by default).
#[derive(Debug)]
enum NextPage {
    /// POST this body, to the link's `href` when it has one, else the
    /// catalog's `/search`. The spec says to use the link's `href`; the two
    /// coincide on Earth Search but need not in general.
    Body {
        href: Option<String>,
        body: serde_json::Value,
        merge: bool,
    },
    /// Follow `href` with `method`.
    Href {
        href: String,
        method: reqwest::Method,
    },
}

impl NextPage {
    /// Stable identity of the request this page would produce, used to detect
    /// a `next` link that points back at a page already fetched.
    fn signature(&self) -> String {
        match self {
            Self::Body { href, body, merge } => {
                format!(
                    "body:{merge}:{}:{body}",
                    href.as_deref().unwrap_or_default()
                )
            }
            Self::Href { href, method } => format!("href:{method}:{href}"),
        }
    }
}

/// Read the `next` link of a STAC response as a followable request.
///
/// Handles both shapes seen in the wild: a link carrying a `body` (Earth Search
/// sends the whole next search with its cursor under `body.next`), and a link
/// carrying only an `href` (and optionally a `method`) to follow.
///
/// Returns `None` when there is no `next` link, or when the link cannot be
/// turned into a request — a bare href-less, body-less link would otherwise
/// stop the loop only by accident.
fn next_page_request(body: &serde_json::Value) -> Option<NextPage> {
    let links = body.get("links")?.as_array()?;
    let next = links
        .iter()
        .find(|l| l.get("rel").and_then(|r| r.as_str()) == Some("next"))?;

    // Shape 1: the link carries the whole next request body.
    if let Some(payload) = next.get("body").filter(|b| b.is_object()) {
        return Some(NextPage::Body {
            href: next
                .get("href")
                .and_then(|h| h.as_str())
                .filter(|h| !h.is_empty())
                .map(str::to_string),
            body: payload.clone(),
            merge: next
                .get("merge")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false),
        });
    }

    // Shape 2: the link carries an href (and possibly a method) to follow.
    let href = next.get("href").and_then(|h| h.as_str())?;
    if href.is_empty() {
        return None;
    }
    let method = next
        .get("method")
        .and_then(|m| m.as_str())
        .and_then(|m| reqwest::Method::from_bytes(m.to_ascii_uppercase().as_bytes()).ok())
        .unwrap_or(reqwest::Method::GET);
    Some(NextPage::Href {
        href: href.to_string(),
        method,
    })
}

/// Shallow-merge `overrides` onto `base`, returning a new object.
///
/// A STAC `next` link with `merge: true` means "keep the original request and
/// change only what this body names". Top-level keys in `overrides` win; keys
/// only in `base` are kept.
fn merge_bodies(base: &serde_json::Value, overrides: &serde_json::Value) -> serde_json::Value {
    let mut merged = base.clone();
    if let (Some(target), Some(src)) = (merged.as_object_mut(), overrides.as_object()) {
        for (k, v) in src {
            target.insert(k.clone(), v.clone());
        }
    }
    merged
}

// `to_gdal_cog_path` lives in the non-feature-gated `sources` module so that
// `cog.rs`/`dem.rs` (behind `raster`) can use it without requiring `stac`.
// Re-exported here for backward-compatible `stac::to_gdal_cog_path` paths.
pub use super::to_gdal_cog_path;

/// Source option that lets a remote STAC catalog point at local or
/// GDAL-virtual (`/vsi…`) asset paths. Off by default.
pub const ALLOW_LOCAL_HREFS_OPTION: &str = "allow_local_hrefs";

/// Whether `href` from a STAC response may reach GDAL.
///
/// `http(s)://` hrefs are always allowed. Anything else (a local path,
/// `file:`, `/vsi…`, `s3://`) is allowed only when the catalog itself is a
/// local file the operator controls, or when the source sets
/// `options.allow_local_hrefs = "true"`. A remote catalog therefore cannot
/// make the server open its own files or GDAL virtual filesystems.
#[must_use]
pub fn asset_href_allowed(template: &SourceConfig, href: &str) -> bool {
    let has_scheme = |s: &str, scheme: &str| {
        s.get(..scheme.len())
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(scheme))
    };
    let is_http = |s: &str| {
        let s = s.trim_start();
        has_scheme(s, "https://") || has_scheme(s, "http://")
    };
    if is_http(href) {
        return true;
    }
    let opted_in = template
        .options
        .as_ref()
        .and_then(|o| o.get(ALLOW_LOCAL_HREFS_OPTION))
        .is_some_and(|v| v.eq_ignore_ascii_case("true"));
    !is_http(&template.path) || opted_in
}

/// A COG source config for one STAC asset, styled like the catalog
/// (`template`: colormap, resampling, zoom range, DEM options).
fn asset_cog_config(template: &SourceConfig, href: &str) -> SourceConfig {
    SourceConfig {
        id: template.id.clone(),
        source_type: crate::config::SourceType::Cog,
        path: to_gdal_cog_path(href),
        name: template.name.clone(),
        attribution: template.attribution.clone(),
        description: template.description.clone(),
        resampling: template.resampling,
        layer_name: None,
        geometry_column: None,
        query: None,
        minzoom: template.minzoom,
        maxzoom: template.maxzoom,
        serve_as: None,
        #[cfg(feature = "raster")]
        colormap: template.colormap.clone(),
        options: None,
        collection: None,
        asset_role: template.asset_role.clone(),
        dynamic: false,
        max_items: template.max_items,
        // Stays `None` when unset: this is a template that may itself be
        // resolved later, so resolving `max_items` here would silently turn an
        // opt-out into an opt-in.
        max_total_items: template.max_total_items,
        stac_bbox: template.stac_bbox,
        datetime: template.datetime.clone(),
        mosaic_max_assets: template.mosaic_max_assets,
        search_bbox_pad: template.search_bbox_pad,
        mosaic_seam_fill: template.mosaic_seam_fill,
        pixel_selection: template.pixel_selection,
        tile_path_template: None,
        tms: false,
        #[cfg(feature = "dem")]
        input_source: None,
        #[cfg(feature = "dem")]
        dem_encoding: template.dem_encoding,
        #[cfg(feature = "dem")]
        dem_scale: template.dem_scale,
        #[cfg(feature = "dem")]
        dem_offset: template.dem_offset,
        #[cfg(feature = "dem")]
        dem_band: template.dem_band,
        #[cfg(feature = "dem")]
        dem_nodata_color: template.dem_nodata_color,
        filter: None,
    }
}

/// The static-mode source: the catalog's first asset as a COG. A failure is
/// logged and leaves the source without tiles.
async fn first_asset_source(config: &SourceConfig, href: &str) -> Option<Arc<CogSource>> {
    if !asset_href_allowed(config, href) {
        tracing::warn!(source = %config.id, "skipping STAC asset with a non-http href from a remote catalog");
        return None;
    }
    match CogSource::from_file(&asset_cog_config(config, href)).await {
        Ok(source) => Some(Arc::new(source)),
        Err(e) => {
            tracing::warn!("failed to create CogSource for first STAC asset {href}: {e}");
            None
        }
    }
}

/// Phase 2 single-asset rendering: construct a one-shot [`CogSource`]
/// pointed at `asset.href`, render the tile, and drop the source.
///
/// The `template` SourceConfig provides shared config (colormap, resampling,
/// etc.) so per-tile renders match the catalog-wide style.
async fn render_single_asset(
    asset: &StacAsset,
    template: &SourceConfig,
    z: u8,
    x: u32,
    y: u32,
) -> Result<Option<TileData>> {
    if !asset_href_allowed(template, &asset.href) {
        tracing::warn!(source = %template.id, item = %asset.id, "skipping STAC asset with a non-http href from a remote catalog");
        return Ok(None);
    }
    let cfg = asset_cog_config(template, &asset.href);

    match CogSource::from_file(&cfg).await {
        Ok(src) => {
            let rendered = src.render_tile(z, x, y, 256, src.resampling()).await?;
            // The same rule as the mosaic path: a tile with no visible pixel
            // is "no tile". The tile cache does not store "no tile", so the
            // next request renders again. A stored blank tile would show a
            // hole until the cache entry expires.
            if rendered.blank {
                tracing::debug!(
                    asset_id = %asset.id,
                    "single-asset render has no visible pixel; treating as no-tile"
                );
                return Ok(None);
            }
            Ok(Some(rendered.into_tile_data()))
        }
        Err(e) => {
            tracing::warn!(
                asset_id = %asset.id,
                href = %asset.href,
                error = %e,
                "failed to load STAC asset for single-tile render"
            );
            Ok(None)
        }
    }
}

/// Phase 3 mosaic: composite multiple COG renders into a single tile.
///
/// Priority semantics: the **first** asset returned by STAC is the
/// highest-priority contributor and must appear on top of the final
/// image (STAC `/search` results are typically ranked newest-first /
/// best-cloud-cover-first, and consumers expect to see those pixels).
///
/// Strategy:
/// 1. Render all candidates **concurrently** via [`futures::future::join_all`].
///    Each asset's fetch+render runs as an independent future, so a
///    5-asset mosaic on cold-cache tiles completes in roughly the
///    slowest asset's latency instead of the sum of all of them.
/// 2. Preserve input order in the result set: `join_all` returns results
///    in the same order as inputs, so index `i` in the output maps back
///    to `assets[i]`'s render outcome.
/// 3. Start from the **lowest-priority** asset (the last one that
///    produced a usable layer) as the canvas.
/// 4. Overlay each higher-priority asset on top using straight-alpha
///    [`image::imageops::overlay`] so the top-priority asset's opaque
///    pixels win where it has coverage and lower-priority pixels fill
///    in the transparent gaps.
/// 5. Skip assets that fail to render or decode; a single bad COG does
///    not blank the tile.
///
/// # Errors
///
/// Returns [`TileServerError::StacError`] when the PNG re-encode fails
/// or when an inner `render_single_asset` bubbles an error up.  Per-
/// asset decode failures are *not* propagated — they are logged and
/// the asset is dropped from the composite.
async fn composite_mosaic(
    assets: &[&StacAsset],
    template: &SourceConfig,
    z: u8,
    x: u32,
    y: u32,
) -> Result<Option<TileData>> {
    use crate::raster::mosaic;

    let ordered_assets = order_assets_for_method(assets, template.pixel_selection);

    let render_futures = ordered_assets
        .iter()
        .map(|asset| render_single_asset(asset, template, z, x, y));
    let render_results = futures::future::join_all(render_futures).await;

    let mut rendered = Vec::with_capacity(render_results.len());
    for (asset, render_result) in ordered_assets.iter().zip(render_results) {
        if let Some(tile) = render_result? {
            rendered.push((asset.id.clone(), tile.data));
        }
    }

    // Decode, composite and encode are CPU work: keep them off the runtime.
    let method = mosaic::build(template.pixel_selection);
    let seam_fill = template.mosaic_seam_fill;
    let png = tokio::task::spawn_blocking(move || composite_rendered(method, rendered, seam_fill))
        .await
        .map_err(|e| TileServerError::StacError(format!("mosaic task failed: {e}")))??;
    let Some(png) = png else {
        return Ok(None);
    };

    Ok(Some(TileData {
        data: png.into(),
        format: TileFormat::Png,
        compression: crate::sources::TileCompression::None,
    }))
}

/// Feed rendered asset tiles (priority order) into `method` and encode the
/// result as PNG. `None` when no tile decoded, or when the composite has no
/// visible pixel.
///
/// `seam_fill` runs the two seam passes on the composite. See
/// [`SourceConfig::mosaic_seam_fill`].
fn composite_rendered(
    mut method: Box<dyn crate::raster::mosaic::MosaicMethod>,
    rendered: Vec<(String, bytes::Bytes)>,
    seam_fill: bool,
) -> Result<Option<Vec<u8>>> {
    // One layer at a time, in priority order.
    //
    // Streaming (rather than decoding every layer first) is what keeps peak
    // memory flat: each 256x256 RGBA f32 layer is ~1 MiB, and `first` can stop
    // as soon as the canvas is fully opaque. Decoding up front made memory grow
    // with the asset count (~100 MiB at 64 assets, from 34 MiB) and cost ~50%
    // more time, because the early exit no longer saved any decode work.
    for (asset_id, data) in rendered {
        let raster = match crate::raster::decode::from_bytes(&data) {
            Ok(raster) => raster,
            Err(e) => {
                tracing::warn!(asset_id = %asset_id, error = %e, "mosaic: failed to decode");
                continue;
            }
        };
        method.feed(raster);
        if method.is_done() {
            break;
        }
    }
    let Some(mut finalised) = method.finalize() else {
        return Ok(None);
    };
    // A fully-transparent composite means every contributor rendered blank
    // (upstream blips, partial coverage). Returning it as a real tile would
    // let the caller write a blank hole into the tile cache for the whole TTL,
    // turning a transient upstream failure into a persistent visible gap.
    // Treat it as "no tile" instead so the next request retries.
    if finalised.is_fully_masked() {
        tracing::debug!("mosaic composited to a fully-transparent tile; treating as no-tile");
        return Ok(None);
    }

    // Optional seam fill (`mosaic_seam_fill`), once, on the composite. It is
    // off by default: it copies a neighbour's value into a pixel that no
    // asset covers, so it also grows every real data edge by one pixel.
    if seam_fill {
        // A rotated-grid COG (a UTM supercell) marks the fractional-pixel coverage
        // at its footprint edge as nodata. Two neighbours meeting at a zone
        // boundary do so on nearly the same output column with opposite sub-pixel
        // phase, so their union leaves a 1-3 px transparent slot neither fills.
        // Measured 2026-11-27: the slot's ground width shrinks 16x with zoom while
        // its pixel width stays ~3 px, which is why this is a pixel-domain repair
        // and not a data gap.
        //
        // Running it here rather than per asset is equivalent and strictly
        // cheaper. The composite's opacity mask IS the union mask — a pixel is
        // opaque exactly when some asset painted it — so "fill only ground no
        // asset covers" needs no precomputed union: every masked pixel here is
        // uncovered ground by definition. A copied value therefore still cannot
        // replace another neighbour's real data (which under `first` it would
        // otherwise beat).
        //
        // Order matters: grow first, then seal. A 2 px slot is closed by one pixel
        // of growth from each side; a 3 px slot leaves a single masked column that
        // `close_holes_1px` then bridges, since it has opaque pixels on both sides.
        // Reversing the two would test `close` against the ungrown mask, where a
        // multi-pixel slot has no 1-px hole to find.
        let repaired = crate::raster::mosaic::dilate_uncovered_into(&mut finalised);
        if repaired > 0 {
            tracing::debug!(pixels = repaired, "mosaic: filled uncovered seam pixels");
        }
        // Safety net: seal any 1-px hole that survived the growth pass. A 1-px
        // morphological close cannot bridge anything wider, so a void wider
        // than one pixel stays open.
        let sealed = crate::raster::mosaic::close_holes_1px(&mut finalised);
        if sealed > 0 {
            tracing::debug!(pixels = sealed, "mosaic: closed 1px seam holes");
        }
    }
    let png = crate::raster::encode::to_png(&finalised)
        .map_err(|e| TileServerError::StacError(format!("mosaic png encode failed: {e}")))?;
    Ok(Some(png))
}

/// Reorder assets to give the chosen [`PixelSelectionMethod`] its
/// expected priority sequence.
///
/// - `LowestCloudCover`: sort by `cloud_cover` ascending, placing
///   assets with no metadata at the end (treated as worst case so an
///   explicitly-clear asset always wins over an unlabelled one).
/// - All other methods: preserve input order (STAC's own ranking).
fn order_assets_for_method<'a>(
    assets: &[&'a StacAsset],
    method: crate::config::PixelSelectionMethod,
) -> Vec<&'a StacAsset> {
    use crate::config::PixelSelectionMethod;
    // Only the references are copied; the assets themselves stay put.
    let mut out: Vec<&StacAsset> = assets.to_vec();
    if method == PixelSelectionMethod::LowestCloudCover {
        out.sort_by(|a, b| {
            // `total_cmp` keeps this a total order: a NaN cloud cover sorts as
            // the worst value, matching how `None` is already treated.
            let ak = a.cloud_cover.unwrap_or(f64::INFINITY);
            let bk = b.cloud_cover.unwrap_or(f64::INFINITY);
            ak.total_cmp(&bk)
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_2x2(rgba: [u8; 4]) -> bytes::Bytes {
        let img = image::RgbaImage::from_pixel(2, 2, image::Rgba(rgba));
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png).unwrap();
        bytes::Bytes::from(out.into_inner())
    }

    #[test]
    fn composite_rendered_skips_undecodable_assets_and_encodes_png() {
        let method = crate::raster::mosaic::build(crate::config::PixelSelectionMethod::First);
        let rendered = vec![
            (
                "broken".to_string(),
                bytes::Bytes::from_static(b"not an image"),
            ),
            ("ok".to_string(), png_2x2([10, 20, 30, 255])),
        ];
        let png = composite_rendered(method, rendered, false)
            .unwrap()
            .expect("the decodable asset is composited");
        let img = image::load_from_memory(&png).unwrap().to_rgba8();
        assert_eq!(img.dimensions(), (2, 2));
        assert_eq!(img.get_pixel(0, 0).0, [10, 20, 30, 255]);
    }

    /// Build a PNG from a per-pixel opacity map: `#` is opaque in `rgb`,
    /// `.` is fully transparent (alpha 0, which decodes to a masked pixel).
    fn png_from_rows(rows: &[&str], rgb: [u8; 3]) -> bytes::Bytes {
        let h = rows.len() as u32;
        let w = rows[0].len() as u32;
        let mut img = image::RgbaImage::new(w, h);
        for (y, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                let px = if ch == '#' {
                    image::Rgba([rgb[0], rgb[1], rgb[2], 255])
                } else {
                    image::Rgba([0, 0, 0, 0])
                };
                img.put_pixel(x as u32, y as u32, px);
            }
        }
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png).unwrap();
        bytes::Bytes::from(out.into_inner())
    }

    /// The review's first behaviour point, end to end: under `first`, asset A's
    /// *copied* edge pixel must never beat asset B's *real* pixel.
    ///
    /// A is highest priority and covers columns 0..=1; B covers 2..=3. The
    /// union is fully opaque, so **no** dilation may happen, and column 2 must
    /// stay green (B's real data) rather than become red (A's dilated copy).
    ///
    /// Without the composite-aware guard this test fails: A's masked column 2
    /// has an opaque inward neighbour at column 1, so A would dilate into it,
    /// go opaque there, and `first` would punch red over B's real pixel.
    #[test]
    fn composite_rendered_first_keeps_neighbours_real_pixel_in_overlap() {
        let method = crate::raster::mosaic::build(crate::config::PixelSelectionMethod::First);
        let rendered = vec![
            (
                "a".to_string(),
                png_from_rows(&["##..", "##.."], [255, 0, 0]),
            ),
            (
                "b".to_string(),
                png_from_rows(&["..##", "..##"], [0, 255, 0]),
            ),
        ];
        let png = composite_rendered(method, rendered, true)
            .unwrap()
            .expect("composite produced a tile");
        let img = image::load_from_memory(&png).unwrap().to_rgba8();

        let px = |x: u32| img.get_pixel(x, 0).0;
        assert_eq!(
            px(0),
            [255, 0, 0, 255],
            "A wins the ground it really covers"
        );
        assert_eq!(px(1), [255, 0, 0, 255]);
        // Column 2 is A's masked edge AND B's real ground: the one place a
        // naive dilation of A would punch red over green.
        assert_eq!(
            px(2),
            [0, 255, 0, 255],
            "B's REAL pixel must survive; a dilated copy from A must not replace it"
        );
        assert_eq!(px(3), [0, 255, 0, 255]);
        assert!(
            img.pixels().all(|p| p.0[3] != 0),
            "the two assets together cover every column"
        );
    }

    /// The seam repair still works: where NO asset covers a 1-px slot, each
    /// neighbour may grow into it and the composite comes out fully opaque.
    /// (The slot is 2 px before dilation; a 1-px close alone would not seal it.)
    #[test]
    fn composite_rendered_still_closes_a_seam_no_asset_covers() {
        let method = crate::raster::mosaic::build(crate::config::PixelSelectionMethod::First);
        let rendered = vec![
            (
                "left".to_string(),
                png_from_rows(&["###.....", "###....."], [255, 0, 0]),
            ),
            (
                "right".to_string(),
                png_from_rows(&[".....###", ".....###"], [0, 255, 0]),
            ),
        ];
        let png = composite_rendered(method, rendered, true)
            .unwrap()
            .expect("composite produced a tile");
        let img = image::load_from_memory(&png).unwrap().to_rgba8();
        assert!(
            img.pixels().all(|p| p.0[3] == 255),
            "the uncovered 2 px slot is closed by one pixel of growth from each side"
        );
    }

    /// Without `mosaic_seam_fill`, the composite is exactly the union of the
    /// assets: a slot that no asset covers stays transparent, and no pixel
    /// gets a copied value.
    #[test]
    fn composite_rendered_leaves_an_uncovered_slot_alone_by_default() {
        let method = crate::raster::mosaic::build(crate::config::PixelSelectionMethod::First);
        let rendered = vec![
            (
                "left".to_string(),
                png_from_rows(&["###.....", "###....."], [255, 0, 0]),
            ),
            (
                "right".to_string(),
                png_from_rows(&[".....###", ".....###"], [0, 255, 0]),
            ),
        ];
        let png = composite_rendered(method, rendered, false)
            .unwrap()
            .expect("composite produced a tile");
        let img = image::load_from_memory(&png).unwrap().to_rgba8();
        for y in 0..2 {
            let row: Vec<[u8; 4]> = (0..8).map(|x| img.get_pixel(x, y).0).collect();
            let red = [255, 0, 0, 255];
            let green = [0, 255, 0, 255];
            let clear = [0, 0, 0, 0];
            assert_eq!(
                row,
                [red, red, red, clear, clear, green, green, green],
                "row {y}"
            );
        }
    }

    #[test]
    fn composite_rendered_returns_none_when_nothing_decodes() {
        let method = crate::raster::mosaic::build(crate::config::PixelSelectionMethod::First);
        let rendered = vec![("broken".to_string(), bytes::Bytes::from_static(b"nope"))];
        assert!(
            composite_rendered(method, rendered, false)
                .unwrap()
                .is_none()
        );
        let method = crate::raster::mosaic::build(crate::config::PixelSelectionMethod::First);
        assert!(
            composite_rendered(method, Vec::new(), false)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn composite_rendered_drops_a_fully_transparent_tile() {
        // Every contributor is fully transparent, so the composite is too.
        // This must surface as "no tile", not as a blank PNG: a blank tile
        // would be cached and hold the hole for the whole TTL.
        let method = crate::raster::mosaic::build(crate::config::PixelSelectionMethod::First);
        let rendered = vec![
            ("a".to_string(), png_2x2([0, 0, 0, 0])),
            ("b".to_string(), png_2x2([0, 0, 0, 0])),
        ];
        assert!(
            composite_rendered(method, rendered, false)
                .unwrap()
                .is_none(),
            "a fully-transparent composite must not become a served tile"
        );
    }

    #[test]
    fn composite_rendered_keeps_a_tile_with_one_opaque_pixel() {
        // The guard must trigger only on *fully* masked output. A tile with a
        // single real pixel is legitimate and must still be served.
        let method = crate::raster::mosaic::build(crate::config::PixelSelectionMethod::First);
        let rendered = vec![("a".to_string(), png_2x2([10, 20, 30, 255]))];
        assert!(
            composite_rendered(method, rendered, false)
                .unwrap()
                .is_some(),
            "a partially opaque tile must still be served"
        );
    }

    #[test]
    fn retryable_status_classification() {
        // Transient upstream conditions are worth a retry.
        assert!(retryable_status(reqwest::StatusCode::REQUEST_TIMEOUT));
        assert!(retryable_status(reqwest::StatusCode::TOO_MANY_REQUESTS));
        assert!(retryable_status(reqwest::StatusCode::BAD_GATEWAY));
        assert!(retryable_status(reqwest::StatusCode::SERVICE_UNAVAILABLE));
        assert!(retryable_status(reqwest::StatusCode::GATEWAY_TIMEOUT));
        assert!(retryable_status(reqwest::StatusCode::INTERNAL_SERVER_ERROR));

        // Client errors cannot succeed on a repeat; retrying only burns the
        // request's latency budget.
        assert!(!retryable_status(reqwest::StatusCode::BAD_REQUEST));
        assert!(!retryable_status(reqwest::StatusCode::UNAUTHORIZED));
        assert!(!retryable_status(reqwest::StatusCode::NOT_FOUND));
        assert!(!retryable_status(reqwest::StatusCode::OK));
    }

    fn sample_item_json(item_id: &str, role: &str, mime: &str) -> serde_json::Value {
        serde_json::json!({
            "id": item_id,
            "type": "Feature",
            "bbox": [-122.5, 37.0, -122.0, 37.5],
            "geometry": {
                "type": "Polygon",
                "coordinates": [[[-122.5, 37.0], [-122.0, 37.0], [-122.0, 37.5], [-122.5, 37.5], [-122.5, 37.0]]]
            },
            "properties": {
                "datetime": "2023-01-15T00:00:00Z"
            },
            "assets": {
                "visual": {
                    "href": "https://example.com/cog.tif",
                    "type": mime,
                    "title": "Visual RGB",
                    "roles": [role]
                },
                "thumbnail": {
                    "href": "https://example.com/thumb.png",
                    "type": "image/png",
                    "title": "Thumbnail",
                    "roles": ["thumbnail"]
                }
            }
        })
    }

    fn sample_item(item_id: &str, role: &str, mime: &str) -> stac::Item {
        serde_json::from_value(sample_item_json(item_id, role, mime)).expect("valid STAC Item")
    }

    fn sample_item_collection(items: Vec<serde_json::Value>) -> serde_json::Value {
        serde_json::json!({
            "type": "FeatureCollection",
            "features": items,
            "numberMatched": items.len(),
            "numberReturned": items.len()
        })
    }

    #[test]
    fn test_build_search_url_basic() {
        assert_eq!(
            build_search_url("https://earth-search.aws.element84.com/v1"),
            "https://earth-search.aws.element84.com/v1/search"
        );
    }

    #[test]
    fn test_build_search_url_strips_trailing_slash() {
        assert_eq!(
            build_search_url("https://example.com/stac/"),
            "https://example.com/stac/search"
        );
    }

    #[test]
    fn test_bbox_to_2d_from_2d() {
        let bbox = stac::Bbox::TwoDimensional([-122.5, 37.0, -122.0, 37.5]);
        assert_eq!(bbox_to_2d(&bbox), [-122.5, 37.0, -122.0, 37.5]);
    }

    #[test]
    fn test_bbox_to_2d_collapses_3d() {
        let bbox = stac::Bbox::ThreeDimensional([-122.5, 37.0, 0.0, -122.0, 37.5, 100.0]);
        assert_eq!(bbox_to_2d(&bbox), [-122.5, 37.0, -122.0, 37.5]);
    }

    #[test]
    fn test_tile_to_wgs84_bbox_z0_covers_world() {
        let b = tile_to_wgs84_bbox(0, 0, 0);
        assert!((b[0] - -180.0).abs() < 1e-6);
        assert!((b[2] - 180.0).abs() < 1e-6);
        assert!((b[1] - -85.051_128).abs() < 1e-3);
        assert!((b[3] - 85.051_128).abs() < 1e-3);
    }

    #[test]
    fn test_tile_to_wgs84_bbox_z1_nw_quadrant() {
        let b = tile_to_wgs84_bbox(1, 0, 0);
        assert!((b[0] - -180.0).abs() < 1e-6);
        assert!((b[2] - 0.0).abs() < 1e-6);
        assert!(b[1] < b[3]);
    }

    #[test]
    fn test_is_cog_mime_type_exact() {
        assert!(is_cog_mime_type(COG_MIME_TYPE));
    }

    #[test]
    fn test_is_cog_mime_type_geotiff() {
        assert!(is_cog_mime_type("image/tiff"));
    }

    #[test]
    fn test_is_cog_mime_type_geotiff_with_params() {
        assert!(is_cog_mime_type("image/tiff; application=geotiff"));
    }

    #[test]
    fn test_is_cog_mime_type_false() {
        assert!(!is_cog_mime_type("image/png"));
        assert!(!is_cog_mime_type("application/json"));
    }

    #[test]
    fn test_is_stac_api_url_https() {
        assert!(is_stac_api_url("https://earth-search.aws.element84.com/v1"));
    }

    #[test]
    fn test_is_stac_api_url_http() {
        assert!(is_stac_api_url("http://localhost:8080/stac"));
    }

    #[test]
    fn test_is_stac_api_url_false() {
        assert!(!is_stac_api_url("/local/path"));
        assert!(!is_stac_api_url("s3://bucket/path"));
    }

    #[test]
    fn test_canonicalize_asset_href_path_style_to_virtual_hosted() {
        // The two spellings of the same object must collapse to ONE form.
        let path_style = "https://s3.us-west-2.amazonaws.com/io-10m-annual-lulc/36U_2023.tif";
        let virtual_hosted = "https://io-10m-annual-lulc.s3.us-west-2.amazonaws.com/36U_2023.tif";
        assert_eq!(canonicalize_asset_href(path_style), virtual_hosted);
        // Idempotent: canonicalising the canonical form is a no-op.
        assert_eq!(canonicalize_asset_href(virtual_hosted), virtual_hosted);
    }

    #[test]
    fn test_canonicalize_asset_href_regionless() {
        assert_eq!(
            canonicalize_asset_href("https://s3.amazonaws.com/bucket/key.tif"),
            "https://bucket.s3.amazonaws.com/key.tif"
        );
    }

    #[test]
    fn test_canonicalize_asset_href_leaves_non_path_style_untouched() {
        // Virtual-hosted S3 host (no `s3.` prefix on the host).
        let vh = "https://io-10m-annual-lulc.s3.us-west-2.amazonaws.com/36U_2023.tif";
        assert_eq!(canonicalize_asset_href(vh), vh);
        // Non-S3 hosts are never rewritten.
        for href in [
            "https://example.com/cog.tif",
            "https://storage.googleapis.com/bucket/cog.tif",
            "http://s3.us-west-2.amazonaws.com/bucket/key.tif",
            "/vsicurl/https://s3.us-west-2.amazonaws.com/bucket/key.tif",
            "s3://bucket/key.tif",
        ] {
            assert_eq!(canonicalize_asset_href(href), href, "unchanged: {href}");
        }
    }

    #[test]
    fn test_canonicalize_asset_href_malformed_path_style_untouched() {
        // No bucket/key boundary, or empty bucket, must not be mangled.
        for href in [
            "https://s3.us-west-2.amazonaws.com",
            "https://s3.us-west-2.amazonaws.com/",
            "https://s3.us-west-2.amazonaws.com/bucketonly",
        ] {
            assert_eq!(canonicalize_asset_href(href), href, "unchanged: {href}");
        }
    }

    #[test]
    fn test_canonicalize_asset_href_preserves_query_and_fragment() {
        // A versioned URL must survive the rewrite intact: the query is part of
        // the object's identity, so dropping it would address the wrong object.
        // `Url::path()` excludes both, so this guards the re-attachment.
        assert_eq!(
            canonicalize_asset_href(
                "https://s3.us-west-2.amazonaws.com/bucket/key.tif?versionId=v1&partNumber=2"
            ),
            "https://bucket.s3.us-west-2.amazonaws.com/key.tif?versionId=v1&partNumber=2"
        );
        assert_eq!(
            canonicalize_asset_href("https://s3.us-west-2.amazonaws.com/bucket/key.tif#frag"),
            "https://bucket.s3.us-west-2.amazonaws.com/key.tif#frag"
        );
    }

    #[test]
    fn test_canonicalize_asset_href_keeps_buckets_that_are_not_one_dns_label() {
        // `my.bucket.s3.us-west-2.amazonaws.com` does not match the S3 wildcard
        // certificate, so the path-style URL is the only one that works.
        for href in [
            "https://s3.us-west-2.amazonaws.com/my.bucket/key.tif",
            "https://s3.amazonaws.com/data.example.org/a/b.tif",
            "https://s3.us-west-2.amazonaws.com/MyBucket/key.tif",
            "https://s3.us-west-2.amazonaws.com/my_bucket/key.tif",
            "https://s3.us-west-2.amazonaws.com/-bucket/key.tif",
            "https://s3.us-west-2.amazonaws.com/bucket-/key.tif",
            "https://s3.us-west-2.amazonaws.com/ab/key.tif",
        ] {
            assert_eq!(canonicalize_asset_href(href), href, "unchanged: {href}");
        }
    }

    #[test]
    fn test_canonicalize_asset_href_keeps_presigned_urls() {
        // The signature covers the host. A rewritten host gives HTTP 403.
        for href in [
            "https://s3.us-west-2.amazonaws.com/bucket/key.tif?X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-SignedHeaders=host&X-Amz-Signature=abc123",
            "https://s3.us-west-2.amazonaws.com/bucket/key.tif?x-amz-signature=abc123",
            "https://s3.amazonaws.com/bucket/key.tif?AWSAccessKeyId=AKIA&Expires=1&Signature=abc",
        ] {
            assert_eq!(canonicalize_asset_href(href), href, "unchanged: {href}");
        }
    }

    #[test]
    fn test_canonicalize_asset_href_keeps_port_and_user_info() {
        for href in [
            "https://s3.us-west-2.amazonaws.com:8443/bucket/key.tif",
            "https://user:pw@s3.us-west-2.amazonaws.com/bucket/key.tif",
        ] {
            assert_eq!(canonicalize_asset_href(href), href, "unchanged: {href}");
        }
    }

    #[test]
    fn test_find_asset_by_role_found() {
        let item = sample_item("s2-001", "visual", COG_MIME_TYPE);
        let (_, asset) = find_asset_by_role(item.assets.iter(), "visual").unwrap();
        assert_eq!(asset.href, "https://example.com/cog.tif");
    }

    #[test]
    fn test_find_asset_by_role_not_found() {
        let item = sample_item("s2-001", "visual", COG_MIME_TYPE);
        assert!(find_asset_by_role(item.assets.iter(), "data").is_none());
    }

    #[test]
    fn test_find_asset_by_role_fallback_to_key() {
        let item_json = serde_json::json!({
            "type": "Feature",
            "id": "test",
            "stac_version": "1.0.0",
            "geometry": null,
            "bbox": [0.0, 0.0, 1.0, 1.0],
            "properties": {"datetime": null},
            "links": [],
            "assets": {
                "visual": {
                    "href": "https://example.com/file.tif",
                    "type": COG_MIME_TYPE
                }
            }
        });
        let item: stac::Item = serde_json::from_value(item_json).unwrap();
        assert!(find_asset_by_role(item.assets.iter(), "visual").is_some());
    }

    #[test]
    fn test_find_asset_by_cog_mime_found() {
        let item = sample_item("s2-001", "visual", COG_MIME_TYPE);
        assert!(find_asset_by_cog_mime(item.assets.iter()).is_some());
    }

    #[test]
    fn test_find_asset_by_cog_mime_geotiff() {
        let item = sample_item("s2-001", "visual", "image/tiff; application=geotiff");
        assert!(find_asset_by_cog_mime(item.assets.iter()).is_some());
    }

    #[test]
    fn test_find_asset_by_cog_mime_none() {
        let item_json = serde_json::json!({
            "type": "Feature",
            "id": "png-only",
            "stac_version": "1.0.0",
            "geometry": null,
            "bbox": [0.0, 0.0, 1.0, 1.0],
            "properties": {"datetime": null},
            "links": [],
            "assets": {
                "thumb": {
                    "href": "https://example.com/thumb.png",
                    "type": "image/png"
                }
            }
        });
        let item: stac::Item = serde_json::from_value(item_json).unwrap();
        assert!(find_asset_by_cog_mime(item.assets.iter()).is_none());
    }

    #[test]
    fn test_extract_cog_asset_by_role() {
        let item = sample_item("s2-001", "visual", COG_MIME_TYPE);
        let asset = extract_cog_asset_from_item(&item, "visual").unwrap();
        assert_eq!(asset.id, "s2-001");
        assert_eq!(asset.href, "https://example.com/cog.tif");
        assert_eq!(asset.title, "Visual RGB");
        assert_eq!(asset.bbox, [-122.5, 37.0, -122.0, 37.5]);
    }

    #[test]
    fn test_extract_cog_asset_fallback_to_mime() {
        let item_json = serde_json::json!({
            "type": "Feature",
            "id": "landsat-001",
            "stac_version": "1.0.0",
            "geometry": null,
            "bbox": [10.0, 20.0, 11.0, 21.0],
            "properties": {"datetime": null},
            "links": [],
            "assets": {
                "B04": {
                    "href": "https://example.com/B04.tif",
                    "type": COG_MIME_TYPE,
                    "title": "Band 4",
                    "roles": ["data"]
                }
            }
        });
        let item: stac::Item = serde_json::from_value(item_json).unwrap();
        let asset = extract_cog_asset_from_item(&item, "visual").unwrap();
        assert_eq!(asset.id, "landsat-001");
        assert_eq!(asset.href, "https://example.com/B04.tif");
    }

    #[test]
    fn test_extract_cog_asset_no_match() {
        let item_json = serde_json::json!({
            "type": "Feature",
            "id": "empty",
            "stac_version": "1.0.0",
            "geometry": null,
            "bbox": [0.0, 0.0, 1.0, 1.0],
            "properties": {"datetime": null},
            "links": [],
            "assets": {
                "thumb": {
                    "href": "https://example.com/thumb.png",
                    "type": "image/png",
                    "roles": ["thumbnail"]
                }
            }
        });
        let item: stac::Item = serde_json::from_value(item_json).unwrap();
        assert!(extract_cog_asset_from_item(&item, "visual").is_none());
    }

    #[test]
    fn test_extract_cog_asset_missing_bbox() {
        let item_json = serde_json::json!({
            "type": "Feature",
            "id": "no-bbox",
            "stac_version": "1.0.0",
            "geometry": null,
            "properties": {"datetime": null},
            "links": [],
            "assets": {
                "visual": {
                    "href": "https://example.com/cog.tif",
                    "type": COG_MIME_TYPE,
                    "roles": ["visual"]
                }
            }
        });
        let item: stac::Item = serde_json::from_value(item_json).unwrap();
        assert!(extract_cog_asset_from_item(&item, "visual").is_none());
    }

    #[test]
    fn test_extract_assets_from_item_collection() {
        let items = vec![
            sample_item_json("item-1", "visual", COG_MIME_TYPE),
            sample_item_json("item-2", "visual", COG_MIME_TYPE),
        ];
        let collection = sample_item_collection(items);
        let assets = extract_assets_from_item_collection(&collection, "visual").unwrap();
        assert_eq!(assets.len(), 2);
        assert_eq!(assets[0].id, "item-1");
        assert_eq!(assets[1].id, "item-2");
    }

    #[test]
    fn test_extract_assets_empty_collection() {
        let collection = sample_item_collection(vec![]);
        let assets = extract_assets_from_item_collection(&collection, "visual").unwrap();
        assert!(assets.is_empty());
    }

    #[test]
    fn test_extract_assets_missing_features_is_empty() {
        let body = serde_json::json!({"type": "FeatureCollection"});
        let assets = extract_assets_from_item_collection(&body, "visual").unwrap();
        assert!(assets.is_empty());
    }

    #[test]
    fn test_extract_assets_non_stac_payload_errors() {
        let body = serde_json::json!({"not": "a stac response"});
        let result = extract_assets_from_item_collection(&body, "visual");
        assert!(result.is_err());
    }

    #[test]
    fn test_extract_assets_mixed_items() {
        let items = vec![
            sample_item_json("has-cog", "visual", COG_MIME_TYPE),
            serde_json::json!({
                "id": "no-cog",
                "bbox": [0.0, 0.0, 1.0, 1.0],
                "assets": {
                    "thumb": {
                        "href": "https://example.com/thumb.png",
                        "type": "image/png",
                        "roles": ["thumbnail"]
                    }
                }
            }),
        ];
        let collection = sample_item_collection(items);
        let assets = extract_assets_from_item_collection(&collection, "visual").unwrap();
        assert_eq!(assets.len(), 1);
        assert_eq!(assets[0].id, "has-cog");
    }

    #[test]
    fn test_compute_merged_bounds_empty() {
        assert!(compute_merged_bounds(&[]).is_none());
    }

    #[test]
    fn test_compute_merged_bounds_single() {
        let assets = vec![StacAsset {
            id: "a".to_string(),
            href: "https://example.com/a.tif".to_string(),
            bbox: [10.0, 20.0, 11.0, 21.0],
            title: "A".to_string(),
            datetime: None,
            cloud_cover: None,
            grid_code: None,
        }];
        let bounds = compute_merged_bounds(&assets).unwrap();
        assert_eq!(bounds, [10.0, 20.0, 11.0, 21.0]);
    }

    #[test]
    fn test_compute_merged_bounds_multiple() {
        let assets = vec![
            StacAsset {
                id: "a".to_string(),
                href: "https://example.com/a.tif".to_string(),
                bbox: [10.0, 20.0, 11.0, 21.0],
                title: "A".to_string(),
                datetime: None,
                cloud_cover: None,
                grid_code: None,
            },
            StacAsset {
                id: "b".to_string(),
                href: "https://example.com/b.tif".to_string(),
                bbox: [9.0, 19.0, 12.0, 22.0],
                title: "B".to_string(),
                datetime: None,
                cloud_cover: None,
                grid_code: None,
            },
        ];
        let bounds = compute_merged_bounds(&assets).unwrap();
        assert_eq!(bounds, [9.0, 19.0, 12.0, 22.0]);
    }

    #[test]
    fn test_compute_merged_bounds_non_overlapping() {
        let assets = vec![
            StacAsset {
                id: "west".to_string(),
                href: "https://example.com/w.tif".to_string(),
                bbox: [-10.0, 0.0, -5.0, 5.0],
                title: "West".to_string(),
                datetime: None,
                cloud_cover: None,
                grid_code: None,
            },
            StacAsset {
                id: "east".to_string(),
                href: "https://example.com/e.tif".to_string(),
                bbox: [5.0, 0.0, 10.0, 5.0],
                title: "East".to_string(),
                datetime: None,
                cloud_cover: None,
                grid_code: None,
            },
        ];
        let bounds = compute_merged_bounds(&assets).unwrap();
        assert_eq!(bounds, [-10.0, 0.0, 10.0, 5.0]);
    }

    #[test]
    fn test_stac_asset_serialization_roundtrip() {
        let asset = StacAsset {
            id: "test-id".to_string(),
            href: "https://example.com/cog.tif".to_string(),
            bbox: [-180.0, -90.0, 180.0, 90.0],
            title: "Test Asset".to_string(),
            datetime: None,
            cloud_cover: None,
            grid_code: None,
        };
        let json = serde_json::to_string(&asset).unwrap();
        let deserialized: StacAsset = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.id, "test-id");
        assert_eq!(deserialized.href, "https://example.com/cog.tif");
        assert_eq!(deserialized.bbox, [-180.0, -90.0, 180.0, 90.0]);
        assert_eq!(deserialized.title, "Test Asset");
    }

    #[test]
    fn test_stac_asset_deserialization() {
        let json = r#"{"id":"s2","href":"https://ex.com/s2.tif","bbox":[0,0,1,1],"title":"S2"}"#;
        let asset: StacAsset = serde_json::from_str(json).unwrap();
        assert_eq!(asset.id, "s2");
        assert_eq!(asset.bbox, [0.0, 0.0, 1.0, 1.0]);
    }

    #[test]
    fn test_extract_cog_asset_title_fallback_to_id() {
        let item_json = serde_json::json!({
            "type": "Feature",
            "id": "item-no-title",
            "stac_version": "1.0.0",
            "geometry": null,
            "bbox": [0.0, 0.0, 1.0, 1.0],
            "properties": {"datetime": null},
            "links": [],
            "assets": {
                "visual": {
                    "href": "https://example.com/cog.tif",
                    "type": COG_MIME_TYPE,
                    "roles": ["visual"]
                }
            }
        });
        let item: stac::Item = serde_json::from_value(item_json).unwrap();
        let asset = extract_cog_asset_from_item(&item, "visual").unwrap();
        assert_eq!(asset.title, "item-no-title");
    }

    #[test]
    fn test_extract_cog_asset_multiple_roles() {
        let item_json = serde_json::json!({
            "type": "Feature",
            "id": "multi-role",
            "stac_version": "1.0.0",
            "geometry": null,
            "bbox": [0.0, 0.0, 1.0, 1.0],
            "properties": {"datetime": null},
            "links": [],
            "assets": {
                "B04": {
                    "href": "https://example.com/B04.tif",
                    "type": COG_MIME_TYPE,
                    "title": "Red Band",
                    "roles": ["data", "visual"]
                }
            }
        });
        let item: stac::Item = serde_json::from_value(item_json).unwrap();
        let asset = extract_cog_asset_from_item(&item, "visual").unwrap();
        assert_eq!(asset.id, "multi-role");
        assert_eq!(asset.title, "Red Band");
    }

    #[test]
    fn test_config_stac_source_type_serialization() {
        assert_eq!(
            serde_json::to_string(&crate::config::SourceType::Stac).unwrap(),
            "\"stac\""
        );
    }

    #[test]
    fn test_config_stac_source_type_deserialization() {
        let parsed: crate::config::SourceType = serde_json::from_str("\"stac\"").unwrap();
        assert_eq!(parsed, crate::config::SourceType::Stac);
    }

    #[test]
    fn test_config_stac_toml_parsing() {
        let toml = r#"
            [[sources]]
            id = "sentinel2"
            type = "stac"
            path = "https://earth-search.aws.element84.com/v1"
            name = "Sentinel-2 L2A"
            collection = "sentinel-2-l2a"
            asset_role = "visual"
            dynamic = false
            max_items = 50
        "#;

        let config: crate::config::Config = toml::from_str(toml).unwrap();
        assert_eq!(config.sources.len(), 1);
        let src = &config.sources[0];
        assert_eq!(src.id, "sentinel2");
        assert_eq!(src.source_type, crate::config::SourceType::Stac);
        assert_eq!(src.path, "https://earth-search.aws.element84.com/v1");
        assert_eq!(src.collection.as_deref(), Some("sentinel-2-l2a"));
        assert_eq!(src.asset_role, "visual");
        assert!(!src.dynamic);
        assert_eq!(src.max_items, 50);
    }

    #[test]
    fn test_config_stac_defaults() {
        let toml = r#"
            [[sources]]
            id = "test-stac"
            type = "stac"
            path = "https://stac-api.example.com"
            collection = "my-collection"
        "#;

        let config: crate::config::Config = toml::from_str(toml).unwrap();
        let src = &config.sources[0];
        assert_eq!(src.asset_role, "visual");
        assert!(!src.dynamic);
        assert_eq!(src.max_items, 100);
    }

    #[test]
    fn test_config_stac_alongside_pmtiles() {
        let toml = r#"
            [[sources]]
            id = "osm"
            type = "pmtiles"
            path = "/data/osm.pmtiles"

            [[sources]]
            id = "sentinel"
            type = "stac"
            path = "https://earth-search.aws.element84.com/v1"
            collection = "sentinel-2-l2a"
        "#;

        let config: crate::config::Config = toml::from_str(toml).unwrap();
        assert_eq!(config.sources.len(), 2);
        assert_eq!(
            config.sources[0].source_type,
            crate::config::SourceType::PMTiles
        );
        assert_eq!(
            config.sources[1].source_type,
            crate::config::SourceType::Stac
        );
    }

    #[test]
    fn test_config_multiple_stac_sources() {
        let toml = r#"
            [[sources]]
            id = "sentinel"
            type = "stac"
            path = "https://earth-search.aws.element84.com/v1"
            collection = "sentinel-2-l2a"

            [[sources]]
            id = "landsat"
            type = "stac"
            path = "https://landsatlook.usgs.gov/stac-server"
            collection = "landsat-c2-l2"
            asset_role = "data"
            max_items = 200
        "#;

        let config: crate::config::Config = toml::from_str(toml).unwrap();
        assert_eq!(config.sources.len(), 2);
        assert_eq!(
            config.sources[0].collection.as_deref(),
            Some("sentinel-2-l2a")
        );
        assert_eq!(
            config.sources[1].collection.as_deref(),
            Some("landsat-c2-l2")
        );
        assert_eq!(config.sources[1].asset_role, "data");
        assert_eq!(config.sources[1].max_items, 200);
    }

    #[test]
    fn test_stac_error_display() {
        let err = TileServerError::StacError("connection timeout".to_string());
        assert_eq!(err.to_string(), "stac error: connection timeout");
    }

    #[test]
    fn test_stac_error_status_code() {
        use axum::response::IntoResponse;
        let err = TileServerError::StacError("api failure".to_string());
        let response = err.into_response();
        assert_eq!(
            response.status(),
            axum::http::StatusCode::INTERNAL_SERVER_ERROR
        );
    }

    fn make_asset_with_cloud_cover(id: &str, cloud_cover: Option<f64>) -> StacAsset {
        StacAsset {
            id: id.to_string(),
            href: format!("https://example.com/{}.tif", id),
            bbox: [-1.0, -1.0, 1.0, 1.0],
            title: format!("title {}", id),
            datetime: None,
            cloud_cover,
            grid_code: None,
        }
    }

    #[test]
    fn test_order_assets_for_method_first_preserves_order() {
        let assets = [
            make_asset_with_cloud_cover("a", Some(50.0)),
            make_asset_with_cloud_cover("b", Some(10.0)),
            make_asset_with_cloud_cover("c", Some(30.0)),
        ];
        let refs: Vec<&StacAsset> = assets.iter().collect();
        let ordered = order_assets_for_method(&refs, crate::config::PixelSelectionMethod::First);
        assert_eq!(ordered[0].id, "a");
        assert_eq!(ordered[1].id, "b");
        assert_eq!(ordered[2].id, "c");
    }

    #[test]
    fn test_order_assets_for_method_lowest_cloud_cover_sorts() {
        let assets = [
            make_asset_with_cloud_cover("a", Some(50.0)),
            make_asset_with_cloud_cover("b", Some(10.0)),
            make_asset_with_cloud_cover("c", Some(30.0)),
        ];
        let refs: Vec<&StacAsset> = assets.iter().collect();
        let ordered =
            order_assets_for_method(&refs, crate::config::PixelSelectionMethod::LowestCloudCover);
        assert_eq!(ordered[0].id, "b");
        assert_eq!(ordered[1].id, "c");
        assert_eq!(ordered[2].id, "a");
    }

    #[test]
    fn test_order_assets_for_method_lowest_cloud_cover_missing_treated_as_worst() {
        let assets = [
            make_asset_with_cloud_cover("a", None),
            make_asset_with_cloud_cover("b", Some(20.0)),
            make_asset_with_cloud_cover("c", Some(5.0)),
        ];
        let refs: Vec<&StacAsset> = assets.iter().collect();
        let ordered =
            order_assets_for_method(&refs, crate::config::PixelSelectionMethod::LowestCloudCover);
        assert_eq!(ordered[0].id, "c");
        assert_eq!(ordered[1].id, "b");
        assert_eq!(ordered[2].id, "a");
    }

    #[test]
    fn test_extract_datetime_present() {
        let item = sample_item("test", "data", "image/tiff");
        let dt = extract_datetime(&item).expect("datetime should be present");
        assert!(dt.starts_with("2023-01-15T00:00:00"), "got {}", dt);
    }

    #[test]
    fn test_extract_datetime_missing() {
        let json = serde_json::json!({
            "id": "no-dt",
            "type": "Feature",
            "stac_version": "1.0.0",
            "bbox": [-1.0, -1.0, 1.0, 1.0],
            "geometry": null,
            "properties": {"datetime": null},
            "assets": {}
        });
        let item: stac::Item = serde_json::from_value(json).unwrap();
        assert!(extract_datetime(&item).is_none());
    }

    #[test]
    fn test_extract_cloud_cover_present() {
        let json = serde_json::json!({
            "id": "with-cc",
            "type": "Feature",
            "stac_version": "1.0.0",
            "bbox": [-1.0, -1.0, 1.0, 1.0],
            "geometry": null,
            "properties": {"datetime": null, "eo:cloud_cover": 12.5},
            "assets": {}
        });
        let item: stac::Item = serde_json::from_value(json).unwrap();
        assert_eq!(extract_cloud_cover(&item), Some(12.5));
    }

    #[test]
    fn test_extract_cloud_cover_missing() {
        let json = serde_json::json!({
            "id": "no-cc",
            "type": "Feature",
            "stac_version": "1.0.0",
            "bbox": [-1.0, -1.0, 1.0, 1.0],
            "geometry": null,
            "properties": {"datetime": null},
            "assets": {}
        });
        let item: stac::Item = serde_json::from_value(json).unwrap();
        assert!(extract_cloud_cover(&item).is_none());
    }

    #[test]
    fn test_extract_cloud_cover_non_numeric_returns_none() {
        let json = serde_json::json!({
            "id": "string-cc",
            "type": "Feature",
            "stac_version": "1.0.0",
            "bbox": [-1.0, -1.0, 1.0, 1.0],
            "geometry": null,
            "properties": {"datetime": null, "eo:cloud_cover": "not-a-number"},
            "assets": {}
        });
        let item: stac::Item = serde_json::from_value(json).unwrap();
        assert!(extract_cloud_cover(&item).is_none());
    }

    #[test]
    fn test_tile_to_wgs84_bbox_z2_corner() {
        let bbox = tile_to_wgs84_bbox(2, 0, 0);
        assert!((bbox[0] - (-180.0)).abs() < 0.01);
        assert!((bbox[2] - (-90.0)).abs() < 0.01);
        assert!(bbox[3] > 0.0);
    }

    // ---- mosaic fan-out cap ----

    fn asset(id: &str, bbox: [f64; 4]) -> StacAsset {
        StacAsset {
            id: id.to_string(),
            href: "https://cdn.example/a.tif".to_string(),
            bbox,
            title: id.to_string(),
            datetime: None,
            cloud_cover: None,
            grid_code: None,
        }
    }

    #[test]
    fn bbox_intersection_area_counts_only_the_overlap() {
        // Quarter-overlapping boxes: a 2x2 deg box and a 2x2 deg tile shifted
        // so they share a 1x1 corner.
        let a = [0.0, 0.0, 2.0, 2.0];
        let b = [1.0, 1.0, 3.0, 3.0];
        assert!((bbox_intersection_area(a, b) - 1.0).abs() < 1e-12);
        // Symmetric: order of arguments must not matter.
        assert!((bbox_intersection_area(b, a) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn bbox_intersection_area_is_zero_for_disjoint_and_touching() {
        let a = [0.0, 0.0, 1.0, 1.0];
        // Fully disjoint.
        assert_eq!(bbox_intersection_area(a, [5.0, 5.0, 6.0, 6.0]), 0.0);
        // Sharing only an edge (east == west) is touching, not overlapping:
        // zero area, so `> 0.0` correctly rejects it.
        assert_eq!(bbox_intersection_area(a, [1.0, 0.0, 2.0, 1.0]), 0.0);
    }

    #[test]
    fn rank_keeps_the_largest_overlaps_within_the_cap() {
        let tile = [0.0, 0.0, 10.0, 10.0];
        let assets = vec![
            asset("sliver", [0.0, 0.0, 1.0, 1.0]), // area 1
            asset("half", [0.0, 0.0, 5.0, 10.0]),  // area 50
            asset("full", [0.0, 0.0, 10.0, 10.0]), // area 100
            asset("tenth", [0.0, 0.0, 2.0, 5.0]),  // area 10
        ];
        let kept = rank_assets_for_tile(&assets, tile, 2);
        assert_eq!(kept.len(), 2);
        // Best coverage first, so the composite is as complete as the cap allows.
        assert_eq!(assets[kept[0]].id, "full");
        assert_eq!(assets[kept[1]].id, "half");
    }

    #[test]
    fn rank_drops_assets_that_do_not_intersect_the_tile() {
        // A bbox search can return an item whose DECLARED footprint only
        // grazes the tile. Such an asset contributes nothing and must not
        // consume a cap slot.
        let tile = [0.0, 0.0, 1.0, 1.0];
        let assets = vec![
            asset("outside", [5.0, 5.0, 6.0, 6.0]),
            asset("inside", [0.0, 0.0, 1.0, 1.0]),
        ];
        let kept = rank_assets_for_tile(&assets, tile, 8);
        assert_eq!(kept.len(), 1);
        assert_eq!(assets[kept[0]].id, "inside");
    }

    #[test]
    fn rank_breaks_ties_by_input_order() {
        // Identical overlap: the collection's own ranking (input order) must
        // decide, so the choice is deterministic across requests.
        let tile = [0.0, 0.0, 1.0, 1.0];
        let assets = vec![
            asset("first", [0.0, 0.0, 1.0, 1.0]),
            asset("second", [0.0, 0.0, 1.0, 1.0]),
        ];
        let kept = rank_assets_for_tile(&assets, tile, 1);
        assert_eq!(kept.len(), 1);
        assert_eq!(assets[kept[0]].id, "first");
    }

    #[test]
    fn rank_falls_back_to_input_order_when_nothing_intersects() {
        // Defensive: a bbox-matched set that somehow does not overlap must
        // still render something rather than come back empty.
        let tile = [0.0, 0.0, 1.0, 1.0];
        let assets = vec![
            asset("a", [5.0, 5.0, 6.0, 6.0]),
            asset("b", [7.0, 7.0, 8.0, 8.0]),
        ];
        let kept = rank_assets_for_tile(&assets, tile, 1);
        assert_eq!(kept.len(), 1);
        assert_eq!(assets[kept[0]].id, "a");
    }

    #[test]
    fn rank_is_a_no_op_when_the_cap_exceeds_the_fan_out() {
        let tile = [0.0, 0.0, 10.0, 10.0];
        let assets = vec![
            asset("a", [0.0, 0.0, 5.0, 5.0]),
            asset("b", [0.0, 0.0, 5.0, 5.0]),
        ];
        assert_eq!(rank_assets_for_tile(&assets, tile, 8).len(), 2);
    }

    #[test]
    fn select_keeps_collection_order_not_area_order() {
        // `rank_assets_for_tile` picks by area, but the composite must receive
        // the survivors in the order the STAC API returned them: with
        // `pixel_selection = "first"` that order decides which scene wins an
        // overlap. Ranking by area only chooses WHO survives, not the paint
        // order.
        let tile = [0.0, 0.0, 10.0, 10.0];
        let assets = vec![
            asset("sliver", [0.0, 0.0, 1.0, 1.0]), // area 1,  index 0
            asset("half", [0.0, 0.0, 5.0, 10.0]),  // area 50, index 1
            asset("full", [0.0, 0.0, 10.0, 10.0]), // area 100, index 2
        ];

        // The ranker prefers `full`, then `half`.
        assert_eq!(rank_assets_for_tile(&assets, tile, 2), vec![2, 1]);

        // Selection drops `sliver` but yields `half` before `full`, matching
        // input order rather than area order.
        let kept = select_assets_for_cap(&assets, tile, 2);
        assert_eq!(kept, vec![1, 2]);
        assert_eq!(assets[kept[0]].id, "half");
        assert_eq!(assets[kept[1]].id, "full");
    }

    #[test]
    fn select_is_ascending_even_when_the_fallback_applies() {
        // The no-intersection fallback returns the first `max` indices, which
        // are already ascending; selection must preserve that.
        let tile = [0.0, 0.0, 1.0, 1.0];
        let assets = vec![
            asset("a", [5.0, 5.0, 6.0, 6.0]),
            asset("b", [7.0, 7.0, 8.0, 8.0]),
            asset("c", [9.0, 9.0, 10.0, 10.0]),
        ];
        let kept = select_assets_for_cap(&assets, tile, 2);
        assert_eq!(kept, vec![0, 1]);
    }
}

/// Against a local mock STAC API whose items point at the repo's RGB test
/// COG (San Francisco, EPSG:4326).
#[cfg(test)]
mod mock_api_tests {
    use super::*;
    // Only the tests need these now: production code receives an already
    // validated `DatetimeInstant` from the config layer.
    use crate::config::{DatetimeInstant, validate_datetime_instant};
    use std::sync::Mutex;

    type Requests = Arc<Mutex<Vec<serde_json::Value>>>;

    /// An item with an explicit footprint. Distinct bboxes per item keep a
    /// two-item fixture from becoming an accidental duplicate-footprint pair.
    fn item_in(id: &str, cloud: f64, bbox: [f64; 4]) -> serde_json::Value {
        let cog = format!(
            "{}/../../data/raster/test-rgb.cog.tif",
            env!("CARGO_MANIFEST_DIR")
        );
        serde_json::json!({
            "type": "Feature", "stac_version": "1.0.0", "id": id,
            "geometry": null, "bbox": bbox,
            "properties": { "datetime": "2024-01-01T00:00:00Z", "eo:cloud_cover": cloud },
            "links": [],
            "assets": { "visual": { "href": cog, "type": "image/tiff; application=geotiff; profile=cloud-optimized", "roles": ["visual"] } }
        })
    }

    fn item(id: &str, cloud: f64) -> serde_json::Value {
        item_in(id, cloud, [-122.5, 37.7, -122.3, 37.9])
    }

    /// `/two/search` answers with two items over two footprints, `/one/search`
    /// with one item, `/dupe/search` with two items over ONE footprint,
    /// `/down/search` with a 500, `/odd/search` with JSON that is not an
    /// ItemCollection.
    ///
    /// `/pages/search` serves two pages linked by a POST-style `body.token`;
    /// `/fail2/search` serves page one and then fails, to exercise the
    /// partial-result path.
    ///
    /// `/edge/search` serves one asset that sits inside the eastern tile
    /// of a grid cell only.
    async fn mock_api() -> (String, Requests) {
        use axum::{Json, Router, http::StatusCode, response::IntoResponse, routing::post};
        let requests: Requests = Arc::default();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let log = |r: Requests| {
            move |Json(body): Json<serde_json::Value>| {
                r.lock().unwrap().push(body);
                async {}
            }
        };
        let two = requests.clone();
        let one = requests.clone();
        let edge = requests.clone();
        let dense = requests.clone();
        let flaky = requests.clone();
        let status = requests.clone();
        let pages = requests.clone();
        let fail2 = requests.clone();
        // The mock advertises its OWN /search as the next link's href: the
        // spec says a `body` link is POSTed to its href, so an external URL
        // here would send the test's traffic off-host.
        // One per `move` closure (a move closure captures the whole String).
        // Each points at the route that mock actually serves: with the spec's
        // `body`-link rule honoured, the link's href is POSTed verbatim.
        let self_search_pages = format!("{base}/pages/search");
        let self_search_fail2 = format!("{base}/fail2/search");
        let mixed = requests.clone();
        let slow = requests.clone();
        let self_search_mixed = format!("{base}/mixed/search");
        let self_search_slow = format!("{base}/slow/search");
        let next_link = |href: &str| {
            serde_json::json!([{
                "rel": "next", "method": "POST", "merge": false, "href": href,
                "body": { "collections": ["sentinel"], "bbox": [0.0, 0.0, 0.0, 0.0], "limit": 2, "next": "page2" }
            }])
        };
        let mixed_links = next_link(&self_search_mixed);
        let slow_links = next_link(&self_search_slow);
        let app = Router::new()
            // A full page (2 of 2) where one item has no usable asset, plus a
            // `next` link that a correct default search must not follow.
            .route(
                "/mixed/search",
                post(move |body: Json<serde_json::Value>| {
                    let r = mixed.clone();
                    let links = mixed_links.clone();
                    async move {
                        r.lock().unwrap().push(body.0);
                        let mut no_asset = item("b", 2.0);
                        no_asset["assets"] = serde_json::json!({
                            "thumbnail": { "href": "https://example.com/t.png", "type": "image/png", "roles": ["thumbnail"] }
                        });
                        Json(serde_json::json!({
                            "type": "FeatureCollection",
                            "features": [item("a", 1.0), no_asset],
                            "links": links
                        }))
                    }
                }),
            )
            // Page one answers at once. Page two answers after 400 ms.
            .route(
                "/slow/search",
                post(move |body: Json<serde_json::Value>| {
                    let r = slow.clone();
                    let links = slow_links.clone();
                    async move {
                        let second = body.0.get("next").is_some();
                        r.lock().unwrap().push(body.0);
                        if second {
                            tokio::time::sleep(std::time::Duration::from_millis(400)).await;
                            Json(serde_json::json!({
                                "type": "FeatureCollection",
                                "features": [item("c", 3.0), item("d", 4.0)]
                            }))
                        } else {
                            Json(serde_json::json!({
                                "type": "FeatureCollection",
                                "features": [item("a", 1.0), item("b", 2.0)],
                                "links": links
                            }))
                        }
                    }
                }),
            )
            .route(
                "/two/search",
                post(move |body: Json<serde_json::Value>| {
                    let r = two.clone();
                    async move {
                        log(r)(body).await;
                        // Two items over TWO footprints: a legitimate mosaic.
                        // Identical bboxes would (correctly) fail the
                        // one-item-per-footprint contract.
                        Json(serde_json::json!({
                            "type": "FeatureCollection",
                            "features": [
                                item_in("a", 40.0, [-122.5, 37.7, -122.3, 37.9]),
                                item_in("b", 5.0, [-122.3, 37.7, -122.1, 37.9])
                            ]
                        }))
                    }
                }),
            )
            .route(
                "/one/search",
                post(move |body: Json<serde_json::Value>| {
                    let r = one.clone();
                    async move {
                        log(r)(body).await;
                        Json(serde_json::json!({ "type": "FeatureCollection", "features": [item("a", 1.0)] }))
                    }
                }),
            )
            .route(
                "/dupe/search",
                post(|| async {
                    // Two items over ONE footprint: the time-series shape,
                    // which must be refused at construction.
                    Json(serde_json::json!({
                        "type": "FeatureCollection",
                        "features": [
                            item_in("a", 40.0, [-122.5, 37.7, -122.3, 37.9]),
                            item_in("dup", 5.0, [-122.5, 37.7, -122.3, 37.9])
                        ]
                    }))
                }),
            )
            // Always a full page: as many items as the request's `limit`,
            // each covering both z14 test tiles, and no `next` link.
            .route(
                "/dense/search",
                post(move |body: Json<serde_json::Value>| {
                    let r = dense.clone();
                    async move {
                        let limit = body.0["limit"].as_u64().unwrap_or(1);
                        r.lock().unwrap().push(body.0);
                        let features: Vec<serde_json::Value> = (0..limit)
                            .map(|i| {
                                let mut f = item(&format!("d{i}"), 0.0);
                                f["bbox"] = serde_json::json!([13.9, 44.0, 14.1, 44.2]);
                                f
                            })
                            .collect();
                        Json(serde_json::json!({ "type": "FeatureCollection", "features": features }))
                    }
                }),
            )
            .route(
                "/edge/search",
                post(move |body: Json<serde_json::Value>| {
                    let r = edge.clone();
                    async move {
                        log(r)(body).await;
                        // Sits inside z14 tile x=8828 ([13.97461 .. 13.99658])
                        // and OUTSIDE its neighbour x=8827 ([13.95264 .. 13.9765]).
                        // Both tiles align to the same 0.05 deg cell, so a
                        // cache that searched only one tile's real bbox would
                        // answer the other tile with this tile's smaller result.
                        Json(serde_json::json!({
                            "type": "FeatureCollection",
                            "features": [{
                                "type": "Feature", "stac_version": "1.0.0", "id": "edge",
                                "geometry": null,
                                "bbox": [13.980, 44.080, 13.990, 44.085],
                                "properties": { "datetime": "2024-01-01T00:00:00Z" },
                                "links": [],
                                "assets": { "visual": {
                                    "href": "https://example.invalid/edge.tif",
                                    "type": "image/tiff; application=geotiff; profile=cloud-optimized",
                                    "roles": ["visual"]
                                } }
                            }]
                        }))
                    }
                }),
            )
            .route("/down/search", post(|| async { StatusCode::INTERNAL_SERVER_ERROR }))
            // A 503 for the first request, then one item.
            .route(
                "/flaky/search",
                post(move |body: Json<serde_json::Value>| {
                    let r = flaky.clone();
                    async move {
                        let first = {
                            let mut sent = r.lock().unwrap();
                            sent.push(body.0);
                            sent.len() == 1
                        };
                        if first {
                            StatusCode::SERVICE_UNAVAILABLE.into_response()
                        } else {
                            Json(serde_json::json!({ "type": "FeatureCollection", "features": [item("a", 1.0)] }))
                                .into_response()
                        }
                    }
                }),
            )
            // Always the status in the path, for example `/status/503/search`.
            .route(
                "/status/{code}/search",
                post(
                    move |axum::extract::Path(code): axum::extract::Path<u16>,
                          body: Json<serde_json::Value>| {
                        let r = status.clone();
                        async move {
                            r.lock().unwrap().push(body.0);
                            StatusCode::from_u16(code).unwrap()
                        }
                    },
                ),
            )
            .route("/odd/search", post(|| async { Json(serde_json::json!({ "hello": 1 })) }))
            .route(
                "/pages/search",
                post(move |body: Json<serde_json::Value>| {
                    let r = pages.clone();
                    async move {
                        r.lock().unwrap().push(body.0.clone());
                        // Earth Search sends the whole next search in the link
                        // body, with its cursor under `next` (not `token`).
                        let cursor = body.0.get("next").and_then(|t| t.as_str());
                        match cursor {
                            // Page one advertises a `body.next` continuation.
                            None => Json(serde_json::json!({
                                "type": "FeatureCollection",
                                "features": [item("a", 1.0), item("b", 2.0)],
                                "links": [{
                                    "rel": "next",
                                    "method": "POST",
                                    "merge": false,
                                    "href": self_search_pages.clone(),
                                    "body": {
                                        "collections": ["sentinel"],
                                        "bbox": [0.0, 0.0, 0.0, 0.0],
                                        "limit": 2,
                                        "next": "page2"
                                    }
                                }]
                            })),
                            // Page two is the last page: no `next` link.
                            Some("page2") => Json(serde_json::json!({
                                "type": "FeatureCollection",
                                "features": [item("c", 3.0), item("d", 4.0)]
                            })),
                            Some(_) => Json(serde_json::json!({
                                "type": "FeatureCollection",
                                "features": []
                            })),
                        }
                    }
                }),
            )
            .route(
                "/fail2/search",
                post(move |body: Json<serde_json::Value>| {
                    let r = fail2.clone();
                    async move {
                        r.lock().unwrap().push(body.0.clone());
                        if body.0.get("next").is_some() {
                            StatusCode::INTERNAL_SERVER_ERROR.into_response()
                        } else {
                            Json(serde_json::json!({
                                "type": "FeatureCollection",
                                "features": [item("a", 1.0), item("b", 2.0)],
                                "links": [{
                                    "rel": "next",
                                    "method": "POST",
                                    "merge": false,
                                    "href": self_search_fail2.clone(),
                                    "body": {
                                        "collections": ["sentinel"],
                                        "bbox": [0.0, 0.0, 0.0, 0.0],
                                        "limit": 2,
                                        "next": "page2"
                                    }
                                }]
                            }))
                            .into_response()
                        }
                    }
                }),
            );
        // Page one is valid and names a next page. Page two answers 200 with
        // JSON that is not an item collection.
        let odd2 = requests.clone();
        let odd2_links = next_link(&format!("{base}/odd2/search"));
        let app = app.route(
            "/odd2/search",
            post(move |body: Json<serde_json::Value>| {
                let (r, links) = (odd2.clone(), odd2_links.clone());
                async move {
                    r.lock().unwrap().push(body.0.clone());
                    if body.0.get("next").is_some() {
                        Json(serde_json::json!({ "hello": 1 }))
                    } else {
                        Json(serde_json::json!({
                            "type": "FeatureCollection",
                            "features": [item("a", 1.0), item("b", 2.0)],
                            "links": links
                        }))
                    }
                }
            }),
        );
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        (base, requests)
    }

    /// The mock items point at a local test COG, so these sources opt in to
    /// local hrefs; [`config_strict`] leaves the default (http only).
    fn config(api: &str, dynamic: bool) -> SourceConfig {
        let mut cfg = config_strict(api, dynamic);
        cfg.options = Some(
            [(ALLOW_LOCAL_HREFS_OPTION.to_string(), "true".to_string())]
                .into_iter()
                .collect(),
        );
        cfg
    }

    fn config_strict(api: &str, dynamic: bool) -> SourceConfig {
        toml::from_str(&format!(
            "id = \"s2\"\ntype = \"stac\"\npath = \"{api}\"\ncollection = \"sentinel\"\nasset_role = \"visual\"\nmax_items = 7\ndynamic = {dynamic}\n"
        ))
        .unwrap()
    }

    #[tokio::test]
    async fn remote_catalog_cannot_point_gdal_at_local_files() {
        let (base, _) = mock_api().await;
        let strict = StacSource::new(&config_strict(&format!("{base}/one"), true))
            .await
            .unwrap();
        assert!(
            strict.get_tile(10, 163, 395).await.unwrap().is_none(),
            "a local href from a remote catalog is skipped"
        );
        let static_src = StacSource::new(&config_strict(&format!("{base}/two"), false))
            .await
            .unwrap();
        assert!(static_src.get_tile(10, 163, 395).await.unwrap().is_none());
    }

    #[test]
    fn asset_href_allowed_by_catalog_origin() {
        let remote = config_strict("https://stac.example/api", true);
        assert!(asset_href_allowed(&remote, "https://cdn.example/a.tif"));
        assert!(asset_href_allowed(&remote, " HTTP://cdn.example/a.tif"));
        for bad in [
            "/etc/passwd",
            "/vsicurl/http://x/a.tif",
            "file:///a.tif",
            "s3://b/a.tif",
        ] {
            assert!(!asset_href_allowed(&remote, bad), "{bad}");
        }
        let local = config_strict("/data/catalog.json", false);
        assert!(
            asset_href_allowed(&local, "/data/a.tif"),
            "local catalog is trusted"
        );
        assert!(asset_href_allowed(
            &config("https://stac.example/api", true),
            "/data/a.tif"
        ));
    }

    #[tokio::test]
    async fn discover_assets_posts_the_search_and_reads_items() {
        let (base, requests) = mock_api().await;
        let api = format!("{base}/two");
        let assets = discover_assets(
            &api,
            "sentinel",
            "visual",
            7,
            Some([1.0, 2.0, 3.0, 4.0]),
            None,
        )
        .await
        .unwrap();
        assert_eq!(assets.len(), 2);
        assert_eq!(assets[0].bbox, [-122.5, 37.7, -122.3, 37.9]);
        assert_eq!(assets[1].cloud_cover, Some(5.0));
        let sent = requests.lock().unwrap()[0].clone();
        assert_eq!(sent["collections"], serde_json::json!(["sentinel"]));
        assert_eq!(sent["limit"], 7);
        assert_eq!(sent["bbox"], serde_json::json!([1.0, 2.0, 3.0, 4.0]));
    }

    fn ids(assets: &[&StacAsset]) -> Vec<String> {
        assets.iter().map(|a| a.id.clone()).collect()
    }

    fn own_cache() -> SearchCache {
        SearchCache::new(std::time::Duration::from_secs(10), 64)
    }

    /// z14 x=8827 and x=8828 share the 0.05 deg cell [13.95, 44.05, 14.0, 44.1].
    /// West is [13.95264, 44.0718, 13.97461, 44.08759], east is
    /// [13.97461, 44.0718, 13.99658, 44.08759]. The `/edge` asset is
    /// [13.980, 44.080, 13.990, 44.085]: inside east, outside west.
    const WEST: (u8, u32, u32) = (14, 8827, 5952);
    const EAST: (u8, u32, u32) = (14, 8828, 5952);

    fn tile(t: (u8, u32, u32)) -> [f64; 4] {
        tile_to_wgs84_bbox(t.0, t.1, t.2)
    }

    /// Wait for the background cell search of `scope` to record its result.
    async fn cell_state(cache: &SearchCache, scope: &SearchScope) -> bool {
        for _ in 0..500 {
            if let Some(complete) = cache.cells_are_complete(scope).await {
                return complete;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        panic!("the cell search did not record a result within 5 s");
    }

    fn bboxes(requests: &Requests) -> Vec<serde_json::Value> {
        let sent = requests.lock().unwrap();
        sent.iter().map(|s| s["bbox"].clone()).collect()
    }

    /// Once the cache knows that a source's cells are complete, two tiles in
    /// one grid cell use one search of the cell, and each tile keeps only the
    /// assets that touch it.
    ///
    /// Regression: the first version keyed the cache on the cell but searched
    /// one tile's bbox, so a neighbour got that tile's assets. The second
    /// version searched the cell and gave every tile all of its assets.
    #[tokio::test]
    async fn tiles_in_one_grid_cell_share_one_search_and_keep_their_own_assets() {
        let (base, requests) = mock_api().await;
        let cache = own_cache();
        let scope = SearchScope::new(&format!("{base}/edge"), "c", "visual", 7, 7);
        let cell = serde_json::json!([13.95, 44.05, 14.0, 44.1]);

        // Not known yet: the first tile gets its own search at once, and the
        // cell search runs in the background.
        let first = search_for_tile(&cache, &scope, tile(WEST)).await.unwrap();
        assert!(!first.covers_cell);
        assert!(cell_state(&cache, &scope).await, "1 of 7 items: complete");
        let mut sent = bboxes(&requests);
        sent.sort_by_key(ToString::to_string);
        let mut want = vec![cell, serde_json::json!(tile(WEST))];
        want.sort_by_key(ToString::to_string);
        assert_eq!(sent, want);

        let west = search_for_tile(&cache, &scope, tile(WEST)).await.unwrap();
        let east = search_for_tile(&cache, &scope, tile(EAST)).await.unwrap();

        assert_eq!(ids(&west.assets_for(tile(WEST))), Vec::<String>::new());
        assert_eq!(ids(&east.assets_for(tile(EAST))), ["edge"]);
        assert_eq!(requests.lock().unwrap().len(), 2, "no further request");
    }

    /// A cell search that the item limit cut off can miss a tile's items, so
    /// the tiles of that source search their own bbox and make no more cell
    /// searches.
    #[tokio::test]
    async fn a_source_with_cut_off_cells_searches_each_tile_exactly() {
        let (base, requests) = mock_api().await;
        let cache = own_cache();
        // `/dense` always answers with a full page: 3 items for limit 3.
        let scope = SearchScope::new(&format!("{base}/dense"), "c", "visual", 3, 3);

        let west = search_for_tile(&cache, &scope, tile(WEST)).await.unwrap();
        assert_eq!(ids(&west.assets_for(tile(WEST))), ["d0", "d1", "d2"]);
        assert!(!cell_state(&cache, &scope).await, "3 of 3 items: cut off");
        let east = search_for_tile(&cache, &scope, tile(EAST)).await.unwrap();
        assert_eq!(ids(&east.assets_for(tile(EAST))), ["d0", "d1", "d2"]);

        let mut sent = bboxes(&requests);
        sent.sort_by_key(ToString::to_string);
        let mut want = vec![
            serde_json::json!([13.95, 44.05, 14.0, 44.1]),
            serde_json::json!(tile(WEST)),
            serde_json::json!(tile(EAST)),
        ];
        want.sort_by_key(ToString::to_string);
        assert_eq!(
            sent, want,
            "one cell search, then one exact search per tile"
        );
    }

    /// A source with complete cells meets a cell that is cut off: that tile
    /// falls back to its exact search, and the source changes to cut off.
    #[tokio::test]
    async fn a_cut_off_cell_in_a_complete_source_falls_back_to_the_exact_search() {
        let (base, requests) = mock_api().await;
        let cache = own_cache();
        let scope = SearchScope::new(&format!("{base}/dense"), "c", "visual", 3, 3);
        cache.record_cell_search(&scope, true).await;

        let west = search_for_tile(&cache, &scope, tile(WEST)).await.unwrap();

        assert!(!west.covers_cell);
        assert_eq!(ids(&west.assets_for(tile(WEST))), ["d0", "d1", "d2"]);
        assert_eq!(
            bboxes(&requests),
            [
                serde_json::json!([13.95, 44.05, 14.0, 44.1]),
                serde_json::json!(tile(WEST)),
            ]
        );
        assert_eq!(cache.cells_are_complete(&scope).await, Some(false));
    }

    /// A tile at least one cell wide has no neighbour to share with. It
    /// searches its own bbox, and a repeat request reuses the result.
    #[tokio::test]
    async fn a_tile_wider_than_one_cell_searches_its_own_bbox_once() {
        let (base, requests) = mock_api().await;
        let cache = own_cache();
        let scope = SearchScope::new(&format!("{base}/edge"), "c", "visual", 7, 7);
        // z10 x=551 y=372 is [13.71094, 43.83453, 14.0625, 44.08759]: 0.35 deg wide.
        let wide = tile_to_wgs84_bbox(10, 551, 372);

        for _ in 0..2 {
            let found = search_for_tile(&cache, &scope, wide).await.unwrap();
            assert_eq!(ids(&found.assets_for(wide)), ["edge"]);
        }

        let sent = requests.lock().unwrap().clone();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0]["bbox"], serde_json::json!(wide));
    }

    /// Two sources that differ only in `max_total_items` never share a result.
    #[tokio::test]
    async fn sources_with_different_search_parameters_do_not_share_results() {
        let (base, requests) = mock_api().await;
        let cache = own_cache();
        let api = format!("{base}/edge");

        // A wide tile: one exact search, and no background cell search.
        let wide = tile_to_wgs84_bbox(10, 551, 372);
        for max_total_items in [7, 64, 7, 64] {
            let scope = SearchScope::new(&api, "c", "visual", 7, max_total_items);
            search_for_tile(&cache, &scope, wide).await.unwrap();
        }

        assert_eq!(requests.lock().unwrap().len(), 2);
    }

    /// `complete` is true only when the catalogue shows it has no more items:
    /// a last page shorter than the page size, with no `next` link.
    #[tokio::test]
    async fn search_reports_whether_the_catalogue_has_more_items() {
        let (base, _) = mock_api().await;
        let budget = std::time::Duration::from_secs(10);
        // (route, page size, item cap, assets, complete)
        let cases = [
            ("two", 7, 7, 2, true),     // 2 of 7: short page, no next link
            ("two", 2, 2, 2, false),    // 2 of 2: full page, more may exist
            ("pages", 2, 64, 4, false), // last page is full
            ("pages", 2, 3, 3, false),  // the cap dropped an item
            ("fail2", 2, 64, 2, false), // page two failed
        ];
        for (route, max_items, max_total_items, assets, complete) in cases {
            let scope = SearchScope::new(
                &format!("{base}/{route}"),
                "sentinel",
                "visual",
                max_items,
                max_total_items,
            );
            let outcome = search_pages(&scope, [0.0; 4], budget).await.unwrap();
            assert_eq!(
                (outcome.assets.len(), outcome.complete),
                (assets, complete),
                "{route} limit={max_items} cap={max_total_items}"
            );
        }
    }

    #[test]
    fn bboxes_touch_matches_a_catalogue_bbox_search() {
        let tile = [10.0, 20.0, 11.0, 21.0];
        assert!(bboxes_touch([10.5, 20.5, 12.0, 22.0], tile), "overlap");
        assert!(bboxes_touch([11.0, 20.0, 12.0, 21.0], tile), "shared edge");
        assert!(
            bboxes_touch([0.0, 0.0, 30.0, 30.0], tile),
            "contains the tile"
        );
        assert!(
            !bboxes_touch([11.5, 20.0, 12.0, 21.0], tile),
            "east of the tile"
        );
        assert!(
            !bboxes_touch([10.0, 21.5, 11.0, 22.0], tile),
            "north of the tile"
        );

        // An asset from 170 E across the antimeridian to 170 W.
        let crossing = [170.0, -10.0, -170.0, 10.0];
        assert!(bboxes_touch(crossing, [175.0, 0.0, 176.0, 1.0]));
        assert!(bboxes_touch(crossing, [-175.0, 0.0, -174.0, 1.0]));
        assert!(!bboxes_touch(crossing, [0.0, 0.0, 1.0, 1.0]));
        assert!(!bboxes_touch(crossing, [175.0, 20.0, 176.0, 21.0]));

        assert!(
            bboxes_touch([f64::NAN, 0.0, 1.0, 1.0], tile),
            "cannot test: keep"
        );
    }

    #[tokio::test]
    async fn discover_assets_reports_http_and_shape_errors() {
        let (base, _) = mock_api().await;
        let down = discover_assets(&format!("{base}/down"), "c", "visual", 1, None, None)
            .await
            .unwrap_err();
        assert!(down.to_string().contains("status 500"), "{down}");
        let odd = discover_assets(&format!("{base}/odd"), "c", "visual", 1, None, None)
            .await
            .unwrap_err();
        assert!(odd.to_string().contains("FeatureCollection"), "{odd}");
    }

    #[tokio::test]
    async fn static_source_serves_the_first_asset() {
        let (base, _) = mock_api().await;
        let source = StacSource::new(&config(&format!("{base}/two"), false))
            .await
            .unwrap();
        assert_eq!(source.metadata().name, "STAC: sentinel");
        // Two items over two distinct footprints (see `mock_api`): bounds are
        // the merged union. Identical bboxes would now (correctly) fail the
        // one-item-per-footprint startup contract.
        assert_eq!(source.metadata().bounds, Some([-122.5, 37.7, -122.1, 37.9]));
        assert_eq!(source.discovered_assets().len(), 2);
        let tile = source.get_tile(10, 163, 395).await.unwrap().unwrap();
        assert!(tile.data.starts_with(&[0x89, b'P', b'N', b'G']));
    }

    #[tokio::test]
    async fn dynamic_source_mosaics_several_assets_and_renders_one_directly() {
        let (base, requests) = mock_api().await;
        for api in ["two", "one"] {
            let source = StacSource::new(&config(&format!("{base}/{api}"), true))
                .await
                .unwrap();
            let tile = source.get_tile(10, 163, 395).await.unwrap().unwrap();
            assert_eq!(tile.format, TileFormat::Png, "{api}");
        }
        // The tile search sends the tile's own bbox.
        let last = requests.lock().unwrap().last().cloned().unwrap();
        assert_eq!(last["bbox"].as_array().unwrap().len(), 4);
    }

    #[tokio::test]
    async fn dynamic_source_with_a_failing_api_has_no_tile() {
        let (base, _) = mock_api().await;
        let mut source = StacSource::new(&config(&format!("{base}/one"), true))
            .await
            .unwrap();
        if let Some(dynamic) = source.dynamic.as_mut() {
            dynamic.scope = SearchScope::new(&format!("{base}/down"), "sentinel", "visual", 1, 1);
        }
        assert!(source.get_tile(10, 163, 395).await.unwrap().is_none());
    }

    // ---- `datetime` pinning ----

    fn asset_at(id: &str, bbox: [f64; 4]) -> StacAsset {
        StacAsset {
            id: id.to_string(),
            href: "https://cdn.example/a.tif".to_string(),
            bbox,
            title: id.to_string(),
            datetime: Some("2024-01-01T00:00:00Z".to_string()),
            cloud_cover: None,
            grid_code: None,
        }
    }

    #[test]
    fn datetime_accepts_z_instant_verbatim() {
        assert_eq!(
            validate_datetime_instant("2024-01-01T00:00:00Z").unwrap(),
            "2024-01-01T00:00:00Z"
        );
        // Surrounding whitespace from a config edit is not meaningful.
        assert_eq!(
            validate_datetime_instant(" 2024-06-15T12:00:00Z ").unwrap(),
            "2024-06-15T12:00:00Z"
        );
    }

    #[test]
    fn datetime_accepts_offset_and_fractional_instant() {
        // No date arithmetic: the value is passed through and the STAC API is
        // the authority on whether it matches anything.
        assert_eq!(
            validate_datetime_instant("2024-06-15T14:00:00+02:00").unwrap(),
            "2024-06-15T14:00:00+02:00"
        );
        assert_eq!(
            validate_datetime_instant("2024-12-31T23:59:59.995Z").unwrap(),
            "2024-12-31T23:59:59.995Z"
        );
        // Lowercase `t`/`z` are legal RFC 3339 and pass through untouched.
        assert_eq!(
            validate_datetime_instant("2024-12-31t23:59:59z").unwrap(),
            "2024-12-31t23:59:59z"
        );
    }

    #[test]
    fn datetime_rejects_intervals() {
        for bad in [
            "2024-01-01T00:00:00Z/2024-12-31T23:59:59Z",
            "2023-01-01T00:00:00Z/2024-12-31T23:59:59Z",
            "2024-01-01T00:00:00Z/2024-01-01T00:00:00Z",
            "../..",
            "2024-01-01T00:00:00Z/..",
            "../2024-01-01T00:00:00Z",
        ] {
            let err = validate_datetime_instant(bad).unwrap_err();
            assert!(err.contains("interval"), "{bad}: {err}");
        }
    }

    #[test]
    fn datetime_rejects_non_instants() {
        for bad in [
            "",
            "   ",
            "2024",
            "latest",
            "yesterday",
            "2024-01-01",
            "2024-01-01T00:00:00",
            // A lone fractional dot with no digits is not a valid instant.
            "2024-01-01T00:00:00.Z",
            // A truncated offset is not a valid instant either.
            "2024-01-01T00:00:00+02",
        ] {
            assert!(
                validate_datetime_instant(bad).is_err(),
                "{bad:?} must not parse as an instant"
            );
        }
    }

    #[test]
    fn datetime_interval_is_rejected_at_config_load_not_source_startup() {
        // The whole point of the newtype: an interval is unrepresentable, so it
        // fails while parsing the config rather than at source construction.
        let json = r#"{
            "id": "s2",
            "kind": "stac",
            "path": "https://example.com/stac",
            "collection": "sentinel-2-l2a",
            "datetime": "2024-01-01T00:00:00Z/2024-12-31T23:59:59Z"
        }"#;
        let err = serde_json::from_str::<SourceConfig>(json)
            .unwrap_err()
            .to_string();
        assert!(err.contains("interval"), "{err}");
    }

    #[test]
    fn datetime_instant_roundtrips_through_serde_as_a_plain_string() {
        let instant = DatetimeInstant::try_from("2024-06-15T12:00:00Z".to_string()).unwrap();
        assert_eq!(
            serde_json::to_string(&instant).unwrap(),
            r#""2024-06-15T12:00:00Z""#
        );
        // Deserializing re-validates: the newtype cannot be built invalid.
        let back: DatetimeInstant = serde_json::from_str(r#""2024-06-15T12:00:00Z""#).unwrap();
        assert_eq!(back, instant);
        assert!(serde_json::from_str::<DatetimeInstant>(r#""2024-01-01""#).is_err());
    }

    // ---- one item per footprint (the global STAC contract) ----

    /// The warning a duplicate footprint produces.
    fn duplicate_message(assets: &[StacAsset], collection: &str, dt: Option<&str>) -> String {
        match validate_single_item_per_footprint(assets, collection, dt) {
            FootprintReport::Clean => panic!("expected duplicates, got a clean report"),
            FootprintReport::Duplicates { message } => message,
        }
    }

    #[test]
    fn multiplicity_unpinned_warns_instead_of_failing() {
        // An unpinned source must NOT stop the server: existing configs rely on
        // this. It still surfaces the problem, loudly.
        let bbox = [-122.5, 37.7, -122.3, 37.9];
        let assets = vec![asset_at("a", bbox), asset_at("b", bbox)];
        let message = duplicate_message(&assets, "sentinel", None);
        assert!(message.contains("2 items for one footprint"), "{message}");
        assert!(message.contains("time-series"), "{message}");
        assert!(message.contains("`datetime`"), "{message}");
    }

    #[test]
    fn multiplicity_allows_distinct_footprints() {
        let assets = vec![
            asset_at("a", [-122.5, 37.7, -122.3, 37.9]),
            asset_at("b", [-122.3, 37.7, -122.1, 37.9]),
        ];
        assert!(matches!(
            validate_single_item_per_footprint(&assets, "sentinel", None),
            FootprintReport::Clean
        ));
    }

    #[test]
    fn multiplicity_allows_empty_result() {
        // Ocean bboxes are legitimately empty; nothing to report.
        assert!(matches!(
            validate_single_item_per_footprint(&[], "sentinel", None),
            FootprintReport::Clean
        ));
    }

    /// An asset on a known grid cell, with a bbox that is deliberately NOT
    /// byte-identical between items — the real-world Earth Search shape.
    fn asset_on_grid(id: &str, grid: &str, bbox: [f64; 4]) -> StacAsset {
        let mut a = asset_at(id, bbox);
        a.grid_code = Some(grid.to_string());
        a
    }

    #[test]
    fn multiplicity_rejects_a_real_earth_search_time_series() {
        // Measured against Earth Search Sentinel-2 L2A, 2024-06 over Prague:
        // 12 items, 7 distinct exact bboxes, ONE MGRS tile. Exact bbox equality
        // saw 7 footprints here and let the time-series through.
        let boxes = [
            [14.0309, 49.8997, 14.6427, 50.2004],
            [14.0313, 49.8997, 14.6427, 50.2004],
            [14.0338, 49.8997, 14.6427, 50.2004],
            [14.0342, 49.8997, 14.6427, 50.2004],
            [14.0352, 49.8997, 14.6427, 50.2004],
            [14.0357, 49.8997, 14.6427, 50.2004],
            [14.0309, 49.8997, 14.6427, 50.2004],
        ];
        let assets: Vec<_> = boxes
            .iter()
            .enumerate()
            .map(|(i, b)| asset_on_grid(&format!("S2B_33UVR_{i}"), "MGRS-33UVR", *b))
            .collect();

        let msg = duplicate_message(&assets, "sentinel-2-l2a", None);
        assert!(msg.contains("grid MGRS-33UVR"), "{msg}");
        assert!(msg.contains("time-series"), "{msg}");
        // All 7 items are reported, not just the first pair found.
        assert!(msg.contains("7 items for one footprint"), "{msg}");
    }

    #[test]
    fn multiplicity_allows_two_distinct_mgrs_tiles() {
        // Adjacent MGRS cells legitimately overlap; only the grid code tells
        // them apart, which is exactly why it is the primary key.
        let assets = vec![
            asset_on_grid("a", "MGRS-33UVR", [14.0, 49.9, 14.7, 50.3]),
            asset_on_grid("b", "MGRS-33UWR", [14.0, 49.9, 14.7, 50.3]),
        ];
        assert!(matches!(
            validate_single_item_per_footprint(&assets, "c", None),
            FootprintReport::Clean
        ));
    }

    #[test]
    fn multiplicity_grid_code_outranks_a_differing_bbox() {
        // Same grid cell, bboxes differing by ~0.2 deg (the measured spread).
        // A bbox-only rule calls these distinct; the grid code must not.
        let assets = vec![
            asset_on_grid("a", "MGRS-33UVR", [14.03, 49.90, 14.64, 50.20]),
            asset_on_grid("b", "MGRS-33UVR", [14.23, 49.90, 14.84, 50.20]),
        ];
        let msg = duplicate_message(&assets, "c", None);
        assert!(msg.contains("2 items for one footprint"), "{msg}");
    }

    #[test]
    fn multiplicity_grid_code_is_case_insensitive() {
        let assets = vec![
            asset_on_grid("a", "MGRS-33UVR", [14.0, 49.9, 14.7, 50.3]),
            asset_on_grid("b", "mgrs-33uvr", [14.0, 49.9, 14.7, 50.3]),
        ];
        assert!(matches!(
            validate_single_item_per_footprint(&assets, "c", None),
            FootprintReport::Duplicates { .. }
        ));
    }

    #[test]
    fn multiplicity_blank_grid_code_falls_back_to_the_bbox() {
        // An empty `grid:code` carries no identity; grouping all of them into
        // one cell would reject perfectly good multi-footprint results.
        let assets = vec![
            asset_on_grid("a", "  ", [-122.5, 37.7, -122.3, 37.9]),
            asset_on_grid("b", "", [-122.3, 37.7, -122.1, 37.9]),
        ];
        assert!(matches!(
            validate_single_item_per_footprint(&assets, "c", None),
            FootprintReport::Clean
        ));
    }

    #[test]
    fn multiplicity_quantized_bbox_absorbs_float_noise() {
        // No grid code, so the fallback quantizes. Sub-~100 m differences are
        // the same footprint; the previous bit-exact rule split them.
        let assets = vec![
            asset_on_grid("a", "", [-122.50000, 37.70000, -122.30000, 37.90000]),
            asset_on_grid("b", "", [-122.50001, 37.70001, -122.29999, 37.90001]),
        ];
        assert!(matches!(
            validate_single_item_per_footprint(&assets, "c", None),
            FootprintReport::Duplicates { .. }
        ));
    }

    #[test]
    fn multiplicity_quantized_bbox_keeps_real_neighbours_apart() {
        // ~0.2 deg apart: distinct footprints, must not collapse.
        let assets = vec![
            asset_on_grid("a", "", [-122.5, 37.7, -122.3, 37.9]),
            asset_on_grid("b", "", [-122.3, 37.7, -122.1, 37.9]),
        ];
        assert!(matches!(
            validate_single_item_per_footprint(&assets, "c", None),
            FootprintReport::Clean
        ));
    }

    #[test]
    fn multiplicity_does_not_panic_on_a_non_finite_bbox() {
        // A malformed provider bbox must not take the startup path down.
        let mut a = asset_at("a", [f64::NAN, 37.7, -122.3, 37.9]);
        a.grid_code = None;
        let mut b = asset_at("b", [f64::NAN, 37.7, -122.3, 37.9]);
        b.grid_code = None;
        assert!(matches!(
            validate_single_item_per_footprint(&[a, b], "c", None),
            FootprintReport::Duplicates { .. }
        ));
    }

    #[test]
    fn multiplicity_lets_the_dev_postgres_sentinel2_source_boot() {
        // The regression that motivated this split. `data/configs/dev-postgres.toml`
        // defines `sentinel2` with no `datetime`, `max_items = 25`, and a bbox
        // over Europe; it returns 25 Earth Search items across 17 MGRS tiles,
        // two per cell. A hard failure here stops a config that has always
        // started.
        let assets: Vec<_> = (0..25)
            .map(|i| {
                let tile = format!("MGRS-33U{:02}", i % 17);
                asset_on_grid(&format!("S2B_{i}"), &tile, [6.0, 43.0, 10.0, 46.0])
            })
            .collect();

        assert!(
            matches!(
                validate_single_item_per_footprint(&assets, "sentinel-2-l2a", None),
                FootprintReport::Duplicates { .. }
            ),
            "an unpinned source must warn, never fail, so existing configs keep booting"
        );

        // The same data pinned is a warning too. It names the instant.
        let pinned = duplicate_message(&assets, "sentinel-2-l2a", Some("2024-06-01T00:00:00Z"));
        assert!(pinned.contains("datetime=2024-06-01T00:00:00Z"), "{pinned}");
    }

    #[test]
    fn multiplicity_pinned_message_blames_the_provider() {
        let bbox = [-122.5, 37.7, -122.3, 37.9];
        let assets = vec![asset_at("a", bbox), asset_at("b", bbox)];
        let message = duplicate_message(&assets, "sentinel", Some("2024-01-01T00:00:00Z"));
        assert!(message.contains("2 items for one footprint"), "{message}");
        assert!(
            message.contains("more than one item for this instant"),
            "{message}"
        );
        assert!(
            message.contains("composited, in catalogue order"),
            "{message}"
        );
        // The pinned path must not tell the user to set what they already set.
        assert!(!message.contains("set `datetime`"), "{message}");
    }

    /// The message names the footprint with the most items, whatever order
    /// the items arrive in.
    #[test]
    fn multiplicity_reports_the_footprint_with_the_most_items() {
        let mut assets = vec![
            asset_on_grid("a1", "MGRS-A", [0.0; 4]),
            asset_on_grid("a2", "MGRS-A", [0.0; 4]),
            asset_on_grid("b1", "MGRS-B", [0.0; 4]),
            asset_on_grid("b2", "MGRS-B", [0.0; 4]),
            asset_on_grid("b3", "MGRS-B", [0.0; 4]),
            asset_on_grid("c1", "MGRS-C", [0.0; 4]),
        ];
        for _ in 0..2 {
            let message = duplicate_message(&assets, "c", None);
            assert!(
                message.contains("3 items for one footprint (grid MGRS-B)"),
                "{message}"
            );
            assert!(message.contains("collection 'c'"), "{message}");
            assert!(message.contains("set `datetime`"), "{message}");
            assert!(!message.contains("at datetime="), "{message}");
            assets.reverse();
        }
    }

    #[tokio::test]
    async fn search_body_carries_datetime_when_pinned() {
        let (base, requests) = mock_api().await;
        let _ = discover_assets(
            &format!("{base}/one"),
            "c",
            "role",
            10,
            Some([1.0, 2.0, 3.0, 4.0]),
            Some("2024-01-01T00:00:00Z"),
        )
        .await
        .expect("search ok");
        let sent = requests
            .lock()
            .unwrap()
            .last()
            .cloned()
            .expect("one request logged");
        assert_eq!(sent["datetime"], "2024-01-01T00:00:00Z");
        assert!(!sent["datetime"].as_str().unwrap().contains('/'));
    }

    #[tokio::test]
    async fn search_body_omits_datetime_when_unset() {
        let (base, requests) = mock_api().await;
        let _ = discover_assets(&format!("{base}/one"), "c", "role", 10, None, None)
            .await
            .expect("search ok");
        let sent = requests.lock().unwrap().last().cloned().expect("logged");
        assert!(sent.get("datetime").is_none(), "{sent}");
    }

    #[test]
    fn interval_datetime_is_rejected_before_new_is_reached() {
        // This used to assert that `StacSource::new` rejected an interval. It
        // cannot any more, by construction: `SourceConfig::datetime` is a
        // `DatetimeInstant`, so an interval fails to deserialize and `new`
        // is never entered. The rejection point moved earlier — which is the
        // entire point of the type — so the guarantee is pinned where it now
        // lives, at config load.
        let json = serde_json::json!({
            "id": "s2",
            "kind": "stac",
            "path": "https://example.com/stac",
            "collection": "sentinel-2-l2a",
            "datetime": "2023-01-01T00:00:00Z/2024-12-31T23:59:59Z",
        });
        let err = serde_json::from_value::<SourceConfig>(json)
            .unwrap_err()
            .to_string();
        assert!(err.contains("interval"), "{err}");
        // And the type itself cannot hold one, so no later path can either.
        assert!(
            DatetimeInstant::try_from("2023-01-01T00:00:00Z/2024-12-31T23:59:59Z".to_string())
                .is_err()
        );
    }

    /// Two items over one footprint, through the real construction path.
    /// The source starts and keeps both items, with and without `datetime`.
    #[tokio::test]
    async fn new_boots_a_source_with_duplicate_footprints_pinned_or_not() {
        let (base, _) = mock_api().await;
        let api = format!("{base}/dupe");

        let unpinned = StacSource::new(&config(&api, false)).await.unwrap();
        assert_eq!(unpinned.discovered_assets().len(), 2);

        let pinned: SourceConfig = toml::from_str(&format!(
            "id = \"s2\"\ntype = \"stac\"\npath = \"{api}\"\ncollection = \"sentinel\"\n\
             asset_role = \"visual\"\nmax_items = 7\ndynamic = false\n\
             datetime = \"2024-06-01T00:00:00Z\"\n"
        ))
        .unwrap();
        let pinned = StacSource::new(&pinned).await.unwrap();
        assert_eq!(pinned.discovered_assets().len(), 2);
    }

    /// A pinned dynamic source sends its instant with every tile search, and
    /// its searches never share a cache entry with an unpinned source.
    #[tokio::test]
    async fn a_pinned_source_sends_datetime_and_has_its_own_cache_entries() {
        let (base, requests) = mock_api().await;
        let cache = own_cache();
        let api = format!("{base}/one");
        let wide = tile_to_wgs84_bbox(10, 163, 395);
        let unpinned = SearchScope::new(&api, "c", "visual", 7, 7);
        let pinned = unpinned.clone().pinned_to(Some("2024-06-01T00:00:00Z"));
        assert_eq!(pinned.datetime(), Some("2024-06-01T00:00:00Z"));
        assert_eq!(unpinned.datetime(), None);

        for scope in [&unpinned, &pinned, &unpinned, &pinned] {
            search_for_tile(&cache, scope, wide).await.unwrap();
        }

        let sent = requests.lock().unwrap().clone();
        assert_eq!(sent.len(), 2, "one search per scope");
        assert!(sent[0].get("datetime").is_none(), "{}", sent[0]);
        assert_eq!(sent[1]["datetime"], "2024-06-01T00:00:00Z");
    }

    /// One 503 does not fail a search: the request goes out again.
    #[tokio::test]
    async fn a_search_is_sent_again_after_a_503() {
        let (base, requests) = mock_api().await;

        let assets = discover_assets(&format!("{base}/flaky"), "c", "visual", 1, None, None)
            .await
            .unwrap();

        assert_eq!(assets.len(), 1);
        assert_eq!(requests.lock().unwrap().len(), 2);
    }

    /// The per-tile search uses the same rule, inside its time budget.
    #[tokio::test]
    async fn a_tile_search_is_sent_again_after_a_503_only_inside_its_budget() {
        let (base, requests) = mock_api().await;
        let scope = SearchScope::new(&format!("{base}/flaky"), "c", "visual", 7, 7);

        // No time left: the first request still runs, and nothing follows it.
        let err = search_pages(&scope, [0.0; 4], std::time::Duration::ZERO)
            .await
            .unwrap_err();
        assert!(err.to_string().contains("status 503"), "{err}");
        assert_eq!(requests.lock().unwrap().len(), 1);

        // `/flaky` now answers. Start again with a server that fails first.
        let (base, requests) = mock_api().await;
        let scope = SearchScope::new(&format!("{base}/flaky"), "c", "visual", 7, 7);
        let outcome = search_pages(&scope, [0.0; 4], std::time::Duration::from_secs(10))
            .await
            .unwrap();
        assert_eq!(outcome.assets.len(), 1);
        assert_eq!(requests.lock().unwrap().len(), 2);
    }

    /// A status that can pass is tried 3 times. A status that cannot is final.
    #[tokio::test]
    async fn only_statuses_that_can_pass_are_sent_again() {
        // (status, requests sent)
        for (code, sent) in [(503, 3), (429, 3), (408, 3), (404, 1), (400, 1)] {
            let (base, requests) = mock_api().await;
            let err = discover_assets(
                &format!("{base}/status/{code}"),
                "c",
                "visual",
                1,
                None,
                None,
            )
            .await
            .unwrap_err();
            assert!(err.to_string().contains(&format!("status {code}")), "{err}");
            assert_eq!(requests.lock().unwrap().len(), sent, "status {code}");
        }
    }

    /// A refused connection is tried 3 times, then reported.
    #[tokio::test]
    async fn a_refused_connection_is_reported_after_the_retries() {
        // Bind a port and close it again, so nothing listens there.
        let port = {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            listener.local_addr().unwrap().port()
        };
        let started = std::time::Instant::now();

        let err = discover_assets(
            &format!("http://127.0.0.1:{port}"),
            "c",
            "visual",
            1,
            None,
            None,
        )
        .await
        .unwrap_err();

        assert!(err.to_string().contains("stac api search failed"), "{err}");
        // Two pauses: 100 ms, then 200 ms.
        assert!(
            started.elapsed() >= std::time::Duration::from_millis(300),
            "{:?}",
            started.elapsed()
        );
    }

    /// One asset covers the tile on paper, but its pixels are elsewhere. The
    /// render has no visible pixel, so the tile is "no tile", not a blank PNG.
    #[tokio::test]
    async fn dynamic_single_asset_tile_outside_the_data_is_no_tile() {
        let (base, _) = mock_api().await;
        let source = StacSource::new(&config(&format!("{base}/one"), true))
            .await
            .unwrap();

        // The same source has a tile where the fixture COG has data...
        assert!(source.get_tile(10, 163, 395).await.unwrap().is_some());
        // ...and none on the other side of the world.
        assert!(source.get_tile(10, 900, 300).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn new_requires_a_collection() {
        let config: SourceConfig =
            toml::from_str("id = \"s\"\ntype = \"stac\"\npath = \"http://127.0.0.1:9\"").unwrap();
        let err = StacSource::new(&config).await.err().unwrap();
        assert!(
            err.to_string().contains("'collection' is required"),
            "{err}"
        );
    }

    // ---- search-bbox padding: under-reported provider footprints ----

    #[test]
    fn pad_bbox_expands_by_the_pad_on_every_side() {
        let b = [11.9531, 47.9899, 12.3047, 48.2247];
        let p = pad_search_bbox(b, 0.02);
        for (got, want) in p.iter().zip([11.9331, 47.9699, 12.3247, 48.2447]) {
            assert!((got - want).abs() < 1e-9, "{p:?}");
        }
    }

    #[test]
    fn pad_bbox_clamps_to_valid_wgs84() {
        // A tile at the antimeridian or pole must not produce an out-of-range
        // bbox that the STAC API would reject.
        let p = pad_search_bbox([-180.0, -90.0, 180.0, 90.0], 0.02);
        assert_eq!(p, [-180.0, -90.0, 180.0, 90.0]);
    }

    #[test]
    fn pad_bbox_never_shrinks_and_stays_ordered() {
        // Padding may only widen the search: if it ever inverted west/east or
        // south/north the API would return nothing and the tile would go blank.
        let b = [0.0, 0.0, 0.001, 0.001];
        let p = pad_search_bbox(b, 0.02);
        assert!(p[0] <= b[0] && p[1] <= b[1]);
        assert!(p[2] >= b[2] && p[3] >= b[3]);
        assert!(p[0] < p[2] && p[1] < p[3]);
    }

    #[test]
    fn pad_bbox_of_zero_or_less_changes_nothing() {
        let b = [11.9531, 47.9899, 12.3047, 48.2247];
        for pad in [0.0, -0.02, f64::NAN, f64::INFINITY] {
            assert_eq!(pad_search_bbox(b, pad), b, "pad {pad}");
        }
    }

    /// Without `search_bbox_pad`, the search uses the tile's own bbox, as it
    /// did before the pad existed.
    #[tokio::test]
    async fn dynamic_tile_searches_its_own_bbox_by_default() {
        let (base, requests) = mock_api().await;
        let source = StacSource::new(&config(&format!("{base}/one"), true))
            .await
            .unwrap();
        requests.lock().unwrap().clear();

        let _ = source.get_tile(10, 544, 352).await;

        let sent = requests.lock().unwrap().last().cloned().unwrap();
        assert_eq!(
            sent["bbox"],
            serde_json::json!(tile_to_wgs84_bbox(10, 544, 352))
        );
    }

    #[tokio::test]
    async fn dynamic_tile_searches_with_a_padded_bbox() {
        // The regression: an exact-bbox search drops a contributor whose
        // DECLARED footprint stops just short of the tile edge, leaving a
        // full-width transparent band. Assert the request carries the padded
        // bbox, not the raw tile bbox.
        let (base, requests) = mock_api().await;
        let mut padded = config(&format!("{base}/one"), true);
        padded.search_bbox_pad = 0.02;
        let source = StacSource::new(&padded).await.unwrap();
        requests.lock().unwrap().clear();

        let _ = source.get_tile(10, 544, 352).await;

        let sent = requests
            .lock()
            .unwrap()
            .last()
            .cloned()
            .expect("the dynamic path issues a /search");
        let bbox: Vec<f64> = sent["bbox"]
            .as_array()
            .expect("bbox present")
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();

        let true_bbox = tile_to_wgs84_bbox(10, 544, 352);
        assert!(
            bbox[0] < true_bbox[0] && bbox[1] < true_bbox[1],
            "search bbox must extend west and south of the tile: {bbox:?} vs {true_bbox:?}"
        );
        assert!(
            bbox[2] > true_bbox[2] && bbox[3] > true_bbox[3],
            "search bbox must extend east and north of the tile: {bbox:?} vs {true_bbox:?}"
        );
    }

    // ---- `next` link parsing (dynamic STAC mosaic pagination) ----

    /// Snapshots the `next` shape served by Earth Search
    /// (`https://earth-search.aws.element84.com/v1`): the link body carries the
    /// whole next search, with its cursor under `next` — not `token`.
    fn earth_search_next_link(cursor: &str) -> serde_json::Value {
        serde_json::json!({
            "type": "FeatureCollection",
            "features": [],
            "links": [
                {
                    "rel": "next",
                    "method": "POST",
                    "merge": false,
                    "href": "https://earth-search.aws.element84.com/v1/search",
                    "body": {
                        "collections": ["sentinel-2-l2a"],
                        "bbox": [-122.5, 37.7, -122.3, 37.9],
                        "limit": 25,
                        "next": cursor
                    }
                },
                { "rel": "root", "href": "https://earth-search.aws.element84.com/v1/" }
            ]
        })
    }

    #[test]
    fn next_page_request_reads_earth_search_body_cursor() {
        // The regression this PR exists for: the cursor key is `next`, so a
        // reader that only looks for `body.token` stops after page one.
        let body = earth_search_next_link("abc123");
        match next_page_request(&body).expect("a body-carrying next link") {
            NextPage::Body { body, merge, .. } => {
                assert_eq!(body.get("next").and_then(|v| v.as_str()), Some("abc123"));
                assert!(body.get("collections").is_some(), "whole request is resent");
                assert!(!merge, "`merge: false` replaces the body");
            }
            other => panic!("expected a body next link, got {other:?}"),
        }
    }

    #[test]
    fn next_page_request_reads_merge_flag() {
        let body = serde_json::json!({
            "type": "FeatureCollection",
            "features": [],
            "links": [{
                "rel": "next",
                "method": "POST",
                "merge": true,
                "href": "https://stac.example.org/search",
                "body": { "next": "cursor-2" }
            }]
        });
        match next_page_request(&body).expect("a next link") {
            NextPage::Body { merge, .. } => assert!(merge, "`merge: true` joins onto the original"),
            other => panic!("expected a body next link, got {other:?}"),
        }
    }

    #[test]
    fn next_page_request_follows_bare_href_with_method() {
        let body = serde_json::json!({
            "type": "FeatureCollection",
            "features": [],
            "links": [{ "rel": "next", "method": "GET", "href": "https://stac.example.org/search?next=zzz" }]
        });
        match next_page_request(&body).expect("an href next link") {
            NextPage::Href { href, method } => {
                assert_eq!(href, "https://stac.example.org/search?next=zzz");
                assert_eq!(method, reqwest::Method::GET);
            }
            other => panic!("expected an href next link, got {other:?}"),
        }
    }

    #[test]
    fn next_page_request_defaults_method_to_get() {
        let body = serde_json::json!({
            "type": "FeatureCollection",
            "features": [],
            "links": [{ "rel": "next", "href": "https://stac.example.org/search?next=zzz" }]
        });
        match next_page_request(&body).expect("an href next link") {
            NextPage::Href { method, .. } => assert_eq!(method, reqwest::Method::GET),
            other => panic!("expected an href next link, got {other:?}"),
        }
    }

    /// Method, URL and JSON body of the request that `page_request` builds.
    fn built(next: Option<&NextPage>) -> (reqwest::Method, String, Option<serde_json::Value>) {
        let client = reqwest::Client::new();
        let initial = serde_json::json!({ "collections": ["c"], "limit": 2 });
        let request = page_request(&client, "https://stac.example.org/search", &initial, next)
            .build()
            .unwrap();
        let body = request
            .body()
            .and_then(reqwest::Body::as_bytes)
            .map(|bytes| serde_json::from_slice(bytes).unwrap());
        (request.method().clone(), request.url().to_string(), body)
    }

    #[test]
    fn page_request_posts_the_initial_search_first() {
        let (method, url, body) = built(None);
        assert_eq!(method, reqwest::Method::POST);
        assert_eq!(url, "https://stac.example.org/search");
        assert_eq!(
            body,
            Some(serde_json::json!({ "collections": ["c"], "limit": 2 }))
        );
    }

    #[test]
    fn page_request_posts_a_body_link_to_its_href_without_the_initial_search() {
        let next = NextPage::Body {
            href: Some("https://stac.example.org/other".to_string()),
            body: serde_json::json!({ "next": "p2" }),
            merge: false,
        };
        let (method, url, body) = built(Some(&next));
        assert_eq!(method, reqwest::Method::POST);
        assert_eq!(url, "https://stac.example.org/other");
        assert_eq!(body, Some(serde_json::json!({ "next": "p2" })));
    }

    #[test]
    fn page_request_merges_a_merge_link_onto_the_initial_search() {
        let next = NextPage::Body {
            href: None,
            body: serde_json::json!({ "next": "p2", "limit": 5 }),
            merge: true,
        };
        let (method, url, body) = built(Some(&next));
        assert_eq!(method, reqwest::Method::POST);
        assert_eq!(
            url, "https://stac.example.org/search",
            "a link with no href goes to the search URL"
        );
        assert_eq!(
            body,
            Some(serde_json::json!({ "collections": ["c"], "limit": 5, "next": "p2" }))
        );
    }

    #[test]
    fn page_request_resends_the_search_for_a_post_href_link() {
        let next = NextPage::Href {
            href: "https://stac.example.org/search?token=t2".to_string(),
            method: reqwest::Method::POST,
        };
        let (method, url, body) = built(Some(&next));
        assert_eq!(method, reqwest::Method::POST);
        assert_eq!(url, "https://stac.example.org/search?token=t2");
        assert_eq!(
            body,
            Some(serde_json::json!({ "collections": ["c"], "limit": 2 }))
        );
    }

    #[test]
    fn page_request_follows_a_get_href_link_with_no_body() {
        let next = NextPage::Href {
            href: "https://stac.example.org/search?token=t2".to_string(),
            method: reqwest::Method::GET,
        };
        let (method, url, body) = built(Some(&next));
        assert_eq!(method, reqwest::Method::GET);
        assert_eq!(url, "https://stac.example.org/search?token=t2");
        assert_eq!(body, None);
    }

    #[test]
    fn next_page_signature_is_the_same_only_for_the_same_request() {
        let body = |cursor: &str, merge: bool| NextPage::Body {
            href: None,
            body: serde_json::json!({ "next": cursor }),
            merge,
        };
        assert_eq!(body("p2", false).signature(), body("p2", false).signature());
        assert_ne!(body("p2", false).signature(), body("p3", false).signature());
        assert_ne!(body("p2", false).signature(), body("p2", true).signature());
        assert_eq!(
            body("p2", false).signature(),
            r#"body:false::{"next":"p2"}"#
        );
    }

    #[test]
    fn next_page_request_is_none_without_a_next_link() {
        let body = serde_json::json!({
            "type": "FeatureCollection",
            "features": [],
            "links": [{ "rel": "self", "href": "https://stac.example.org/search" }]
        });
        assert!(next_page_request(&body).is_none());
    }

    #[test]
    fn next_page_request_is_none_when_links_are_absent() {
        let body = serde_json::json!({ "type": "FeatureCollection", "features": [] });
        assert!(next_page_request(&body).is_none());
    }

    #[test]
    fn next_page_request_is_none_for_bodyless_hrefless_link() {
        // Neither a body nor an href: nothing to follow, and returning
        // something here would loop forever.
        let body = serde_json::json!({
            "type": "FeatureCollection",
            "features": [],
            "links": [{ "rel": "next" }]
        });
        assert!(next_page_request(&body).is_none());
    }

    #[test]
    fn merge_bodies_keeps_base_keys_and_overrides_named_ones() {
        let base = serde_json::json!({
            "collections": ["c"], "bbox": [0, 0, 1, 1], "limit": 25
        });
        let overrides = serde_json::json!({ "next": "cursor-2" });
        let merged = merge_bodies(&base, &overrides);
        assert_eq!(merged["collections"], serde_json::json!(["c"]));
        assert_eq!(merged["limit"], serde_json::json!(25));
        assert_eq!(merged["next"], serde_json::json!("cursor-2"));

        // A key present in both: the override wins.
        let overrides = serde_json::json!({ "limit": 50 });
        assert_eq!(
            merge_bodies(&base, &overrides)["limit"],
            serde_json::json!(50)
        );
    }

    #[test]
    fn test_source_config_max_total_items_defaults_and_overrides() {
        use crate::config::{SourceConfig, SourceType};

        // Omitted -> `None`, which resolves to `max_items` and therefore
        // means exactly one request. Pagination is opt-in.
        let toml = r#"
id = "s"
type = "stac"
path = "https://stac.example.org"
collection = "C"
"#;
        let cfg: SourceConfig = toml::from_str(toml).expect("parses");
        assert_eq!(cfg.source_type, SourceType::Stac);
        assert_eq!(cfg.max_total_items, None);

        // Explicit override is honoured.
        let toml = r#"
id = "s"
type = "stac"
path = "https://stac.example.org"
collection = "C"
max_items = 20
max_total_items = 200
"#;
        let cfg: SourceConfig = toml::from_str(toml).expect("parses");
        assert_eq!(cfg.max_items, 20);
        assert_eq!(cfg.max_total_items, Some(200));
    }

    /// A config that sets only `max_items` must make exactly ONE request.
    ///
    /// Regression: `max_total_items` defaulted to 64, so `max_items = 5` still
    /// paged 13 times over a time-series collection and opened 64 assets
    /// instead of 5 — ~9x slower per tile for identical output.
    #[tokio::test]
    async fn max_items_alone_sends_exactly_one_request() {
        let (base, requests) = mock_api().await;
        let api = format!("{base}/pages");
        // `max_items = 2` and `/pages` returns exactly 2 features per page, so
        // page one is FULL: the short-page stop cannot fire and only the total
        // cap can end the loop. That is what makes this test discriminate — an
        // earlier version used `max_items = 7`, which stopped on the short page
        // and passed even with the old `64` default restored.
        let toml = format!(
            "id = \"s2\"\ntype = \"stac\"\npath = \"{api}\"\ncollection = \"sentinel\"\n\
             asset_role = \"visual\"\nmax_items = 2\ndynamic = true\n"
        );
        let cfg: SourceConfig = toml::from_str(&toml).unwrap();
        assert_eq!(cfg.max_total_items, None, "the cap must be left unset");
        let source = StacSource::new(&cfg).await.unwrap();
        // `new` performs its own discovery search; measure only the tile.
        let before = requests.lock().unwrap().len();

        let _ = source.get_tile(10, 163, 395).await;
        let after = requests.lock().unwrap().len();
        assert_eq!(
            after - before,
            1,
            "max_items alone must mean one request, got {} for a single tile",
            after - before
        );
    }

    /// Raising `max_total_items` above `max_items` is the opt-in for paging.
    #[tokio::test]
    async fn explicit_max_total_items_opts_into_pagination() {
        let (base, requests) = mock_api().await;
        let api = format!("{base}/pages");
        let toml = format!(
            "id = \"s2\"\ntype = \"stac\"\npath = \"{api}\"\ncollection = \"sentinel\"\n\
             asset_role = \"visual\"\nmax_items = 2\nmax_total_items = 64\n\
             dynamic = true\n"
        );
        let cfg: SourceConfig = toml::from_str(&toml).unwrap();
        assert_eq!(cfg.max_total_items, Some(64));
        let source = StacSource::new(&cfg).await.unwrap();
        let _ = source.get_tile(10, 163, 395).await;
        assert!(
            requests.lock().unwrap().len() > 1,
            "an explicit cap above max_items must paginate"
        );
    }

    // ---- Pagination loop -------------------------------------------------

    #[tokio::test]
    async fn pagination_follows_next_link_until_exhausted() {
        let (base, requests) = mock_api().await;
        let api = format!("{base}/pages");

        let assets = discover_assets_by_bbox(&api, "sentinel", "visual", 2, 64, [0.0; 4], None)
            .await
            .unwrap();

        // Page one (a, b) plus page two (c, d): a single-page search would
        // have returned only the first two.
        assert_eq!(assets.len(), 4);
        let ids: Vec<&str> = assets.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, vec!["a", "b", "c", "d"]);

        // Two requests, and the second carries the continuation cursor.
        let sent = requests.lock().unwrap().clone();
        assert_eq!(sent.len(), 2, "one request per page");
        assert!(
            sent[0].get("next").is_none(),
            "the first request must not send a cursor"
        );
        assert_eq!(sent[1]["next"], serde_json::json!("page2"));
        assert_eq!(
            sent[0]["limit"],
            serde_json::json!(2),
            "limit is the page size"
        );
    }

    /// A full page where one item has no usable asset gives fewer assets
    /// than `max_items`. The cap counts items, so the default search still
    /// sends one request and does not follow the `next` link.
    #[tokio::test]
    async fn full_page_with_an_item_without_the_asset_sends_one_request() {
        let (base, requests) = mock_api().await;
        let api = format!("{base}/mixed");

        let assets = discover_assets_by_bbox(&api, "sentinel", "visual", 2, 2, [0.0; 4], None)
            .await
            .unwrap();

        let ids: Vec<&str> = assets.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["a"]);
        assert_eq!(requests.lock().unwrap().len(), 1);
    }

    /// With no time left after page one, the search does not request page
    /// two and returns page one.
    #[tokio::test]
    async fn pagination_stops_when_the_time_budget_is_spent() {
        let (base, requests) = mock_api().await;
        let api = format!("{base}/slow");

        let scope = SearchScope::new(&api, "sentinel", "visual", 2, 64);
        let assets = search_pages(&scope, [0.0; 4], std::time::Duration::ZERO)
            .await
            .unwrap()
            .assets;

        let ids: Vec<&str> = assets.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["a", "b"]);
        assert_eq!(requests.lock().unwrap().len(), 1);
    }

    /// A page that answers after the budget ends is abandoned: the request
    /// is sent, times out, and the search returns page one.
    #[tokio::test]
    async fn a_page_slower_than_the_time_budget_is_abandoned() {
        let (base, requests) = mock_api().await;
        let api = format!("{base}/slow");

        let started = std::time::Instant::now();
        let scope = SearchScope::new(&api, "sentinel", "visual", 2, 64);
        let assets = search_pages(&scope, [0.0; 4], std::time::Duration::from_millis(150))
            .await
            .unwrap()
            .assets;

        let ids: Vec<&str> = assets.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["a", "b"]);
        assert_eq!(requests.lock().unwrap().len(), 2);
        assert!(
            started.elapsed() < std::time::Duration::from_millis(390),
            "the search must not wait for the 400 ms page"
        );
    }

    #[tokio::test]
    async fn pagination_stops_at_max_total_items() {
        let (base, requests) = mock_api().await;
        let api = format!("{base}/pages");

        // Page size 2, but the cap is 3: page two must be truncated.
        let assets = discover_assets_by_bbox(&api, "sentinel", "visual", 2, 3, [0.0; 4], None)
            .await
            .unwrap();

        assert_eq!(assets.len(), 3, "the total cap is honoured exactly");
        assert_eq!(requests.lock().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn pagination_keeps_partial_result_when_a_later_page_fails() {
        let (base, requests) = mock_api().await;
        let api = format!("{base}/fail2");

        // Page two answers 500. A mid-pagination failure must keep page one
        // rather than blanking the tile.
        let assets = discover_assets_by_bbox(&api, "sentinel", "visual", 2, 64, [0.0; 4], None)
            .await
            .unwrap();

        assert_eq!(assets.len(), 2, "page one survives a later failure");
        // Page one, then page two 3 times: a 500 is sent again twice.
        assert_eq!(requests.lock().unwrap().len(), 4);
    }

    /// A later page that is not an item collection must not discard the pages
    /// before it. The result is not complete, so it is not treated as the
    /// whole answer for the bbox.
    #[tokio::test]
    async fn pagination_keeps_partial_result_when_a_later_page_is_not_an_item_collection() {
        let (base, requests) = mock_api().await;
        let api = format!("{base}/odd2");

        let scope = SearchScope::new(&api, "sentinel", "visual", 2, 64);
        let outcome = search_pages(&scope, [0.0; 4], STAC_SEARCH_BUDGET)
            .await
            .unwrap();

        let ids: Vec<&str> = outcome.assets.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["a", "b"]);
        assert!(!outcome.complete);
        assert_eq!(requests.lock().unwrap().len(), 2);
    }

    #[test]
    fn quantize_deg_clamps_a_coordinate_outside_the_globe() {
        // 0.001 degree per step: 12.3456 -> 12346 steps.
        assert_eq!(quantize_deg(12.3456), 12_346);
        assert_eq!(quantize_deg(-122.5), -122_500);
        assert_eq!(quantize_deg(1e300), 360_000);
        assert_eq!(quantize_deg(-1e300), -360_000);
        assert_eq!(quantize_deg(f64::NAN), 0);
        assert_eq!(quantize_deg(f64::INFINITY), 0);
    }

    #[test]
    fn asset_href_allowed_accepts_http_schemes_in_any_case() {
        let strict = config_strict("https://stac.example.org", true);
        assert!(asset_href_allowed(&strict, "https://a.example/x.tif"));
        assert!(asset_href_allowed(&strict, "  HTTP://a.example/x.tif"));
        assert!(asset_href_allowed(&strict, "HtTpS://a.example/x.tif"));
        assert!(!asset_href_allowed(
            &strict,
            "/vsicurl/https://a.example/x.tif"
        ));
        assert!(!asset_href_allowed(&strict, "s3://bucket/x.tif"));
        assert!(!asset_href_allowed(&strict, "http"));
        // The byte offset 7 is inside `é`: not a prefix, and not a panic.
        assert!(!asset_href_allowed(&strict, "http:/é/x"));
    }

    #[tokio::test]
    async fn search_live_is_none_for_a_source_that_is_not_dynamic() {
        let (base, requests) = mock_api().await;
        let source = StacSource::new(&config(&format!("{base}/two"), false))
            .await
            .unwrap();
        let before = requests.lock().unwrap().len();

        let found = source
            .search_live([-122.4, 37.75, -122.2, 37.85], None)
            .await
            .unwrap();

        assert!(found.is_none());
        assert_eq!(requests.lock().unwrap().len(), before, "no search is sent");
        assert!(!source.settings().dynamic);
    }

    #[tokio::test]
    async fn search_live_uses_the_scope_of_the_source_and_the_given_datetime() {
        let (base, requests) = mock_api().await;
        let source = StacSource::new(&config(&format!("{base}/two"), true))
            .await
            .unwrap();
        // 0.2 degree wide: wider than a grid cell, so the search is exact.
        let bbox = [-122.4, 37.75, -122.2, 37.85];

        let found = source
            .search_live(bbox, Some("2024-01-01T00:00:00Z/.."))
            .await
            .unwrap()
            .expect("the source is dynamic");

        let ids: Vec<&str> = found.assets.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["a", "b"]);
        assert!(found.complete, "2 items are fewer than max_items = 7");
        let sent = requests.lock().unwrap().last().cloned().unwrap();
        assert_eq!(sent["bbox"], serde_json::json!(bbox));
        assert_eq!(sent["collections"], serde_json::json!(["sentinel"]));
        assert_eq!(sent["limit"], 7);
        assert_eq!(sent["datetime"], "2024-01-01T00:00:00Z/..");
    }

    #[tokio::test]
    async fn pagination_first_page_failure_is_fatal() {
        let (base, _) = mock_api().await;
        let api = format!("{base}/down");

        let err = discover_assets_by_bbox(&api, "sentinel", "visual", 2, 64, [0.0; 4], None)
            .await
            .unwrap_err();

        assert!(err.to_string().contains("status 500"), "{err}");
    }

    #[tokio::test]
    async fn pagination_sends_no_token_and_one_request_when_page_is_short() {
        let (base, requests) = mock_api().await;
        let api = format!("{base}/two");

        // `/two` yields 2 items with page_size 7 and no `next` link, so the
        // loop must stop after exactly one request.
        let assets = discover_assets_by_bbox(&api, "sentinel", "visual", 7, 64, [0.0; 4], None)
            .await
            .unwrap();

        assert_eq!(assets.len(), 2);
        assert_eq!(requests.lock().unwrap().len(), 1);
    }

    // ---- zoom window enforcement on the dynamic path ----

    fn config_with_zoom(api: &str, minzoom: u8, maxzoom: u8) -> SourceConfig {
        let mut cfg = config(api, true);
        cfg.minzoom = Some(minzoom);
        cfg.maxzoom = Some(maxzoom);
        cfg
    }

    #[tokio::test]
    async fn dynamic_tile_below_minzoom_returns_none_without_search() {
        let (base, requests) = mock_api().await;
        let source = StacSource::new(&config_with_zoom(&format!("{base}/one"), 3, 18))
            .await
            .unwrap();
        // Construction runs the startup probe; only per-tile requests matter.
        requests.lock().unwrap().clear();

        assert!(source.get_tile(2, 1, 1).await.unwrap().is_none());
        assert!(
            requests.lock().unwrap().is_empty(),
            "the zoom guard fires before discovery -- no /search may be sent"
        );
    }

    #[tokio::test]
    async fn dynamic_tile_above_maxzoom_returns_none_without_search() {
        let (base, requests) = mock_api().await;
        let source = StacSource::new(&config_with_zoom(&format!("{base}/one"), 0, 14))
            .await
            .unwrap();
        requests.lock().unwrap().clear();

        assert!(source.get_tile(15, 1, 1).await.unwrap().is_none());
        assert!(
            requests.lock().unwrap().is_empty(),
            "no /search for a tile beyond maxzoom"
        );
    }

    #[tokio::test]
    async fn dynamic_tile_inside_the_zoom_window_still_searches() {
        // The guard must not overshoot into never serving. A tile inside the
        // declared window still reaches upstream.
        let (base, requests) = mock_api().await;
        let source = StacSource::new(&config_with_zoom(&format!("{base}/one"), 0, 18))
            .await
            .unwrap();
        requests.lock().unwrap().clear();

        let _ = source.get_tile(10, 163, 395).await;
        assert!(
            !requests.lock().unwrap().is_empty(),
            "an in-window tile must still issue a /search"
        );
    }
}

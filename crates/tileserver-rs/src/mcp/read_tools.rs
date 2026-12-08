//! Read-only MCP tools that answer from data the server already holds.
//!
//! Each tool calls the function behind an HTTP route, so the two give the
//! same answer. None of them writes, takes a URL or a file path from the
//! caller, or returns more than [`MAX_TEXT_BYTES`] of text.

use std::collections::BTreeMap;
use std::sync::Arc;

use rmcp::model::{CallToolResult, ContentBlock};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::error::TileServerError;
use crate::inspect::TileAddress;
use crate::mcp::error::{tile_error_to_call_result, tool_error};
use crate::mcp::handlers::{ToolFailure, fail};
use crate::reload::AppState;
use crate::routes::LayerFeatures;

/// Upper bound on the text of one tool result (1 MiB). A larger result
/// fills the context of the client and can end its session.
pub(super) const MAX_TEXT_BYTES: usize = 1_048_576;

/// Default and upper bound for `limit` of `tileserver_get_tile_geojson`.
const TILE_GEOJSON_DEFAULT_LIMIT: i64 = 100;
const TILE_GEOJSON_MAX_LIMIT: i64 = 1000;

/// Highest zoom a tile address can have here. `2^z` must fit in a `u32`.
const MAX_ZOOM: u8 = 30;

/// Upper bound on the member sources of one composite.
const MAX_COMPOSITE_MEMBERS: usize = 8;

/// Input parameters for `tileserver_get_tile_geojson`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct GetTileGeojsonArgs {
    /// Id of a vector (PBF) source.
    pub source_id: String,
    /// Zoom level.
    pub z: u8,
    /// Tile column index (XYZ scheme).
    pub x: u32,
    /// Tile row index (XYZ scheme, top-down).
    pub y: u32,
    /// Return only the features of this layer. The `layers` object of a
    /// result names the layers of the tile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer: Option<String>,
    /// Maximum number of features to return (default 100, maximum 1000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Number of matching features to skip (default 0). A result that is
    /// `truncated` gives the value for the next call in `next_offset`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
}

/// Input parameters for the tools that take only a source id.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct SourceArgs {
    /// Source id. One of the ids returned by `tileserver_list_sources`.
    pub source_id: String,
}

/// Input parameters for `tileserver_inspect_tile`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct InspectTileArgs {
    /// Source id. One of the ids returned by `tileserver_list_sources`.
    pub source_id: String,
    /// Zoom level.
    pub z: u8,
    /// Tile column index (XYZ scheme).
    pub x: u32,
    /// Tile row index (XYZ scheme, top-down).
    pub y: u32,
}

/// Input parameters for `tileserver_get_composite_tilejson`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct GetCompositeTilejsonArgs {
    /// Two to eight vector source ids, in merge order. For layers with the
    /// same id, the first source wins.
    pub source_ids: Vec<String>,
}

/// Input parameters for `tileserver_get_wmts_capabilities`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct GetWmtsCapabilitiesArgs {
    /// Style id. One of the ids returned by `tileserver_list_styles`.
    pub style_id: String,
}

/// `text` as tool content, refused above [`MAX_TEXT_BYTES`]. `hint` tells
/// the caller how to ask for less.
fn capped_text(text: String, hint: &str) -> CallToolResult {
    if text.len() > MAX_TEXT_BYTES {
        return tool_error(format!(
            "the result is {} bytes; the cap is {MAX_TEXT_BYTES} bytes. {hint}",
            text.len()
        ));
    }
    CallToolResult::success(vec![ContentBlock::text(text)])
}

/// `value` as JSON tool content, refused above [`MAX_TEXT_BYTES`].
fn capped_json(value: &Value, hint: &str) -> CallToolResult {
    capped_text(value.to_string(), hint)
}

fn source_not_found(source_id: &str) -> ToolFailure {
    fail(tile_error_to_call_result(TileServerError::SourceNotFound(
        source_id.to_string(),
    )))
}

/// Refuse a tile address that is not on the grid of its zoom.
fn check_tile_address(z: u8, x: u32, y: u32) -> Result<TileAddress, ToolFailure> {
    if z > MAX_ZOOM {
        return Err(fail(tool_error(format!(
            "zoom {z} is too high; the maximum is {MAX_ZOOM}"
        ))));
    }
    let side = 1u32 << z;
    if x >= side || y >= side {
        return Err(fail(tool_error(format!(
            "tile {z}/{x}/{y} is outside the grid; at zoom {z}, x and y are 0 to {}",
            side - 1
        ))));
    }
    Ok(TileAddress { z, x, y })
}

/// Run CPU work off the async worker threads.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, ToolFailure> {
    tokio::task::spawn_blocking(work).await.map_err(|e| {
        fail(tile_error_to_call_result(TileServerError::Internal(
            anyhow::anyhow!("tool task failed: {e}"),
        )))
    })
}

/// A point in tile coordinates as WGS84 `[longitude, latitude]`, rounded to
/// 7 decimals (about 1 cm).
fn tile_point_to_wgs84(tile: TileAddress, extent: f64, px: f64, py: f64) -> [f64; 2] {
    let side = f64::from(1u32 << tile.z);
    let lon = (f64::from(tile.x) + px / extent) / side * 360.0 - 180.0;
    let mercator_y = std::f64::consts::PI * (1.0 - 2.0 * (f64::from(tile.y) + py / extent) / side);
    let lat = mercator_y.sinh().atan().to_degrees();
    let round = |degrees: f64| (degrees * 1e7).round() / 1e7;
    [round(lon), round(lat)]
}

/// Convert GeoJSON `coordinates` from tile coordinates to WGS84 in place.
/// The value is a position `[x, y]` or an array of such values, at any depth.
fn coordinates_to_wgs84(coordinates: &mut Value, tile: TileAddress, extent: f64) {
    let Value::Array(items) = coordinates else {
        return;
    };
    if let [Value::Number(px), Value::Number(py)] = items.as_slice()
        && let (Some(px), Some(py)) = (px.as_f64(), py.as_f64())
    {
        let [lon, lat] = tile_point_to_wgs84(tile, extent, px, py);
        *coordinates = json!([lon, lat]);
        return;
    }
    for item in items {
        coordinates_to_wgs84(item, tile, extent);
    }
}

/// The features of one tile, picked for a `tileserver_get_tile_geojson` result.
struct PickedFeatures {
    /// Feature count of every layer of the tile, before `layer` and `limit`.
    layers: BTreeMap<String, usize>,
    /// Feature count after the `layer` filter.
    matched: usize,
    features: Vec<Value>,
}

/// Which features of a tile a `tileserver_get_tile_geojson` call asks for.
struct Pick<'a> {
    /// Only this layer, when set.
    layer: Option<&'a str>,
    /// Matching features to skip.
    offset: usize,
    /// Maximum number of features.
    limit: usize,
    /// Maximum bytes of JSON for the features.
    budget: usize,
}

/// Apply the `layer` filter, `offset` and `limit`, set `_layer` on each
/// feature, and convert the geometry to WGS84. Stops before the features
/// pass `budget` bytes of JSON. One feature is always returned, if there is
/// one, so a caller that follows `next_offset` always moves forward.
fn pick_features(
    tile_layers: Vec<LayerFeatures>,
    tile: TileAddress,
    pick: &Pick,
) -> PickedFeatures {
    let Pick {
        layer,
        offset,
        limit,
        budget,
    } = *pick;
    let layers: BTreeMap<String, usize> = tile_layers
        .iter()
        .map(|l| (l.name.clone(), l.features.len()))
        .collect();
    let mut matched = 0;
    let mut used = 0;
    let mut features = Vec::new();
    let mut full = false;
    for tile_layer in tile_layers {
        if layer.is_some_and(|wanted| wanted != tile_layer.name) {
            continue;
        }
        // Index of the first feature of this layer among the matching ones.
        let first = matched;
        matched += tile_layer.features.len();
        let extent = f64::from(tile_layer.extent.max(1));
        let skip = offset.saturating_sub(first);
        for mut feature in tile_layer.features.into_iter().skip(skip) {
            if full || features.len() >= limit {
                break;
            }
            if let Some(Value::Object(properties)) = feature.get_mut("properties") {
                properties.insert("_layer".to_string(), Value::from(tile_layer.name.as_str()));
            }
            if let Some(coordinates) = feature.pointer_mut("/geometry/coordinates") {
                coordinates_to_wgs84(coordinates, tile, extent);
            }
            // +1 for the comma between two features.
            used += feature.to_string().len() + 1;
            if used > budget && !features.is_empty() {
                full = true;
                break;
            }
            features.push(feature);
        }
    }
    PickedFeatures {
        layers,
        matched,
        features,
    }
}

/// `tileserver_get_tile_geojson`: the features of one vector tile as GeoJSON
/// in WGS84.
pub(super) async fn tile_geojson(
    state: &Arc<AppState>,
    args: GetTileGeojsonArgs,
) -> Result<CallToolResult, ToolFailure> {
    let tile = check_tile_address(args.z, args.x, args.y)?;
    let raw = crate::routes::vector_tile_raw(state, &args.source_id, tile.z, tile.x, tile.y)
        .await
        .map_err(|e| fail(tile_error_to_call_result(e)))?;
    let limit = args
        .limit
        .unwrap_or(TILE_GEOJSON_DEFAULT_LIMIT)
        .clamp(1, TILE_GEOJSON_MAX_LIMIT) as usize;
    let offset = usize::try_from(args.offset.unwrap_or(0)).unwrap_or(0);
    let layer = args.layer;

    let picked = blocking(move || {
        crate::routes::mvt_features(&raw)
            .map(|layers| {
                let pick = Pick {
                    layer: layer.as_deref(),
                    offset,
                    limit,
                    // Leave room for the fields around the feature list.
                    budget: MAX_TEXT_BYTES - 16 * 1024,
                };
                pick_features(layers, tile, &pick)
            })
            .map(|picked| (picked, layer))
    })
    .await?
    .map_err(|e| fail(tile_error_to_call_result(e)));
    let (picked, layer) = picked?;

    if let Some(layer) = layer.as_deref()
        && !picked.layers.contains_key(layer)
    {
        let names: Vec<&str> = picked.layers.keys().map(String::as_str).collect();
        return Err(fail(tool_error(format!(
            "tile {}/{}/{} has no layer '{layer}'; its layers are: {}",
            tile.z,
            tile.x,
            tile.y,
            names.join(", ")
        ))));
    }

    let end = offset + picked.features.len();
    let truncated = end < picked.matched;
    let mut body = json!({
        "type": "FeatureCollection",
        "source_id": args.source_id,
        "tile": tile,
        "layers": picked.layers,
        "numberMatched": picked.matched,
        "numberReturned": picked.features.len(),
        "truncated": truncated,
        "features": picked.features,
    });
    if truncated {
        body["next_offset"] = end.into();
    }
    Ok(capped_json(
        &body,
        "One feature is larger than the cap. Use tileserver_inspect_tile for its layer.",
    ))
}

/// `tileserver_get_source_schema`: the layers and fields of a source.
pub(super) fn source_schema(
    state: &AppState,
    args: &SourceArgs,
) -> Result<CallToolResult, ToolFailure> {
    let source = state
        .sources
        .get(&args.source_id)
        .ok_or_else(|| source_not_found(&args.source_id))?;
    let schema = crate::routes::source_schema(source.metadata());
    let mut body = json!(schema);
    body["layer_count"] = body["layers"].as_array().map_or(0, Vec::len).into();
    Ok(capped_json(&body, "The source has too many layers."))
}

/// `tileserver_inspect_tile`: sizes of one stored tile and, for a vector
/// tile, the feature count, geometry types and property keys of each layer.
pub(super) async fn inspect_tile(
    state: &Arc<AppState>,
    args: &InspectTileArgs,
) -> Result<CallToolResult, ToolFailure> {
    let tile = check_tile_address(args.z, args.x, args.y)?;
    let source = state
        .sources
        .get(&args.source_id)
        .ok_or_else(|| source_not_found(&args.source_id))?;
    let format = source.metadata().format.extension();
    let stored = state
        .sources
        .get_tile(&args.source_id, tile.z, tile.x, tile.y)
        .await
        .map_err(|e| fail(tile_error_to_call_result(e)))?;
    let compression = stored
        .as_ref()
        .map(|t| crate::inspect::compression_name(t.compression));

    let report = blocking(move || {
        let (data, compression) = match stored {
            Some(t) => (Some(t.data), t.compression),
            None => (None, crate::sources::TileCompression::None),
        };
        crate::inspect::tile_report(tile, data, compression)
    })
    .await?
    .map_err(|e| fail(tile_error_to_call_result(e)))?;

    let body = json!({
        "source_id": args.source_id,
        "format": format,
        "compression": compression,
        "tile": report,
    });
    Ok(capped_json(&body, "The tile has too many layers."))
}

/// `tileserver_get_composite_tilejson`: the TileJSON of several vector
/// sources merged into one tile set.
pub(super) fn composite_tilejson(
    state: &AppState,
    args: &GetCompositeTilejsonArgs,
) -> Result<CallToolResult, ToolFailure> {
    let ids: Vec<String> = args
        .source_ids
        .iter()
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty())
        .collect();
    if !(2..=MAX_COMPOSITE_MEMBERS).contains(&ids.len()) {
        return Err(fail(tool_error(format!(
            "a composite needs 2 to {MAX_COMPOSITE_MEMBERS} source ids; got {}",
            ids.len()
        ))));
    }
    if let Some(id) = ids.iter().find(|id| id.contains('+')) {
        return Err(fail(tool_error(format!(
            "source id '{id}' has a '+'; give each member as its own id"
        ))));
    }
    crate::composite::validate_composite_source_ids(&ids, |id| state.sources.exists(id))
        .map_err(|e| fail(tile_error_to_call_result(e)))?;

    let members: Vec<&crate::sources::TileMetadata> = ids
        .iter()
        .filter_map(|id| state.sources.get(id).map(|source| source.metadata()))
        .collect();
    let tilejson =
        crate::composite::composite_tilejson(&ids.join("+"), &members, &state.base_url, None);
    Ok(capped_json(&json!(tilejson), "Give fewer source ids."))
}

/// `tileserver_list_fonts`: the font stacks a style can name in `text-font`.
pub(super) async fn list_fonts(state: &AppState) -> CallToolResult {
    let fonts = crate::routes::list_fonts(state.fonts_dir.as_deref()).await;
    let body = json!({
        "fonts": fonts,
        "glyphs": format!("{}/fonts/{{fontstack}}/{{range}}.pbf", state.base_url),
    });
    capped_json(&body, "The server has too many fonts.")
}

/// `tileserver_get_wmts_capabilities`: the WMTS capabilities XML of a style,
/// for desktop GIS clients.
pub(super) fn wmts_capabilities(
    state: &AppState,
    args: &GetWmtsCapabilitiesArgs,
) -> Result<CallToolResult, ToolFailure> {
    let style = state.styles.get(&args.style_id).ok_or_else(|| {
        fail(tile_error_to_call_result(TileServerError::StyleNotFound(
            args.style_id.clone(),
        )))
    })?;
    // The same zoom range as `GET /styles/{style}/wmts.xml`.
    let xml = crate::wmts::generate_wmts_capabilities(
        &state.base_url,
        &style.id,
        &style.name,
        0,
        22,
        None,
    );
    Ok(capped_text(xml, "The capabilities document is too large."))
}

/// `tileserver_get_queryables`: the columns of a PostgreSQL table source,
/// with their JSON Schema type.
#[cfg(feature = "postgres")]
pub(super) async fn queryables(
    state: &AppState,
    args: &SourceArgs,
) -> Result<CallToolResult, ToolFailure> {
    let table = crate::mcp::handlers::postgres_table(state, &args.source_id, "")?;
    let info = table.table_info();
    let columns = table
        .column_schemas()
        .await
        .map_err(|e| fail(tile_error_to_call_result(e)))?;

    let mut properties = serde_json::Map::with_capacity(columns.len());
    for (name, mut schema, sortable) in columns {
        // Only these columns pass the CQL2 gate of
        // `tileserver_query_features_cql2`.
        schema["filterable"] = info.properties.contains(&name).into();
        schema["sortable"] = sortable.into();
        properties.insert(name, schema);
    }
    let body = json!({
        "source_id": args.source_id,
        "geometry_column": info.geometry_column,
        "geometry_type": info.geometry_type,
        "srid": info.srid,
        "id_column": info.id_column,
        "properties": properties,
    });
    Ok(capped_json(&body, "The table has too many columns."))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");

    /// App state with the Zurich MBTiles (`zurich`, OpenMapTiles schema,
    /// zoom 0-14), the Florence PMTiles (`florence`, Protomaps schema, zoom
    /// 0-15), the `protomaps-light` style and the fixture fonts.
    async fn state() -> Arc<AppState> {
        let mut sources = crate::sources::SourceManager::new();
        for (id, kind, file) in [
            ("zurich", "mbtiles", "zurich_switzerland.mbtiles"),
            ("florence", "pmtiles", "protomaps-sample.pmtiles"),
        ] {
            let config: crate::config::SourceConfig = toml::from_str(&format!(
                "id = \"{id}\"\ntype = \"{kind}\"\npath = \"{DATA}/tiles/{file}\"\n"
            ))
            .unwrap();
            sources.load_source(&config).await.unwrap();
        }
        let styles = crate::styles::StyleManager::from_configs(&[crate::config::StyleConfig {
            id: "light".to_string(),
            path: format!("{DATA}/styles/protomaps-light/style.json").into(),
            name: Some("Light".to_string()),
        }])
        .unwrap();
        Arc::new(AppState {
            sources: Arc::new(sources),
            styles: Arc::new(styles),
            renderer: None,
            base_url: "http://localhost:8080".into(),
            render_base_url: "http://127.0.0.1:8080".into(),
            ui_enabled: false,
            fonts_dir: Some(format!("{DATA}/fonts").into()),
            files_dir: None,
            upload_dir: None,
        })
    }

    /// `Ok` with the text of a successful result, `Err` with the text of a
    /// tool error.
    fn text(result: Result<CallToolResult, ToolFailure>) -> Result<String, String> {
        let result = result.unwrap_or_else(|failure| *failure);
        let text = result.content[0]
            .as_text()
            .expect("text content")
            .text
            .clone();
        if result.is_error == Some(true) {
            Err(text)
        } else {
            Ok(text)
        }
    }

    fn parsed(result: Result<CallToolResult, ToolFailure>) -> Value {
        serde_json::from_str(&text(result).expect("a successful result")).unwrap()
    }

    fn geojson_args(value: Value) -> GetTileGeojsonArgs {
        serde_json::from_value(value).unwrap()
    }

    /// The tile at zoom 10 that holds the centre of Zürich.
    const ZURICH_TILE: (u8, u32, u32) = (10, 536, 358);

    #[test]
    fn tile_corners_are_the_web_mercator_limits() {
        let world = TileAddress { z: 0, x: 0, y: 0 };
        assert_eq!(
            tile_point_to_wgs84(world, 4096.0, 0.0, 0.0),
            [-180.0, 85.051_128_8]
        );
        assert_eq!(
            tile_point_to_wgs84(world, 4096.0, 4096.0, 4096.0),
            [180.0, -85.051_128_8]
        );
        assert_eq!(
            tile_point_to_wgs84(world, 4096.0, 2048.0, 2048.0),
            [0.0, 0.0]
        );
        // Tile 1/1/0 is the north-east quarter: its south-west corner is 0, 0.
        let north_east = TileAddress { z: 1, x: 1, y: 0 };
        assert_eq!(
            tile_point_to_wgs84(north_east, 256.0, 0.0, 256.0),
            [0.0, 0.0]
        );
    }

    #[test]
    fn coordinates_are_converted_at_every_depth() {
        let world = TileAddress { z: 0, x: 0, y: 0 };
        let mut polygon = json!([[[0, 0], [4096, 0], [2048, 2048], [0, 0]]]);
        coordinates_to_wgs84(&mut polygon, world, 4096.0);
        assert_eq!(
            polygon,
            json!([[
                [-180.0, 85.051_128_8],
                [180.0, 85.051_128_8],
                [0.0, 0.0],
                [-180.0, 85.051_128_8]
            ]])
        );
    }

    #[test]
    fn tile_address_must_be_on_the_grid() {
        assert!(check_tile_address(0, 0, 0).is_ok());
        assert!(check_tile_address(2, 3, 3).is_ok());
        let off = text(check_tile_address(2, 4, 0).map(|_| unreachable!())).unwrap_err();
        assert_eq!(
            off,
            "tile 2/4/0 is outside the grid; at zoom 2, x and y are 0 to 3"
        );
        let high = text(check_tile_address(31, 0, 0).map(|_| unreachable!())).unwrap_err();
        assert_eq!(high, "zoom 31 is too high; the maximum is 30");
    }

    fn point(id: u64) -> Value {
        json!({ "type": "Feature", "id": id, "properties": {},
                "geometry": { "type": "Point", "coordinates": [0, 0] } })
    }

    fn layers() -> Vec<LayerFeatures> {
        vec![
            LayerFeatures {
                name: "roads".into(),
                extent: 4096,
                features: vec![point(1), point(2), point(3)],
            },
            LayerFeatures {
                name: "water".into(),
                extent: 4096,
                features: vec![point(4)],
            },
        ]
    }

    #[test]
    fn pick_features_applies_layer_and_limit() {
        let world = TileAddress { z: 0, x: 0, y: 0 };

        let pick = |layer, offset, limit, budget| Pick {
            layer,
            offset,
            limit,
            budget,
        };

        let all = pick_features(layers(), world, &pick(None, 0, 10, usize::MAX));
        assert_eq!(all.matched, 4);
        assert_eq!(all.features.len(), 4);
        assert_eq!(all.layers["roads"], 3);
        assert_eq!(all.layers["water"], 1);
        assert_eq!(all.features[3]["properties"]["_layer"], "water");
        assert_eq!(
            all.features[0]["geometry"]["coordinates"],
            json!([-180.0, 85.051_128_8])
        );

        let water = pick_features(layers(), world, &pick(Some("water"), 0, 10, usize::MAX));
        assert_eq!(water.matched, 1);
        assert_eq!(water.features[0]["id"], 4);
        assert_eq!(water.layers.len(), 2, "`layers` names every layer");

        let two = pick_features(layers(), world, &pick(None, 0, 2, usize::MAX));
        assert_eq!(two.matched, 4);
        assert_eq!(two.features.len(), 2);

        // An offset counts over the layers: skip two of `roads`, then take
        // the last of `roads` and the one of `water`.
        let rest = pick_features(layers(), world, &pick(None, 2, 10, usize::MAX));
        assert_eq!(rest.matched, 4);
        let ids: Vec<&Value> = rest.features.iter().map(|f| &f["id"]).collect();
        assert_eq!(ids, [&json!(3), &json!(4)]);

        let past_the_end = pick_features(layers(), world, &pick(None, 9, 10, usize::MAX));
        assert_eq!(past_the_end.matched, 4);
        assert!(past_the_end.features.is_empty());
    }

    #[test]
    fn pick_features_stops_at_the_byte_budget() {
        let world = TileAddress { z: 0, x: 0, y: 0 };
        let pick = |budget| Pick {
            layer: None,
            offset: 0,
            limit: 10,
            budget,
        };
        let one = pick_features(layers(), world, &pick(usize::MAX)).features[0]
            .to_string()
            .len()
            + 1;

        // Room for two features and half of the third.
        let picked = pick_features(layers(), world, &pick(2 * one + one / 2));
        assert_eq!(picked.features.len(), 2);
        assert_eq!(picked.matched, 4);

        // A budget smaller than one feature still returns one feature.
        let picked = pick_features(layers(), world, &pick(1));
        assert_eq!(picked.features.len(), 1);
        assert_eq!(picked.features[0]["id"], 1);
    }

    #[test]
    fn a_result_over_the_cap_is_refused_with_the_hint() {
        let ok = capped_text("x".repeat(MAX_TEXT_BYTES), "hint");
        assert_ne!(ok.is_error, Some(true));
        let err = text(Ok(capped_text(
            "x".repeat(MAX_TEXT_BYTES + 1),
            "Ask for less.",
        )))
        .unwrap_err();
        assert_eq!(
            err,
            "the result is 1048577 bytes; the cap is 1048576 bytes. Ask for less."
        );
    }

    #[tokio::test]
    async fn tile_geojson_puts_zurich_at_its_real_position() {
        let state = state().await;
        let (z, x, y) = ZURICH_TILE;
        let found = parsed(
            tile_geojson(
                &state,
                geojson_args(json!({
                    "source_id": "zurich", "z": z, "x": x, "y": y,
                    "layer": "place", "limit": 1000
                })),
            )
            .await,
        );

        assert_eq!(found["type"], "FeatureCollection");
        assert_eq!(found["tile"], json!({ "z": 10, "x": 536, "y": 358 }));
        assert_eq!(found["numberMatched"], found["layers"]["place"]);
        assert_eq!(found["truncated"], false);
        let city = found["features"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["properties"]["name"] == "Zürich" && f["properties"]["class"] == "city")
            .expect("the tile has the city of Zürich");
        assert_eq!(city["properties"]["_layer"], "place");
        // Zürich is at 8.5417 E, 47.3769 N.
        let lon = city["geometry"]["coordinates"][0].as_f64().unwrap();
        let lat = city["geometry"]["coordinates"][1].as_f64().unwrap();
        assert!((lon - 8.5417).abs() < 0.01, "longitude {lon}");
        assert!((lat - 47.3769).abs() < 0.01, "latitude {lat}");
    }

    #[tokio::test]
    async fn tile_geojson_reports_a_cut_result() {
        let state = state().await;
        let (z, x, y) = ZURICH_TILE;
        let found = parsed(
            tile_geojson(
                &state,
                geojson_args(json!({ "source_id": "zurich", "z": z, "x": x, "y": y, "limit": 5 })),
            )
            .await,
        );

        assert_eq!(found["numberReturned"], 5);
        assert_eq!(found["features"].as_array().unwrap().len(), 5);
        assert_eq!(found["truncated"], true);
        assert_eq!(found["next_offset"], 5);
        let in_tile: u64 = found["layers"]
            .as_object()
            .unwrap()
            .values()
            .map(|count| count.as_u64().unwrap())
            .sum();
        assert_eq!(found["numberMatched"], in_tile);
        assert!(in_tile > 1000, "the tile has {in_tile} features");
    }

    #[tokio::test]
    async fn tile_geojson_pages_give_every_feature_once() {
        let state = state().await;
        let (z, x, y) = ZURICH_TILE;
        let page = |offset: u64| {
            let state = state.clone();
            async move {
                parsed(
                    tile_geojson(
                        &state,
                        geojson_args(json!({
                            "source_id": "zurich", "z": z, "x": x, "y": y,
                            "layer": "place", "limit": 200, "offset": offset
                        })),
                    )
                    .await,
                )
            }
        };

        let mut offset = 0;
        let mut ids = Vec::new();
        loop {
            let found = page(offset).await;
            assert_eq!(found["numberMatched"], 425);
            ids.extend(
                found["features"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|f| f["properties"].to_string() + &f["geometry"].to_string()),
            );
            if found["truncated"] == false {
                assert!(found.get("next_offset").is_none());
                break;
            }
            offset = found["next_offset"].as_u64().unwrap();
        }

        // 425 features in pages of 200: offsets 0, 200 and 400.
        assert_eq!(offset, 400);
        assert_eq!(ids.len(), 425);
        let whole = page(0).await["layers"]["place"].clone();
        assert_eq!(whole, 425);
    }

    #[tokio::test]
    async fn tile_geojson_names_the_layers_for_an_unknown_layer() {
        let state = state().await;
        let (z, x, y) = ZURICH_TILE;
        let err = text(
            tile_geojson(
                &state,
                geojson_args(json!({
                    "source_id": "zurich", "z": z, "x": x, "y": y, "layer": "places"
                })),
            )
            .await,
        )
        .unwrap_err();
        assert!(
            err.starts_with("tile 10/536/358 has no layer 'places'; its layers are: "),
            "{err}"
        );
        assert!(err.contains("place, "), "{err}");
    }

    #[tokio::test]
    async fn tile_geojson_errors_for_a_missing_tile_and_an_unknown_source() {
        let state = state().await;
        // Zoom 10 over the Pacific: the Zurich archive has no tile there.
        let missing = text(
            tile_geojson(
                &state,
                geojson_args(json!({ "source_id": "zurich", "z": 10, "x": 0, "y": 500 })),
            )
            .await,
        )
        .unwrap_err();
        assert!(missing.to_lowercase().contains("not found"), "{missing}");

        let unknown = text(
            tile_geojson(
                &state,
                geojson_args(json!({ "source_id": "nope", "z": 0, "x": 0, "y": 0 })),
            )
            .await,
        )
        .unwrap_err();
        assert!(unknown.contains("nope"), "{unknown}");
    }

    #[tokio::test]
    async fn source_schema_lists_layers_and_fields() {
        let state = state().await;
        let schema = parsed(source_schema(
            &state,
            &SourceArgs {
                source_id: "zurich".into(),
            },
        ));

        assert_eq!(schema["source"], "zurich");
        assert_eq!(schema["format"], "pbf");
        assert_eq!(schema["minzoom"], 0);
        assert_eq!(schema["maxzoom"], 14);
        // `tileserver-rs inspect` reports 16 layers for this archive.
        assert_eq!(schema["layer_count"], 16);
        let place = schema["layers"]
            .as_array()
            .unwrap()
            .iter()
            .find(|layer| layer["id"] == "place")
            .expect("the OpenMapTiles schema has a `place` layer");
        assert!(
            place["fields"]
                .as_array()
                .unwrap()
                .iter()
                .any(|field| field["name"] == "name" && field["type"] == "String"),
            "{place}"
        );

        let unknown = text(source_schema(
            &state,
            &SourceArgs {
                source_id: "nope".into(),
            },
        ))
        .unwrap_err();
        assert!(unknown.contains("nope"), "{unknown}");
    }

    #[tokio::test]
    async fn inspect_tile_counts_the_features_of_each_layer() {
        let state = state().await;
        let (z, x, y) = ZURICH_TILE;
        let args = InspectTileArgs {
            source_id: "zurich".into(),
            z,
            x,
            y,
        };
        let report = parsed(inspect_tile(&state, &args).await);

        assert_eq!(report["format"], "pbf");
        assert_eq!(report["compression"], "gzip");
        let tile = &report["tile"];
        assert_eq!(tile["found"], true);
        assert!(
            tile["raw_bytes"].as_u64().unwrap() > tile["stored_bytes"].as_u64().unwrap(),
            "gzip makes the stored tile smaller: {tile}"
        );
        let place = tile["layers"]
            .as_array()
            .unwrap()
            .iter()
            .find(|layer| layer["name"] == "place")
            .expect("a `place` layer");
        // The same count as the GeoJSON of this tile.
        let geojson = parsed(
            tile_geojson(
                &state,
                geojson_args(json!({ "source_id": "zurich", "z": z, "x": x, "y": y, "limit": 1 })),
            )
            .await,
        );
        assert_eq!(place["features"], geojson["layers"]["place"]);
        assert_eq!(place["features"], 425);
        assert_eq!(place["geometry"], json!({ "point": 425 }));
        assert!(
            place["keys"].as_array().unwrap().contains(&json!("name")),
            "{place}"
        );
    }

    #[tokio::test]
    async fn inspect_tile_reports_a_tile_that_is_not_stored() {
        let state = state().await;
        let args = InspectTileArgs {
            source_id: "zurich".into(),
            z: 10,
            x: 0,
            y: 500,
        };
        let report = parsed(inspect_tile(&state, &args).await);
        assert_eq!(report["tile"]["found"], false);
        assert_eq!(report["tile"]["stored_bytes"], 0);
        assert_eq!(report["compression"], Value::Null);

        let off_grid = InspectTileArgs {
            source_id: "zurich".into(),
            z: 1,
            x: 2,
            y: 0,
        };
        let err = text(inspect_tile(&state, &off_grid).await).unwrap_err();
        assert!(err.contains("outside the grid"), "{err}");
    }

    #[tokio::test]
    async fn composite_tilejson_merges_the_members() {
        let state = state().await;
        let args = GetCompositeTilejsonArgs {
            source_ids: vec!["zurich".into(), " florence ".into()],
        };
        let tilejson = parsed(composite_tilejson(&state, &args));

        assert_eq!(tilejson["id"], "zurich+florence");
        assert_eq!(
            tilejson["tiles"],
            json!(["http://localhost:8080/data/zurich+florence/{z}/{x}/{y}.pbf"])
        );
        // Zurich is zoom 0-14 and Florence is zoom 0-15: the range both have.
        assert_eq!(tilejson["minzoom"], 0);
        assert_eq!(tilejson["maxzoom"], 14);
        let layer_ids: Vec<&str> = tilejson["vector_layers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|layer| layer["id"].as_str().unwrap())
            .collect();
        assert!(
            layer_ids.contains(&"place"),
            "OpenMapTiles layer: {layer_ids:?}"
        );
        assert!(
            layer_ids.contains(&"places"),
            "Protomaps layer: {layer_ids:?}"
        );
    }

    #[tokio::test]
    async fn composite_tilejson_refuses_bad_member_lists() {
        let state = state().await;
        let call = |ids: &[&str]| {
            text(composite_tilejson(
                &state,
                &GetCompositeTilejsonArgs {
                    source_ids: ids.iter().map(|id| (*id).to_string()).collect(),
                },
            ))
            .unwrap_err()
        };

        assert_eq!(
            call(&["zurich"]),
            "a composite needs 2 to 8 source ids; got 1"
        );
        assert_eq!(
            call(&["zurich"; 9]),
            "a composite needs 2 to 8 source ids; got 9"
        );
        assert_eq!(
            call(&["zurich+florence", "zurich"]),
            "source id 'zurich+florence' has a '+'; give each member as its own id"
        );
        assert!(call(&["zurich", "nope"]).contains("nope"));
    }

    #[tokio::test]
    async fn list_fonts_names_the_font_stacks() {
        let state = state().await;
        let fonts = parsed(Ok(list_fonts(&state).await));
        assert_eq!(
            fonts["fonts"],
            json!(["Noto Sans Medium", "Noto Sans Regular"])
        );
        assert_eq!(
            fonts["glyphs"],
            "http://localhost:8080/fonts/{fontstack}/{range}.pbf"
        );
    }

    #[tokio::test]
    async fn list_fonts_is_empty_without_a_fonts_directory() {
        let with_fonts = state().await;
        let state = AppState {
            sources: with_fonts.sources.clone(),
            styles: with_fonts.styles.clone(),
            renderer: None,
            base_url: with_fonts.base_url.clone(),
            render_base_url: with_fonts.render_base_url.clone(),
            ui_enabled: false,
            fonts_dir: None,
            files_dir: None,
            upload_dir: None,
        };
        let fonts = parsed(Ok(list_fonts(&state).await));
        assert_eq!(fonts["fonts"], json!([]));
    }

    #[tokio::test]
    async fn wmts_capabilities_names_the_style_and_its_tile_url() {
        let state = state().await;
        let xml = text(wmts_capabilities(
            &state,
            &GetWmtsCapabilitiesArgs {
                style_id: "light".into(),
            },
        ))
        .unwrap();

        assert!(xml.starts_with("<?xml"), "{}", &xml[..60]);
        // One layer per tile size, named `{style id}-{size}`.
        assert!(xml.contains("<ows:Identifier>light-256</ows:Identifier>"));
        assert!(xml.contains("<ows:Identifier>light-512</ows:Identifier>"));
        assert!(xml.contains("<ows:Title>Light-256</ows:Title>"));
        assert!(xml.contains(
            r#"template="http://localhost:8080/styles/light/{TileMatrix}/{TileCol}/{TileRow}.png""#
        ));

        let unknown = text(wmts_capabilities(
            &state,
            &GetWmtsCapabilitiesArgs {
                style_id: "nope".into(),
            },
        ))
        .unwrap_err();
        assert!(unknown.contains("nope"), "{unknown}");
    }
}

/// `tileserver_get_queryables` against a live PostGIS (`DATABASE_URL`, loaded
/// with `benchmarks/postgres/init-ogc.sql`).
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

    /// `cities` is `id SERIAL PRIMARY KEY, name TEXT NOT NULL, country TEXT
    /// NOT NULL, population BIGINT, geom GEOMETRY(Point, 4326)`.
    #[tokio::test]
    async fn queryables_give_the_type_of_each_column() {
        let state = state().await;
        let args = SourceArgs {
            source_id: "cities".into(),
        };
        let result = queryables(&state, &args)
            .await
            .unwrap_or_else(|failure| *failure);
        assert_ne!(result.is_error, Some(true), "{result:?}");
        let body: Value = serde_json::from_str(&result.content[0].as_text().unwrap().text).unwrap();

        assert_eq!(body["source_id"], "cities");
        assert_eq!(body["geometry_column"], "geom");
        assert_eq!(body["srid"], 4326);
        assert_eq!(body["id_column"], "id");
        let properties = body["properties"].as_object().unwrap();
        assert!(
            !properties.contains_key("geom"),
            "geometry is not a property"
        );
        assert_eq!(properties["name"]["type"], "string");
        assert_eq!(properties["name"]["filterable"], true);
        assert_eq!(properties["name"]["sortable"], true);
        assert_eq!(
            properties["population"]["type"],
            json!(["integer", "null"]),
            "a nullable BIGINT"
        );
        assert_eq!(properties["population"]["filterable"], true);
    }

    #[tokio::test]
    async fn queryables_refuse_an_unknown_source() {
        let state = state().await;
        let args = SourceArgs {
            source_id: "nope".into(),
        };
        let result = queryables(&state, &args)
            .await
            .unwrap_or_else(|failure| *failure);
        assert_eq!(result.is_error, Some(true));
        assert!(
            result.content[0].as_text().unwrap().text.contains("nope"),
            "{result:?}"
        );
    }
}

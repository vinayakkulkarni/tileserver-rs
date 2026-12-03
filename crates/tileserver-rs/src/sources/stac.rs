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
use crate::sources::{TileData, TileFormat, TileMetadata, TileSource};

/// MIME type for Cloud-Optimized GeoTIFF files.
const COG_MIME_TYPE: &str = "image/tiff; application=geotiff; profile=cloud-optimized";

/// MIME type prefix for standard GeoTIFF files.
const GEOTIFF_MIME_TYPE: &str = "image/tiff";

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
    /// Phase 2/3: dynamic per-tile discovery config (populated when
    /// `dynamic=true` in [`SourceConfig`]).
    dynamic: Option<DynamicConfig>,
}

/// Configuration needed to re-query STAC for each incoming tile (Phase 2+).
#[derive(Clone)]
struct DynamicConfig {
    /// STAC API root URL (same as static path).
    api_url: String,
    /// Collection id to search within.
    collection: String,
    /// Asset role used to pick the COG asset out of returned items.
    asset_role: String,
    /// Optional RFC 3339 instant pinning every search to one point in time.
    /// Already validated by [`crate::config::DatetimeInstant`] at config load;
    /// `None` leaves the source unpinned.
    datetime: Option<String>,
    /// Upper bound on items inspected per tile.
    max_items: usize,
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

        // One item per footprint. Duplicates are fatal only for a *pinned*
        // source, where the user has asserted "one item for this instant" and
        // the provider disagrees. On an unpinned source it is a warning: a
        // shared config that has always started must keep starting, and many
        // real collections legitimately return several items per footprint.
        // See `validate_single_item_per_footprint`.
        match validate_single_item_per_footprint(&assets, collection, datetime.as_deref())
            .map_err(|e| TileServerError::StacError(format!("source '{}': {e}", config.id)))?
        {
            FootprintReport::Clean => {}
            FootprintReport::Duplicates { message } => {
                tracing::warn!(source = %config.id, "{message}");
            }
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
                api_url: api_url.to_string(),
                collection: collection.to_string(),
                asset_role: asset_role.to_string(),
                datetime: datetime.clone(),
                max_items,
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

        Ok(Self {
            id: config.id.clone(),
            metadata,
            cog_source,
            discovered_assets: assets,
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
        let bbox = tile_to_wgs84_bbox(z, x, y);
        let assets = match discover_assets_by_bbox(
            &cfg.api_url,
            &cfg.collection,
            &cfg.asset_role,
            cfg.max_items,
            bbox,
            cfg.datetime.as_deref(),
        )
        .await
        {
            Ok(a) => a,
            Err(e) => {
                tracing::warn!(error = %e, z, x, y, "STAC bbox search failed; returning empty tile");
                return Ok(None);
            }
        };

        if assets.is_empty() {
            tracing::debug!(
                z,
                x,
                y,
                datetime = cfg.datetime.as_deref().unwrap_or("-"),
                "no stac assets for tile (void — expected where no item covers this bbox/datetime)"
            );
            return Ok(None);
        }

        if assets.len() == 1 {
            return render_single_asset(&assets[0], &cfg.template, z, x, y).await;
        }

        composite_mosaic(&assets, &cfg.template, z, x, y).await
    }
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

/// POST `body` to the API's `/search` and pick each item's COG asset.
async fn search_assets(
    api_url: &str,
    body: &serde_json::Value,
    asset_role: &str,
) -> Result<Vec<StacAsset>> {
    let client = reqwest::Client::builder()
        .user_agent("tileserver-rs/stac")
        .build()
        .map_err(|e| TileServerError::StacError(format!("failed to create HTTP client: {e}")))?;
    let response = client
        .post(build_search_url(api_url))
        .json(body)
        .send()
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
        href: asset.href.clone(),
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

/// Quantize one coordinate. Non-finite values collapse to `0` rather than
/// panicking on the `as i64` cast; a malformed bbox should not take the
/// startup path down, it should just not group with anything sensible.
fn quantize_deg(v: f64) -> i64 {
    if !v.is_finite() {
        return 0;
    }
    (v / BBOX_QUANTUM_DEG).round() as i64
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
    /// Duplicates were found on an **unpinned** source. Not fatal — the caller
    /// logs this and the source keeps running.
    Duplicates { message: String },
}

/// Check the one-item-per-footprint rule.
///
/// Multiple items sharing a footprint is what a time-series collection looks
/// like (one item per timestep per place). Rendering it unpinned means serving
/// an arbitrary subset of timesteps — bounded by the per-tile asset cap, so one
/// place can starve its neighbours (the classic gap: a whole tile edge missing
/// because one footprint's history filled the cap).
///
/// Whether that is an error depends on what the source claims:
///
/// - **Pinned** (`datetime` set): the user asserts one item exists for that
///   instant. More than one per footprint means the provider disagrees with the
///   configuration, and there is no correct way to serve it — an error.
/// - **Unpinned** (no `datetime`): the source has made no such claim. Time
///   series collections legitimately return several items per footprint, and
///   failing here would stop existing configs from booting. A warning, so the
///   operator can see it and pin the source if that is what they meant.
///
/// This distinction is not hypothetical: `data/configs/dev-postgres.toml`'s
/// `sentinel2` source (no `datetime`, `max_items = 25`, bbox over Europe)
/// returns 25 Earth Search items across 17 MGRS tiles, and a hard failure
/// would stop the server at startup.
///
/// Footprints are identified by [`footprint_id`]: the provider's grid code
/// when published, else a quantized bbox. Exact bbox equality was the previous
/// rule and it silently passed real time-series collections — see the
/// measurements on [`FootprintId`].
///
/// # Errors
///
/// Returns [`TileServerError::StacError`] only when the source is pinned and
/// duplicates were found.
fn validate_single_item_per_footprint(
    assets: &[StacAsset],
    collection: &str,
    datetime: Option<&str>,
) -> Result<FootprintReport> {
    let mut counts: std::collections::HashMap<FootprintId, usize> =
        std::collections::HashMap::with_capacity(assets.len());
    for asset in assets {
        *counts.entry(footprint_id(asset)).or_insert(0) += 1;
    }

    let Some((id, n)) = counts.iter().find(|(_, n)| **n > 1) else {
        return Ok(FootprintReport::Clean);
    };

    let Some(dt) = datetime else {
        // Unpinned: report, do not reject. Naming the count and the footprint
        // is what makes the warning actionable.
        return Ok(FootprintReport::Duplicates {
            message: format!(
                "query returns {n} items for one footprint ({id}); this looks like a \
                 time-series collection (collection '{collection}'). Serving it unpinned \
                 means an arbitrary subset of timesteps; set `datetime` to an instant to pin it"
            ),
        });
    };

    Err(TileServerError::StacError(format!(
        "query returns {n} items for one footprint ({id}); a pinned STAC source must return \
         exactly one item per footprint, but the provider appears to publish overlapping \
         items for one instant (collection '{collection}', datetime={dt})"
    )))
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
/// Same wire format as [`discover_assets`] but injects `bbox` and drops
/// the `limit` if the caller wants unbounded results.
///
/// # Errors
///
/// Returns [`TileServerError::StacError`] on HTTP or JSON failure.
pub async fn discover_assets_by_bbox(
    api_url: &str,
    collection: &str,
    asset_role: &str,
    max_items: usize,
    bbox: [f64; 4],
    datetime: Option<&str>,
) -> Result<Vec<StacAsset>> {
    discover_assets(
        api_url,
        collection,
        asset_role,
        max_items,
        Some(bbox),
        datetime,
    )
    .await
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
    let is_http = |s: &str| {
        let lower = s.trim_start().to_ascii_lowercase();
        lower.starts_with("https://") || lower.starts_with("http://")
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
        stac_bbox: template.stac_bbox,
        datetime: template.datetime.clone(),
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
        Ok(src) => src.get_tile(z, x, y).await,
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
    assets: &[StacAsset],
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
    let png = tokio::task::spawn_blocking(move || composite_rendered(method, rendered))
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
/// result as PNG. `None` when no tile decoded.
fn composite_rendered(
    mut method: Box<dyn crate::raster::mosaic::MosaicMethod>,
    rendered: Vec<(String, bytes::Bytes)>,
) -> Result<Option<Vec<u8>>> {
    for (asset_id, data) in rendered {
        let raster = match crate::raster::decode::from_bytes(&data) {
            Ok(r) => r,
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
    let Some(finalised) = method.finalize() else {
        return Ok(None);
    };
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
fn order_assets_for_method(
    assets: &[StacAsset],
    method: crate::config::PixelSelectionMethod,
) -> Vec<StacAsset> {
    use crate::config::PixelSelectionMethod;
    let mut out = assets.to_vec();
    if method == PixelSelectionMethod::LowestCloudCover {
        out.sort_by(|a, b| {
            let ak = a.cloud_cover.unwrap_or(f64::INFINITY);
            let bk = b.cloud_cover.unwrap_or(f64::INFINITY);
            ak.partial_cmp(&bk).unwrap_or(std::cmp::Ordering::Equal)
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
        let png = composite_rendered(method, rendered)
            .unwrap()
            .expect("the decodable asset is composited");
        let img = image::load_from_memory(&png).unwrap().to_rgba8();
        assert_eq!(img.dimensions(), (2, 2));
        assert_eq!(img.get_pixel(0, 0).0, [10, 20, 30, 255]);
    }

    #[test]
    fn composite_rendered_returns_none_when_nothing_decodes() {
        let method = crate::raster::mosaic::build(crate::config::PixelSelectionMethod::First);
        let rendered = vec![("broken".to_string(), bytes::Bytes::from_static(b"nope"))];
        assert!(composite_rendered(method, rendered).unwrap().is_none());
        let method = crate::raster::mosaic::build(crate::config::PixelSelectionMethod::First);
        assert!(composite_rendered(method, Vec::new()).unwrap().is_none());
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
        let assets = vec![
            make_asset_with_cloud_cover("a", Some(50.0)),
            make_asset_with_cloud_cover("b", Some(10.0)),
            make_asset_with_cloud_cover("c", Some(30.0)),
        ];
        let ordered = order_assets_for_method(&assets, crate::config::PixelSelectionMethod::First);
        assert_eq!(ordered[0].id, "a");
        assert_eq!(ordered[1].id, "b");
        assert_eq!(ordered[2].id, "c");
    }

    #[test]
    fn test_order_assets_for_method_lowest_cloud_cover_sorts() {
        let assets = vec![
            make_asset_with_cloud_cover("a", Some(50.0)),
            make_asset_with_cloud_cover("b", Some(10.0)),
            make_asset_with_cloud_cover("c", Some(30.0)),
        ];
        let ordered = order_assets_for_method(
            &assets,
            crate::config::PixelSelectionMethod::LowestCloudCover,
        );
        assert_eq!(ordered[0].id, "b");
        assert_eq!(ordered[1].id, "c");
        assert_eq!(ordered[2].id, "a");
    }

    #[test]
    fn test_order_assets_for_method_lowest_cloud_cover_missing_treated_as_worst() {
        let assets = vec![
            make_asset_with_cloud_cover("a", None),
            make_asset_with_cloud_cover("b", Some(20.0)),
            make_asset_with_cloud_cover("c", Some(5.0)),
        ];
        let ordered = order_assets_for_method(
            &assets,
            crate::config::PixelSelectionMethod::LowestCloudCover,
        );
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
    /// with one item, `/dupe/search` with two items over ONE footprint (the
    /// rejected shape), `/down/search` with a 500, `/odd/search` with JSON that
    /// is not an ItemCollection.
    async fn mock_api() -> (String, Requests) {
        use axum::{Json, Router, http::StatusCode, routing::post};
        let requests: Requests = Arc::default();
        let log = |r: Requests| {
            move |Json(body): Json<serde_json::Value>| {
                r.lock().unwrap().push(body);
                async {}
            }
        };
        let two = requests.clone();
        let one = requests.clone();
        let app = Router::new()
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
            .route("/down/search", post(|| async { StatusCode::INTERNAL_SERVER_ERROR }))
            .route("/odd/search", post(|| async { Json(serde_json::json!({ "hello": 1 })) }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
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
            dynamic.api_url = format!("{base}/down");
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

    /// The message a duplicate footprint produces, whichever way it is
    /// reported. Unpinned returns it as a warning; pinned as an error.
    fn duplicate_message(assets: &[StacAsset], collection: &str, dt: Option<&str>) -> String {
        match validate_single_item_per_footprint(assets, collection, dt) {
            Ok(FootprintReport::Clean) => panic!("expected duplicates, got a clean report"),
            Ok(FootprintReport::Duplicates { message }) => message,
            Err(e) => e.to_string(),
        }
    }

    #[test]
    fn multiplicity_unpinned_warns_instead_of_failing() {
        // An unpinned source must NOT stop the server: existing configs rely on
        // this. It still surfaces the problem, loudly.
        let bbox = [-122.5, 37.7, -122.3, 37.9];
        let assets = vec![asset_at("a", bbox), asset_at("b", bbox)];
        let report = validate_single_item_per_footprint(&assets, "sentinel", None)
            .expect("an unpinned source must never fail the startup check");
        let FootprintReport::Duplicates { message } = report else {
            panic!("expected a duplicate report");
        };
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
            Ok(FootprintReport::Clean)
        ));
    }

    #[test]
    fn multiplicity_allows_empty_result() {
        // Ocean bboxes are legitimately empty; nothing to report.
        assert!(matches!(
            validate_single_item_per_footprint(&[], "sentinel", None),
            Ok(FootprintReport::Clean)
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
            Ok(FootprintReport::Clean)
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
            Ok(FootprintReport::Duplicates { .. })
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
            Ok(FootprintReport::Clean)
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
            Ok(FootprintReport::Duplicates { .. })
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
            Ok(FootprintReport::Clean)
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
            Ok(FootprintReport::Duplicates { .. })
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
                Ok(FootprintReport::Duplicates { .. })
            ),
            "an unpinned source must warn, never fail, so existing configs keep booting"
        );

        // The same data pinned *is* an error: the user asserted one item.
        assert!(
            validate_single_item_per_footprint(
                &assets,
                "sentinel-2-l2a",
                Some("2024-06-01T00:00:00Z")
            )
            .is_err(),
            "a pinned source that returns duplicates is a configuration error"
        );
    }

    #[test]
    fn multiplicity_pinned_message_blames_the_provider() {
        let bbox = [-122.5, 37.7, -122.3, 37.9];
        let assets = vec![asset_at("a", bbox), asset_at("b", bbox)];
        let Err(e) =
            validate_single_item_per_footprint(&assets, "sentinel", Some("2024-01-01T00:00:00Z"))
        else {
            panic!("a pinned source must fail when the provider returns duplicates");
        };
        let err = e.to_string();
        assert!(err.contains("overlapping items for one instant"), "{err}");
        // The pinned path must not tell the user to set what they already set.
        assert!(!err.contains("set `datetime`"), "{err}");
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

    #[tokio::test]
    async fn new_boots_an_unpinned_time_series_but_rejects_a_pinned_one() {
        // Two items over one footprint, exercised through the real
        // construction path. Unpinned it must BOOT — existing configs (notably
        // `dev-postgres.toml`'s `sentinel2`) return duplicates and must keep
        // starting. Pinned it must fail: the user asserted one item.
        let (base, _) = mock_api().await;
        let api = format!("{base}/dupe");

        assert!(
            StacSource::new(&config(&api, false)).await.is_ok(),
            "an unpinned source with duplicate footprints must still start"
        );

        let pinned: SourceConfig = toml::from_str(&format!(
            "id = \"s2\"\ntype = \"stac\"\npath = \"{api}\"\ncollection = \"sentinel\"\n\
             asset_role = \"visual\"\nmax_items = 7\ndynamic = false\n\
             datetime = \"2024-06-01T00:00:00Z\"\n"
        ))
        .unwrap();
        let err = StacSource::new(&pinned).await.err().unwrap().to_string();
        assert!(err.contains("one item per footprint"), "{err}");
        assert!(err.contains("overlapping items for one instant"), "{err}");
        assert!(err.contains("source 's2'"), "{err}");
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
}

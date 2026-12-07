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
    /// Upper bound on items inspected per tile.
    max_items: usize,
    /// Hard cap on assets opened and rendered per tile (0 = unlimited).
    mosaic_max_assets: usize,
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

        let assets =
            discover_assets(api_url, collection, asset_role, max_items, config.stac_bbox).await?;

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
                max_items,
                mosaic_max_assets: config.mosaic_max_assets,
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
        let assets = match discover_assets_by_bbox(
            &cfg.api_url,
            &cfg.collection,
            &cfg.asset_role,
            cfg.max_items,
            bbox,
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
                return render_single_asset(&assets[kept[0]], &cfg.template, z, x, y).await;
            }
            // Ranking yields indices, so neither this path nor `composite_mosaic`
            // has to clone the kept assets.
            let capped: Vec<&StacAsset> = kept.iter().map(|&i| &assets[i]).collect();
            return composite_mosaic(&capped, &cfg.template, z, x, y).await;
        }

        if assets.len() == 1 {
            return render_single_asset(&assets[0], &cfg.template, z, x, y).await;
        }

        let all: Vec<&StacAsset> = assets.iter().collect();
        composite_mosaic(&all, &cfg.template, z, x, y).await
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
) -> Result<Vec<StacAsset>> {
    let mut search_body = serde_json::json!({
        "collections": [collection],
        "limit": max_items
    });
    if let Some(b) = bbox {
        search_body["bbox"] = serde_json::json!(b);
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

/// Select up to `max` assets for a tile, most-relevant-first.
///
/// Used by the mosaic fan-out cap to keep a low-zoom tile's live COG handles
/// bounded (see [`SourceConfig::mosaic_max_assets`]). Ranking is deliberately
/// simple and local -- no extra network calls:
///
/// 1. Drop assets whose footprint does not intersect the tile at all (a STAC
///    bbox search can return an item whose *declared* bbox only grazes the
///    tile).
/// 2. Sort by the area of the asset's intersection with the tile, descending:
///    the contributors that cover most of the tile win, so the composite is
///    as complete as it can be within the cap.
/// 3. Break ties by the input order (which already reflects the collection's
///    own ranking / pixel-selection priority), so a deterministic choice is
///    made and the highest-priority contributor is preferred.
///
/// If no asset intersects (which should not happen for a bbox-matched result
/// set), fall back to the first `max` assets in input order so a tile is never
/// rendered empty purely because of this filter.
#[must_use]
fn rank_assets_for_tile(assets: &[StacAsset], tile_bbox: [f64; 4], max: usize) -> Vec<usize> {
    let mut scored: Vec<(f64, usize)> = assets
        .iter()
        .enumerate()
        .map(|(i, a)| (bbox_intersection_area(a.bbox, tile_bbox), i))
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
fn select_assets_for_cap(assets: &[StacAsset], tile_bbox: [f64; 4], max: usize) -> Vec<usize> {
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
) -> Result<Vec<StacAsset>> {
    discover_assets(api_url, collection, asset_role, max_items, Some(bbox)).await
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
        mosaic_max_assets: template.mosaic_max_assets,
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
            },
            StacAsset {
                id: "b".to_string(),
                href: "https://example.com/b.tif".to_string(),
                bbox: [9.0, 19.0, 12.0, 22.0],
                title: "B".to_string(),
                datetime: None,
                cloud_cover: None,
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
            },
            StacAsset {
                id: "east".to_string(),
                href: "https://example.com/e.tif".to_string(),
                bbox: [5.0, 0.0, 10.0, 5.0],
                title: "East".to_string(),
                datetime: None,
                cloud_cover: None,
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
    use std::sync::Mutex;

    type Requests = Arc<Mutex<Vec<serde_json::Value>>>;

    fn item(id: &str, cloud: f64) -> serde_json::Value {
        let cog = format!(
            "{}/../../data/raster/test-rgb.cog.tif",
            env!("CARGO_MANIFEST_DIR")
        );
        serde_json::json!({
            "type": "Feature", "stac_version": "1.0.0", "id": id,
            "geometry": null, "bbox": [-122.5, 37.7, -122.3, 37.9],
            "properties": { "datetime": "2024-01-01T00:00:00Z", "eo:cloud_cover": cloud },
            "links": [],
            "assets": { "visual": { "href": cog, "type": "image/tiff; application=geotiff; profile=cloud-optimized", "roles": ["visual"] } }
        })
    }

    /// `/two/search` and `/one/search` answer with items, `/down/search`
    /// with a 500, `/odd/search` with JSON that is not an ItemCollection.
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
                        Json(serde_json::json!({
                            "type": "FeatureCollection",
                            "features": [item("a", 40.0), item("b", 5.0)]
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
        let assets = discover_assets(&api, "sentinel", "visual", 7, Some([1.0, 2.0, 3.0, 4.0]))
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
        let down = discover_assets(&format!("{base}/down"), "c", "visual", 1, None)
            .await
            .unwrap_err();
        assert!(down.to_string().contains("status 500"), "{down}");
        let odd = discover_assets(&format!("{base}/odd"), "c", "visual", 1, None)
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
        assert_eq!(source.metadata().bounds, Some([-122.5, 37.7, -122.3, 37.9]));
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

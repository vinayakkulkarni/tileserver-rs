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
    /// Page size for each STAC `/search` request (the `limit` sent on the wire).
    /// The total number of items fetched per tile is bounded by
    /// `max_total_items`, which may span several pages.
    max_items: usize,
    /// Upper bound on the TOTAL number of items fetched per tile across all
    /// pages. Bounds the number of remote COG opens a single tile can trigger.
    max_total_items: usize,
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
                // Unset means "one request": the cap is the page size. Only a
                // user who raises `max_total_items` above `max_items` opts
                // into pagination.
                max_total_items: config.max_total_items.unwrap_or(max_items),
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
            cfg.max_total_items,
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
    let client = stac_client()?;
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
) -> Result<Vec<StacAsset>> {
    let search_url = build_search_url(api_url);
    let client = stac_client()?;

    // Page size: at least 1, never more than the total cap.
    let page_size = max_items.max(1).min(max_total_items.max(1));

    // The body of the first request. It is also the base a `merge: true` next
    // link is merged onto, and the body resent for POST `next` links that
    // carry an href but no body of their own.
    let initial_body = serde_json::json!({
        "collections": [collection],
        "bbox": bbox,
        "limit": page_size
    });

    let mut assets: Vec<StacAsset> = Vec::new();
    // `None` = first request; `Some(_)` = follow the previous `next` link.
    let mut next: Option<NextPage> = None;
    let mut pages = 0usize;
    // Guards against a `next` link that points back at a request already made
    // (some APIs echo an unchanged link). Any real cursor changes the payload.
    let mut seen: Vec<String> = Vec::new();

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

        let request = match &next {
            None => client.post(&search_url).json(&initial_body),
            Some(NextPage::Body { href, body, merge }) => {
                let payload = if *merge {
                    merge_bodies(&initial_body, body)
                } else {
                    body.clone()
                };
                // Post where the link says to; fall back to the catalog's
                // `/search` when it carries no href.
                client
                    .post(href.as_deref().unwrap_or(search_url.as_str()))
                    .json(&payload)
            }
            Some(NextPage::Href { href, method }) => {
                if *method == reqwest::Method::POST {
                    // A POST `next` link with an href but no body still needs a
                    // body: resend the search that produced it.
                    client
                        .request(method.clone(), href.as_str())
                        .json(&initial_body)
                } else {
                    client.request(method.clone(), href.as_str())
                }
            }
        }
        .header(
            reqwest::header::ACCEPT,
            "application/geo+json, application/json",
        );

        let response = request
            .send()
            .await
            .map_err(|e| TileServerError::StacError(format!("stac bbox search failed: {e}")))?;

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

        let body: serde_json::Value = response.json().await.map_err(|e| {
            TileServerError::StacError(format!("failed to parse stac response: {e}"))
        })?;

        let page_assets = extract_assets_from_item_collection(&body, asset_role)?;
        // Compare the RAW feature count to the page size. Counting assets after
        // the role filter makes a full page look short whenever some items lack
        // the requested `asset_role`, which would stop paging early.
        let raw_features = body
            .get("features")
            .and_then(|f| f.as_array())
            .map_or(0, Vec::len);
        assets.extend(page_assets);
        pages += 1;

        // Stop when the total cap is reached.
        if assets.len() >= max_total_items {
            assets.truncate(max_total_items);
            break;
        }
        // A short page means the collection is exhausted for this bbox.
        if raw_features < page_size {
            break;
        }

        let Some(upcoming) = next_page_request(&body) else {
            break;
        };
        // Refuse to repeat a request already sent: a `next` link that loops
        // back to the same href or body would otherwise never terminate.
        let signature = upcoming.signature();
        if seen.contains(&signature) {
            tracing::debug!(pages, "stac pagination repeated a request; stopping");
            break;
        }
        seen.push(signature);
        next = Some(upcoming);
    }

    Ok(assets)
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
                    "body:{merge}:{}:{}",
                    href.as_deref().unwrap_or_default(),
                    serde_json::to_string(body).unwrap_or_default()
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
        // Stays `None` when unset: this is a template that may itself be
        // resolved later, so resolving `max_items` here would silently turn an
        // opt-out into an opt-in.
        max_total_items: template.max_total_items,
        stac_bbox: template.stac_bbox,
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
    ///
    /// `/pages/search` serves two pages linked by a POST-style `body.token`;
    /// `/fail2/search` serves page one and then fails, to exercise the
    /// partial-result path.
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

        let assets = discover_assets_by_bbox(&api, "sentinel", "visual", 2, 64, [0.0; 4])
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

    #[tokio::test]
    async fn pagination_stops_at_max_total_items() {
        let (base, requests) = mock_api().await;
        let api = format!("{base}/pages");

        // Page size 2, but the cap is 3: page two must be truncated.
        let assets = discover_assets_by_bbox(&api, "sentinel", "visual", 2, 3, [0.0; 4])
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
        let assets = discover_assets_by_bbox(&api, "sentinel", "visual", 2, 64, [0.0; 4])
            .await
            .unwrap();

        assert_eq!(assets.len(), 2, "page one survives a later failure");
        assert_eq!(requests.lock().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn pagination_first_page_failure_is_fatal() {
        let (base, _) = mock_api().await;
        let api = format!("{base}/down");

        let err = discover_assets_by_bbox(&api, "sentinel", "visual", 2, 64, [0.0; 4])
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
        let assets = discover_assets_by_bbox(&api, "sentinel", "visual", 7, 64, [0.0; 4])
            .await
            .unwrap();

        assert_eq!(assets.len(), 2);
        assert_eq!(requests.lock().unwrap().len(), 1);
    }
}

//! Coalesced STAC bbox-search cache.
//!
//! A dynamic STAC source issues one `/search` per requested tile. A single
//! map viewport is tens of tiles, so a fast pan or zoom-out fires a burst of
//! concurrent searches at the upstream API. Real endpoints treat that as abuse
//! and start refusing connections: every tile in the viewport then stalls
//! through its retries and the browser reports the service as unreachable.
//!
//! This module collapses that burst. Searches are keyed by the parameters that
//! change the upstream result (see [`SearchScope`]) plus the bbox, and:
//!
//! - **Single-flight**: concurrent callers for the same key await one in-flight
//!   upstream request instead of each issuing their own.
//! - **Short TTL**: a completed result is reused for a brief window, so a
//!   pan/zoom burst that straddles the request boundary still costs one call.
//!
//! Both are provided by [`moka::future::Cache::try_get_with`] rather than a
//! hand-rolled entry map. That is deliberate: moka's single-flight is
//! *cancellation-safe*. If the leader future is dropped (the client cancels the
//! tile request), moka's waiter guard marks the waiter aborted and a blocked
//! follower retries from the beginning, becoming the new leader. A hand-rolled
//! implementation has to reproduce that correctly or followers hang forever.
//!
//! # Two kinds of key
//!
//! A tile that is smaller than one grid cell ([`STAC_BBOX_KEY_GRID`]) shares
//! its cell with its neighbours, so the caller searches the whole cell
//! ([`grid_aligned_bbox`]) once and each tile then keeps the assets that touch
//! it. That is only correct when the cell result is complete
//! ([`SearchOutcome::complete`]): a result that the item limit cut off can miss
//! the items one tile needs. For such a source the caller searches the exact
//! tile bbox instead. The cache remembers for a while what the cell searches
//! of each source showed ([`SearchCache::cells_are_complete`]), so a source
//! whose cells are always cut off does not pay for cell searches.
//!
//! The cache is process-global and bounded by entry count and TTL. It holds
//! only the discovered asset list (stable metadata), never tile pixels, and a
//! hit hands out an `Arc`, so reuse copies nothing.
//!
//! # Errors are not cached
//!
//! `try_get_with` shares an error with the callers already waiting on that
//! in-flight attempt, but does not store it. A subsequent caller retries
//! upstream. That is the intended behaviour for transient STAC failures: a
//! single 502 should not be served from cache for the rest of the TTL window.

use std::fmt;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use moka::future::Cache;

use super::stac::StacAsset;
use crate::error::TileServerError;

/// How long a completed bbox search stays reusable.
///
/// Long enough to absorb the burst from one viewport settling (a pan/zoom
/// fires its tiles within ~1-2 s), short enough that a genuinely new area is
/// fetched on the next interaction. Ten seconds is deliberately modest: STAC
/// catalogues change slowly, and the cost of a rare stale refresh is one extra
/// upstream call, whereas the cost of no coalescing is the burst we are fixing.
const DEFAULT_TTL_SECONDS: u64 = 10;

/// Hard ceiling on cache entries. Keys are per-bbox; a long session across a
/// wide area would otherwise grow the cache without bound. Tiny compared to the
/// tile cache — each entry is a handful of asset metadata records.
const DEFAULT_MAX_ENTRIES: u64 = 512;

/// How long the cache remembers whether a source's cell searches are
/// complete.
///
/// A cut-off cell search is wasted work, because the tile then needs an exact
/// search as well. While the cache knows that a source's cells are cut off (an
/// unpinned time series holds more items per cell than any limit), its tiles
/// skip the cell search. After this period the source is checked again.
const CELL_STATE_SECONDS: u64 = 300;

/// Upper bound on remembered sources. One entry per distinct source query.
const CELL_STATE_MAX_ENTRIES: u64 = 256;

/// Size of the grid cell that small tiles share one search for, in degrees.
///
/// A tile narrower than this (z13 and above) shares the cell with its
/// neighbours. A wider tile gets no benefit from a cell search, so it is
/// searched by its exact bbox.
pub const STAC_BBOX_KEY_GRID: f64 = 0.05;

/// The parameters of one source's catalogue query, without the bbox.
///
/// Every field changes the upstream result, so every field is part of the
/// cache key: two sources that differ in any of them never share an entry.
///
/// Build it once per source and clone it per tile. The variable-length parts
/// are `Arc<str>`, so a clone is a few pointer bumps and no allocation.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SearchScope {
    api_url: Arc<str>,
    collection: Arc<str>,
    asset_role: Arc<str>,
    max_items: usize,
    max_total_items: usize,
    datetime: Option<Arc<str>>,
}

impl SearchScope {
    /// Describe a source's catalogue query.
    #[must_use]
    pub fn new(
        api_url: &str,
        collection: &str,
        asset_role: &str,
        max_items: usize,
        max_total_items: usize,
    ) -> Self {
        Self {
            api_url: Arc::from(api_url),
            collection: Arc::from(collection),
            asset_role: Arc::from(asset_role),
            max_items,
            max_total_items,
            datetime: None,
        }
    }

    /// Limit every search to one instant (the STAC `datetime` parameter).
    /// `None` leaves the query without a time filter.
    #[must_use]
    pub fn pinned_to(mut self, datetime: Option<&str>) -> Self {
        self.datetime = datetime.map(Arc::from);
        self
    }

    /// The instant every search is limited to, if any.
    #[must_use]
    pub fn datetime(&self) -> Option<&str> {
        self.datetime.as_deref()
    }

    /// STAC API root URL.
    #[must_use]
    pub fn api_url(&self) -> &str {
        &self.api_url
    }

    /// Collection id.
    #[must_use]
    pub fn collection(&self) -> &str {
        &self.collection
    }

    /// Asset role to pick from each item.
    #[must_use]
    pub fn asset_role(&self) -> &str {
        &self.asset_role
    }

    /// Page size of one request.
    #[must_use]
    pub fn max_items(&self) -> usize {
        self.max_items
    }

    /// Upper bound on items across all pages.
    #[must_use]
    pub fn max_total_items(&self) -> usize {
        self.max_total_items
    }
}

/// Identity of one upstream bbox search: a [`SearchScope`] and a bbox.
///
/// A struct, not a `format!`-built `String`: this is constructed on every tile
/// request, and the bbox is compared as raw bits rather than parsed back out
/// of text.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct SearchKey {
    scope: SearchScope,
    /// `[west, south, east, north]`, each as `f64::to_bits`.
    bbox_bits: [u64; 4],
}

impl SearchKey {
    /// Build the key for a search of exactly `bbox`.
    ///
    /// The bbox is used as given. To share a search between the tiles of one
    /// grid cell, pass the box from [`grid_aligned_bbox`] here and send that
    /// same box upstream.
    #[must_use]
    pub fn new(scope: &SearchScope, bbox: [f64; 4]) -> Self {
        Self {
            scope: scope.clone(),
            bbox_bits: bbox.map(bits),
        }
    }
}

impl fmt::Debug for SearchKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SearchKey")
            .field("scope", &self.scope)
            .field("bbox", &self.bbox_bits.map(f64::from_bits))
            .finish()
    }
}

/// The result of one upstream bbox search.
#[derive(Debug)]
pub struct SearchOutcome {
    /// Assets in the order the catalogue returned them.
    pub assets: Vec<StacAsset>,
    /// `true` when the catalogue has no more items for the bbox than
    /// `assets` holds. `false` when the item limit, the page limit, the time
    /// budget or a failed page cut the result off, or when that is not known.
    pub complete: bool,
}

/// Align a bbox outward to the search grid.
///
/// West and south move **down** (`floor`), east and north move **up**
/// (`ceil`). The aligned box therefore always *contains* the input, so a
/// search run on it cannot drop an asset that touches the original edge.
/// `round` would be wrong here: it can move an edge inward and lose an asset
/// that only covers the strip between the tile's bbox and the rounded edge.
///
/// Non-finite values are passed through untouched; [`bits`] collapses them.
#[must_use]
pub fn grid_aligned_bbox(bbox: [f64; 4]) -> [f64; 4] {
    if !bbox.iter().all(|v| v.is_finite()) {
        return bbox;
    }
    let snap = |v: f64, up: bool| {
        let cells = v / STAC_BBOX_KEY_GRID;
        let cells = if up { cells.ceil() } else { cells.floor() };
        cells * STAC_BBOX_KEY_GRID
    };
    [
        snap(bbox[0], false),
        snap(bbox[1], false),
        snap(bbox[2], true),
        snap(bbox[3], true),
    ]
}

/// Whether a bbox is small enough to share a grid cell with its neighbours.
///
/// A box at least one cell wide or tall aligns to a box that is nearly its
/// own, which no other tile shares, so a cell search would gain nothing.
#[must_use]
pub fn shares_a_grid_cell(bbox: [f64; 4]) -> bool {
    bbox.iter().all(|v| v.is_finite())
        && bbox[2] - bbox[0] < STAC_BBOX_KEY_GRID
        && bbox[3] - bbox[1] < STAC_BBOX_KEY_GRID
}

/// Bits of a bbox coordinate, for the key.
///
/// `to_bits` makes two details load-bearing, so both are handled here rather
/// than left to chance:
///
/// - `-0.0` and `0.0` are numerically equal but have different bit patterns,
///   so they would hash to separate keys. Both normalize to `0.0`.
/// - Non-finite input (a malformed bbox) would otherwise produce a distinct
///   key per NaN payload. All non-finite values collapse to one sentinel so a
///   bad bbox cannot spray entries across the cache.
fn bits(v: f64) -> u64 {
    if !v.is_finite() {
        return u64::MAX;
    }
    (v + 0.0).to_bits()
}

/// Process-global cache of coalesced STAC bbox searches.
#[derive(Clone)]
pub struct SearchCache {
    searches: Cache<SearchKey, Arc<SearchOutcome>>,
    /// Per source: whether its last cell search was complete.
    cells: Cache<SearchScope, bool>,
}

static GLOBAL: OnceLock<SearchCache> = OnceLock::new();

/// Access the process-global [`SearchCache`].
#[must_use]
pub fn global() -> &'static SearchCache {
    GLOBAL.get_or_init(SearchCache::default)
}

impl Default for SearchCache {
    fn default() -> Self {
        Self::new(
            Duration::from_secs(DEFAULT_TTL_SECONDS),
            DEFAULT_MAX_ENTRIES,
        )
    }
}

impl SearchCache {
    pub(crate) fn new(ttl: Duration, max_entries: u64) -> Self {
        Self {
            searches: Cache::builder()
                .max_capacity(max_entries)
                .time_to_live(ttl)
                .build(),
            cells: Cache::builder()
                .max_capacity(CELL_STATE_MAX_ENTRIES)
                .time_to_live(Duration::from_secs(CELL_STATE_SECONDS))
                .build(),
        }
    }

    /// Return a cached/coalesced result for `key`, or run `search` to produce
    /// one.
    ///
    /// Only the **first** caller for a given key runs `search`; every caller
    /// that arrives while it is in flight awaits the same outcome. A completed
    /// outcome is served from cache until the TTL elapses. An error is shared
    /// with those in-flight waiters but not cached — see the module docs.
    ///
    /// Cancellation is handled by moka: if the leading future is dropped, a
    /// waiting follower takes over instead of hanging.
    ///
    /// # Errors
    ///
    /// Returns the shared [`TileServerError`] from the upstream search.
    pub async fn get_or_search<F, Fut>(
        &self,
        key: SearchKey,
        search: F,
    ) -> std::result::Result<Arc<SearchOutcome>, Arc<TileServerError>>
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = std::result::Result<SearchOutcome, TileServerError>>,
    {
        let search = search();
        self.searches
            .try_get_with(key, async move { search.await.map(Arc::new) })
            .await
    }

    /// What the cell searches of this source showed: `Some(true)` when the
    /// last one was complete, `Some(false)` when it was cut off, and `None`
    /// when no cell search finished in the last few minutes.
    pub async fn cells_are_complete(&self, scope: &SearchScope) -> Option<bool> {
        self.cells.get(scope).await
    }

    /// Record whether a cell search of this source was complete.
    ///
    /// An unchanged value is not written again, so the entry expires a fixed
    /// time after it was first seen and the source is then checked afresh.
    pub async fn record_cell_search(&self, scope: &SearchScope, complete: bool) {
        if self.cells.get(scope).await != Some(complete) {
            self.cells.insert(scope.clone(), complete).await;
        }
    }

    /// Number of cached searches. Test helper.
    #[must_use]
    pub fn len(&self) -> usize {
        usize::try_from(self.searches.entry_count()).unwrap_or(usize::MAX)
    }

    /// Whether the cache holds no searches. Test helper.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Remove every entry, so tests do not observe each other. Test helper.
    pub fn clear(&self) {
        self.searches.invalidate_all();
        self.cells.invalidate_all();
    }

    /// Let moka finish outstanding bookkeeping (eviction, insertion). Test
    /// helper: `entry_count` is an estimate until pending tasks run.
    pub async fn settle(&self) {
        self.searches.run_pending_tasks().await;
        self.cells.run_pending_tasks().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::time::timeout;

    fn asset(id: &str) -> StacAsset {
        StacAsset {
            id: id.to_string(),
            href: format!("https://example.invalid/{id}.tif"),
            bbox: [0.0, 0.0, 1.0, 1.0],
            title: id.to_string(),
            datetime: None,
            cloud_cover: None,
            grid_code: None,
        }
    }

    fn found(id: &str) -> SearchOutcome {
        SearchOutcome {
            assets: vec![asset(id)],
            complete: true,
        }
    }

    fn scope(api: &str) -> SearchScope {
        SearchScope::new(api, "c", "visual", 10, 10)
    }

    fn key(k: &str) -> SearchKey {
        SearchKey::new(&scope(k), [0.0, 0.0, 1.0, 1.0])
    }

    /// The property a hand-rolled single-flight got wrong: if the leader is
    /// dropped mid-flight, a follower must still get an answer.
    #[tokio::test]
    async fn dropped_leader_does_not_strand_followers() {
        let cache = SearchCache::new(Duration::from_secs(10), 64);

        let leader = tokio::spawn({
            let cache = cache.clone();
            async move {
                cache
                    .get_or_search(key("k"), || async {
                        tokio::time::sleep(Duration::from_secs(3600)).await;
                        Ok(found("leader"))
                    })
                    .await
            }
        });

        tokio::time::sleep(Duration::from_millis(50)).await;
        leader.abort();
        let _ = leader.await;

        let follower = timeout(
            Duration::from_secs(5),
            cache.get_or_search(key("k"), || async { Ok(found("follower")) }),
        )
        .await;

        let result = follower.expect("follower must not hang after the leader is dropped");
        assert_eq!(
            result.expect("follower should succeed").assets[0].id,
            "follower"
        );
    }

    #[tokio::test]
    async fn single_flight_collapses_concurrent_callers() {
        let cache = SearchCache::new(Duration::from_secs(10), 64);
        let calls = Arc::new(AtomicUsize::new(0));

        let mut handles = Vec::new();
        for _ in 0..16 {
            let cache = cache.clone();
            let calls = Arc::clone(&calls);
            handles.push(async move {
                cache
                    .get_or_search(key("k"), || async move {
                        calls.fetch_add(1, Ordering::SeqCst);
                        tokio::time::sleep(Duration::from_millis(50)).await;
                        Ok(found("a"))
                    })
                    .await
            });
        }
        let results = futures::future::join_all(handles).await;

        assert_eq!(
            calls.load(Ordering::SeqCst),
            1,
            "16 concurrent callers must issue exactly one upstream search"
        );
        for r in results {
            assert_eq!(r.expect("all succeed").assets.len(), 1);
        }
    }

    #[tokio::test]
    async fn completed_result_is_reused_within_ttl() {
        let cache = SearchCache::new(Duration::from_secs(10), 64);
        let calls = Arc::new(AtomicUsize::new(0));

        for _ in 0..3 {
            let calls = Arc::clone(&calls);
            cache
                .get_or_search(key("k"), || async move {
                    calls.fetch_add(1, Ordering::SeqCst);
                    Ok(found("a"))
                })
                .await
                .expect("ok");
        }
        assert_eq!(calls.load(Ordering::SeqCst), 1, "TTL reuse must serve all");
    }

    /// A hit hands out the stored value, not a copy of the asset list.
    #[tokio::test]
    async fn a_hit_shares_the_stored_result() {
        let cache = SearchCache::new(Duration::from_secs(10), 64);
        let first = cache
            .get_or_search(key("k"), || async { Ok(found("a")) })
            .await
            .expect("ok");
        let second = cache
            .get_or_search(key("k"), || async { Ok(found("never-run")) })
            .await
            .expect("ok");
        assert!(Arc::ptr_eq(&first, &second));
    }

    #[tokio::test]
    async fn expired_entry_is_refetched() {
        let cache = SearchCache::new(Duration::from_millis(1), 64);
        let calls = Arc::new(AtomicUsize::new(0));

        for _ in 0..2 {
            let calls = Arc::clone(&calls);
            cache
                .get_or_search(key("k"), || async move {
                    calls.fetch_add(1, Ordering::SeqCst);
                    Ok(found("a"))
                })
                .await
                .expect("ok");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(
            calls.load(Ordering::SeqCst),
            2,
            "a stale entry must be refetched"
        );
    }

    #[tokio::test]
    async fn error_is_shared_with_waiters_but_not_cached() {
        let cache = SearchCache::new(Duration::from_secs(10), 64);
        let calls = Arc::new(AtomicUsize::new(0));

        let mut handles = Vec::new();
        for _ in 0..5 {
            let cache = cache.clone();
            let calls = Arc::clone(&calls);
            handles.push(async move {
                cache
                    .get_or_search(key("k"), || async move {
                        calls.fetch_add(1, Ordering::SeqCst);
                        tokio::time::sleep(Duration::from_millis(20)).await;
                        Err(TileServerError::StacError("boom".to_string()))
                    })
                    .await
            });
        }
        let results = futures::future::join_all(handles).await;

        assert_eq!(calls.load(Ordering::SeqCst), 1, "one upstream attempt");
        for r in results {
            let err = r.expect_err("every coalesced caller sees the error");
            assert!(err.to_string().contains("boom"), "{err}");
        }

        cache
            .get_or_search(key("k"), || async {
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(found("recovered"))
            })
            .await
            .expect("a retry after an error should reach upstream");
        assert_eq!(
            calls.load(Ordering::SeqCst),
            2,
            "errors must not be served from cache"
        );
    }

    #[tokio::test]
    async fn distinct_keys_are_independent() {
        let cache = SearchCache::new(Duration::from_secs(10), 64);
        let calls = Arc::new(AtomicUsize::new(0));

        for k in ["a", "b", "a", "c"] {
            let cache = cache.clone();
            let calls = Arc::clone(&calls);
            let k = k.to_string();
            cache
                .get_or_search(key(&k), || async move {
                    calls.fetch_add(1, Ordering::SeqCst);
                    Ok(found(&k))
                })
                .await
                .expect("ok");
        }
        assert_eq!(calls.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn entry_ceiling_is_enforced() {
        let cache = SearchCache::new(Duration::from_secs(60), 4);
        for i in 0..64 {
            cache
                .get_or_search(key(&format!("k{i}")), || async { Ok(found("a")) })
                .await
                .expect("ok");
        }
        cache.settle().await;
        assert!(
            cache.len() <= 4,
            "entry ceiling must cap the cache, got {}",
            cache.len()
        );
    }

    /// Every parameter that changes the upstream result is part of the key.
    #[test]
    fn keys_differ_when_any_search_parameter_differs() {
        let bbox = [0.0, 0.0, 1.0, 1.0];
        let base = SearchKey::new(&SearchScope::new("api", "c", "visual", 10, 10), bbox);
        let same = SearchKey::new(&SearchScope::new("api", "c", "visual", 10, 10), bbox);
        assert_eq!(base, same);

        for other in [
            SearchScope::new("api2", "c", "visual", 10, 10),
            SearchScope::new("api", "c2", "visual", 10, 10),
            SearchScope::new("api", "c", "data", 10, 10),
            SearchScope::new("api", "c", "visual", 11, 11),
            SearchScope::new("api", "c", "visual", 10, 64),
        ] {
            assert_ne!(base, SearchKey::new(&other, bbox), "{other:?}");
        }
        assert_ne!(
            base,
            SearchKey::new(
                &SearchScope::new("api", "c", "visual", 10, 10),
                [0.0, 0.0, 1.0, 2.0]
            )
        );
    }

    #[test]
    fn negative_zero_and_zero_share_a_key() {
        let s = scope("api");
        let a = SearchKey::new(&s, [-0.0, -0.0, 0.0, 0.0]);
        let b = SearchKey::new(&s, [0.0, 0.0, -0.0, -0.0]);
        assert_eq!(a, b);
    }

    #[test]
    fn non_finite_bbox_does_not_panic_and_is_stable() {
        let s = scope("api");
        let a = SearchKey::new(&s, [f64::NAN, f64::INFINITY, 0.0, -1.0]);
        let b = SearchKey::new(&s, [f64::NAN, f64::INFINITY, 0.0, -1.0]);
        assert_eq!(a, b);
    }

    /// Values computed by hand: 13.96 / 0.05 = 279.2 -> cell 279 -> 13.95;
    /// 13.98 / 0.05 = 279.6 -> cell 280 -> 14.00; 44.06 -> 44.05; 44.08 -> 44.10.
    #[test]
    fn grid_aligned_bbox_grows_to_the_cell_that_contains_it() {
        let aligned = grid_aligned_bbox([13.96, 44.06, 13.98, 44.08]);
        for (got, want) in aligned.iter().zip([13.95, 44.05, 14.0, 44.1]) {
            assert!((got - want).abs() < 1e-9, "{aligned:?}");
        }
        assert_eq!(
            grid_aligned_bbox(aligned),
            aligned,
            "aligning twice changes nothing"
        );

        let west = grid_aligned_bbox([-104.99, 39.74, -104.97, 39.76]);
        for (got, want) in west.iter().zip([-105.0, 39.7, -104.95, 39.8]) {
            assert!((got - want).abs() < 1e-9, "{west:?}");
        }
    }

    #[test]
    fn only_a_bbox_smaller_than_one_cell_shares_a_cell() {
        assert!(shares_a_grid_cell([0.0, 0.0, 0.04, 0.04]));
        assert!(!shares_a_grid_cell([0.0, 0.0, 0.05, 0.04]), "one cell wide");
        assert!(!shares_a_grid_cell([0.0, 0.0, 0.04, 0.05]), "one cell tall");
        assert!(!shares_a_grid_cell([0.0, 0.0, 0.35, 0.35]), "a z10 tile");
        assert!(!shares_a_grid_cell([f64::NAN, 0.0, 0.01, 0.01]));
    }

    #[tokio::test]
    async fn cell_state_is_per_source_and_can_change() {
        let cache = SearchCache::new(Duration::from_secs(10), 64);
        let dense = scope("dense");
        let sparse = scope("sparse");
        assert_eq!(cache.cells_are_complete(&dense).await, None);

        cache.record_cell_search(&dense, false).await;
        cache.record_cell_search(&sparse, true).await;
        assert_eq!(cache.cells_are_complete(&dense).await, Some(false));
        assert_eq!(cache.cells_are_complete(&sparse).await, Some(true));

        cache.record_cell_search(&sparse, false).await;
        assert_eq!(cache.cells_are_complete(&sparse).await, Some(false));
    }
}

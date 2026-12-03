//! Coalesced STAC bbox-search cache.
//!
//! A dynamic STAC source issues one `/search` per requested tile. A single
//! map viewport is tens of tiles sharing a near-identical WGS-84 bbox, so a
//! fast pan or zoom-out fires a burst of concurrent searches at the upstream
//! API. Real endpoints treat that as abuse and start refusing connections:
//! every tile in the viewport then stalls through its retries and the browser
//! reports the service as unreachable.
//!
//! This module collapses that burst. Searches are keyed by the exact search
//! parameters (api, collection, role, caps, snapped bbox), and:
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
//! The cache is process-global and bounded by entry count and TTL. It holds
//! only the discovered asset list (stable metadata), never tile pixels, so its
//! footprint is small and its entries are cheap to clone.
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

/// Coarse grid the query bbox is snapped to before it becomes part of a key.
///
/// STAC search is a bbox query, so near-identical boxes return the same items.
/// Snapping to a coarse grid lets them share one upstream call. 0.05° is small
/// relative to a z10 tile (~0.35° wide) yet coarse enough to merge a cluster,
/// and it far exceeds the sub-metre differences between neighbouring tiles.
pub const STAC_BBOX_KEY_GRID: f64 = 0.05;

/// Identity of one upstream bbox search.
///
/// A struct, not a `format!`-built `String`: this is constructed on every tile
/// request, and formatting four floats plus three strings into a heap `String`
/// per tile is pure allocation churn. Here the variable-length parts are
/// `Arc<str>`, so cloning a key is a pointer bump, and the bbox is compared as
/// raw bits rather than parsed back out of text.
///
/// The fields are exactly the ones that change the upstream result: the API
/// root, collection, asset role, page cap, and the snapped bbox.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct SearchKey {
    api_url: Arc<str>,
    collection: Arc<str>,
    asset_role: Arc<str>,
    max_items: usize,
    /// Snapped `[west, south, east, north]`, each as `f64::to_bits`.
    bbox_bits: [u64; 4],
}

impl SearchKey {
    /// Build a key for a bbox search.
    ///
    /// The bbox is aligned outward via [`grid_aligned_bbox`], so the key
    /// identifies exactly the box the caller must send upstream. Callers go
    /// through [`grid_aligned_bbox`] themselves to obtain that box — the
    /// alignment is idempotent, so doing it twice is free and consistent.
    #[must_use]
    pub fn new(
        api_url: &str,
        collection: &str,
        asset_role: &str,
        max_items: usize,
        bbox: [f64; 4],
    ) -> Self {
        Self {
            api_url: Arc::from(api_url),
            collection: Arc::from(collection),
            asset_role: Arc::from(asset_role),
            max_items,
            bbox_bits: grid_aligned_bbox(bbox).map(bits),
        }
    }
}

impl fmt::Debug for SearchKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SearchKey")
            .field("api_url", &self.api_url)
            .field("collection", &self.collection)
            .field("asset_role", &self.asset_role)
            .field("max_items", &self.max_items)
            .field("bbox", &self.bbox_bits.map(f64::from_bits))
            .finish()
    }
}

/// Align a bbox outward to the search grid.
///
/// West and south move **down** (`floor`), east and north move **up**
/// (`ceil`). The aligned box therefore always *contains* the input, so a
/// search run on it cannot drop an asset that touches the original edge.
/// `round` would be wrong here: it can move an edge inward and lose an asset
/// that only covers the strip between the tile's bbox and the rounded edge.
///
/// This is the single definition of "which bbox does a key stand for". The
/// key and the upstream query must both use it — see
/// [`SearchKey::new`] and `discover_assets_by_bbox`. Snapping only in the key
/// (the previous behaviour) let one tile's result serve a neighbour, because
/// at z13+ a tile is smaller than one grid cell and neighbours share a key.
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

/// Bits of an already-grid-aligned coordinate.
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
    // `+ 0.0` turns `-0.0` into `0.0` without disturbing any other value.
    (v + 0.0).to_bits()
}

/// Process-global cache of coalesced STAC bbox searches.
#[derive(Clone)]
pub struct SearchCache {
    cache: Cache<SearchKey, Vec<StacAsset>>,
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
    fn new(ttl: Duration, max_entries: u64) -> Self {
        Self {
            cache: Cache::builder()
                .max_capacity(max_entries)
                .time_to_live(ttl)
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
    ) -> std::result::Result<Vec<StacAsset>, Arc<TileServerError>>
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = std::result::Result<Vec<StacAsset>, TileServerError>>,
    {
        self.cache.try_get_with(key, search()).await
    }

    /// Number of cached entries. Test helper.
    #[must_use]
    pub fn len(&self) -> usize {
        usize::try_from(self.cache.entry_count()).unwrap_or(usize::MAX)
    }

    /// Whether the cache holds no entries. Test helper.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Remove every entry, so tests do not observe each other. Test helper.
    pub fn clear(&self) {
        self.cache.invalidate_all();
    }

    /// Let moka finish outstanding bookkeeping (eviction, insertion). Test
    /// helper: `entry_count` is an estimate until pending tasks run.
    pub async fn settle(&self) {
        self.cache.run_pending_tasks().await;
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
        }
    }

    fn key(k: &str) -> SearchKey {
        SearchKey::new(k, "c", "visual", 10, [0.0, 0.0, 1.0, 1.0])
    }

    /// A follower must never be left waiting on a leader that was dropped.
    ///
    /// This is the regression test for the cancellation bug: the old
    /// hand-rolled version kept a `broadcast` sender inside the abandoned
    /// entry, so `recv().await` never returned and the follower hung for the
    /// lifetime of the process. The timeout makes a regression fail loudly
    /// instead of wedging the test suite.
    #[tokio::test]
    async fn dropped_leader_does_not_strand_followers() {
        let cache = SearchCache::new(Duration::from_secs(10), 64);

        // Start a leader whose init future will never finish on its own.
        let leader = tokio::spawn({
            let cache = cache.clone();
            async move {
                cache
                    .get_or_search(key("k"), || async {
                        tokio::time::sleep(Duration::from_secs(3600)).await;
                        Ok(vec![asset("leader")])
                    })
                    .await
            }
        });

        // Let the leader register its waiter before cancelling it.
        tokio::time::sleep(Duration::from_millis(50)).await;
        leader.abort();
        let _ = leader.await;

        // A follower arriving after the abort must complete. moka hands
        // leadership over rather than leaving a dead waiter behind.
        let follower = timeout(
            Duration::from_secs(5),
            cache.get_or_search(key("k"), || async { Ok(vec![asset("follower")]) }),
        )
        .await;

        let result = follower.expect("follower must not hang after the leader is dropped");
        assert_eq!(result.expect("follower should succeed").len(), 1);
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
                        // Give followers time to join while this is in flight.
                        tokio::time::sleep(Duration::from_millis(50)).await;
                        Ok(vec![asset("a")])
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
            assert_eq!(r.expect("all succeed").len(), 1);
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
                    Ok(vec![asset("a")])
                })
                .await
                .expect("ok");
        }
        assert_eq!(calls.load(Ordering::SeqCst), 1, "TTL reuse must serve all");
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
                    Ok(vec![asset("a")])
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

        // A burst of concurrent callers: one upstream attempt, and every
        // waiter sees the error.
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

        // But the error is NOT cached: a later caller retries upstream. A
        // transient failure must not poison the key for the whole TTL.
        cache
            .get_or_search(key("k"), || async {
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(vec![asset("recovered")])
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
                    Ok(vec![asset(&k)])
                })
                .await
                .expect("ok");
        }
        // a, b, c distinct; the second "a" is a TTL hit.
        assert_eq!(calls.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn entry_ceiling_is_enforced() {
        let cache = SearchCache::new(Duration::from_secs(60), 4);
        for i in 0..64 {
            cache
                .get_or_search(key(&format!("k{i}")), || async { Ok(vec![asset("a")]) })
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

    #[test]
    fn snapped_negative_zero_and_zero_share_a_key() {
        // `to_bits` distinguishes -0.0 from 0.0; the key must not.
        let a = SearchKey::new("api", "c", "r", 10, [-0.0, -0.0, 0.0, 0.0]);
        let b = SearchKey::new("api", "c", "r", 10, [0.0, 0.0, -0.0, -0.0]);
        assert_eq!(a, b);
    }

    #[test]
    fn non_finite_bbox_does_not_panic_and_is_stable() {
        // A malformed bbox must produce a usable key, not a panic, and the
        // same malformed input must key identically each time.
        let a = SearchKey::new("api", "c", "r", 10, [f64::NAN, f64::INFINITY, 0.0, -1.0]);
        let b = SearchKey::new("api", "c", "r", 10, [f64::NAN, f64::INFINITY, 0.0, -1.0]);
        assert_eq!(a, b);
    }

    #[test]
    fn bbox_is_snapped_to_the_grid() {
        // Two boxes inside the same 0.05° cell must share a key.
        let a = SearchKey::new("api", "c", "r", 10, [14.001, 49.901, 14.049, 49.949]);
        let b = SearchKey::new("api", "c", "r", 10, [14.002, 49.902, 14.048, 49.948]);
        assert_eq!(a, b);
    }

    #[test]
    fn differing_parameters_produce_different_keys() {
        let base = SearchKey::new("api", "c", "r", 10, [0.0, 0.0, 1.0, 1.0]);
        assert_ne!(
            base,
            SearchKey::new("other", "c", "r", 10, [0.0, 0.0, 1.0, 1.0])
        );
        assert_ne!(
            base,
            SearchKey::new("api", "c2", "r", 10, [0.0, 0.0, 1.0, 1.0])
        );
        assert_ne!(
            base,
            SearchKey::new("api", "c", "r2", 10, [0.0, 0.0, 1.0, 1.0])
        );
        assert_ne!(
            base,
            SearchKey::new("api", "c", "r", 11, [0.0, 0.0, 1.0, 1.0])
        );
        assert_ne!(
            base,
            SearchKey::new("api", "c", "r", 10, [0.0, 0.0, 1.0, 2.0])
        );
    }
}

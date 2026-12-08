//! Source manager for loading, querying, and hot-reloading tile sources.

use std::collections::HashMap;
use std::sync::Arc;

#[cfg(feature = "postgres")]
use crate::config::PostgresConfig;
#[cfg(feature = "raster")]
use crate::config::ResamplingMethod;
use crate::config::{SourceConfig, SourceType};
use crate::error::{Result, TileServerError};
#[cfg(feature = "raster")]
use crate::sources::cog::CogSource;
use crate::sources::dir::DirSource;
#[cfg(feature = "duckdb")]
use crate::sources::duckdb::DuckDbSource;
#[cfg(feature = "geoparquet")]
use crate::sources::geoparquet::GeoParquetSource;
use crate::sources::mbtiles::MbTilesSource;
use crate::sources::pmtiles::http::HttpPmTilesSource;
use crate::sources::pmtiles::local::LocalPmTilesSource;
#[cfg(all(feature = "postgres", feature = "raster"))]
use crate::sources::postgres::PostgresOutDbRasterSource;
#[cfg(feature = "postgres")]
use crate::sources::postgres::{
    PoolSettings, PostgresFunctionSource, PostgresPool, PostgresTableSource, TileCache,
};
#[cfg(feature = "stac")]
use crate::sources::stac::StacSource;
use crate::sources::tar::TarSource;
use crate::sources::{TileMetadata, TileSource};
#[cfg(feature = "postgres")]
use tokio_postgres::types::Type;

pub struct SourceManager {
    sources: HashMap<String, Arc<dyn TileSource>>,
    #[cfg(feature = "postgres")]
    postgres_pool: Option<Arc<PostgresPool>>,
    #[cfg(feature = "postgres")]
    tile_cache: Option<Arc<TileCache>>,
    global_cache: Option<Arc<crate::cache::TileCache>>,
    /// Per-source CEL filter presets, applied to every tile read through the
    /// manager. A source with a preset is never served unfiltered.
    #[cfg(feature = "cel")]
    filters: HashMap<String, Arc<crate::cel_filter::CelFilter>>,
}

impl SourceManager {
    #[must_use]
    pub fn new() -> Self {
        Self {
            sources: HashMap::new(),
            #[cfg(feature = "postgres")]
            postgres_pool: None,
            #[cfg(feature = "postgres")]
            tile_cache: None,
            global_cache: None,
            #[cfg(feature = "cel")]
            filters: HashMap::new(),
        }
    }

    /// Attach a global tile cache. All non-postgres `get_tile` calls will use it.
    #[must_use]
    pub fn with_cache(mut self, cache: Arc<crate::cache::TileCache>) -> Self {
        self.global_cache = Some(cache);
        self
    }

    /// The CEL filter preset for a source, if one is configured.
    #[cfg(feature = "cel")]
    #[must_use]
    pub fn preset_filter(&self, id: &str) -> Option<&Arc<crate::cel_filter::CelFilter>> {
        self.filters.get(id)
    }

    /// Copy of every configured CEL preset, keyed by source id. Used to keep
    /// presets when the manager is rebuilt (uploads).
    #[cfg(feature = "cel")]
    #[must_use]
    pub fn clone_filters(&self) -> HashMap<String, Arc<crate::cel_filter::CelFilter>> {
        self.filters.clone()
    }

    /// Attach CEL presets (see [`SourceManager::clone_filters`]).
    #[cfg(feature = "cel")]
    #[must_use]
    pub fn with_filters(
        mut self,
        filters: HashMap<String, Arc<crate::cel_filter::CelFilter>>,
    ) -> Self {
        self.filters = filters;
        self
    }

    /// Register the preset from `config`, failing when it does not compile.
    #[cfg(feature = "cel")]
    fn register_filter(
        &mut self,
        id: &str,
        config: Option<&crate::config::CelFilterConfig>,
    ) -> Result<()> {
        if let Some(config) = config {
            let filter = crate::cel_filter::CelFilter::from_config(config)?;
            self.filters.insert(id.to_string(), Arc::new(filter));
        }
        Ok(())
    }

    /// Apply the source's preset to a fetched tile. No-op without a preset.
    ///
    /// # Errors
    ///
    /// Fails when the tile cannot be decoded or is not a vector tile.
    #[cfg(feature = "cel")]
    pub async fn apply_preset(
        &self,
        id: &str,
        tile: Option<crate::sources::TileData>,
    ) -> Result<Option<crate::sources::TileData>> {
        match (self.filters.get(id), tile) {
            (Some(filter), Some(tile)) => {
                let filter = Arc::clone(filter);
                // Decode, filter and re-encode is CPU work: keep it off the runtime.
                crate::cel_filter::apply_blocking(tile, vec![filter])
                    .await
                    .map(Some)
            }
            (_, tile) => Ok(tile),
        }
    }

    /// Without the `cel` feature there are no presets: returns `tile` as is.
    ///
    /// # Errors
    ///
    /// Never fails.
    #[cfg(not(feature = "cel"))]
    #[allow(clippy::unnecessary_wraps, clippy::unused_self)]
    pub async fn apply_preset(
        &self,
        _id: &str,
        tile: Option<crate::sources::TileData>,
    ) -> Result<Option<crate::sources::TileData>> {
        Ok(tile)
    }

    /// Cache-key filter component for a source: its preset hash, or `0`.
    #[cfg(feature = "cel")]
    #[must_use]
    pub fn preset_hash(&self, id: &str) -> u64 {
        self.filters.get(id).map_or(0, |filter| filter.hash())
    }

    /// Without the `cel` feature there are no presets: always `0`.
    #[cfg(not(feature = "cel"))]
    #[must_use]
    #[allow(clippy::unused_self)]
    pub fn preset_hash(&self, _id: &str) -> u64 {
        0
    }

    /// Reference to the global cache, if configured (used by admin flush endpoint).
    #[must_use]
    pub fn cache(&self) -> Option<&Arc<crate::cache::TileCache>> {
        self.global_cache.as_ref()
    }

    /// Get a vector tile, checking the global cache first when enabled.
    ///
    /// # Errors
    ///
    /// [`TileServerError::SourceNotFound`] for an unknown `id`, and the
    /// errors of the source and of its CEL preset.
    pub async fn get_tile(
        &self,
        id: &str,
        z: u8,
        x: u32,
        y: u32,
    ) -> crate::error::Result<Option<crate::sources::TileData>> {
        let started = std::time::Instant::now();

        let source = match self.sources.get(id) {
            Some(s) => s,
            None => return Err(TileServerError::SourceNotFound(id.to_string())),
        };
        let format = source.format();

        if let Some(cache) = &self.global_cache {
            let key = crate::cache::TileCacheKey {
                source_id: id.into(),
                z,
                x,
                y,
                encoding: crate::sources::TileCompression::None,
                filter: self.preset_hash(id),
            };
            if let Some(cached) = cache.get(&key).await {
                crate::metrics::cache_hit_recorded(id);
                crate::metrics::tile_request_recorded(crate::metrics::TileEvent {
                    source: id,
                    format,
                    z,
                    x,
                    y,
                    bytes: cached.data.len(),
                    duration: started.elapsed(),
                    outcome: crate::metrics::TileOutcome::Hit,
                });
                return Ok(Some(cached));
            }
            crate::metrics::cache_miss_recorded(id);

            let fetch_result = source.get_tile(z, x, y).await;
            let (outcome, bytes) = match &fetch_result {
                Ok(Some(tile)) => (crate::metrics::TileOutcome::Miss, tile.data.len()),
                Ok(None) => (crate::metrics::TileOutcome::NotFound, 0),
                Err(_) => (crate::metrics::TileOutcome::Error, 0),
            };
            crate::metrics::tile_request_recorded(crate::metrics::TileEvent {
                source: id,
                format,
                z,
                x,
                y,
                bytes,
                duration: started.elapsed(),
                outcome,
            });

            let result = self.apply_preset(id, fetch_result?).await?;
            if let Some(ref tile) = result {
                cache.insert(key, tile.clone()).await;
            }
            Ok(result)
        } else {
            let fetch_result = source.get_tile(z, x, y).await;
            let (outcome, bytes) = match &fetch_result {
                Ok(Some(tile)) => (crate::metrics::TileOutcome::Miss, tile.data.len()),
                Ok(None) => (crate::metrics::TileOutcome::NotFound, 0),
                Err(_) => (crate::metrics::TileOutcome::Error, 0),
            };
            crate::metrics::tile_request_recorded(crate::metrics::TileEvent {
                source: id,
                format,
                z,
                x,
                y,
                bytes,
                duration: started.elapsed(),
                outcome,
            });
            self.apply_preset(id, fetch_result?).await
        }
    }

    /// Load sources from configuration.
    ///
    /// DEM sources are loaded in a second pass because a DEM source may
    /// reference another `[[sources]]` entry via `input_source`; deferring
    /// them guarantees the referenced source already exists in the map
    /// regardless of declaration order in the config file.
    ///
    /// # Errors
    ///
    /// Returns the first source load error, or an invalid CEL preset.
    pub async fn from_configs(configs: &[SourceConfig]) -> Result<Self> {
        let mut manager = Self::new();

        let is_dem = |_config: &SourceConfig| -> bool {
            #[cfg(feature = "dem")]
            {
                _config.source_type == SourceType::Dem
            }
            #[cfg(not(feature = "dem"))]
            {
                false
            }
        };

        for config in configs.iter().filter(|c| !is_dem(c)) {
            match manager.load_source(config).await {
                Ok(_) => tracing::info!("Loaded source: {} ({})", config.id, config.path),
                Err(e) => tracing::error!("Failed to load source {}: {}", config.id, e),
            }
        }
        for config in configs.iter().filter(|c| is_dem(c)) {
            match manager.load_source(config).await {
                Ok(_) => tracing::info!("Loaded source: {} ({})", config.id, config.path),
                Err(e) => tracing::error!("Failed to load source {}: {}", config.id, e),
            }
        }

        Ok(manager)
    }

    /// Load sources from configuration including PostgreSQL sources
    ///
    /// # Errors
    ///
    /// Returns the first source or PostgreSQL load error.
    #[cfg(feature = "postgres")]
    pub async fn from_configs_with_postgres(
        configs: &[SourceConfig],
        postgres_config: Option<&PostgresConfig>,
    ) -> Result<Self> {
        let mut manager = Self::from_configs(configs).await?;

        if let Some(pg_config) = postgres_config {
            manager.load_postgres_sources(pg_config).await?;
        }

        Ok(manager)
    }

    /// # Errors
    ///
    /// Returns an error when the pool cannot connect or a table, function or
    /// out-db source fails to load.
    #[cfg(feature = "postgres")]
    pub async fn load_postgres_sources(&mut self, config: &PostgresConfig) -> Result<()> {
        let pool = Arc::new(
            PostgresPool::new(
                &config.connection_string,
                pool_settings(config),
                config.ssl_cert.as_ref(),
                config.ssl_key.as_ref(),
                config.ssl_root_cert.as_ref(),
            )
            .await?,
        );
        self.postgres_pool = Some(pool.clone());
        let tile_cache = config.cache.as_ref().map(postgres_tile_cache);
        self.tile_cache = tile_cache.clone();

        let functions = load_function_sources(&pool, &config.functions, &tile_cache).await;
        let tables = load_table_sources(&pool, &config.tables, &tile_cache).await;
        #[cfg(feature = "raster")]
        let outdb = load_outdb_sources(&pool, &config.outdb_rasters).await;

        if config.pool_pre_warm {
            let queries = tile_queries(&functions, &tables);
            #[cfg(feature = "raster")]
            let queries: Vec<_> = queries
                .into_iter()
                .chain(outdb.iter().map(|s| (s.tile_query(), OUTDB_PARAM_TYPES)))
                .collect();
            pool.warmup(&queries).await?;
        }

        #[cfg(feature = "cel")]
        for (id, filter) in config
            .functions
            .iter()
            .map(|f| (&f.id, f.filter.as_ref()))
            .chain(config.tables.iter().map(|t| (&t.id, t.filter.as_ref())))
        {
            if self.sources_contain_loaded(id, &functions, &tables) {
                self.register_filter(id, filter)?;
            }
        }

        for source in functions {
            self.sources
                .insert(source.metadata().id.clone(), Arc::new(source));
        }
        for source in tables {
            self.sources
                .insert(source.metadata().id.clone(), Arc::new(source));
        }
        #[cfg(feature = "raster")]
        for source in outdb {
            self.sources
                .insert(source.metadata().id.clone(), Arc::new(source));
        }
        Ok(())
    }

    /// Whether `id` names a function or table source that loaded.
    #[cfg(all(feature = "postgres", feature = "cel"))]
    fn sources_contain_loaded(
        &self,
        id: &str,
        functions: &[PostgresFunctionSource],
        tables: &[PostgresTableSource],
    ) -> bool {
        functions.iter().any(|s| s.metadata().id == id)
            || tables.iter().any(|s| s.metadata().id == id)
    }

    /// Load a single source from config
    ///
    /// # Errors
    ///
    /// [`TileServerError::ConfigError`] for an unsupported source, and the
    /// errors of the source constructor.
    pub async fn load_source(&mut self, config: &SourceConfig) -> Result<()> {
        let source = self.open_source(config).await?;
        #[cfg(feature = "cel")]
        self.register_filter(&config.id, config.filter.as_ref())?;
        self.sources.insert(config.id.clone(), source);
        Ok(())
    }

    /// Open the source a [`SourceConfig`] describes. DEM sources may refer
    /// to raster sources loaded before them.
    async fn open_source(&self, config: &SourceConfig) -> Result<Arc<dyn TileSource>> {
        Ok(match config.source_type {
            SourceType::PMTiles => open_pmtiles(config).await?,
            SourceType::MBTiles => Arc::new(MbTilesSource::from_file(config).await?),
            SourceType::Dir => Arc::new(DirSource::from_file(config).await?),
            SourceType::Tar => Arc::new(TarSource::from_file(config).await?),
            #[cfg(feature = "postgres")]
            SourceType::Postgres => {
                return Err(TileServerError::ConfigError(
                    "PostgreSQL sources should be configured in the [postgres] section, not as regular sources".to_string(),
                ));
            }
            #[cfg(feature = "raster")]
            SourceType::Cog | SourceType::Vrt => Arc::new(CogSource::from_file(config).await?),
            #[cfg(feature = "geoparquet")]
            SourceType::GeoParquet => Arc::new(GeoParquetSource::from_config(config).await?),
            #[cfg(feature = "duckdb")]
            SourceType::DuckDB => Arc::new(DuckDbSource::from_config(config).await?),
            #[cfg(feature = "stac")]
            SourceType::Stac => Arc::new(StacSource::new(config).await?),
            #[cfg(feature = "dem")]
            SourceType::Dem => {
                Arc::new(crate::sources::dem::DemSource::from_config(config, &self.sources).await?)
            }
        })
    }

    /// Get a source by ID
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Arc<dyn TileSource>> {
        self.sources.get(id)
    }

    /// Get all source IDs
    #[must_use]
    pub fn ids(&self) -> Vec<&str> {
        self.sources.keys().map(|s| s.as_str()).collect()
    }

    /// Get metadata for all sources
    #[must_use]
    pub fn all_metadata(&self) -> Vec<&TileMetadata> {
        self.sources.values().map(|s| s.metadata()).collect()
    }

    /// Check if a source exists
    #[must_use]
    pub fn exists(&self, id: &str) -> bool {
        self.sources.contains_key(id)
    }

    /// Get the number of sources
    #[must_use]
    pub fn len(&self) -> usize {
        self.sources.len()
    }

    /// Check if there are no sources
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.sources.is_empty()
    }

    /// Clone the internal sources map (values are `Arc`, cheap to clone)
    #[must_use]
    pub fn clone_sources(&self) -> HashMap<String, Arc<dyn TileSource>> {
        self.sources.clone()
    }

    /// Create a SourceManager from an existing sources map
    #[must_use]
    pub fn from_sources(sources: HashMap<String, Arc<dyn TileSource>>) -> Self {
        Self {
            sources,
            #[cfg(feature = "postgres")]
            postgres_pool: None,
            #[cfg(feature = "postgres")]
            tile_cache: None,
            global_cache: None,
            #[cfg(feature = "cel")]
            filters: HashMap::new(),
        }
    }

    /// Remove a source by ID. Returns `true` if it existed.
    pub fn remove_source(&mut self, id: &str) -> bool {
        self.sources.remove(id).is_some()
    }

    /// Get a raster tile with default parameters.
    ///
    /// # Errors
    ///
    /// The errors of [`SourceManager::get_raster_tile_with_params`].
    #[cfg(feature = "raster")]
    pub async fn get_raster_tile(
        &self,
        id: &str,
        z: u8,
        x: u32,
        y: u32,
        tile_size: u32,
        resampling: Option<ResamplingMethod>,
    ) -> crate::error::Result<Option<crate::sources::TileData>> {
        self.get_raster_tile_with_params(id, z, x, y, tile_size, resampling, None)
            .await
    }

    /// # Errors
    ///
    /// [`TileServerError::SourceNotFound`] for an unknown or non-raster
    /// `id`, and the errors of the source.
    #[cfg(feature = "raster")]
    #[allow(clippy::too_many_arguments)]
    pub async fn get_raster_tile_with_params(
        &self,
        id: &str,
        z: u8,
        x: u32,
        y: u32,
        tile_size: u32,
        resampling: Option<ResamplingMethod>,
        query_params: Option<serde_json::Value>,
    ) -> crate::error::Result<Option<crate::sources::TileData>> {
        let source = self
            .sources
            .get(id)
            .ok_or_else(|| TileServerError::SourceNotFound(id.to_string()))?;

        // Classify before the cache wrapper. `get_tile` already does cache,
        // preset and metrics, so a call to it from inside this wrapper would
        // run all three twice.
        let Some(raster) = RasterSource::of(source.as_ref()) else {
            // Vector and anything else: the standard path owns cache, preset
            // and metrics.
            return self.get_tile(id, z, x, y).await;
        };

        let started = std::time::Instant::now();
        let format = source.format();
        let cache = self
            .global_cache
            .as_ref()
            .filter(|_| raster.is_canonical(tile_size, resampling, query_params.as_ref()));
        let cache_key = cache.map(|_| crate::cache::TileCacheKey {
            source_id: id.into(),
            z,
            x,
            y,
            encoding: crate::sources::TileCompression::None,
            filter: self.preset_hash(id),
        });

        if let (Some(cache), Some(key)) = (cache, cache_key.as_ref()) {
            if let Some(cached) = cache.get(key).await {
                crate::metrics::cache_hit_recorded(id);
                crate::metrics::tile_request_recorded(crate::metrics::TileEvent {
                    source: id,
                    format,
                    z,
                    x,
                    y,
                    bytes: cached.data.len(),
                    duration: started.elapsed(),
                    outcome: crate::metrics::TileOutcome::Hit,
                });
                return Ok(Some(cached));
            }
            crate::metrics::cache_miss_recorded(id);
        }

        let rendered = raster
            .render(z, x, y, tile_size, resampling, query_params)
            .await;
        record_uncached(id, format, z, x, y, started, &rendered);
        let tile = rendered?;

        if let (Some(cache), Some(key), Some(tile)) = (cache, cache_key, tile.as_ref()) {
            cache.insert(key, tile.clone()).await;
        }
        Ok(tile)
    }

    #[cfg(all(feature = "postgres", feature = "raster"))]
    #[must_use]
    pub fn is_outdb_raster_source(&self, id: &str) -> bool {
        self.sources
            .get(id)
            .map(|s| {
                s.as_ref()
                    .as_any()
                    .downcast_ref::<PostgresOutDbRasterSource>()
                    .is_some()
            })
            .unwrap_or(false)
    }

    /// # Errors
    ///
    /// [`TileServerError::SourceNotFound`] for an unknown `id`, and the
    /// errors of the source.
    #[cfg(feature = "postgres")]
    pub async fn get_vector_tile_with_query_params(
        &self,
        id: &str,
        z: u8,
        x: u32,
        y: u32,
        query_params: &serde_json::Value,
    ) -> crate::error::Result<Option<crate::sources::TileData>> {
        let source = self
            .sources
            .get(id)
            .ok_or_else(|| TileServerError::SourceNotFound(id.to_string()))?;

        if let Some(pg_func) = source
            .as_ref()
            .as_any()
            .downcast_ref::<PostgresFunctionSource>()
        {
            let started = std::time::Instant::now();
            let result = pg_func
                .get_tile_with_query_params(z, x, y, query_params)
                .await;
            record_uncached(id, source.format(), z, x, y, started, &result);
            self.apply_preset(id, result?).await
        } else {
            self.get_tile(id, z, x, y).await
        }
    }

    #[cfg(feature = "postgres")]
    #[must_use]
    pub fn is_postgres_function_source(&self, id: &str) -> bool {
        self.sources
            .get(id)
            .map(|s| {
                s.as_ref()
                    .as_any()
                    .downcast_ref::<PostgresFunctionSource>()
                    .is_some()
            })
            .unwrap_or(false)
    }
}

impl Default for SourceManager {
    fn default() -> Self {
        Self::new()
    }
}

/// A source that renders raster tiles itself, with its concrete type.
///
/// The downcast happens once, in [`RasterSource::of`]. `&dyn Any` is not
/// `Send`, so it must not be alive across an `.await` in an axum handler
/// future; the references in this enum are.
#[cfg(feature = "raster")]
enum RasterSource<'a> {
    Cog(&'a CogSource),
    #[cfg(feature = "dem")]
    Dem(&'a crate::sources::dem::DemSource),
    #[cfg(feature = "postgres")]
    OutDb(&'a PostgresOutDbRasterSource),
}

#[cfg(feature = "raster")]
impl<'a> RasterSource<'a> {
    /// `None` for a source that takes the standard tile path (vector tiles
    /// and every other source type).
    fn of(source: &'a dyn TileSource) -> Option<Self> {
        let any = source.as_any();
        if let Some(cog) = any.downcast_ref() {
            return Some(Self::Cog(cog));
        }
        #[cfg(feature = "dem")]
        if let Some(dem) = any.downcast_ref() {
            return Some(Self::Dem(dem));
        }
        #[cfg(feature = "postgres")]
        if let Some(outdb) = any.downcast_ref() {
            return Some(Self::OutDb(outdb));
        }
        None
    }

    /// True when the query string changes the render. Only out-db rasters
    /// take the query string, as SQL parameters.
    fn takes_query_params(&self) -> bool {
        match self {
            #[cfg(feature = "postgres")]
            Self::OutDb(_) => true,
            _ => false,
        }
    }

    /// True for the one render of a tile that the global tile cache can hold.
    ///
    /// A raster tile is deterministic in `(source_id, z, x, y, encoding,
    /// filter)` for a given render configuration, exactly like a vector
    /// tile, so the same global cache and the same key apply.
    ///
    /// That configuration is the caveat. `tile_size` is fixed at 256 by the
    /// tile route, but `resampling` is client-controlled (`?resampling=`),
    /// and out-db rasters additionally take the query string as SQL
    /// parameters. Neither is a component of `TileCacheKey`, so the key
    /// cannot tell a nearest render from a cubic one; caching both under
    /// one key would serve the wrong bytes.
    ///
    /// Extending the public key type would fix that at the root, but it is a
    /// breaking change to `tileserver_rs::cache::TileCacheKey`, so instead
    /// only the canonical render is cached and requests varying those
    /// inputs bypass the source-level cache. They stay covered one level up:
    /// the route cache keys on `request_variant`, a hash of the whole sorted
    /// query string, so its `?resampling=cubic` entry can never serve a
    /// `?resampling=nearest` request.
    fn is_canonical(
        &self,
        tile_size: u32,
        resampling: Option<ResamplingMethod>,
        query_params: Option<&serde_json::Value>,
    ) -> bool {
        let params_vary = self.takes_query_params()
            && query_params
                .and_then(serde_json::Value::as_object)
                .is_some_and(|query| !query.is_empty());
        tile_size == 256 && resampling.is_none() && !params_vary
    }

    async fn render(
        self,
        z: u8,
        x: u32,
        y: u32,
        tile_size: u32,
        resampling: Option<ResamplingMethod>,
        query_params: Option<serde_json::Value>,
    ) -> crate::error::Result<Option<crate::sources::TileData>> {
        #[cfg(not(feature = "postgres"))]
        let _ = query_params;

        match self {
            Self::Cog(cog) => {
                let resample = resampling.unwrap_or(cog.resampling());
                cog.get_tile_with_resampling(z, x, y, tile_size, resample)
                    .await
            }
            #[cfg(feature = "dem")]
            Self::Dem(dem) => dem.get_tile_sized(z, x, y, tile_size).await,
            #[cfg(feature = "postgres")]
            Self::OutDb(outdb) => {
                outdb
                    .get_tile_with_params(z, x, y, tile_size, resampling, query_params)
                    .await
            }
        }
    }
}

/// Record a tile request served outside [`SourceManager::get_tile`] (raster
/// renders and parameterised PostGIS function tiles, which bypass the tile
/// cache).
#[cfg(any(feature = "raster", feature = "postgres"))]
fn record_uncached(
    id: &str,
    format: crate::sources::TileFormat,
    z: u8,
    x: u32,
    y: u32,
    started: std::time::Instant,
    result: &crate::error::Result<Option<crate::sources::TileData>>,
) {
    let (outcome, bytes) = match result {
        Ok(Some(tile)) => (crate::metrics::TileOutcome::Miss, tile.data.len()),
        Ok(None) => (crate::metrics::TileOutcome::NotFound, 0),
        Err(_) => (crate::metrics::TileOutcome::Error, 0),
    };
    crate::metrics::tile_request_recorded(crate::metrics::TileEvent {
        source: id,
        format,
        z,
        x,
        y,
        bytes,
        duration: started.elapsed(),
        outcome,
    });
}

/// Pick the PMTiles backend from the path: cloud object store, SFTP,
/// HTTP(S) or a local file.
async fn open_pmtiles(config: &SourceConfig) -> Result<Arc<dyn TileSource>> {
    #[cfg(feature = "cloud")]
    if crate::sources::pmtiles::cloud::is_cloud_url(&config.path) {
        return Ok(Arc::new(
            crate::sources::pmtiles::cloud::CloudPmTilesSource::from_url(config).await?,
        ));
    }
    #[cfg(feature = "sftp")]
    if crate::sources::pmtiles::sftp::is_sftp_url(&config.path) {
        return Ok(Arc::new(
            crate::sources::pmtiles::sftp::SftpPmTilesSource::from_url(config).await?,
        ));
    }
    if config.path.starts_with("http://") || config.path.starts_with("https://") {
        let client = reqwest::Client::builder()
            .user_agent("tileserver-rs/0.1.0")
            .build()
            .map_err(|e| {
                TileServerError::ConfigError(format!("failed to create HTTP client: {e}"))
            })?;
        return Ok(Arc::new(HttpPmTilesSource::from_url(config, client).await?));
    }
    Ok(Arc::new(LocalPmTilesSource::from_file(config).await?))
}

/// Prepared-statement parameter types of a vector tile query: `z, x, y`.
#[cfg(feature = "postgres")]
const TILE_PARAM_TYPES: &[Type] = &[Type::INT4, Type::INT4, Type::INT4];
/// Out-db raster query parameters: `z, x, y, bounds, params`.
#[cfg(all(feature = "postgres", feature = "raster"))]
const OUTDB_PARAM_TYPES: &[Type] = &[Type::INT4, Type::INT4, Type::INT4, Type::TEXT, Type::JSONB];

#[cfg(feature = "postgres")]
fn pool_settings(config: &PostgresConfig) -> PoolSettings {
    PoolSettings {
        max_size: config.pool_size,
        wait_timeout_ms: config.pool_wait_timeout_ms,
        create_timeout_ms: config.pool_create_timeout_ms,
        recycle_timeout_ms: config.pool_recycle_timeout_ms,
        pre_warm: config.pool_pre_warm,
    }
}

#[cfg(feature = "postgres")]
fn postgres_tile_cache(cache: &crate::config::PostgresCacheConfig) -> Arc<TileCache> {
    tracing::info!(
        "Initialized PostgreSQL tile cache: {}MB, TTL {}s",
        cache.size_mb,
        cache.ttl_seconds
    );
    Arc::new(TileCache::new(cache.size_mb, cache.ttl_seconds))
}

/// Statements to prepare on every pooled connection when `pre_warm` is on.
#[cfg(feature = "postgres")]
fn tile_queries<'a>(
    functions: &'a [PostgresFunctionSource],
    tables: &'a [PostgresTableSource],
) -> Vec<(&'a str, &'static [Type])> {
    functions
        .iter()
        .map(PostgresFunctionSource::tile_query)
        .chain(tables.iter().map(PostgresTableSource::tile_query))
        .map(|q| (q, TILE_PARAM_TYPES))
        .collect()
}

/// Load each function source; a failure is logged and the rest still load.
#[cfg(feature = "postgres")]
async fn load_function_sources(
    pool: &Arc<PostgresPool>,
    configs: &[crate::config::PostgresFunctionConfig],
    cache: &Option<Arc<TileCache>>,
) -> Vec<PostgresFunctionSource> {
    let mut loaded = Vec::with_capacity(configs.len());
    for c in configs {
        match PostgresFunctionSource::new(pool.clone(), c, cache.clone()).await {
            Ok(source) => {
                tracing::info!(
                    "Loaded PostgreSQL function source: {} ({}.{})",
                    c.id,
                    c.schema,
                    c.function
                );
                loaded.push(source);
            }
            Err(e) => tracing::error!("Failed to load PostgreSQL function source {}: {}", c.id, e),
        }
    }
    loaded
}

/// Load each table source; a failure is logged and the rest still load.
#[cfg(feature = "postgres")]
async fn load_table_sources(
    pool: &Arc<PostgresPool>,
    configs: &[crate::config::PostgresTableConfig],
    cache: &Option<Arc<TileCache>>,
) -> Vec<PostgresTableSource> {
    let mut loaded = Vec::with_capacity(configs.len());
    for c in configs {
        match PostgresTableSource::new(pool.clone(), c, cache.clone()).await {
            Ok(source) => {
                tracing::info!(
                    "Loaded PostgreSQL table source: {} ({}.{})",
                    c.id,
                    c.schema,
                    c.table
                );
                loaded.push(source);
            }
            Err(e) => tracing::error!("Failed to load PostgreSQL table source {}: {}", c.id, e),
        }
    }
    loaded
}

/// Load each out-db raster source; a failure is logged and the rest still load.
#[cfg(all(feature = "postgres", feature = "raster"))]
async fn load_outdb_sources(
    pool: &Arc<PostgresPool>,
    configs: &[crate::config::PostgresOutDbRasterConfig],
) -> Vec<PostgresOutDbRasterSource> {
    let mut loaded = Vec::with_capacity(configs.len());
    for c in configs {
        match PostgresOutDbRasterSource::new(pool.clone(), c).await {
            Ok(source) => {
                tracing::info!(
                    "Loaded PostgreSQL out-db raster source: {} ({}.{})",
                    c.id,
                    c.schema,
                    c.function.as_ref().unwrap_or(&c.id)
                );
                loaded.push(source);
            }
            Err(e) => {
                tracing::error!(
                    "Failed to load PostgreSQL out-db raster source {}: {}",
                    c.id,
                    e
                );
            }
        }
    }
    loaded
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::{TileCompression, TileData, TileFormat, TileMetadata, TileSource};
    use async_trait::async_trait;
    use bytes::Bytes;

    /// A trivial in-memory tile source for unit tests.
    struct MockSource {
        meta: TileMetadata,
        tile: Option<TileData>,
    }

    impl MockSource {
        fn new(id: &str) -> Self {
            Self {
                meta: TileMetadata {
                    id: id.to_string(),
                    name: id.to_string(),
                    description: None,
                    attribution: None,
                    format: TileFormat::Pbf,
                    minzoom: 0,
                    maxzoom: 14,
                    bounds: None,
                    center: None,
                    vector_layers: None,
                },
                tile: Some(TileData {
                    data: Bytes::from_static(b"mock-tile-data"),
                    format: TileFormat::Pbf,
                    compression: TileCompression::None,
                }),
            }
        }
    }

    #[async_trait]
    impl TileSource for MockSource {
        async fn get_tile(
            &self,
            _z: u8,
            _x: u32,
            _y: u32,
        ) -> crate::error::Result<Option<TileData>> {
            Ok(self.tile.clone())
        }
        fn metadata(&self) -> &TileMetadata {
            &self.meta
        }
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
    }

    #[test]
    fn test_source_manager_new_is_empty() {
        let mgr = SourceManager::new();
        assert!(mgr.is_empty());
        assert_eq!(mgr.len(), 0);
    }

    #[test]
    fn test_source_manager_default_is_empty() {
        let mgr = SourceManager::default();
        assert!(mgr.is_empty());
    }

    #[test]
    fn preset_hash_is_zero_without_a_preset() {
        let mgr = SourceManager::new();
        assert_eq!(mgr.preset_hash("nonexistent"), 0);
    }

    #[cfg(feature = "cel")]
    #[test]
    fn preset_hash_matches_the_registered_filter() {
        let config = crate::config::CelFilterConfig {
            expression: "kind == 'cafe'".to_string(),
            applies_to_layers: None,
        };
        let filter =
            Arc::new(crate::cel_filter::CelFilter::from_config(&config).expect("compiles"));
        let expected = filter.hash();
        let mut filters = HashMap::new();
        filters.insert("pois".to_string(), filter);
        let mgr = SourceManager::new().with_filters(filters);

        assert_ne!(expected, 0);
        assert_eq!(mgr.preset_hash("pois"), expected);
        assert_eq!(mgr.preset_hash("other"), 0);
    }

    #[test]
    fn test_source_manager_get_returns_none_for_unknown() {
        let mgr = SourceManager::new();
        assert!(mgr.get("nonexistent").is_none());
    }

    #[test]
    fn test_source_manager_exists_returns_false_for_unknown() {
        let mgr = SourceManager::new();
        assert!(!mgr.exists("nonexistent"));
    }

    #[test]
    fn test_source_manager_from_sources() {
        let mut map = HashMap::new();
        map.insert(
            "src-a".to_string(),
            Arc::new(MockSource::new("src-a")) as Arc<dyn TileSource>,
        );
        map.insert(
            "src-b".to_string(),
            Arc::new(MockSource::new("src-b")) as Arc<dyn TileSource>,
        );

        let mgr = SourceManager::from_sources(map);
        assert_eq!(mgr.len(), 2);
        assert!(mgr.exists("src-a"));
        assert!(mgr.exists("src-b"));
        assert!(!mgr.exists("src-c"));
    }

    #[test]
    fn test_source_manager_ids() {
        let mut map = HashMap::new();
        map.insert(
            "alpha".to_string(),
            Arc::new(MockSource::new("alpha")) as Arc<dyn TileSource>,
        );
        map.insert(
            "beta".to_string(),
            Arc::new(MockSource::new("beta")) as Arc<dyn TileSource>,
        );

        let mgr = SourceManager::from_sources(map);
        let mut ids = mgr.ids();
        ids.sort();
        assert_eq!(ids, vec!["alpha", "beta"]);
    }

    #[test]
    fn test_source_manager_all_metadata() {
        let mut map = HashMap::new();
        map.insert(
            "x".to_string(),
            Arc::new(MockSource::new("x")) as Arc<dyn TileSource>,
        );

        let mgr = SourceManager::from_sources(map);
        let metas = mgr.all_metadata();
        assert_eq!(metas.len(), 1);
        assert_eq!(metas[0].id, "x");
    }

    #[test]
    fn test_source_manager_remove_source() {
        let mut map = HashMap::new();
        map.insert(
            "rem".to_string(),
            Arc::new(MockSource::new("rem")) as Arc<dyn TileSource>,
        );

        let mut mgr = SourceManager::from_sources(map);
        assert!(mgr.exists("rem"));
        assert!(mgr.remove_source("rem"));
        assert!(!mgr.exists("rem"));
        assert!(!mgr.remove_source("rem")); // second remove returns false
    }

    #[test]
    fn test_source_manager_clone_sources() {
        let mut map = HashMap::new();
        map.insert(
            "c".to_string(),
            Arc::new(MockSource::new("c")) as Arc<dyn TileSource>,
        );

        let mgr = SourceManager::from_sources(map);
        let cloned = mgr.clone_sources();
        assert_eq!(cloned.len(), 1);
        assert!(cloned.contains_key("c"));
    }

    #[test]
    fn test_source_manager_with_cache() {
        let mgr = SourceManager::new();
        assert!(mgr.cache().is_none());

        let cache = Arc::new(crate::cache::TileCache::new(1, 60));
        let mgr = mgr.with_cache(cache);
        assert!(mgr.cache().is_some());
    }

    #[tokio::test]
    async fn test_source_manager_get_tile_no_cache() {
        let mut map = HashMap::new();
        map.insert(
            "src".to_string(),
            Arc::new(MockSource::new("src")) as Arc<dyn TileSource>,
        );
        let mgr = SourceManager::from_sources(map);

        let tile = mgr.get_tile("src", 0, 0, 0).await.unwrap();
        assert!(tile.is_some());
        assert_eq!(tile.unwrap().data.as_ref(), b"mock-tile-data");
    }

    #[tokio::test]
    async fn test_source_manager_get_tile_with_cache() {
        let mut map = HashMap::new();
        map.insert(
            "cached".to_string(),
            Arc::new(MockSource::new("cached")) as Arc<dyn TileSource>,
        );
        let cache = Arc::new(crate::cache::TileCache::new(1, 3600));
        let mgr = SourceManager::from_sources(map).with_cache(cache.clone());

        // First call populates cache
        let tile1 = mgr.get_tile("cached", 1, 2, 3).await.unwrap();
        assert!(tile1.is_some());

        // Verify it's in the cache now
        let key = crate::cache::TileCacheKey {
            source_id: "cached".into(),
            z: 1,
            x: 2,
            y: 3,
            encoding: crate::sources::TileCompression::None,
            filter: 0,
        };
        let cached = cache.get(&key).await;
        assert!(cached.is_some());
    }

    #[tokio::test]
    async fn source_manager_from_empty_configs_is_empty() {
        let mgr = SourceManager::from_configs(&[])
            .await
            .expect("empty configs");
        assert!(mgr.is_empty());
        assert_eq!(mgr.len(), 0);
        assert!(mgr.cache().is_none());
    }

    #[test]
    fn source_manager_new_all_metadata_is_empty() {
        let mgr = SourceManager::new();
        assert!(mgr.all_metadata().is_empty());
    }

    #[tokio::test]
    async fn source_manager_get_tile_unknown_returns_source_not_found() {
        let mgr = SourceManager::new();
        let result = mgr.get_tile("nonexistent-source", 0, 0, 0).await;
        assert!(result.is_err());
        let err = result.unwrap_err();
        match err {
            crate::error::TileServerError::SourceNotFound(id) => {
                assert_eq!(id, "nonexistent-source");
            }
            other => panic!("expected SourceNotFound, got: {other:?}"),
        }
    }

    #[test]
    fn source_manager_from_sources_empty_map_is_empty() {
        let mgr = SourceManager::from_sources(HashMap::new());
        assert!(mgr.is_empty());
        assert_eq!(mgr.len(), 0);
    }

    #[test]
    fn source_manager_clone_sources_on_empty_is_empty() {
        let mgr = SourceManager::new();
        let cloned = mgr.clone_sources();
        assert!(cloned.is_empty());
    }

    #[tokio::test]
    async fn get_tile_with_cache_hit_returns_cached_data_on_second_call() {
        let mut map = HashMap::new();
        map.insert(
            "hit".to_string(),
            Arc::new(MockSource::new("hit")) as Arc<dyn TileSource>,
        );
        let cache = Arc::new(crate::cache::TileCache::new(4, 3600));
        let mgr = SourceManager::from_sources(map).with_cache(cache);

        let first = mgr.get_tile("hit", 5, 1, 1).await.unwrap().unwrap();
        assert_eq!(first.data.as_ref(), b"mock-tile-data");

        let second = mgr.get_tile("hit", 5, 1, 1).await.unwrap().unwrap();
        assert_eq!(second.data.as_ref(), b"mock-tile-data");
    }

    /// Counts `get_tile` calls so tests can tell cache hits from source reads.
    #[cfg(any(feature = "raster", feature = "postgres"))]
    struct CountingSource {
        inner: MockSource,
        calls: Arc<std::sync::atomic::AtomicUsize>,
    }

    #[cfg(any(feature = "raster", feature = "postgres"))]
    #[async_trait]
    impl TileSource for CountingSource {
        async fn get_tile(&self, z: u8, x: u32, y: u32) -> crate::error::Result<Option<TileData>> {
            self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            self.inner.get_tile(z, x, y).await
        }

        fn metadata(&self) -> &TileMetadata {
            self.inner.metadata()
        }

        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
    }

    #[cfg(any(feature = "raster", feature = "postgres"))]
    fn counting_manager() -> (SourceManager, Arc<std::sync::atomic::AtomicUsize>) {
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let mut map = HashMap::new();
        map.insert(
            "vec".to_string(),
            Arc::new(CountingSource {
                inner: MockSource::new("vec"),
                calls: Arc::clone(&calls),
            }) as Arc<dyn TileSource>,
        );
        let cache = Arc::new(crate::cache::TileCache::new(4, 3600));
        (SourceManager::from_sources(map).with_cache(cache), calls)
    }

    /// With the `raster` feature the tile route calls
    /// `get_raster_tile_with_params` for every source. A vector source must
    /// still go through the tile cache there (it used to read the source on
    /// every request).
    #[cfg(feature = "raster")]
    #[tokio::test]
    async fn raster_entry_point_uses_the_cache_for_vector_sources() {
        let (mgr, calls) = counting_manager();
        for _ in 0..3 {
            let tile = mgr
                .get_raster_tile_with_params("vec", 5, 1, 1, 256, None, None)
                .await
                .unwrap()
                .unwrap();
            assert_eq!(tile.data.as_ref(), b"mock-tile-data");
        }
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    #[cfg(feature = "postgres")]
    #[tokio::test]
    async fn query_param_entry_point_uses_the_cache_for_other_sources() {
        let (mgr, calls) = counting_manager();
        let params = serde_json::json!({});
        for _ in 0..3 {
            mgr.get_vector_tile_with_query_params("vec", 5, 1, 1, &params)
                .await
                .unwrap()
                .unwrap();
        }
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    struct NoneSource(TileMetadata);

    #[async_trait]
    impl TileSource for NoneSource {
        async fn get_tile(
            &self,
            _z: u8,
            _x: u32,
            _y: u32,
        ) -> crate::error::Result<Option<TileData>> {
            Ok(None)
        }
        fn metadata(&self) -> &TileMetadata {
            &self.0
        }
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
    }

    fn none_source(id: &str) -> Arc<dyn TileSource> {
        Arc::new(NoneSource(TileMetadata {
            id: id.to_string(),
            name: id.to_string(),
            description: None,
            attribution: None,
            format: TileFormat::Pbf,
            minzoom: 0,
            maxzoom: 14,
            bounds: None,
            center: None,
            vector_layers: None,
        }))
    }

    #[tokio::test]
    async fn get_tile_returns_none_when_source_has_no_tile() {
        let mut map = HashMap::new();
        map.insert("empty".to_string(), none_source("empty"));
        let mgr = SourceManager::from_sources(map);

        let result = mgr.get_tile("empty", 1, 0, 0).await.unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn get_tile_none_via_cache_does_not_pollute_cache() {
        let mut map = HashMap::new();
        map.insert("empty-c".to_string(), none_source("empty-c"));
        let cache = Arc::new(crate::cache::TileCache::new(4, 3600));
        let mgr = SourceManager::from_sources(map).with_cache(cache.clone());

        let result = mgr.get_tile("empty-c", 2, 1, 1).await.unwrap();
        assert!(result.is_none());

        let key = crate::cache::TileCacheKey {
            source_id: "empty-c".into(),
            z: 2,
            x: 1,
            y: 1,
            encoding: crate::sources::TileCompression::None,
            filter: 0,
        };
        assert!(cache.get(&key).await.is_none());
    }

    struct ErrSource(TileMetadata);

    #[async_trait]
    impl TileSource for ErrSource {
        async fn get_tile(
            &self,
            _z: u8,
            _x: u32,
            _y: u32,
        ) -> crate::error::Result<Option<TileData>> {
            Err(TileServerError::Internal(anyhow::anyhow!("forced")))
        }
        fn metadata(&self) -> &TileMetadata {
            &self.0
        }
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
    }

    #[tokio::test]
    async fn get_tile_propagates_underlying_source_error() {
        let mut map = HashMap::new();
        map.insert(
            "err".to_string(),
            Arc::new(ErrSource(TileMetadata {
                id: "err".to_string(),
                name: "err".to_string(),
                description: None,
                attribution: None,
                format: TileFormat::Pbf,
                minzoom: 0,
                maxzoom: 14,
                bounds: None,
                center: None,
                vector_layers: None,
            })) as Arc<dyn TileSource>,
        );
        let mgr = SourceManager::from_sources(map);

        let result = mgr.get_tile("err", 0, 0, 0).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn get_tile_with_cache_propagates_source_error() {
        let mut map = HashMap::new();
        map.insert(
            "err-c".to_string(),
            Arc::new(ErrSource(TileMetadata {
                id: "err-c".to_string(),
                name: "err-c".to_string(),
                description: None,
                attribution: None,
                format: TileFormat::Pbf,
                minzoom: 0,
                maxzoom: 14,
                bounds: None,
                center: None,
                vector_layers: None,
            })) as Arc<dyn TileSource>,
        );
        let cache = Arc::new(crate::cache::TileCache::new(4, 3600));
        let mgr = SourceManager::from_sources(map).with_cache(cache);

        let result = mgr.get_tile("err-c", 0, 0, 0).await;
        assert!(result.is_err());
    }

    fn missing_mbtiles_config(id: &str) -> SourceConfig {
        SourceConfig {
            id: id.to_string(),
            source_type: SourceType::MBTiles,
            path: format!("/nonexistent/path/{id}.mbtiles"),
            name: None,
            attribution: None,
            description: None,
            resampling: None,
            layer_name: None,
            geometry_column: None,
            query: None,
            minzoom: None,
            maxzoom: None,
            serve_as: None,
            #[cfg(feature = "raster")]
            colormap: None,
            options: None,
            collection: None,
            asset_role: "visual".to_string(),
            dynamic: false,
            max_items: 100,
            max_total_items: None,
            mosaic_max_assets: 8,
            search_bbox_pad: 0.0,
            mosaic_seam_fill: false,
            stac_bbox: None,
            datetime: None,
            pixel_selection: crate::config::PixelSelectionMethod::First,
            tile_path_template: None,
            tms: false,
            #[cfg(feature = "dem")]
            input_source: None,
            #[cfg(feature = "dem")]
            dem_encoding: crate::config::DemEncoding::Terrarium,
            #[cfg(feature = "dem")]
            dem_scale: None,
            #[cfg(feature = "dem")]
            dem_offset: None,
            #[cfg(feature = "dem")]
            dem_band: 1,
            #[cfg(feature = "dem")]
            dem_nodata_color: None,
            filter: None,
        }
    }

    #[tokio::test]
    async fn from_configs_continues_on_load_failure() {
        let cfg = missing_mbtiles_config("missing");
        let mgr = SourceManager::from_configs(&[cfg]).await.unwrap();
        assert!(mgr.is_empty());
    }

    #[cfg(feature = "postgres")]
    #[tokio::test]
    async fn load_source_rejects_postgres_source_type() {
        let mut cfg = missing_mbtiles_config("pg-as-regular");
        cfg.source_type = SourceType::Postgres;
        let mut mgr = SourceManager::new();
        let err = mgr
            .load_source(&cfg)
            .await
            .expect_err("Postgres source_type must be rejected in load_source");
        assert!(
            matches!(err, TileServerError::ConfigError(msg) if msg.contains("[postgres] section"))
        );
        assert!(mgr.is_empty());
    }

    #[cfg(feature = "sftp")]
    #[tokio::test]
    async fn load_source_dispatches_sftp_url_to_sftp_branch() {
        let mut cfg = missing_mbtiles_config("sftp-dispatch");
        cfg.source_type = SourceType::PMTiles;
        cfg.path = "sftp://tester@nonexistent.invalid:2222/tiles.pmtiles".to_string();
        // Force a deterministic identity so resolution does not depend on the
        // test host's ~/.ssh contents; connection then fails at the network.
        let mut options = HashMap::new();
        options.insert(
            "ssh_strict_host_key_checking".to_string(),
            "false".to_string(),
        );
        cfg.options = Some(options);

        let mut mgr = SourceManager::new();
        let err = mgr
            .load_source(&cfg)
            .await
            .expect_err("sftp:// URL to an unreachable host must fail");
        assert!(
            matches!(
                err,
                crate::error::TileServerError::SftpAuthError(_)
                    | crate::error::TileServerError::SftpConnectionError(_)
            ),
            "sftp:// URL must route to the SFTP branch, got: {err:?}"
        );
    }

    #[cfg(feature = "postgres")]
    #[tokio::test]
    async fn from_configs_with_postgres_no_pg_config_is_ok() {
        let mgr = SourceManager::from_configs_with_postgres(&[], None)
            .await
            .expect("no postgres config");
        assert!(mgr.is_empty());
    }

    #[cfg(feature = "postgres")]
    #[tokio::test]
    async fn get_vector_tile_with_query_params_unknown_source_returns_error() {
        let mgr = SourceManager::new();
        let params = serde_json::json!({});
        let result = mgr
            .get_vector_tile_with_query_params("nope", 0, 0, 0, &params)
            .await;
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            crate::error::TileServerError::SourceNotFound(_)
        ));
    }

    #[cfg(feature = "postgres")]
    #[tokio::test]
    async fn get_vector_tile_with_query_params_non_function_source_falls_through() {
        let mut map = HashMap::new();
        map.insert(
            "regular".to_string(),
            Arc::new(MockSource::new("regular")) as Arc<dyn TileSource>,
        );
        let mgr = SourceManager::from_sources(map);
        let params = serde_json::json!({});

        let result = mgr
            .get_vector_tile_with_query_params("regular", 0, 0, 0, &params)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(result.data.as_ref(), b"mock-tile-data");
    }

    #[cfg(feature = "postgres")]
    #[test]
    fn is_postgres_function_source_unknown_id_returns_false() {
        let mgr = SourceManager::new();
        assert!(!mgr.is_postgres_function_source("nope"));
    }

    #[cfg(feature = "postgres")]
    #[test]
    fn is_postgres_function_source_non_pg_source_returns_false() {
        let mut map = HashMap::new();
        map.insert(
            "mock".to_string(),
            Arc::new(MockSource::new("mock")) as Arc<dyn TileSource>,
        );
        let mgr = SourceManager::from_sources(map);
        assert!(!mgr.is_postgres_function_source("mock"));
    }

    #[cfg(all(feature = "postgres", feature = "raster"))]
    #[test]
    fn is_outdb_raster_source_unknown_id_returns_false() {
        let mgr = SourceManager::new();
        assert!(!mgr.is_outdb_raster_source("nope"));
    }

    #[cfg(all(feature = "postgres", feature = "raster"))]
    #[test]
    fn is_outdb_raster_source_non_raster_returns_false() {
        let mut map = HashMap::new();
        map.insert(
            "mock".to_string(),
            Arc::new(MockSource::new("mock")) as Arc<dyn TileSource>,
        );
        let mgr = SourceManager::from_sources(map);
        assert!(!mgr.is_outdb_raster_source("mock"));
    }

    // -------- raster-path caching --------
    //
    // The raster dispatch used to bypass `global_cache` entirely, so a
    // `cog`/`dem` source was recomputed (warp + read + encode, plus remote
    // range-reads) on every request even with `[cache]` enabled.  These tests
    // pin the new behaviour: the raster path consults and populates the same
    // global cache as the vector path, and never caches a `None`.

    /// A raster tile source that counts how many times `get_tile` ran, so a
    /// cache hit is observable as "the source was not consulted again".
    #[cfg(feature = "raster")]
    struct CountingRasterSource {
        meta: TileMetadata,
        calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    }

    #[cfg(feature = "raster")]
    #[async_trait]
    impl TileSource for CountingRasterSource {
        async fn get_tile(
            &self,
            _z: u8,
            _x: u32,
            _y: u32,
        ) -> crate::error::Result<Option<TileData>> {
            use std::sync::atomic::Ordering;
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(Some(TileData {
                data: Bytes::from_static(b"mock-raster-png"),
                format: TileFormat::Png,
                compression: TileCompression::None,
            }))
        }
        fn metadata(&self) -> &TileMetadata {
            &self.meta
        }
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
    }

    #[cfg(feature = "raster")]
    fn counting_raster_source(
        id: &str,
        calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    ) -> Arc<dyn TileSource> {
        Arc::new(CountingRasterSource {
            meta: TileMetadata {
                id: id.to_string(),
                name: id.to_string(),
                description: None,
                attribution: None,
                format: TileFormat::Png,
                minzoom: 0,
                maxzoom: 14,
                bounds: None,
                center: None,
                vector_layers: None,
            },
            calls,
        })
    }

    /// Second request for the same raster tile must be served from the cache:
    /// the source is consulted once, and the returned bytes are identical.
    #[cfg(feature = "raster")]
    #[tokio::test]
    async fn raster_tile_with_cache_served_from_cache_on_second_call() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let calls = std::sync::Arc::new(AtomicUsize::new(0));
        let mut map = HashMap::new();
        map.insert(
            "cog-c".to_string(),
            counting_raster_source("cog-c", calls.clone()),
        );
        let cache = Arc::new(crate::cache::TileCache::new(4, 3600));
        let mgr = SourceManager::from_sources(map).with_cache(cache);

        let first = mgr
            .get_raster_tile_with_params("cog-c", 5, 1, 1, 256, None, None)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(first.data.as_ref(), b"mock-raster-png");
        assert_eq!(
            calls.load(Ordering::SeqCst),
            1,
            "first call must hit the source"
        );

        let second = mgr
            .get_raster_tile_with_params("cog-c", 5, 1, 1, 256, None, None)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(second.data.as_ref(), b"mock-raster-png");
        assert_eq!(
            calls.load(Ordering::SeqCst),
            1,
            "second call must be served from the cache, not the source"
        );
    }

    /// A different `(z, x, y)` is a different key and must miss.
    #[cfg(feature = "raster")]
    #[tokio::test]
    async fn raster_tile_different_coords_do_not_share_a_cache_entry() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let calls = std::sync::Arc::new(AtomicUsize::new(0));
        let mut map = HashMap::new();
        map.insert(
            "cog-d".to_string(),
            counting_raster_source("cog-d", calls.clone()),
        );
        let cache = Arc::new(crate::cache::TileCache::new(4, 3600));
        let mgr = SourceManager::from_sources(map).with_cache(cache);

        mgr.get_raster_tile_with_params("cog-d", 5, 1, 1, 256, None, None)
            .await
            .unwrap()
            .unwrap();
        mgr.get_raster_tile_with_params("cog-d", 5, 1, 2, 256, None, None)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            calls.load(Ordering::SeqCst),
            2,
            "distinct tiles must each hit the source"
        );
    }

    /// Without a cache configured the raster path must still work (no
    /// regression for the default deployment) and consult the source every
    /// time.
    #[cfg(feature = "raster")]
    #[tokio::test]
    async fn raster_tile_without_cache_always_consults_source() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let calls = std::sync::Arc::new(AtomicUsize::new(0));
        let mut map = HashMap::new();
        map.insert(
            "cog-n".to_string(),
            counting_raster_source("cog-n", calls.clone()),
        );
        let mgr = SourceManager::from_sources(map);

        mgr.get_raster_tile_with_params("cog-n", 5, 1, 1, 256, None, None)
            .await
            .unwrap()
            .unwrap();
        mgr.get_raster_tile_with_params("cog-n", 5, 1, 1, 256, None, None)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            calls.load(Ordering::SeqCst),
            2,
            "no cache means no short-circuit"
        );
    }

    /// A `None` tile must not be cached: the key stays absent so a source that
    /// later gains coverage at those coords is not permanently shadowed.
    #[cfg(feature = "raster")]
    #[tokio::test]
    async fn raster_tile_none_via_cache_does_not_pollute_cache() {
        let mut map = HashMap::new();
        map.insert("cog-empty".to_string(), none_source("cog-empty"));
        let cache = Arc::new(crate::cache::TileCache::new(4, 3600));
        let mgr = SourceManager::from_sources(map).with_cache(cache.clone());

        let result = mgr
            .get_raster_tile_with_params("cog-empty", 2, 1, 1, 256, None, None)
            .await
            .unwrap();
        assert!(result.is_none());

        let key = crate::cache::TileCacheKey {
            source_id: "cog-empty".into(),
            z: 2,
            x: 1,
            y: 1,
            encoding: crate::sources::TileCompression::None,
            filter: 0,
        };
        assert!(cache.get(&key).await.is_none(), "None must not be cached");
    }
    /// A z11 tile inside the footprint of the `data/raster/test-*.cog.tif`
    /// fixtures (lon -122.5..-122.3, lat 37.7..37.9).
    #[cfg(feature = "raster")]
    const COVER: (u8, u32, u32) = (11, 327, 791);

    #[cfg(feature = "raster")]
    fn raster_fixture(id: &str, source_type: &str, file: &str) -> SourceConfig {
        toml::from_str(&format!(
            "id = \"{id}\"\ntype = \"{source_type}\"\npath = \"{}/../../data/raster/{file}\"",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap()
    }

    /// A manager with the RGB COG fixture as source `rgb`, and its tile cache.
    #[cfg(feature = "raster")]
    async fn cog_manager() -> (SourceManager, Arc<crate::cache::TileCache>) {
        let cache = Arc::new(crate::cache::TileCache::new(8, 3600));
        let mut mgr = SourceManager::new().with_cache(Arc::clone(&cache));
        mgr.load_source(&raster_fixture("rgb", "cog", "test-rgb.cog.tif"))
            .await
            .unwrap();
        (mgr, cache)
    }

    /// The key that the canonical render of [`COVER`] has in the tile cache.
    #[cfg(feature = "raster")]
    fn cover_key(id: &str) -> crate::cache::TileCacheKey {
        crate::cache::TileCacheKey {
            source_id: id.into(),
            z: COVER.0,
            x: COVER.1,
            y: COVER.2,
            encoding: TileCompression::None,
            filter: 0,
        }
    }

    /// Width and height from the IHDR chunk of a PNG.
    #[cfg(feature = "raster")]
    fn png_size(png: &[u8]) -> (u32, u32) {
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n", "not a PNG");
        let be = |at: usize| u32::from_be_bytes([png[at], png[at + 1], png[at + 2], png[at + 3]]);
        (be(16), be(20))
    }

    #[cfg(feature = "raster")]
    #[tokio::test]
    async fn raster_source_is_some_only_for_a_source_that_renders_rasters() {
        let (mgr, _) = cog_manager().await;
        let cog = mgr.get("rgb").unwrap();
        assert!(matches!(
            RasterSource::of(cog.as_ref()),
            Some(RasterSource::Cog(_))
        ));

        let vector = MockSource::new("vec");
        assert!(RasterSource::of(&vector).is_none());
    }

    #[cfg(feature = "raster")]
    #[tokio::test]
    async fn only_the_256_px_render_with_no_resampling_is_canonical() {
        let (mgr, _) = cog_manager().await;
        let raster = RasterSource::of(mgr.get("rgb").unwrap().as_ref()).unwrap();
        let query = serde_json::json!({ "year": "2024" });

        assert!(raster.is_canonical(256, None, None));
        assert!(!raster.is_canonical(512, None, None));
        assert!(!raster.is_canonical(256, Some(ResamplingMethod::Cubic), None));
        assert!(
            raster.is_canonical(256, None, Some(&query)),
            "a COG does not read the query string"
        );
    }

    #[cfg(feature = "raster")]
    #[tokio::test]
    async fn canonical_cog_render_is_stored_under_the_tile_cache_key() {
        let (mgr, cache) = cog_manager().await;
        let (z, x, y) = COVER;
        assert!(cache.get(&cover_key("rgb")).await.is_none());

        let first = mgr
            .get_raster_tile_with_params("rgb", z, x, y, 256, None, None)
            .await
            .unwrap()
            .expect("the tile is inside the fixture");
        assert_eq!(png_size(&first.data), (256, 256));

        let stored = cache
            .get(&cover_key("rgb"))
            .await
            .expect("the canonical render is in the cache");
        assert_eq!(stored.data, first.data);

        let second = mgr
            .get_raster_tile_with_params("rgb", z, x, y, 256, None, None)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(second.data, first.data);
    }

    /// A query string does not change a COG render, so it must not stop the
    /// cache.
    #[cfg(feature = "raster")]
    #[tokio::test]
    async fn cog_render_with_a_query_string_is_cached() {
        let (mgr, cache) = cog_manager().await;
        let (z, x, y) = COVER;
        let query = serde_json::json!({ "year": "2024" });
        mgr.get_raster_tile_with_params("rgb", z, x, y, 256, None, Some(query))
            .await
            .unwrap()
            .unwrap();
        assert!(cache.get(&cover_key("rgb")).await.is_some());
    }

    /// `resampling` and `tile_size` are not in the cache key. A render that
    /// sets one of them must not be stored under the canonical key.
    #[cfg(feature = "raster")]
    #[tokio::test]
    async fn cog_render_that_varies_resampling_or_size_bypasses_the_cache() {
        let (mgr, cache) = cog_manager().await;
        let (z, x, y) = COVER;

        let nearest = Some(ResamplingMethod::Nearest);
        let tile = mgr
            .get_raster_tile_with_params("rgb", z, x, y, 256, nearest, None)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(png_size(&tile.data), (256, 256));
        assert!(cache.get(&cover_key("rgb")).await.is_none());

        let retina = mgr
            .get_raster_tile_with_params("rgb", z, x, y, 512, None, None)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(png_size(&retina.data), (512, 512));
        assert!(cache.get(&cover_key("rgb")).await.is_none());
    }

    #[cfg(feature = "dem")]
    #[tokio::test]
    async fn canonical_dem_render_is_stored_under_the_tile_cache_key() {
        let cache = Arc::new(crate::cache::TileCache::new(8, 3600));
        let mut mgr = SourceManager::new().with_cache(Arc::clone(&cache));
        mgr.load_source(&raster_fixture("dem", "dem", "test-dem.cog.tif"))
            .await
            .unwrap();
        assert!(matches!(
            RasterSource::of(mgr.get("dem").unwrap().as_ref()),
            Some(RasterSource::Dem(_))
        ));

        let (z, x, y) = COVER;
        let tile = mgr
            .get_raster_tile_with_params("dem", z, x, y, 256, None, None)
            .await
            .unwrap()
            .expect("the tile is inside the fixture");
        assert_eq!(png_size(&tile.data), (256, 256));

        let stored = cache.get(&cover_key("dem")).await.expect("cached");
        assert_eq!(stored.data, tile.data);
    }
}

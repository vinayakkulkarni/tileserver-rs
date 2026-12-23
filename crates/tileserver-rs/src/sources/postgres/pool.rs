//! PostgreSQL connection pool with PostGIS support.

use deadpool_postgres::{ManagerConfig, Object, Pool, PoolError, RecyclingMethod, Timeouts};
use semver::Version;
use std::path::PathBuf;
use std::time::Duration;
use tokio_postgres::types::Type;

use crate::error::{Result, TileServerError};

use super::tls::{self, SslFiles};
use super::{MINIMUM_POSTGIS_VERSION, MINIMUM_POSTGRES_VERSION, ST_TILE_ENVELOPE_MARGIN_VERSION};

#[derive(Clone, Debug, Default)]
pub struct PoolSettings {
    pub max_size: usize,
    pub wait_timeout_ms: u64,
    pub create_timeout_ms: u64,
    pub recycle_timeout_ms: u64,
    pub pre_warm: bool,
}

#[derive(Clone, Debug)]
pub struct PostgresPool {
    id: String,
    pool: Pool,
    supports_tile_margin: bool,
    postgres_version: Version,
    postgis_version: Version,
}

impl PostgresPool {
    /// # Errors
    ///
    /// [`TileServerError::PostgresError`] for an invalid connection string or
    /// a missing or invalid `ssl_*` file,
    /// [`TileServerError::PostgresPoolError`] when the pool cannot connect,
    /// and [`TileServerError::PostgresVersionError`] when PostgreSQL or
    /// PostGIS is too old.
    pub async fn new(
        connection_string: &str,
        settings: PoolSettings,
        ssl_cert: Option<&PathBuf>,
        ssl_key: Option<&PathBuf>,
        ssl_root_cert: Option<&PathBuf>,
    ) -> Result<Self> {
        let (pg_config, ssl_mode) = tls::parse_connection_string(connection_string)?;
        let ssl_files = SslFiles {
            cert: ssl_cert.cloned(),
            key: ssl_key.cloned(),
            root_cert: ssl_root_cert.cloned(),
        };
        let tls_config =
            tokio::task::spawn_blocking(move || tls::client_config(ssl_mode, &ssl_files))
                .await
                .map_err(|e| TileServerError::PostgresError(format!("TLS setup failed: {e}")))??;

        let id = pg_config
            .get_dbname()
            .map(ToString::to_string)
            .unwrap_or_else(|| "postgres".to_string());

        let mgr_config = ManagerConfig {
            recycling_method: RecyclingMethod::Fast,
        };

        let mgr = tls::manager(pg_config, ssl_mode, tls_config, mgr_config);

        let timeouts = Timeouts {
            wait: Some(Duration::from_millis(settings.wait_timeout_ms)),
            create: Some(Duration::from_millis(settings.create_timeout_ms)),
            recycle: Some(Duration::from_millis(settings.recycle_timeout_ms)),
        };

        let pool = Pool::builder(mgr)
            .max_size(settings.max_size)
            .timeouts(timeouts)
            .runtime(deadpool_postgres::Runtime::Tokio1)
            .build()
            .map_err(|e| {
                TileServerError::PostgresPoolError(format!("failed to build pool: {}", e))
            })?;

        let mut result = Self {
            id: id.clone(),
            pool,
            supports_tile_margin: false,
            postgres_version: Version::new(0, 0, 0),
            postgis_version: Version::new(0, 0, 0),
        };

        // Get a connection to check versions
        let conn = result.pool.get().await.map_err(startup_error)?;

        // Check PostgreSQL version
        let pg_version = Self::get_postgres_version(&conn).await?;
        if pg_version < MINIMUM_POSTGRES_VERSION {
            return Err(TileServerError::PostgresVersionError(format!(
                "PostgreSQL {} is older than minimum required {}",
                pg_version, MINIMUM_POSTGRES_VERSION
            )));
        }

        // Check PostGIS version
        let postgis_version = Self::get_postgis_version(&conn).await?;
        if postgis_version < MINIMUM_POSTGIS_VERSION {
            return Err(TileServerError::PostgresVersionError(format!(
                "PostGIS {} is older than minimum required {}",
                postgis_version, MINIMUM_POSTGIS_VERSION
            )));
        }

        result.postgres_version = pg_version;
        result.postgis_version = postgis_version.clone();
        result.supports_tile_margin = postgis_version >= ST_TILE_ENVELOPE_MARGIN_VERSION;

        if !result.supports_tile_margin {
            tracing::warn!(
                "PostGIS {} is older than {}. Margin parameter in ST_TileEnvelope is not supported.",
                postgis_version,
                ST_TILE_ENVELOPE_MARGIN_VERSION
            );
        }

        tracing::info!(
            "Connected to PostgreSQL {} / PostGIS {} for source {}",
            result.postgres_version,
            result.postgis_version,
            id
        );

        Ok(result)
    }

    /// # Errors
    ///
    /// [`TileServerError::PostgresPoolError`] when no connection is available.
    pub async fn get(&self) -> Result<Object> {
        self.pool.get().await.map_err(|e| {
            TileServerError::PostgresPoolError(format!("failed to get connection: {}", e))
        })
    }

    /// Open every pool connection and prepare `queries` on each.
    ///
    /// # Errors
    ///
    /// [`TileServerError::PostgresPoolError`] when a connection cannot be
    /// opened.
    pub async fn warmup(&self, queries: &[(&str, &[Type])]) -> Result<()> {
        let max_size = self.pool.status().max_size;
        let mut connections = Vec::with_capacity(max_size);

        tracing::info!("Pre-warming {} database connections...", max_size);

        for i in 0..max_size {
            match self.pool.get().await {
                Ok(conn) => {
                    for (query, types) in queries {
                        if let Err(e) = conn.prepare_typed_cached(query, types).await {
                            tracing::warn!(
                                "Failed to prepare statement on connection {}: {}",
                                i,
                                e
                            );
                        }
                    }
                    connections.push(conn);
                }
                Err(e) => {
                    tracing::warn!("Failed to pre-warm connection {}: {}", i, e);
                }
            }
        }

        let warmed = connections.len();
        drop(connections);

        tracing::info!(
            "Pre-warmed {}/{} connections with {} prepared statements for pool '{}'",
            warmed,
            max_size,
            queries.len(),
            self.id
        );

        Ok(())
    }

    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Returns whether ST_TileEnvelope supports the margin parameter.
    #[must_use]
    pub fn supports_tile_margin(&self) -> bool {
        self.supports_tile_margin
    }

    #[must_use]
    pub fn postgres_version(&self) -> &Version {
        &self.postgres_version
    }

    #[must_use]
    pub fn postgis_version(&self) -> &Version {
        &self.postgis_version
    }

    /// Gets the PostgreSQL server version.
    async fn get_postgres_version(conn: &Object) -> Result<Version> {
        let row = conn
            .query_one(
                r"SELECT (regexp_matches(
                    current_setting('server_version'),
                    '^(\d+\.\d+)',
                    'g'
                ))[1] || '.0' as version;",
                &[],
            )
            .await
            .map_err(|e| {
                TileServerError::PostgresError(format!("failed to query PostgreSQL version: {}", e))
            })?;

        let version_str: String = row.get("version");
        version_str.parse().map_err(|e| {
            TileServerError::PostgresVersionError(format!(
                "invalid PostgreSQL version '{}': {}",
                version_str, e
            ))
        })
    }

    /// Gets the PostGIS library version.
    async fn get_postgis_version(conn: &Object) -> Result<Version> {
        let row = conn
            .query_one(
                r"SELECT (regexp_matches(
                    PostGIS_Lib_Version(),
                    '^(\d+\.\d+\.\d+)',
                    'g'
                ))[1] as version;",
                &[],
            )
            .await
            .map_err(|e| {
                TileServerError::PostgresError(format!("failed to query PostGIS version: {}", e))
            })?;

        let version_str: String = row.get("version");
        version_str.parse().map_err(|e| {
            TileServerError::PostgresVersionError(format!(
                "invalid PostGIS version '{}': {}",
                version_str, e
            ))
        })
    }
}

/// The first connection failed: report the full cause, such as the reason a
/// certificate was refused. [`PostgresPool::get`] keeps the short text, because
/// HTTP clients see its errors.
fn startup_error(error: PoolError) -> TileServerError {
    let cause = match &error {
        PoolError::Backend(e) => tls::error_chain(e),
        _ => error.to_string(),
    };
    TileServerError::PostgresPoolError(format!("failed to connect: {cause}"))
}

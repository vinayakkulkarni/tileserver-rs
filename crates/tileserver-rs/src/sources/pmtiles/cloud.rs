//! Cloud object storage PMTiles source (S3/Azure Blob/GCS) via `object_store` crate.

use async_trait::async_trait;
use pmtiles::{
    AsyncPmTilesReader, Compression as PmCompression, HashMapCache, ObjectStoreBackend, TileCoord,
    TileType,
};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::config::SourceConfig;
use crate::error::{Result, TileServerError};
use crate::sources::{TileCompression, TileData, TileFormat, TileMetadata, TileSource};

type CloudReader = AsyncPmTilesReader<ObjectStoreBackend, HashMapCache>;

pub struct CloudPmTilesSource {
    reader: Arc<RwLock<CloudReader>>,
    metadata: TileMetadata,
    tile_compression: TileCompression,
    native_format: TileFormat,
}

/// URL schemes recognized as cloud object storage paths.
const CLOUD_SCHEMES: &[&str] = &["s3://", "s3a://", "az://", "gs://"];

/// Returns `true` if the path starts with a cloud object storage URL scheme.
#[must_use]
pub fn is_cloud_url(path: &str) -> bool {
    CLOUD_SCHEMES.iter().any(|s| path.starts_with(s))
}

impl CloudPmTilesSource {
    /// # Errors
    ///
    /// [`TileServerError::ConfigError`] for an invalid URL or store setup, and
    /// [`TileServerError::MetadataError`] when the header cannot be read.
    pub async fn from_url(config: &SourceConfig) -> Result<Self> {
        let url_str = &config.path;

        tracing::info!("Opening cloud PMTiles source: {}", url_str);

        let backend = object_store_backend(config)?;
        let reader: CloudReader =
            AsyncPmTilesReader::try_from_source_and_cache(backend, HashMapCache::default())
                .await
                .map_err(|e| {
                    TileServerError::MetadataError(format!(
                        "failed to read PMTiles header from '{}': {}",
                        url_str, e
                    ))
                })?;

        let native_format = native_format(&reader, &config.id).await;
        let metadata_format = config.serve_as.unwrap_or(native_format);
        if config.serve_as.is_some() {
            tracing::info!(
                "Source '{}': native format {:?}, serving as {:?} (serve_as override)",
                config.id,
                native_format,
                metadata_format
            );
        }

        let vector_layers = reader
            .get_metadata()
            .await
            .ok()
            .and_then(|metadata| vector_layers(&metadata));

        let header = reader.get_header();
        let tile_compression = convert_compression(header.tile_compression);
        let metadata = TileMetadata {
            id: config.id.clone(),
            name: config.name.clone().unwrap_or_else(|| config.id.clone()),
            description: config.description.clone(),
            attribution: config.attribution.clone(),
            format: metadata_format,
            minzoom: header.min_zoom,
            maxzoom: header.max_zoom,
            bounds: Some([
                header.min_longitude,
                header.min_latitude,
                header.max_longitude,
                header.max_latitude,
            ]),
            center: Some([
                header.center_longitude,
                header.center_latitude,
                header.center_zoom as f64,
            ]),
            vector_layers,
        };

        tracing::info!(
            "Loaded cloud PMTiles source '{}': zoom {}-{}, format {:?}",
            config.id,
            header.min_zoom,
            header.max_zoom,
            metadata_format
        );

        Ok(Self {
            reader: Arc::new(RwLock::new(reader)),
            metadata,
            tile_compression,
            native_format,
        })
    }
}

/// Builds the object store and the object path from the source URL and the
/// source `options`.
fn object_store_backend(config: &SourceConfig) -> Result<ObjectStoreBackend> {
    let url_str = &config.path;
    let url: url::Url = url_str.parse().map_err(|e| {
        TileServerError::ConfigError(format!("invalid cloud storage URL '{}': {}", url_str, e))
    })?;

    let (store, path) = object_store::parse_url_opts(&url, config.options.iter().flatten())
        .map_err(|e| {
            TileServerError::ConfigError(format!(
                "failed to configure object store for '{}': {}",
                url_str, e
            ))
        })?;

    Ok(ObjectStoreBackend::new(store, path))
}

/// The tile format that the archive stores. When the header says `Unknown`,
/// one tile at the minimum zoom is read to detect MLT.
async fn native_format(reader: &CloudReader, source_id: &str) -> TileFormat {
    let header = reader.get_header();
    let format = tile_format(header.tile_type);

    if format == TileFormat::Unknown
        && let Ok(coord) = TileCoord::new(header.min_zoom, 0, 0)
        && let Ok(Some(sample)) = reader.get_tile(coord).await
        && crate::sources::detect_mlt_format(&sample)
    {
        tracing::info!(
            "Auto-detected MLT format for source '{}' via tile probe",
            source_id
        );
        return TileFormat::Mlt;
    }

    format
}

fn tile_format(tile_type: TileType) -> TileFormat {
    match tile_type {
        TileType::Mvt => TileFormat::Pbf,
        TileType::Png => TileFormat::Png,
        TileType::Jpeg => TileFormat::Jpeg,
        TileType::Webp => TileFormat::Webp,
        TileType::Avif => TileFormat::Avif,
        TileType::Mlt => TileFormat::Mlt,
        TileType::Unknown => TileFormat::Unknown,
    }
}

/// The `vector_layers` member of the archive's JSON metadata. Metadata that is
/// not JSON, or that has no such member, gives `None`.
fn vector_layers(metadata: &str) -> Option<serde_json::Value> {
    serde_json::from_str::<serde_json::Value>(metadata)
        .ok()?
        .get("vector_layers")
        .cloned()
}

fn convert_compression(compression: PmCompression) -> TileCompression {
    match compression {
        PmCompression::None => TileCompression::None,
        PmCompression::Gzip => TileCompression::Gzip,
        PmCompression::Brotli => TileCompression::Brotli,
        PmCompression::Zstd => TileCompression::Zstd,
        PmCompression::Unknown => TileCompression::None,
    }
}

#[async_trait]
impl TileSource for CloudPmTilesSource {
    async fn get_tile(&self, z: u8, x: u32, y: u32) -> Result<Option<TileData>> {
        let max_tile = 1u32 << z;
        if x >= max_tile || y >= max_tile {
            return Err(TileServerError::InvalidCoordinates { z, x, y });
        }

        if z < self.metadata.minzoom || z > self.metadata.maxzoom {
            return Ok(None);
        }

        let coord = match TileCoord::new(z, x, y) {
            Ok(c) => c,
            Err(_) => return Err(TileServerError::InvalidCoordinates { z, x, y }),
        };

        let reader = self.reader.read().await;

        match reader.get_tile(coord).await {
            Ok(Some(tile_data)) => Ok(Some(TileData {
                data: tile_data,
                format: self.native_format,
                compression: self.tile_compression,
            })),
            Ok(None) => Ok(None),
            Err(e) => {
                tracing::warn!("Error reading cloud tile z={} x={} y={}: {}", z, x, y, e);
                Ok(None)
            }
        }
    }

    fn metadata(&self) -> &TileMetadata {
        &self.metadata
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn pmtiles_config(id: &str, path: &str) -> SourceConfig {
        toml::from_str(&format!(
            "id = \"{id}\"\ntype = \"pmtiles\"\npath = \"{path}\""
        ))
        .unwrap()
    }

    /// Serves `data/tiles` as the bucket `bucket` on a local path-style S3
    /// endpoint. Returns a source config for the object `key` in that bucket.
    async fn fixture_bucket_config(id: &str, key: &str) -> SourceConfig {
        use axum::http::{HeaderValue, header::ETAG};
        let dir = format!("{}/../../data/tiles", env!("CARGO_MANIFEST_DIR"));
        let app = axum::Router::new()
            .nest_service("/bucket", tower_http::services::ServeDir::new(dir))
            .layer(
                tower_http::set_header::SetResponseHeaderLayer::if_not_present(
                    ETAG,
                    HeaderValue::from_static("\"fixture\""),
                ),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await });

        let mut config = pmtiles_config(id, &format!("s3://bucket/{key}"));
        config.options = Some(HashMap::from([
            ("aws_endpoint".to_string(), format!("http://{addr}")),
            ("aws_allow_http".to_string(), "true".to_string()),
            ("aws_skip_signature".to_string(), "true".to_string()),
            ("aws_region".to_string(), "us-east-1".to_string()),
        ]));
        config
    }

    /// Open `s3://bucket/protomaps-sample.pmtiles` through `object_store` and
    /// pmtiles' `ObjectStoreBackend`.
    #[tokio::test]
    async fn opens_an_archive_from_an_s3_compatible_endpoint() {
        let config = fixture_bucket_config("s3", "protomaps-sample.pmtiles").await;
        let source = CloudPmTilesSource::from_url(&config).await.unwrap();
        assert_eq!(source.metadata().id, "s3");
        assert_eq!(source.metadata().name, "s3", "the name defaults to the id");
        assert_eq!(source.metadata().format, TileFormat::Pbf);
        assert!(
            source.metadata().vector_layers.is_some(),
            "the fixture archive lists its vector layers"
        );
        let tile = source.get_tile(0, 0, 0).await.unwrap().unwrap();
        assert!(!tile.data.is_empty());
    }

    /// `serve_as` changes the format in the metadata. The tile bytes keep the
    /// format that the archive stores.
    #[tokio::test]
    async fn serve_as_overrides_the_metadata_format_only() {
        let mut config = fixture_bucket_config("s3-mlt", "protomaps-sample.pmtiles").await;
        config.serve_as = Some(TileFormat::Mlt);
        config.name = Some("Sample".to_string());
        let source = CloudPmTilesSource::from_url(&config).await.unwrap();
        assert_eq!(source.metadata().format, TileFormat::Mlt);
        assert_eq!(source.metadata().name, "Sample");
        let tile = source.get_tile(0, 0, 0).await.unwrap().unwrap();
        assert_eq!(tile.format, TileFormat::Pbf);
    }

    #[tokio::test]
    async fn from_url_missing_object_returns_metadata_error() {
        let config = fixture_bucket_config("s3-missing", "no-such-archive.pmtiles").await;
        let err = CloudPmTilesSource::from_url(&config)
            .await
            .err()
            .expect("an object that does not exist has no header");
        match err {
            TileServerError::MetadataError(msg) => {
                assert!(
                    msg.contains(
                        "failed to read PMTiles header from 's3://bucket/no-such-archive.pmtiles'"
                    ),
                    "the message must name the URL, got: {msg}"
                );
            }
            other => panic!("expected MetadataError, got {other:?}"),
        }
    }

    #[test]
    fn tile_format_maps_every_pmtiles_tile_type() {
        assert_eq!(tile_format(TileType::Mvt), TileFormat::Pbf);
        assert_eq!(tile_format(TileType::Png), TileFormat::Png);
        assert_eq!(tile_format(TileType::Jpeg), TileFormat::Jpeg);
        assert_eq!(tile_format(TileType::Webp), TileFormat::Webp);
        assert_eq!(tile_format(TileType::Avif), TileFormat::Avif);
        assert_eq!(tile_format(TileType::Mlt), TileFormat::Mlt);
        assert_eq!(tile_format(TileType::Unknown), TileFormat::Unknown);
    }

    #[test]
    fn vector_layers_reads_the_member_from_json_metadata() {
        let layers = vector_layers(r#"{"name":"x","vector_layers":[{"id":"roads"}]}"#);
        assert_eq!(layers, Some(serde_json::json!([{"id": "roads"}])));
    }

    #[test]
    fn vector_layers_is_none_without_the_member_or_without_json() {
        assert_eq!(vector_layers(r#"{"name":"x"}"#), None);
        assert_eq!(vector_layers("not json"), None);
        assert_eq!(vector_layers(""), None);
    }

    #[test]
    fn test_is_cloud_url_s3() {
        assert!(is_cloud_url("s3://bucket/path/tiles.pmtiles"));
        assert!(is_cloud_url("s3a://bucket/path/tiles.pmtiles"));
    }

    #[test]
    fn test_is_cloud_url_azure() {
        assert!(is_cloud_url("az://container/tiles.pmtiles"));
    }

    #[test]
    fn test_is_cloud_url_gcs() {
        assert!(is_cloud_url("gs://bucket/tiles.pmtiles"));
    }

    #[test]
    fn test_is_cloud_url_not_cloud() {
        assert!(!is_cloud_url("/local/path/tiles.pmtiles"));
        assert!(!is_cloud_url("https://example.com/tiles.pmtiles"));
        assert!(!is_cloud_url("http://example.com/tiles.pmtiles"));
        assert!(!is_cloud_url("./relative/path.pmtiles"));
    }

    #[test]
    fn test_is_cloud_url_empty_string() {
        assert!(!is_cloud_url(""));
    }

    #[test]
    fn test_is_cloud_url_scheme_prefix_only() {
        assert!(is_cloud_url("s3://"));
        assert!(is_cloud_url("gs://"));
        assert!(is_cloud_url("az://"));
    }

    #[test]
    fn test_is_cloud_url_case_sensitive() {
        assert!(!is_cloud_url("S3://bucket/key"));
        assert!(!is_cloud_url("GS://bucket/key"));
    }

    #[test]
    fn test_convert_compression_all_variants() {
        assert_eq!(
            convert_compression(PmCompression::None),
            TileCompression::None
        );
        assert_eq!(
            convert_compression(PmCompression::Gzip),
            TileCompression::Gzip
        );
        assert_eq!(
            convert_compression(PmCompression::Brotli),
            TileCompression::Brotli
        );
        assert_eq!(
            convert_compression(PmCompression::Zstd),
            TileCompression::Zstd
        );
        assert_eq!(
            convert_compression(PmCompression::Unknown),
            TileCompression::None
        );
    }

    fn make_config(path: &str) -> crate::config::SourceConfig {
        crate::config::SourceConfig {
            id: "test-cloud".to_string(),
            source_type: crate::config::SourceType::PMTiles,
            path: path.to_string(),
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
            pixel_selection: crate::config::PixelSelectionMethod::default(),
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
    async fn from_url_invalid_url_string_returns_config_error() {
        let cfg = make_config("not a valid url at all");
        let result = CloudPmTilesSource::from_url(&cfg).await;
        let err = result
            .err()
            .expect("malformed URL must fail before any network call");
        match err {
            TileServerError::ConfigError(msg) => {
                assert!(
                    msg.contains("invalid cloud storage URL"),
                    "error message must explain the failure, got: {msg}"
                );
            }
            other => panic!("expected ConfigError, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn from_url_unknown_scheme_returns_config_error() {
        let cfg = make_config("ftp://example.com/tiles.pmtiles");
        let result = CloudPmTilesSource::from_url(&cfg).await;
        let err = result
            .err()
            .expect("unknown scheme must fail at object_store parsing");
        match err {
            TileServerError::ConfigError(msg) => {
                assert!(
                    msg.contains("failed to configure object store"),
                    "must surface object_store error, got: {msg}"
                );
            }
            other => panic!("expected ConfigError, got {other:?}"),
        }
    }
}

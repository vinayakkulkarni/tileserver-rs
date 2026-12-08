//! PMTiles source re-exports for local file, HTTP remote, and cloud storage backends.

#[cfg(feature = "cloud")]
pub mod cloud;
pub mod http;
pub mod local;
#[cfg(feature = "sftp")]
pub mod sftp;

use ::pmtiles::Compression;

use super::TileCompression;

/// The tile compression a PMTiles header names. An archive that does not
/// name one stores its tiles as they are.
fn convert_compression(compression: Compression) -> TileCompression {
    match compression {
        Compression::None | Compression::Unknown => TileCompression::None,
        Compression::Gzip => TileCompression::Gzip,
        Compression::Brotli => TileCompression::Brotli,
        Compression::Zstd => TileCompression::Zstd,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn convert_compression_maps_every_variant() {
        let cases = [
            (Compression::None, TileCompression::None),
            (Compression::Unknown, TileCompression::None),
            (Compression::Gzip, TileCompression::Gzip),
            (Compression::Brotli, TileCompression::Brotli),
            (Compression::Zstd, TileCompression::Zstd),
        ];
        for (from, to) in cases {
            assert_eq!(convert_compression(from), to);
        }
    }
}

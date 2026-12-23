//! TLS for PostgreSQL connections, with the `sslmode` rules of libpq.
//!
//! `tokio-postgres` knows only `disable`, `prefer` and `require`, and leaves
//! certificate checks to the TLS connector. This module reads `sslmode` from
//! the connection string, adds `verify-ca` and `verify-full`, and builds the
//! rustls connector that each mode needs.

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;

use deadpool_postgres::{ConfigConnectImpl, Connect, Manager, ManagerConfig};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::client::{verify_server_cert_signed_by_trust_anchor, verify_server_name};
use rustls::crypto::{CryptoProvider, verify_tls12_signature, verify_tls13_signature};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName, UnixTime};
use rustls::server::ParsedCertificate;
use rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, RootCertStore, SignatureScheme,
};
use tokio::task::JoinHandle;
use tokio_postgres::error::SqlState;
use tokio_postgres::{Client, Config, Error, NoTls};
use tokio_postgres_rustls::MakeRustlsConnect;

use crate::error::{Result, TileServerError};

/// The `sslmode` of a connection string.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SslMode {
    Disable,
    Prefer,
    Require,
    VerifyCa,
    VerifyFull,
}

impl SslMode {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "disable" => Ok(Self::Disable),
            "prefer" => Ok(Self::Prefer),
            "require" => Ok(Self::Require),
            "verify-ca" => Ok(Self::VerifyCa),
            "verify-full" => Ok(Self::VerifyFull),
            // The value is not echoed: a malformed string can put part of the
            // password here.
            _ => Err(TileServerError::PostgresError(
                "unknown sslmode in the connection string: use disable, prefer, require, \
                 verify-ca or verify-full"
                    .to_string(),
            )),
        }
    }

    /// Whether the server certificate must chain to a trusted root. As in
    /// libpq, `require` checks it only when a root certificate is configured.
    fn checks_ca(self, has_root_cert: bool) -> bool {
        match self {
            Self::Disable | Self::Prefer => false,
            Self::Require => has_root_cert,
            Self::VerifyCa | Self::VerifyFull => true,
        }
    }
}

/// The `ssl_*` paths of the `[postgres]` config section.
#[derive(Clone, Debug, Default)]
pub(super) struct SslFiles {
    pub cert: Option<PathBuf>,
    pub key: Option<PathBuf>,
    pub root_cert: Option<PathBuf>,
}

/// Parse a connection string, including the `sslmode` values that the driver
/// rejects.
///
/// Errors never contain any part of the string, because it holds the password.
pub(super) fn parse_connection_string(connection_string: &str) -> Result<(Config, SslMode)> {
    let values = ssl_mode_values(connection_string);
    let mode = values.last().map_or(Ok(SslMode::Prefer), |range| {
        SslMode::parse(&connection_string[range.clone()])
    })?;

    let mut for_driver = connection_string.to_string();
    for range in values.into_iter().rev() {
        if connection_string[range.clone()].starts_with("verify-") {
            for_driver.replace_range(range, "require");
        }
    }
    let config = for_driver
        .parse()
        .map_err(|_| TileServerError::PostgresError("invalid connection string".to_string()))?;
    Ok((config, mode))
}

/// Byte ranges of every `sslmode` value, found with the driver's own rules.
fn ssl_mode_values(s: &str) -> Vec<Range<usize>> {
    ["postgres://", "postgresql://"]
        .iter()
        .find_map(|scheme| s.strip_prefix(scheme))
        .map_or_else(|| keyword_values(s), |rest| url_values(s, rest))
}

/// `postgresql://user:pass@host/db?sslmode=…`
fn url_values(s: &str, rest: &str) -> Vec<Range<usize>> {
    const KEY: &str = "sslmode=";
    // The credentials end at the first `@`, so a `?` in the password does not
    // start the parameters.
    let after_credentials = rest.find('@').map_or(rest, |at| &rest[at + 1..]);
    let Some((_, params)) = after_credentials.split_once('?') else {
        return Vec::new();
    };
    let mut start = s.len() - params.len();
    let mut values = Vec::new();
    for param in params.split('&') {
        if param.starts_with(KEY) {
            values.push(start + KEY.len()..start + param.len());
        }
        start += param.len() + 1;
    }
    values
}

/// `host=… password='…' sslmode=…`
fn keyword_values(s: &str) -> Vec<Range<usize>> {
    let mut values = Vec::new();
    let mut rest = s;
    while let Some((key, value)) = rest.split_once('=') {
        let value = value.trim_start();
        let (quoted, body) = value
            .strip_prefix('\'')
            .map_or((false, value), |body| (true, body));
        let end = keyword_value_end(body, quoted);
        if key.trim() == "sslmode" {
            let start = s.len() - body.len();
            values.push(start..start + end);
        }
        rest = &body[end..];
        if quoted {
            rest = rest.strip_prefix('\'').unwrap_or(rest);
        }
    }
    values
}

fn keyword_value_end(body: &str, quoted: bool) -> usize {
    let mut escaped = false;
    for (i, c) in body.char_indices() {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if (quoted && c == '\'') || (!quoted && c.is_whitespace()) {
            return i;
        }
    }
    body.len()
}

/// Build the TLS client config for `mode`; `None` for `disable`.
///
/// Reads certificate files, so call it off the async runtime.
pub(super) fn client_config(mode: SslMode, files: &SslFiles) -> Result<Option<ClientConfig>> {
    let client_auth = match (&files.cert, &files.key) {
        (Some(cert), Some(key)) => Some((cert, key)),
        (None, None) => None,
        _ => {
            return Err(TileServerError::PostgresError(
                "ssl_cert and ssl_key must be set together".to_string(),
            ));
        }
    };
    if mode == SslMode::Disable {
        if client_auth.is_some() || files.root_cert.is_some() {
            tracing::warn!("sslmode=disable: the PostgreSQL ssl_* settings are not used");
        }
        return Ok(None);
    }
    if mode == SslMode::Prefer && files.root_cert.is_some() {
        tracing::warn!(
            "ssl_root_cert is set, but sslmode=prefer does not check the server certificate; \
             use sslmode=verify-full"
        );
    }

    let check_ca = mode.checks_ca(files.root_cert.is_some());
    let root_certs = match &files.root_cert {
        Some(path) => load_certs("ssl_root_cert", path)?,
        None if check_ca => system_root_certs()?,
        None => Vec::new(),
    };
    let mut roots = RootCertStore::empty();
    if let Some(path) = &files.root_cert {
        for cert in &root_certs {
            roots
                .add(cert.clone())
                .map_err(|e| file_error("ssl_root_cert", path, e))?;
        }
    } else {
        // System stores can hold certificates that webpki cannot parse.
        roots.add_parsable_certificates(root_certs.iter().cloned());
    }

    // Explicit provider: rustls panics on an ambiguous process default when
    // another dependency also enables `ring`.
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let verifier = ServerVerifier {
        trust: check_ca.then_some(Trust {
            roots,
            root_certs,
            check_hostname: mode == SslMode::VerifyFull,
        }),
        provider: provider.clone(),
    };
    let builder = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| TileServerError::PostgresError(format!("TLS setup failed: {e}")))?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier));

    let mut config = match client_auth {
        None => builder.with_no_client_auth(),
        Some((cert_path, key_path)) => {
            let certs = load_certs("ssl_cert", cert_path)?;
            let key = PrivateKeyDer::from_pem_file(key_path)
                .map_err(|e| file_error("ssl_key", key_path, e))?;
            builder
                .with_client_auth_cert(certs, key)
                .map_err(|e| file_error("ssl_key", key_path, e))?
        }
    };
    // Required by `sslnegotiation=direct`; other servers ignore it.
    config.alpn_protocols = vec![b"postgresql".to_vec()];
    Ok(Some(config))
}

fn load_certs(setting: &str, path: &Path) -> Result<Vec<CertificateDer<'static>>> {
    let certs = CertificateDer::pem_file_iter(path)
        .and_then(Iterator::collect::<std::result::Result<Vec<_>, _>>)
        .map_err(|e| file_error(setting, path, e))?;
    if certs.is_empty() {
        return Err(file_error(setting, path, "no PEM certificate in the file"));
    }
    Ok(certs)
}

fn system_root_certs() -> Result<Vec<CertificateDer<'static>>> {
    let loaded = rustls_native_certs::load_native_certs();
    if loaded.certs.is_empty() {
        return Err(TileServerError::PostgresError(
            "no trusted root certificates on this system: set ssl_root_cert".to_string(),
        ));
    }
    Ok(loaded.certs)
}

fn file_error(setting: &str, path: &Path, reason: impl std::fmt::Display) -> TileServerError {
    TileServerError::PostgresError(format!("{setting} '{}': {reason}", path.display()))
}

/// Create the pool manager for `mode`. `tls` comes from [`client_config`].
pub(super) fn manager(
    pg_config: Config,
    mode: SslMode,
    tls: Option<ClientConfig>,
    config: ManagerConfig,
) -> Manager {
    let Some(tls) = tls.map(MakeRustlsConnect::new) else {
        return Manager::from_config(pg_config, NoTls, config);
    };
    if mode == SslMode::Prefer {
        Manager::from_connect(pg_config, PreferTls(tls), config)
    } else {
        Manager::from_config(pg_config, tls, config)
    }
}

/// `sslmode=prefer`: TLS first, then plaintext when that attempt fails.
///
/// The driver falls back only when the server answers "no TLS". libpq also
/// falls back when the handshake fails or `pg_hba.conf` rejects TLS, and
/// servers that worked before TLS support depend on that.
struct PreferTls(MakeRustlsConnect);

type ConnectResult = std::result::Result<(Client, JoinHandle<()>), Error>;

impl Connect for PreferTls {
    fn connect(
        &self,
        pg_config: &Config,
    ) -> Pin<Box<dyn Future<Output = ConnectResult> + Send + '_>> {
        let with_tls = ConfigConnectImpl {
            tls: self.0.clone(),
        };
        let pg_config = pg_config.clone();
        Box::pin(async move {
            match with_tls.connect(&pg_config).await {
                Err(e) if plaintext_can_help(&e) => {
                    tracing::warn!(
                        "PostgreSQL connection with TLS failed, trying without TLS \
                         (sslmode=prefer): {}",
                        error_chain(&e)
                    );
                    ConfigConnectImpl { tls: NoTls }.connect(&pg_config).await
                }
                result => result,
            }
        })
    }
}

/// Database errors such as a wrong password are the same without TLS. Only a
/// `pg_hba.conf` rejection depends on it.
fn plaintext_can_help(error: &Error) -> bool {
    error
        .as_db_error()
        .is_none_or(|e| *e.code() == SqlState::INVALID_AUTHORIZATION_SPECIFICATION)
}

/// An error with all its causes. The driver's own text for a failed handshake
/// is only "error performing TLS handshake".
pub(super) fn error_chain(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

#[derive(Debug)]
struct Trust {
    roots: RootCertStore,
    root_certs: Vec<CertificateDer<'static>>,
    check_hostname: bool,
}

/// Checks the server certificate as far as the `sslmode` asks for.
///
/// The handshake signature is always checked: SCRAM channel binding relies on
/// the server holding the key of the certificate it sends.
#[derive(Debug)]
struct ServerVerifier {
    trust: Option<Trust>,
    provider: Arc<CryptoProvider>,
}

impl ServerCertVerifier for ServerVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        now: UnixTime,
    ) -> std::result::Result<ServerCertVerified, rustls::Error> {
        let Some(trust) = &self.trust else {
            return Ok(ServerCertVerified::assertion());
        };
        let cert = ParsedCertificate::try_from(end_entity)?;
        let chain = verify_server_cert_signed_by_trust_anchor(
            &cert,
            &trust.roots,
            intermediates,
            now,
            self.provider.signature_verification_algorithms.all,
        );
        match chain {
            Ok(()) => {}
            // `openssl req -x509` marks a self-signed server certificate as a
            // CA. webpki refuses a CA certificate as a server certificate,
            // libpq accepts it when it is the configured root. Expiry is
            // checked before this rule and has its own error.
            Err(rustls::Error::InvalidCertificate(CertificateError::Other(_)))
                if trust.root_certs.contains(end_entity) => {}
            Err(e) => return Err(e),
        }
        if trust.check_hostname {
            verify_server_name(&cert, server_name)?;
        }
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(
            message,
            cert,
            dss,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(
            message,
            cert,
            dss,
            &self.provider.signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rcgen::{BasicConstraints, CertificateParams, CertifiedIssuer, IsCa, KeyPair};
    use std::time::Duration;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    const SECRET: &str = "s3cr3t";

    fn mode_of(connection_string: &str) -> SslMode {
        parse_connection_string(connection_string).unwrap().1
    }

    #[test]
    fn reads_every_ssl_mode_from_a_url() {
        for (value, expected) in [
            ("disable", SslMode::Disable),
            ("prefer", SslMode::Prefer),
            ("require", SslMode::Require),
            ("verify-ca", SslMode::VerifyCa),
            ("verify-full", SslMode::VerifyFull),
        ] {
            let url = format!("postgresql://u:p@db/gis?connect_timeout=5&sslmode={value}");
            assert_eq!(mode_of(&url), expected);
            assert_eq!(
                mode_of(&format!("host=db sslmode={value} user=u")),
                expected
            );
        }
        assert_eq!(mode_of("postgresql://u:p@db/gis"), SslMode::Prefer);
        assert_eq!(mode_of("host=db user=u"), SslMode::Prefer);
    }

    #[test]
    fn driver_config_requires_tls_and_keeps_the_other_fields() {
        for s in [
            "postgres://u:s3cr3t@db:6432/gis?sslmode=verify-full&application_name=tiles",
            "host=db port=6432 user=u password='s3cr3t' dbname=gis sslmode='verify-full' application_name=tiles",
        ] {
            let (config, mode) = parse_connection_string(s).unwrap();
            assert_eq!(mode, SslMode::VerifyFull);
            assert_eq!(
                config.get_ssl_mode(),
                tokio_postgres::config::SslMode::Require
            );
            assert_eq!(config.get_password(), Some(SECRET.as_bytes()));
            assert_eq!(config.get_ports(), [6432]);
            assert_eq!(config.get_dbname(), Some("gis"));
            assert_eq!(config.get_application_name(), Some("tiles"));
        }
    }

    #[test]
    fn an_ssl_mode_inside_the_password_is_not_an_option() {
        for s in [
            "postgresql://u:a?sslmode=verify-ca@db/gis",
            r"host=db user=u password='a\' sslmode=verify-ca'",
            r"host=db user=u password=a\ sslmode=verify-ca",
        ] {
            let (config, mode) = parse_connection_string(s).unwrap();
            assert_eq!(mode, SslMode::Prefer, "{s}");
            let password = std::str::from_utf8(config.get_password().unwrap()).unwrap();
            assert!(password.ends_with("sslmode=verify-ca"), "{password}");
        }
    }

    #[test]
    fn the_last_ssl_mode_wins() {
        assert_eq!(
            mode_of("postgresql://db/gis?sslmode=verify-ca&sslmode=disable"),
            SslMode::Disable
        );
    }

    #[test]
    fn bad_strings_fail_without_the_password() {
        for s in [
            "postgresql://u:s3cr3t@db/gis?sslmode=allow",
            "postgresql://u:s3cr3t@db/gis?sslmode=",
            "host=db password=s3cr3t sslmode=s3cr3t",
            // The driver names the unknown option, here a piece of the password.
            "host=db password=my s3cr3t=x",
            "postgresql://u:s3cr3t@db:notaport/gis",
        ] {
            let error = parse_connection_string(s).unwrap_err().to_string();
            assert!(!error.contains(SECRET), "{error}");
        }
    }

    #[test]
    fn only_these_modes_check_the_ca() {
        // (mode, without ssl_root_cert, with ssl_root_cert)
        for (mode, without, with) in [
            (SslMode::Disable, false, false),
            (SslMode::Prefer, false, false),
            (SslMode::Require, false, true),
            (SslMode::VerifyCa, true, true),
            (SslMode::VerifyFull, true, true),
        ] {
            assert_eq!(mode.checks_ca(false), without, "{mode:?}");
            assert_eq!(mode.checks_ca(true), with, "{mode:?}");
        }
    }

    fn ca(name: &str) -> CertifiedIssuer<'static, KeyPair> {
        let mut params = CertificateParams::new(Vec::new()).unwrap();
        params
            .distinguished_name
            .push(rcgen::DnType::CommonName, name);
        params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        CertifiedIssuer::self_signed(params, KeyPair::generate().unwrap()).unwrap()
    }

    fn write(dir: &tempfile::TempDir, name: &str, content: &str) -> PathBuf {
        let path = dir.path().join(name);
        std::fs::write(&path, content).unwrap();
        path
    }

    fn config_error(mode: SslMode, files: &SslFiles) -> String {
        client_config(mode, files).unwrap_err().to_string()
    }

    #[test]
    fn a_certificate_without_its_key_is_an_error_in_every_mode() {
        for mode in [SslMode::Disable, SslMode::Prefer, SslMode::VerifyFull] {
            for (cert, key) in [(Some("c.crt".into()), None), (None, Some("c.key".into()))] {
                let files = SslFiles {
                    cert,
                    key,
                    root_cert: None,
                };
                assert!(config_error(mode, &files).contains("must be set together"));
            }
        }
    }

    #[test]
    fn bad_files_fail_with_the_setting_and_the_path() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing.pem");
        let text = write(&dir, "text.pem", "not a certificate");
        let broken = write(
            &dir,
            "broken.pem",
            "-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n",
        );
        let key = KeyPair::generate().unwrap();
        let cert = CertificateParams::new(vec!["client".into()])
            .unwrap()
            .self_signed(&key)
            .unwrap();
        let good_cert = write(&dir, "client.crt", &cert.pem());
        let other_key = write(
            &dir,
            "other.key",
            &KeyPair::generate().unwrap().serialize_pem(),
        );

        for path in [&missing, &text, &broken] {
            let error = config_error(
                SslMode::Prefer,
                &SslFiles {
                    root_cert: Some(path.clone()),
                    ..SslFiles::default()
                },
            );
            assert!(error.contains("ssl_root_cert"), "{error}");
            assert!(error.contains(path.to_str().unwrap()), "{error}");
        }
        for (cert, key, setting, path) in [
            (&missing, &other_key, "ssl_cert", &missing),
            (&good_cert, &missing, "ssl_key", &missing),
            (&good_cert, &text, "ssl_key", &text),
            // A key that belongs to another certificate.
            (&good_cert, &other_key, "ssl_key", &other_key),
        ] {
            let error = config_error(
                SslMode::Require,
                &SslFiles {
                    cert: Some(cert.clone()),
                    key: Some(key.clone()),
                    root_cert: None,
                },
            );
            assert!(error.contains(setting), "{error}");
            assert!(error.contains(path.to_str().unwrap()), "{error}");
        }
    }

    #[test]
    fn disable_builds_no_tls_config() {
        let files = SslFiles {
            root_cert: Some("/does/not/exist".into()),
            ..SslFiles::default()
        };
        assert!(client_config(SslMode::Disable, &files).unwrap().is_none());
    }

    #[test]
    fn verify_full_uses_the_system_roots_without_a_root_cert() {
        assert!(
            client_config(SslMode::VerifyFull, &SslFiles::default())
                .unwrap()
                .is_some()
        );
    }

    fn verifier(root: Option<&CertificateDer<'static>>, check_hostname: bool) -> ServerVerifier {
        ServerVerifier {
            trust: root.map(|root| {
                let mut roots = RootCertStore::empty();
                roots.add(root.clone()).unwrap();
                Trust {
                    roots,
                    root_certs: vec![root.clone()],
                    check_hostname,
                }
            }),
            provider: Arc::new(rustls::crypto::aws_lc_rs::default_provider()),
        }
    }

    fn accepts(verifier: &ServerVerifier, cert: &CertificateDer<'_>, host: &str) -> bool {
        accepts_at(verifier, cert, host, UnixTime::now())
    }

    fn accepts_at(
        verifier: &ServerVerifier,
        cert: &CertificateDer<'_>,
        host: &str,
        now: UnixTime,
    ) -> bool {
        let host = ServerName::try_from(host.to_string()).unwrap();
        verifier
            .verify_server_cert(cert, &[], &host, &[], now)
            .is_ok()
    }

    #[test]
    fn checks_the_ca_and_the_hostname_only_when_asked() {
        let trusted = ca("trusted");
        let other = ca("other");
        let cert = CertificateParams::new(vec!["db.example.com".into()])
            .unwrap()
            .signed_by(&KeyPair::generate().unwrap(), &trusted)
            .unwrap();

        let none = verifier(None, false);
        assert!(accepts(&none, cert.der(), "other.example.com"));

        let verify_ca = verifier(Some(trusted.der()), false);
        assert!(accepts(&verify_ca, cert.der(), "other.example.com"));
        assert!(!accepts(
            &verifier(Some(other.der()), false),
            cert.der(),
            "db.example.com"
        ));

        let verify_full = verifier(Some(trusted.der()), true);
        assert!(accepts(&verify_full, cert.der(), "db.example.com"));
        assert!(!accepts(&verify_full, cert.der(), "other.example.com"));
    }

    #[test]
    fn a_self_signed_ca_certificate_is_accepted_only_as_its_own_root() {
        let mut params = CertificateParams::new(vec!["db.example.com".into()]).unwrap();
        params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        params.not_before = rcgen::date_time_ymd(2020, 1, 1);
        params.not_after = rcgen::date_time_ymd(2100, 1, 1);
        let cert = params.self_signed(&KeyPair::generate().unwrap()).unwrap();

        let pinned = verifier(Some(cert.der()), true);
        assert!(accepts(&pinned, cert.der(), "db.example.com"));
        assert!(!accepts(&pinned, cert.der(), "other.example.com"));
        let year_2110 = UnixTime::since_unix_epoch(Duration::from_secs(140 * 365 * 86_400));
        assert!(!accepts_at(
            &pinned,
            cert.der(),
            "db.example.com",
            year_2110
        ));

        let other = ca("other");
        assert!(!accepts(
            &verifier(Some(other.der()), true),
            cert.der(),
            "db.example.com"
        ));
    }

    /// Protocol codes that start a connection, from the PostgreSQL docs.
    const SSL_REQUEST: u32 = 80_877_103;
    const PROTOCOL_3_0: u32 = 196_608;

    /// Offers TLS, then breaks the handshake. Answers a plaintext startup with
    /// "wrong password". Returns the code of each connection it saw.
    async fn server_with_broken_tls(ssl_mode: &str) -> (Vec<u32>, String) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
        let log = seen.clone();
        let server = tokio::spawn(async move {
            loop {
                let (mut socket, _) = listener.accept().await.unwrap();
                let _len = socket.read_u32().await.unwrap();
                let code = socket.read_u32().await.unwrap();
                log.lock().unwrap().push(code);
                if code == SSL_REQUEST {
                    socket.write_all(b"Snot a TLS server").await.unwrap();
                } else {
                    let fields = b"SFATAL\0C28P01\0Mwrong password\0\0";
                    socket.write_u8(b'E').await.unwrap();
                    socket.write_u32(fields.len() as u32 + 4).await.unwrap();
                    socket.write_all(fields).await.unwrap();
                }
            }
        });

        let url = format!("postgresql://u:{SECRET}@127.0.0.1:{port}/gis?sslmode={ssl_mode}");
        let settings = super::super::PoolSettings {
            max_size: 1,
            wait_timeout_ms: 10_000,
            create_timeout_ms: 10_000,
            recycle_timeout_ms: 10_000,
            pre_warm: false,
        };
        let error = super::super::PostgresPool::new(&url, settings, None, None, None)
            .await
            .unwrap_err()
            .to_string();
        server.abort();
        let seen = seen.lock().unwrap().clone();
        (seen, error)
    }

    #[tokio::test]
    async fn prefer_falls_back_to_plaintext_when_the_handshake_fails() {
        let (seen, error) = server_with_broken_tls("prefer").await;
        assert_eq!(seen, [SSL_REQUEST, PROTOCOL_3_0]);
        assert!(error.contains("wrong password"), "{error}");
    }

    #[tokio::test]
    async fn require_never_sends_a_plaintext_startup() {
        let (seen, error) = server_with_broken_tls("require").await;
        assert_eq!(seen, [SSL_REQUEST]);
        assert!(error.contains("TLS handshake: "), "no cause: {error}");
        assert!(!error.contains(SECRET), "{error}");
    }
}

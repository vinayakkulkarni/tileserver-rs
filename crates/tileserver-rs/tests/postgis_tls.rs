//! End-to-end tests against a PostGIS server that accepts only TLS.
//!
//! `.github/scripts/start-postgis-tls.sh` starts the server and writes its
//! certificates to `target/postgis-tls`. Like `postgis_live.rs`, these tests
//! FAIL when the server is not there.

#![cfg(feature = "postgres-integration")]

mod common;

use std::path::PathBuf;

use serde_json::json;
use tileserver_rs::config::PostgresConfig;
use tileserver_rs::sources::SourceManager;
use tileserver_rs::{PoolSettings, PostgresPool};

fn tls_file(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/postgis-tls")
        .join(name)
}

fn url(user: &str, host: &str, params: &str) -> String {
    let port = std::env::var("POSTGIS_TLS_PORT").unwrap_or_else(|_| "55433".to_string());
    format!("postgresql://{user}@{host}:{port}/tiles{params}")
}

const PASSWORD_USER: &str = "tileserver:tileserver";

/// Connect with these settings; `Ok(true)` when the session uses TLS.
async fn connect(
    url: &str,
    root_cert: Option<&str>,
    client_cert: Option<&str>,
) -> Result<bool, String> {
    let settings = PoolSettings {
        max_size: 1,
        wait_timeout_ms: 20_000,
        create_timeout_ms: 20_000,
        recycle_timeout_ms: 20_000,
        pre_warm: false,
    };
    let root_cert = root_cert.map(tls_file);
    let cert = client_cert.map(|name| tls_file(&format!("{name}.crt")));
    let key = client_cert.map(|name| tls_file(&format!("{name}.key")));
    let pool = PostgresPool::new(
        url,
        settings,
        cert.as_ref(),
        key.as_ref(),
        root_cert.as_ref(),
    )
    .await
    .map_err(|e| e.to_string())?;
    let conn = pool.get().await.map_err(|e| e.to_string())?;
    let row = conn
        .query_one(
            "SELECT ssl FROM pg_stat_ssl WHERE pid = pg_backend_pid()",
            &[],
        )
        .await
        .map_err(|e| e.to_string())?;
    Ok(row.get(0))
}

#[tokio::test]
async fn encrypts_without_a_ca_for_prefer_and_require() {
    for params in ["", "?sslmode=prefer", "?sslmode=require"] {
        // 127.0.0.1 is not in the certificate: these modes do not check it.
        let url = url(PASSWORD_USER, "127.0.0.1", params);
        assert_eq!(connect(&url, None, None).await, Ok(true), "{params}");
    }
}

#[tokio::test]
async fn disable_is_rejected_by_the_server() {
    let url = url(PASSWORD_USER, "localhost", "?sslmode=disable");
    let error = connect(&url, None, None).await.unwrap_err();
    assert!(error.contains("no encryption"), "{error}");
}

#[tokio::test]
async fn prefer_falls_back_when_pg_hba_rejects_tls() {
    let user = "plainuser:plainuser";
    let prefer = url(user, "localhost", "");
    assert_eq!(connect(&prefer, None, None).await, Ok(false));

    let require = url(user, "localhost", "?sslmode=require");
    let error = connect(&require, None, None).await.unwrap_err();
    assert!(error.contains("no pg_hba.conf entry"), "{error}");
}

#[tokio::test]
async fn verify_full_checks_the_ca_and_the_hostname() {
    let localhost = url(PASSWORD_USER, "localhost", "?sslmode=verify-full");
    assert_eq!(connect(&localhost, Some("ca.crt"), None).await, Ok(true));

    let error = connect(&localhost, Some("other-ca.crt"), None)
        .await
        .unwrap_err();
    assert!(error.contains("UnknownIssuer"), "{error}");
    // The test CA is not in the operating system's store.
    connect(&localhost, None, None).await.unwrap_err();

    let by_ip = url(PASSWORD_USER, "127.0.0.1", "?sslmode=verify-full");
    let error = connect(&by_ip, Some("ca.crt"), None).await.unwrap_err();
    assert!(error.contains("not valid for name"), "{error}");
}

#[tokio::test]
async fn verify_ca_and_require_with_a_root_check_only_the_ca() {
    for mode in ["verify-ca", "require"] {
        let by_ip = url(PASSWORD_USER, "127.0.0.1", &format!("?sslmode={mode}"));
        assert_eq!(
            connect(&by_ip, Some("ca.crt"), None).await,
            Ok(true),
            "{mode}"
        );
        let error = connect(&by_ip, Some("other-ca.crt"), None)
            .await
            .unwrap_err();
        assert!(error.contains("UnknownIssuer"), "{mode}: {error}");
    }
}

#[tokio::test]
async fn mtls_needs_the_client_certificate() {
    let url = url("certuser", "localhost", "?sslmode=verify-full");
    assert_eq!(
        connect(&url, Some("ca.crt"), Some("client")).await,
        Ok(true)
    );
    let error = connect(&url, Some("ca.crt"), None).await.unwrap_err();
    assert!(error.contains("certificate"), "{error}");
}

fn config(root_cert: &str) -> PostgresConfig {
    serde_json::from_value(json!({
        "connection_string": url(PASSWORD_USER, "localhost", "?sslmode=verify-full"),
        "pool_size": 2,
        "ssl_root_cert": tls_file(root_cert),
        "tables": [{
            "id": "cities",
            "table": "cities",
            "geometry_column": "geom",
            "srid": 4326,
        }],
    }))
    .expect("valid postgres config")
}

/// The config keys reach the pool, and a tile comes back over TLS. A reload
/// builds its sources through the same call, so new paths take effect there.
#[tokio::test]
async fn serves_a_vector_tile_with_the_configured_ca() {
    let sources = SourceManager::from_configs_with_postgres(&[], Some(&config("ca.crt")))
        .await
        .expect("start .github/scripts/start-postgis-tls.sh first");
    let mut state = common::minimal_app_state();
    state.sources = std::sync::Arc::new(sources);
    let response = common::server_from_state(state)
        .get("/data/cities/0/0/0.pbf")
        .await;
    response.assert_status_ok();
    assert!(!response.as_bytes().is_empty());

    let error = SourceManager::from_configs_with_postgres(&[], Some(&config("other-ca.crt")))
        .await
        .err()
        .expect("the wrong CA must fail at startup")
        .to_string();
    assert!(error.contains("UnknownIssuer"), "{error}");
}

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::PathBuf;

#[cfg(feature = "raster")]
use gdal::raster::ResampleAlg;

/// Main configuration for the tileserver
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub server: ServerConfig,
    #[serde(default)]
    pub telemetry: TelemetryConfig,
    #[serde(default)]
    pub sources: Vec<SourceConfig>,
    #[serde(default)]
    pub styles: Vec<StyleConfig>,
    /// Named multi-source composites exposed at `/data/{id}` (issue #601).
    #[serde(default)]
    pub composites: Vec<CompositeConfig>,
    /// Path to fonts directory containing PBF glyph files
    #[serde(default)]
    pub fonts: Option<PathBuf>,
    /// Path to static files directory for /files/{filename} endpoint
    #[serde(default)]
    pub files: Option<PathBuf>,
    /// PostgreSQL configuration (optional, requires `postgres` feature)
    #[serde(default)]
    #[cfg(feature = "postgres")]
    pub postgres: Option<PostgresConfig>,
    #[serde(default)]
    #[cfg(feature = "raster")]
    pub raster: RasterConfig,
    /// Native renderer pool configuration
    #[serde(default)]
    pub render: RenderPoolConfig,
    /// Global in-process tile cache
    #[serde(default)]
    pub cache: CacheConfig,
    /// Tile body compression negotiation (`Accept-Encoding` → br/zstd/gzip)
    #[serde(default)]
    pub compression: CompressionConfig,
    /// Server-side LLM proxy for the Map AI chat panel (`[llm]`).
    #[serde(default)]
    pub llm: LlmConfig,
    /// Live source updates over WebSocket (`[live]`).
    #[serde(default)]
    pub live: LiveConfig,
    /// Model Context Protocol (MCP) server configuration.
    ///
    /// Only present when the binary is compiled with `--features mcp`.
    /// When enabled, the HTTP server mounts a Streamable HTTP MCP service at
    /// `/mcp` for AI assistants (Cursor, Claude Desktop via mcp-remote, MCP
    /// Inspector). Stdio mode is reached via the `mcp-stdio` subcommand.
    #[serde(default)]
    #[cfg(feature = "mcp")]
    pub mcp: McpConfig,
    /// Global defaults for SFTP PMTiles sources.
    ///
    /// Only present when the binary is compiled with `--features sftp`.
    /// Per-source overrides live in `[[sources]].options`.
    #[serde(default)]
    #[cfg(feature = "sftp")]
    pub sftp: Option<SftpConfig>,
}

/// Live source updates over WebSocket (`[live]`, issue #596).
///
/// With `enabled = true` the server mounts `GET /ws` and sends a `reload`
/// message for each source whose data changes. Sources listed in `watch`
/// (or `["*"]` for all) are polled every `interval_secs`: local files by
/// modification time and size, `http(s)` sources by `ETag` /
/// `Last-Modified`. A change reloads the server's sources and is then
/// broadcast.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LiveConfig {
    #[serde(default)]
    pub enabled: bool,
    /// Source ids to poll for changes; `["*"]` polls every source.
    #[serde(default)]
    pub watch: Vec<String>,
    /// Seconds between polls (minimum 1).
    #[serde(default = "default_live_interval_secs")]
    pub interval_secs: u64,
    /// Maximum concurrent WebSocket clients; more get `503`.
    #[serde(default = "default_live_max_clients")]
    pub max_clients: usize,
}

impl Default for LiveConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            watch: Vec::new(),
            interval_secs: default_live_interval_secs(),
            max_clients: default_live_max_clients(),
        }
    }
}

fn default_live_interval_secs() -> u64 {
    5
}

fn default_live_max_clients() -> usize {
    1000
}

/// Global defaults for SFTP PMTiles sources.
#[cfg(feature = "sftp")]
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
#[non_exhaustive]
pub struct SftpConfig {
    /// Default known_hosts file. Defaults to `~/.ssh/known_hosts` when
    /// unset. Per-source `options.ssh_known_hosts_path` overrides this.
    pub known_hosts_path: Option<PathBuf>,
    /// When `false`, accept first-seen host keys (TOFU). Defaults to
    /// `true` (fail-closed on unknown hosts).
    #[serde(default = "default_true")]
    pub strict_host_key: bool,
}

#[cfg(feature = "sftp")]
const fn default_true() -> bool {
    true
}

/// MCP server configuration block.
///
/// ```toml
/// [mcp]
/// enabled = true
/// auth_token = "secret"          # optional bearer token; omit to disable auth
/// cors_origins = ["*"]           # wildcard by default; lock down in production
///
/// [mcp.oauth]                    # optional; mutually exclusive with auth_token
/// enabled = true
/// issuer_url = "https://tiles.example.com"
/// signing_key_path = "/etc/tileserver/mcp-jwt-key.pem"
/// token_ttl_secs = 3600
/// ```
#[cfg(feature = "mcp")]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct McpConfig {
    /// Whether to mount the `/mcp` Streamable HTTP service on the main listener.
    pub enabled: bool,
    /// Optional bearer token. When `Some`, requests to `/mcp` must include
    /// `Authorization: Bearer <token>`. Stdio transport never reads this.
    ///
    /// **Mutually exclusive with `oauth.enabled = true`.**
    pub auth_token: Option<String>,
    /// Origins allowed by the `/mcp` CORS layer.
    ///
    /// Defaults to `["*"]` (wildcard, preserving pre-1.0 behavior). Set
    /// explicit origins such as `["https://claude.ai", "https://app.cursor.com"]`
    /// to restrict access. An empty list falls back to wildcard with a warning
    /// at startup.
    #[serde(default = "default_mcp_cors_origins")]
    pub cors_origins: Vec<String>,
    /// OAuth 2.0 authorization server for the `/mcp` route — RFC 7591 Dynamic
    /// Client Registration + claude.ai Custom Connector compatibility.
    /// Mutually exclusive with [`Self::auth_token`].
    #[serde(default)]
    pub oauth: McpOAuthConfig,
}

/// OAuth 2.0 authorization-server configuration for the MCP HTTP transport.
///
/// Implements RFC 7591 (DCR) + the MCP authorization-flow spec used by
/// claude.ai Custom Connectors. Tokens are JWTs signed with RS256 using a
/// key loaded from disk at startup.
///
/// **Token store is in-memory by default** — restarting the server
/// invalidates all issued access and refresh tokens and clients must
/// re-authorize. Set `store_path` (with the `mcp-persistence` feature)
/// to persist the store in SQLite across restarts.
#[cfg(feature = "mcp")]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct McpOAuthConfig {
    /// Master switch — when `false` (the default), the OAuth flow is
    /// disabled and the optional static `auth_token` is used instead.
    pub enabled: bool,
    /// Issuer URL — must match the public URL the server is reachable at.
    /// Example: `"https://tiles.example.com"`. Required when `enabled = true`.
    pub issuer_url: Option<String>,
    /// Path to an RSA private key (PEM PKCS#8) for signing access tokens.
    /// Required when `enabled = true`. Generate with:
    /// `openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out mcp-jwt-key.pem`
    pub signing_key_path: Option<std::path::PathBuf>,
    /// Token TTL in seconds. Default `3600` (1 hour). Clamped to 86 400
    /// (24 h) at startup.
    #[serde(default = "default_token_ttl_secs")]
    pub token_ttl_secs: u64,
    /// Path to a SQLite file backing the OAuth store (clients, auth codes,
    /// refresh tokens survive restarts). Requires the `mcp-persistence`
    /// Cargo feature — startup fails fast if set without it. When unset,
    /// the store is in-memory and resets on every restart.
    pub store_path: Option<std::path::PathBuf>,
    /// Operator secret that the consent page asks for before it issues an
    /// authorization code. Required when `enabled = true`: without it, any
    /// anonymous caller could approve itself. Use `${ENV_VAR}` to keep it
    /// out of the config file.
    pub approval_secret: Option<String>,
}

#[cfg(feature = "mcp")]
fn default_token_ttl_secs() -> u64 {
    3600
}

#[cfg(feature = "mcp")]
impl Default for McpOAuthConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            issuer_url: None,
            signing_key_path: None,
            token_ttl_secs: default_token_ttl_secs(),
            store_path: None,
            approval_secret: None,
        }
    }
}

/// Default CORS allow-list for the `/mcp` endpoint — wildcard.
///
/// Wrapped in a function rather than a const so `#[serde(default = "…")]`
/// can reference it and the manual [`Default`] impl can reuse it.
#[cfg(feature = "mcp")]
fn default_mcp_cors_origins() -> Vec<String> {
    vec!["*".to_string()]
}

#[cfg(feature = "mcp")]
impl Default for McpConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            auth_token: None,
            cors_origins: default_mcp_cors_origins(),
            oauth: McpOAuthConfig::default(),
        }
    }
}

/// Native renderer pool configuration for server-side raster tile generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderPoolConfig {
    /// Number of concurrent renderer worker threads (default: 4)
    #[serde(default = "default_render_pool_size")]
    pub pool_size: usize,
    /// Render timeout in seconds — requests exceeding this are dropped (default: 30)
    #[serde(default = "default_render_timeout_secs")]
    pub render_timeout_secs: u64,
    /// Render requests that may wait for a free worker; more get `503` (default: 256)
    #[serde(default = "default_render_queue_size")]
    pub queue_size: usize,
}

fn default_render_pool_size() -> usize {
    4
}

fn default_render_timeout_secs() -> u64 {
    30
}

fn default_render_queue_size() -> usize {
    256
}

impl Default for RenderPoolConfig {
    fn default() -> Self {
        Self {
            pool_size: default_render_pool_size(),
            render_timeout_secs: default_render_timeout_secs(),
            queue_size: default_render_queue_size(),
        }
    }
}

/// Global in-process tile cache configuration.
///
/// ```toml
/// [cache]
/// enabled = true
/// max_size_mb = 512
/// ttl_seconds = 3600
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheConfig {
    /// Enable the tile cache (default: `false`)
    #[serde(default)]
    pub enabled: bool,
    /// Maximum cache size in megabytes (default: 512)
    #[serde(default = "default_global_cache_max_size_mb")]
    pub max_size_mb: u64,
    /// Time-to-live for cache entries in seconds (default: 3600)
    #[serde(default = "default_global_cache_ttl_seconds")]
    pub ttl_seconds: u64,
    /// Scratch / state directory for on-disk subsystems (today: uploads).
    /// Storage location only — NOT a cache eviction policy; tile/dataset
    /// cache lifetime is governed by `max_size_mb` / `ttl_seconds`.
    /// Overridden by `--cache-dir` / `TILESERVER_CACHE_DIR`. See
    /// [`Config::resolve_cache_dir`].
    #[serde(default)]
    pub dir: Option<PathBuf>,
}

fn default_global_cache_max_size_mb() -> u64 {
    512
}
fn default_global_cache_ttl_seconds() -> u64 {
    3600
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            max_size_mb: default_global_cache_max_size_mb(),
            ttl_seconds: default_global_cache_ttl_seconds(),
            dir: None,
        }
    }
}

/// Tile body compression negotiation knobs (`[compression]`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompressionConfig {
    /// Brotli quality, 0-11 (default: 5 — balances ratio against encode latency).
    #[serde(default = "default_br_quality")]
    pub br_quality: u8,
    /// Zstandard level, 1-22 (default: 3).
    #[serde(default = "default_zstd_level")]
    pub zstd_level: i32,
    /// When `true`, never decode/re-encode — always serve the source's stored
    /// encoding regardless of `Accept-Encoding` (today's passthrough behaviour).
    #[serde(default)]
    pub minimal_recompression: bool,
}

fn default_br_quality() -> u8 {
    5
}
fn default_zstd_level() -> i32 {
    3
}

impl Default for CompressionConfig {
    fn default() -> Self {
        Self {
            br_quality: default_br_quality(),
            zstd_level: default_zstd_level(),
            minimal_recompression: false,
        }
    }
}

impl CompressionConfig {
    /// Validate the compression knobs against their accepted ranges.
    ///
    /// # Errors
    ///
    /// [`TileServerError::ConfigError`](crate::error::TileServerError::ConfigError) for an out-of-range setting.
    pub fn validate(&self) -> crate::error::Result<()> {
        if self.br_quality > 11 {
            return Err(crate::error::TileServerError::ConfigError(format!(
                "compression.br_quality must be 0-11, got {}",
                self.br_quality
            )));
        }
        if !(1..=22).contains(&self.zstd_level) {
            return Err(crate::error::TileServerError::ConfigError(format!(
                "compression.zstd_level must be 1-22, got {}",
                self.zstd_level
            )));
        }
        Ok(())
    }
}

/// API family spoken by the upstream LLM provider behind `/api/llm/chat`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LlmProviderKind {
    /// `POST {base_url}/chat/completions` (OpenAI, OpenRouter, Groq, vLLM,
    /// Ollama, LM Studio, OmniRoute, ...).
    #[default]
    OpenaiCompatible,
    /// `POST {base_url}/v1/messages` (Anthropic Messages API).
    Anthropic,
}

impl LlmProviderKind {
    /// Stable wire name, identical to the serde spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OpenaiCompatible => "openai-compatible",
            Self::Anthropic => "anthropic",
        }
    }
}

/// Server-side LLM proxy for the Map AI chat panel (`[llm]`).
///
/// When enabled, `POST /api/llm/chat` forwards chat requests to the upstream
/// provider and streams the response back. The API key is read from the
/// environment variable named by `api_key_env` on every request, so it never
/// appears in the config file or reaches the browser.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmConfig {
    /// Enable the `/api/llm/chat` proxy (default: false).
    #[serde(default)]
    pub enabled: bool,
    /// Upstream API family (default: `openai-compatible`).
    #[serde(default)]
    pub provider: LlmProviderKind,
    /// Upstream base URL, e.g. `https://api.anthropic.com` or
    /// `https://openrouter.ai/api/v1`. `https://` only, except loopback hosts.
    #[serde(default)]
    pub base_url: Option<String>,
    /// Name of the environment variable that holds the upstream API key.
    /// Optional for keyless local servers (Ollama, LM Studio).
    #[serde(default)]
    pub api_key_env: Option<String>,
    /// Model sent upstream. Overrides any model in the client request.
    #[serde(default)]
    pub model: Option<String>,
    /// Also let users bring their own key from the browser (default: true).
    #[serde(default = "default_true_llm")]
    pub allow_user_keys: bool,
    /// Upstream timeout for one chat response, in seconds (default: 120).
    #[serde(default = "default_llm_timeout_secs")]
    pub timeout_secs: u64,
    /// Largest accepted request body, in bytes (default: 1 MiB).
    #[serde(default = "default_llm_max_body_bytes")]
    pub max_body_bytes: usize,
    /// Proxy requests allowed per minute across all clients; 0 = unlimited
    /// (default: 30).
    #[serde(default = "default_llm_rate_limit")]
    pub rate_limit_per_minute: u32,
    /// Largest output a proxied request may ask for, in tokens (default:
    /// 8192). `max_tokens`, `max_completion_tokens` and a thinking budget
    /// above it are lowered to it, and `n` is forced to 1, so a client
    /// cannot multiply the cost of the operator's key.
    #[serde(default = "default_llm_max_output_tokens")]
    pub max_output_tokens: u32,
}

const fn default_true_llm() -> bool {
    true
}
const fn default_llm_timeout_secs() -> u64 {
    120
}
const fn default_llm_max_body_bytes() -> usize {
    1024 * 1024
}
const fn default_llm_rate_limit() -> u32 {
    30
}
const fn default_llm_max_output_tokens() -> u32 {
    8192
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            provider: LlmProviderKind::default(),
            base_url: None,
            api_key_env: None,
            model: None,
            allow_user_keys: default_true_llm(),
            timeout_secs: default_llm_timeout_secs(),
            max_body_bytes: default_llm_max_body_bytes(),
            rate_limit_per_minute: default_llm_rate_limit(),
            max_output_tokens: default_llm_max_output_tokens(),
        }
    }
}

/// Whether `url` is an acceptable LLM provider base URL: `https://` for any
/// host, plain `http://` only for loopback hosts (local Ollama / LM Studio).
#[must_use]
pub fn is_allowed_llm_base_url(url: &str) -> bool {
    let url = url.trim();
    let lower = url.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("https://") {
        return !rest.is_empty() && !rest.starts_with('/');
    }
    let Some(rest) = lower.strip_prefix("http://") else {
        return false;
    };
    ["localhost", "127.0.0.1", "[::1]"].iter().any(|host| {
        rest.strip_prefix(host)
            .is_some_and(|tail| tail.is_empty() || tail.starts_with(':') || tail.starts_with('/'))
    })
}

impl LlmConfig {
    /// Validate the proxy settings. A disabled proxy is always valid.
    ///
    /// # Errors
    ///
    /// Returns a config error when the proxy is enabled without a valid
    /// `base_url` or `model`, with an `api_key_env` that is not set, or with
    /// a zero timeout / body limit.
    pub fn validate(&self) -> crate::error::Result<()> {
        use crate::error::TileServerError::ConfigError;
        if !self.enabled {
            return Ok(());
        }
        let base_url = self.base_url.as_deref().unwrap_or_default();
        if !is_allowed_llm_base_url(base_url) {
            return Err(ConfigError(format!(
                "llm.base_url must be an https:// URL (http:// only for localhost), got '{base_url}'"
            )));
        }
        if self.model.as_deref().is_none_or(|m| m.trim().is_empty()) {
            return Err(ConfigError(
                "llm.model is required when llm.enabled = true".to_string(),
            ));
        }
        if let Some(var) = self.api_key_env.as_deref()
            && std::env::var(var).is_err()
        {
            return Err(ConfigError(format!(
                "llm.api_key_env names '{var}', but that environment variable is not set"
            )));
        }
        if self.timeout_secs == 0 || self.max_body_bytes == 0 {
            return Err(ConfigError(
                "llm.timeout_secs and llm.max_body_bytes must be greater than 0".to_string(),
            ));
        }
        Ok(())
    }
}

#[cfg(feature = "raster")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RasterConfig {
    #[serde(default)]
    pub default_resampling: ResamplingMethod,
    #[serde(default = "default_tile_size")]
    pub tile_size: u32,
}

#[cfg(feature = "raster")]
fn default_tile_size() -> u32 {
    256
}

#[cfg(feature = "raster")]
impl Default for RasterConfig {
    fn default() -> Self {
        Self {
            default_resampling: ResamplingMethod::default(),
            tile_size: default_tile_size(),
        }
    }
}

/// How the server serves the embedded GUI and API routes when deployed
/// under a URL subfolder (derived from [`ServerConfig::public_url`]).
///
/// The subfolder itself is taken from the path component of `public_url`
/// (e.g. `https://example.com/maps` yields the base path `/maps`). When
/// `public_url` has no path, both modes behave identically to a root
/// deployment and this setting has no effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum SubfolderMode {
    /// The reverse proxy strips the subfolder prefix before forwarding
    /// (e.g. nginx `proxy_pass http://backend/;` with a trailing slash).
    /// The server keeps serving its routes at the root; only the embedded
    /// GUI is rebased so the browser requests subfolder-prefixed URLs that
    /// the proxy strips back to root. This is the default.
    #[default]
    ProxyStrip,
    /// The reverse proxy forwards the subfolder prefix untouched. The server
    /// mounts its entire router under the base path, so it serves the GUI
    /// and API directly at `/<subfolder>/*`.
    Nested,
}

impl SubfolderMode {
    /// The in-server strip base for this mode given the derived subfolder
    /// `base_path`.
    ///
    /// In [`SubfolderMode::Nested`] the server strips the subfolder prefix
    /// itself, so the strip base is the full `base_path`. In
    /// [`SubfolderMode::ProxyStrip`] the reverse proxy strips it, so the
    /// in-server strip base is empty and the strip layer becomes a no-op.
    ///
    /// # Examples
    ///
    /// ```
    /// # use tileserver_rs::config::SubfolderMode;
    /// assert_eq!(SubfolderMode::Nested.strip_base("/maps"), "/maps");
    /// assert_eq!(SubfolderMode::ProxyStrip.strip_base("/maps"), "");
    /// ```
    #[must_use]
    pub fn strip_base(self, base_path: &str) -> String {
        match self {
            Self::Nested => base_path.to_owned(),
            Self::ProxyStrip => String::new(),
        }
    }
}

/// Server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default)]
    pub cors_origins: Vec<String>,
    /// Optional admin bind address for the reload endpoint.
    /// Use `"127.0.0.1:0"` (default) to disable.
    #[serde(default = "default_admin_bind")]
    pub admin_bind: String,
    /// Public URL for tile URLs in TileJSON responses.
    /// Use this when running behind a reverse proxy or Docker port mapping.
    /// Example: "http://localhost:4000" when Docker maps 4000:8080
    /// If not set, auto-generated from host:port
    #[serde(default)]
    pub public_url: Option<String>,
    /// Directory for uploaded files (temporary sources).
    /// Defaults to `<cache_dir>/uploads` (i.e. `resolve_cache_dir(None)`) if not set.
    #[serde(default)]
    pub upload_dir: Option<PathBuf>,
    /// Extra `Host`/`Origin` names the admin listener accepts besides
    /// loopback (`localhost`, `127.0.0.1`, `[::1]`). Needed when a reverse
    /// proxy forwards its own `Host` header to the admin port. Other names
    /// get 403, which blocks DNS-rebinding and cross-site requests.
    #[serde(default)]
    pub admin_allowed_hosts: Vec<String>,
    /// Maximum upload file size in megabytes (default: 500 MB)
    #[serde(default = "default_upload_max_size_mb")]
    pub upload_max_size_mb: u32,
    /// Total disk space all uploaded files may use, in megabytes
    /// (default: 5120 MB). Uploads past it get 413.
    #[serde(default = "default_upload_max_total_mb")]
    pub upload_max_total_mb: u32,
    /// Maximum number of uploaded files kept at once (default: 100).
    #[serde(default = "default_upload_max_files")]
    pub upload_max_files: u32,
    /// User-defined response headers applied to every HTTP response.
    ///
    /// Header names must conform to RFC 7230 token grammar (alphanumeric
    /// plus `!#$%&'*+-.^_`|~`). Reserved headers managed by the transport
    /// (`Content-Length`, `Transfer-Encoding`, `Date`, `Connection`) are
    /// rejected at startup. An empty string value removes the header,
    /// which is useful to drop a header that an upstream middleware would
    /// have otherwise emitted.
    ///
    /// ```toml
    /// [server.extra_response_headers]
    /// "Cache-Control" = "public, max-age=86400, immutable"
    /// "CDN-Cache-Control" = "max-age=604800"
    /// "X-Robots-Tag" = "noindex, nofollow"
    /// ```
    #[serde(default)]
    pub extra_response_headers: Option<HashMap<String, String>>,
    /// Disable raster render routes (raster tiles + static images) at
    /// startup. Style metadata (`style.json`, sprites, WMTS) stays served.
    #[serde(default)]
    pub disable_render: bool,
    /// Disable OGC API routes (`/ogc/*`) at startup. No effect unless the
    /// binary was built with the `ogc` feature.
    #[serde(default)]
    pub disable_ogc: bool,
    /// How to serve under a URL subfolder when [`Self::public_url`] carries a
    /// path component. Ignored for root deployments. See [`SubfolderMode`].
    #[serde(default)]
    pub subfolder_mode: SubfolderMode,
}

/// Derive the URL subfolder base path from an optional public URL.
///
/// Returns the normalized path component with a leading slash and no trailing
/// slash (e.g. `/maps`), or an empty string for a root deployment (no path,
/// a bare `/`, or an unparseable value).
///
/// # Examples
///
/// ```
/// # use tileserver_rs::config::derive_base_path;
/// assert_eq!(derive_base_path(Some("https://example.com/maps")), "/maps");
/// assert_eq!(derive_base_path(Some("https://example.com/maps/")), "/maps");
/// assert_eq!(derive_base_path(Some("https://example.com")), "");
/// assert_eq!(derive_base_path(Some("https://example.com/")), "");
/// assert_eq!(derive_base_path(None), "");
/// ```
#[must_use]
pub fn derive_base_path(public_url: Option<&str>) -> String {
    let Some(raw) = public_url else {
        return String::new();
    };
    // Strip the scheme + authority if present so we are left with the path.
    let after_scheme = raw.split_once("://").map_or(raw, |(_, rest)| rest);
    let path = match after_scheme.find('/') {
        Some(idx) => &after_scheme[idx..],
        None => "",
    };
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        String::new()
    } else {
        trimmed.to_string()
    }
}

fn default_host() -> String {
    "0.0.0.0".to_string()
}

fn default_port() -> u16 {
    8080
}

fn default_admin_bind() -> String {
    "127.0.0.1:0".to_string()
}

fn default_upload_max_total_mb() -> u32 {
    5120
}

fn default_upload_max_files() -> u32 {
    100
}

fn default_upload_max_size_mb() -> u32 {
    500
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: default_host(),
            port: default_port(),
            cors_origins: vec!["*".to_string()],
            admin_bind: default_admin_bind(),
            public_url: None,
            upload_dir: None,
            admin_allowed_hosts: Vec::new(),
            upload_max_size_mb: default_upload_max_size_mb(),
            upload_max_total_mb: default_upload_max_total_mb(),
            upload_max_files: default_upload_max_files(),
            extra_response_headers: None,
            disable_render: false,
            disable_ogc: false,
            subfolder_mode: SubfolderMode::default(),
        }
    }
}

/// OpenTelemetry configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryConfig {
    /// Enable OpenTelemetry tracing
    #[serde(default)]
    pub enabled: bool,
    /// OTLP endpoint (e.g., "http://localhost:4317")
    #[serde(default = "default_otlp_endpoint")]
    pub endpoint: String,
    /// Service name for traces
    #[serde(default = "default_service_name")]
    pub service_name: String,
    /// Sampling rate (0.0 to 1.0, where 1.0 = 100% of traces)
    #[serde(default = "default_sample_rate")]
    pub sample_rate: f64,
    /// Enable OpenTelemetry metrics (requires `enabled = true`)
    #[serde(default = "default_metrics_enabled")]
    pub metrics_enabled: bool,
    /// Metrics export interval in seconds
    #[serde(default = "default_metrics_export_interval_secs")]
    pub metrics_export_interval_secs: u64,
    /// Bind address for the standalone Prometheus `/metrics` listener
    /// (e.g., `"127.0.0.1:9100"`). When `None` (the default), the
    /// listener task is never spawned and there is zero runtime cost.
    /// Independent of `enabled` — Prometheus pull works without OTLP
    /// push and vice versa.
    #[serde(default)]
    pub prometheus_bind: Option<String>,
    /// HTTP path for the Prometheus exposition endpoint (default
    /// `/metrics`). Only relevant when `prometheus_bind` is set.
    #[serde(default = "default_prometheus_path")]
    pub prometheus_path: String,
    /// Cardinality strategy for metric labels:
    /// - `Strict` (default): zoom collapsed to `low|mid|high` buckets,
    ///   tile coordinates dropped — bounded combinations safe for
    ///   long-term Prometheus retention.
    /// - `Standard`: same as strict for now (reserved for future
    ///   intermediate strategies).
    /// - `Verbose`: zoom passed through 0..=22, useful for debugging
    ///   short-window investigations but can blow up cardinality if
    ///   left enabled in production.
    #[serde(default)]
    pub metrics_label_cardinality: MetricsLabelCardinality,
    /// Collect per-request statistics for the admin analytics dashboard
    /// (`GET /__admin/stats`, `/admin/analytics`). Off by default; when on,
    /// each tile request updates an in-memory, bounded store.
    #[serde(default)]
    pub dashboard: bool,
    /// Requests kept in the dashboard's "recent requests" list.
    #[serde(default = "default_dashboard_recent_requests")]
    pub dashboard_recent_requests: usize,
    /// Zoom level the dashboard heatmap aggregates requests to (0-16).
    #[serde(default = "default_dashboard_heatmap_zoom")]
    pub dashboard_heatmap_zoom: u8,
}

impl TelemetryConfig {
    /// Dashboard collection settings derived from this section.
    #[must_use]
    pub fn dashboard_settings(&self) -> crate::metrics::dashboard::DashboardSettings {
        crate::metrics::dashboard::DashboardSettings {
            enabled: self.dashboard,
            recent_requests: self.dashboard_recent_requests,
            heatmap_zoom: self.dashboard_heatmap_zoom,
        }
    }
}

fn default_dashboard_recent_requests() -> usize {
    200
}

fn default_dashboard_heatmap_zoom() -> u8 {
    10
}

/// Cardinality strategy for metric labels emitted via the
/// Prometheus `/metrics` endpoint and the OTLP push pipeline.
///
/// See [`TelemetryConfig::metrics_label_cardinality`] for behavior
/// of each variant. Default is [`MetricsLabelCardinality::Strict`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MetricsLabelCardinality {
    /// Bounded label set safe for production Prometheus scrape.
    #[default]
    Strict,
    /// Reserved for future intermediate cardinality (currently aliases `Strict`).
    Standard,
    /// Pass-through high-cardinality labels (debug only).
    Verbose,
}

fn default_otlp_endpoint() -> String {
    "http://localhost:4317".to_string()
}

fn default_service_name() -> String {
    "tileserver-rs".to_string()
}

fn default_sample_rate() -> f64 {
    1.0
}

fn default_metrics_enabled() -> bool {
    true
}

fn default_metrics_export_interval_secs() -> u64 {
    60
}

fn default_prometheus_path() -> String {
    "/metrics".to_string()
}

impl Default for TelemetryConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            endpoint: default_otlp_endpoint(),
            service_name: default_service_name(),
            sample_rate: default_sample_rate(),
            metrics_enabled: default_metrics_enabled(),
            metrics_export_interval_secs: default_metrics_export_interval_secs(),
            prometheus_bind: None,
            prometheus_path: default_prometheus_path(),
            metrics_label_cardinality: MetricsLabelCardinality::Strict,
            dashboard: false,
            dashboard_recent_requests: default_dashboard_recent_requests(),
            dashboard_heatmap_zoom: default_dashboard_heatmap_zoom(),
        }
    }
}

/// Per-feature CEL filter preset for a vector source (`[sources.filter]`).
///
/// Every tile served from the source is filtered with `expression`; a request
/// `?filter=` expression is applied on top (logical AND). A source with a
/// preset can never be read without it, so operators can use presets for
/// data isolation. Needs the `cel` cargo feature.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CelFilterConfig {
    /// CEL boolean expression evaluated against each feature's properties.
    pub expression: String,
    /// Only filter these layers; other layers pass through untouched.
    /// `None` filters every layer.
    #[serde(default)]
    pub applies_to_layers: Option<Vec<String>>,
}

/// An RFC 3339 **instant** for a STAC source's `datetime` pin.
///
/// A newtype rather than an `Option<String>` because the value must be valid
/// the moment it exists: an interval or a bare year silently changes what the
/// source queries (an interval returns one item per footprint *per timestep*,
/// which breaks the one-item-per-footprint contract every STAC source is
/// validated against at startup). Validating in the constructor means an
/// invalid pin cannot reach the search, and no later code has to remember to
/// re-check it.
///
/// Validation is deliberately shape-only. The STAC API remains the oracle for
/// everything semantic — whether the instant matches anything, and whether it
/// lies inside the collection's temporal extent — so there is no date
/// arithmetic here and no calendar dependency.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct DatetimeInstant(String);

impl DatetimeInstant {
    /// The validated value, exactly as it will go on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for DatetimeInstant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for DatetimeInstant {
    type Error = String;

    /// Rejects intervals and non-instants, trims surrounding whitespace, and
    /// otherwise passes the value through verbatim.
    fn try_from(raw: String) -> std::result::Result<Self, Self::Error> {
        validate_datetime_instant(&raw).map(Self)
    }
}

impl From<DatetimeInstant> for String {
    fn from(v: DatetimeInstant) -> Self {
        v.0
    }
}

/// Validate a `datetime` value and return it trimmed.
///
/// Public entry point for callers that build a [`SourceConfig`] in code
/// rather than through serde; serde reaches the same check via
/// [`DatetimeInstant::try_from`].
///
/// # Errors
///
/// Returns a human-readable reason for an empty value, an interval
/// (`"a/b"`, `"../.."`), or anything that is not an RFC 3339 instant.
pub fn validate_datetime_instant(raw: &str) -> std::result::Result<String, String> {
    let value = raw.trim();
    if value.is_empty() {
        return Err(
            "`datetime` is empty; omit the key or give an RFC 3339 instant like \
                    \"2024-01-01T00:00:00Z\""
                .to_string(),
        );
    }
    if value.contains('/') {
        return Err(format!(
            "`datetime` = {value:?} is an interval; only a single RFC 3339 instant is valid \
             (an interval returns one item per footprint per timestep)"
        ));
    }
    if !looks_like_rfc3339_instant(value) {
        return Err(format!(
            "`datetime` = {value:?} is not an RFC 3339 instant; expected e.g. \
             \"2024-01-01T00:00:00Z\" (intervals and bare years are not accepted)"
        ));
    }
    Ok(value.to_string())
}

/// Validate a STAC `datetime` search value and return it trimmed.
///
/// Unlike a source's `datetime`, a search can use an interval: `start/end`,
/// where each side is an RFC 3339 instant or `..` for an open end.
///
/// # Errors
///
/// Returns a human-readable reason for an empty value, an interval with more
/// than two parts or with two open ends, or a part that is not an RFC 3339
/// instant.
pub fn validate_datetime_filter(raw: &str) -> std::result::Result<String, String> {
    let value = raw.trim();
    let Some((start, end)) = value.split_once('/') else {
        return validate_datetime_instant(value);
    };
    let instant_or_open = |part: &str| part == ".." || looks_like_rfc3339_instant(part);
    if start == ".." && end == ".." {
        return Err(
            "`datetime` = \"../..\" has two open ends; give an instant on one side".to_string(),
        );
    }
    if !instant_or_open(start) || !instant_or_open(end) {
        return Err(format!(
            "`datetime` = {value:?} is not a valid interval; expected \"start/end\" with RFC 3339 \
             instants, e.g. \"2024-06-01T00:00:00Z/2024-06-30T23:59:59Z\", or \"..\" for an open end"
        ));
    }
    Ok(value.to_string())
}

/// Shape check for `YYYY-MM-DDTHH:MM:SS[.fff](Z|±HH:MM)`.
///
/// No calendar validation (month 13 passes) — that is the upstream's job. This
/// only separates a plausible instant from intervals, bare years and prose.
fn looks_like_rfc3339_instant(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() < 20 {
        return false;
    }
    let digits = |r: std::ops::Range<usize>| {
        b.get(r)
            .is_some_and(|slice| slice.iter().all(u8::is_ascii_digit))
    };
    let date_ok = digits(0..4)
        && b[4] == b'-'
        && digits(5..7)
        && b[7] == b'-'
        && digits(8..10)
        // RFC 3339 permits a space separator; STAC APIs in the wild use `T`.
        && matches!(b[10], b'T' | b't' | b' ');
    let time_ok =
        digits(11..13) && b[13] == b':' && digits(14..16) && b[16] == b':' && digits(17..19);
    if !(date_ok && time_ok) {
        return false;
    }

    let mut i = 19;
    if b.get(i) == Some(&b'.') {
        i += 1;
        let start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == start {
            return false; // lone `.` with no fraction digits
        }
    }

    match b.get(i) {
        Some(b'Z' | b'z') => i + 1 == b.len(),
        Some(b'+' | b'-') => {
            let offset = &b[i + 1..];
            offset.len() == 5
                && offset[..2].iter().all(u8::is_ascii_digit)
                && offset[2] == b':'
                && offset[3..].iter().all(u8::is_ascii_digit)
        }
        _ => false,
    }
}

/// Configuration for a tile source (PMTiles or MBTiles)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceConfig {
    /// Unique identifier for this source
    pub id: String,
    /// Type of source: "pmtiles" or "mbtiles"
    #[serde(rename = "type")]
    pub source_type: SourceType,
    /// Path to the file (local path, HTTP URL, or S3 URL). Defaults to
    /// empty: a DEM source that sets `input_source` reads through the
    /// referenced source and needs no path of its own.
    #[serde(default)]
    pub path: String,
    /// Optional display name
    pub name: Option<String>,
    /// Optional attribution text
    pub attribution: Option<String>,
    /// Optional description
    pub description: Option<String>,
    /// Resampling algorithm for rescaling raster tiles to the target
    /// 256×256 Web Mercator grid.  `None` falls back to the global
    /// [`RasterConfig::default_resampling`] (defaults to `Bilinear`).
    /// Matters when a COG's native resolution differs from the served
    /// tile size — e.g., Sentinel-2 10 m bands served as 256×256 Web
    /// Mercator tiles need downsampling, and `Bilinear` or `Cubic`
    /// give visibly better results than the `Nearest` default for
    /// continuous imagery.
    #[serde(default)]
    pub resampling: Option<ResamplingMethod>,
    #[serde(default)]
    pub layer_name: Option<String>,
    #[serde(default)]
    pub geometry_column: Option<String>,
    #[serde(default)]
    pub query: Option<String>,
    #[serde(default)]
    pub minzoom: Option<u8>,
    #[serde(default)]
    pub maxzoom: Option<u8>,
    /// Optional format transcoding: serve tiles as this format instead of native format.
    /// E.g., set `serve_as = "mlt"` on a PBF source to transcode MVT→MLT on the fly.
    #[serde(default)]
    pub serve_as: Option<crate::sources::TileFormat>,
    #[cfg(feature = "raster")]
    #[serde(default)]
    pub colormap: Option<ColorMapConfig>,
    /// Provider-specific options for cloud object storage (S3/Azure/GCS).
    #[serde(default)]
    pub options: Option<std::collections::HashMap<String, String>>,
    #[serde(default)]
    pub collection: Option<String>,
    #[serde(default = "default_stac_asset_role")]
    pub asset_role: String,
    #[serde(default)]
    pub dynamic: bool,
    /// Page size for each STAC `/search` request (the `limit` sent on the wire).
    #[serde(default = "default_stac_max_items")]
    pub max_items: usize,
    /// Upper bound on the TOTAL number of STAC items fetched per tile across
    /// all pages. Unset (the default) means **exactly one request**: the cap
    /// resolves to [`Self::max_items`], so a config that only sets `max_items`
    /// behaves as it always has.
    ///
    /// Set it ABOVE `max_items` to opt into pagination. The dynamic path then
    /// follows `links[rel="next"]` until the bbox is exhausted or this cap is
    /// hit, so dense spatial-grid collections fill a tile completely instead of
    /// rendering only the first page's footprints. That costs one sequential
    /// request per page and one remote COG open per item, so it is opt-in
    /// rather than the default: a time-series collection (Sentinel-2) matches
    /// 64+ items for every tile z8-z14, which turned one request into thirteen
    /// and made a tile ~9x slower.
    #[serde(default)]
    pub max_total_items: Option<usize>,
    /// Hard cap on how many STAC assets a SINGLE tile may composite into one
    /// mosaic. Distinct from `max_items`, which bounds how many items a tile
    /// *fetches*: this bounds how many of them are *opened and rendered* at
    /// once.
    ///
    /// Why it exists: every open COG handle is charged an estimated 16 MiB
    /// against the dataset-cache byte budget, so a 256 MiB budget retains
    /// roughly 16 handles. A low-zoom tile spans a continent of supercells x
    /// years -- one z6 `io-lulc` tile matches 32 items (4 cells x 8 years) --
    /// so the whole set is rendered concurrently by `composite_mosaic`.
    ///
    /// Budget exhaustion does NOT blank the tile: `acquire_with_reclaim`
    /// reclaims idle pools, waits briefly for a returned handle, then falls
    /// back to an uncounted one-shot open bounded by a cache-wide semaphore.
    /// The tile renders either way. What the cap buys is therefore latency and
    /// handle pressure, not correctness: assets past the budget each pay the
    /// one-shot wait and a fresh open on EVERY tile request rather than being
    /// reused, so a wide fan-out makes tail latency unpredictable and churns
    /// the budget.
    ///
    /// Assets are chosen by overlap with the tile, so the cap keeps the most
    /// relevant contributors. Selection order is not paint order: the kept
    /// assets are handed to the composite in the collection's own order, so
    /// `pixel_selection = "first"` still resolves ties the way it did before.
    ///
    /// Note that the cap ranks by overlap only. With `pixel_selection =
    /// "lowest_cloud_cover"` a scene with poor overlap but the clearest pixels
    /// can therefore be dropped; raise the cap if that matters.
    ///
    /// Defaults to `0` (uncapped), so upgrading never changes an existing
    /// mosaic's output. `8` is a reasonable starting point if you want to
    /// bound the fan-out.
    #[serde(default = "default_stac_mosaic_max_assets")]
    pub mosaic_max_assets: usize,

    /// Degrees added to each side of the tile bbox for the per-tile STAC
    /// search when `dynamic = true`. Defaults to `0` (no padding).
    ///
    /// A catalogue matches items by their declared footprint. Some providers
    /// declare a footprint that is smaller than the pixels the COG holds.
    /// Measured on `io-10m-annual-lulc` at the 48 N UTM band boundary
    /// (2026-11-12): item `33T-2024` declares its north edge at lat 47.98783,
    /// but its pixels reach 48.00009. A tile that starts at 47.9899 does not
    /// match the item, and the strip the item covers renders transparent.
    /// For such a source, set a pad a little larger than the gap (`0.02`).
    ///
    /// Only the search uses the padded box. Rendering uses the true tile, so
    /// the pad cannot add pixels outside it. The cost is more candidates per
    /// tile: for a collection of small footprints, a 0.02 pad at z16 searches
    /// about 60 times the tile's area. Each candidate is one more COG to open,
    /// and when more items match than `max_items`, items outside the tile can
    /// take the place of items inside it. Set `mosaic_max_assets` together
    /// with a pad to bound this.
    #[serde(default)]
    pub search_bbox_pad: f64,

    /// Fill sub-pixel seams between the assets of a STAC mosaic when
    /// `dynamic = true`. Defaults to `false`.
    ///
    /// Two COGs on rotated grids (UTM supercells that meet at a zone
    /// boundary) each mark the partly covered pixels at their edge as nodata.
    /// The union can leave a transparent slot 1 to 3 pixels wide that neither
    /// asset fills, at every zoom. With this key on, the composite gets two
    /// passes: each pixel that no asset covers and that touches a covered
    /// pixel takes that neighbour's value, and then holes one pixel wide are
    /// closed. A value is copied, never blended, so a class id stays a class
    /// id.
    ///
    /// The fill cannot tell a seam from a real edge. It is off by default
    /// because it grows every data edge (a coastline, a swath edge, a cloud
    /// hole) by one pixel and closes real one-pixel holes. That is invisible
    /// in imagery, but it writes a class or a height where the source has
    /// none. It also costs two more passes over every mosaic tile. Turn it on
    /// for a source that shows seams.
    #[serde(default)]
    pub mosaic_seam_fill: bool,
    /// Optional WGS-84 bounding box `[west, south, east, north]` used to scope
    /// Phase 1 static discovery AND to override the merged item bounds exposed
    /// to clients. Essential when a global STAC collection would otherwise
    /// anchor discovery on whichever items the API happens to rank first.
    #[serde(default)]
    pub stac_bbox: Option<[f64; 4]>,
    /// Pin this STAC source to one instant in time.
    ///
    /// Wired verbatim to STAC's standard `datetime` search parameter — an
    /// RFC 3339 **instant only** (`"2024-01-01T00:00:00Z"`, or an offset form
    /// such as `"2024-06-15T14:00:00+02:00"`). Intervals
    /// (`"2023-01-01/2024-12-31"`, `"../.."`) are rejected: a span returns one
    /// item per footprint and time step, and the source would composite the
    /// time steps together.
    ///
    /// Optional. Omit it for collections without a time dimension. When a
    /// query returns more than one item for one footprint, the source logs
    /// one warning at startup and still serves: without `datetime` that is
    /// what a time-series collection looks like, and the warning says to set
    /// it. With `datetime` the provider publishes several items for the
    /// instant (Sentinel-2 split granules), and all of them are composited.
    ///
    /// The shape is checked when the config loads (an RFC 3339 instant, no
    /// interval). The STAC API decides the rest: the startup search sends
    /// this instant. An instant that matches nothing logs a startup warning
    /// (it may lie outside the collection's temporal extent) but does not
    /// fail, because an ocean bbox is legitimately empty.
    ///
    /// Where a footprint has no item covering this instant, the area renders
    /// as a void — accepted, not a bug.
    ///
    /// The value is a [`DatetimeInstant`]: it can only be constructed from a
    /// valid RFC 3339 instant, so an interval or bare year fails at config
    /// load rather than reaching the search.
    #[serde(default)]
    pub datetime: Option<DatetimeInstant>,
    /// STAC mosaic pixel-selection method. Defaults to [`PixelSelectionMethod::First`]
    /// which preserves pre-4.0 behaviour (first asset wins where opaque).
    #[serde(default)]
    pub pixel_selection: PixelSelectionMethod,
    /// Tile path layout for `dir` and `tar` sources. `None` defaults to
    /// `{z}/{x}/{y}.{ext}`. Must contain the `{z}`, `{x}`, and `{y}`
    /// placeholders; `{ext}` is optional and is replaced with the detected
    /// (or `serve_as`) extension. Example: `{z}/{x}/{y}@2x.png`.
    #[serde(default)]
    pub tile_path_template: Option<String>,
    /// Tile addressing scheme for `dir` and `tar` sources. `false` (default)
    /// serves XYZ (Slippy / north-up) — what tippecanoe emits by default and
    /// what web clients expect. `true` flips the Y axis for TMS (south-up)
    /// archives.
    #[serde(default)]
    pub tms: bool,
    /// Per-feature CEL filter preset (vector sources only).
    #[serde(default)]
    pub filter: Option<CelFilterConfig>,
    #[cfg(feature = "dem")]
    #[serde(default)]
    pub input_source: Option<String>,
    #[cfg(feature = "dem")]
    #[serde(default)]
    pub dem_encoding: DemEncoding,
    /// Per-band scalar applied before encoding as `encoded = (value * scale + offset) * precision`.
    /// Use for unit conversion (e.g. source stores feet, consumers want metres).
    #[cfg(feature = "dem")]
    #[serde(default)]
    pub dem_scale: Option<f64>,
    #[cfg(feature = "dem")]
    #[serde(default)]
    pub dem_offset: Option<f64>,
    #[cfg(feature = "dem")]
    #[serde(default = "default_dem_band")]
    pub dem_band: usize,
    /// RGB triplet written for nodata pixels. MapLibre GL JS IGNORES the
    /// tile's alpha channel — the sentinel RGB must encode "no data" in
    /// both encodings. Default Mapbox: `(1, 134, 160)`. Default Terrarium:
    /// `(0, 0, 0)`. See `sources/dem.rs::nodata_rgb`.
    #[cfg(feature = "dem")]
    #[serde(default)]
    pub dem_nodata_color: Option<[u8; 4]>,
}

/// Pixel-selection strategy for STAC mosaic compositing.
///
/// Matches rio-tiler's `rio_tiler.mosaic.methods` set so operators who
/// already know titiler feel at home.  When the default `first` is
/// used, cold-path latency is minimal: the method short-circuits on
/// the first fully-opaque pixel and stops fetching downstream assets.
///
/// Short-circuit capability is declared in [`PixelSelectionMethod::can_short_circuit`]
/// and is honoured by the mosaic pipeline.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum PixelSelectionMethod {
    /// First valid (non-masked) pixel wins. Short-circuits once the
    /// canvas is fully opaque; this is the lowest-latency strategy.
    #[default]
    First,
    /// Per-pixel maximum across all input bands.  Useful for highlighting
    /// bright features (e.g., snow, water glare).
    Highest,
    /// Per-pixel minimum.  Useful for deep-shadow emphasis.
    Lowest,
    /// Per-pixel arithmetic mean across all valid inputs.
    Mean,
    /// Per-pixel median across all valid inputs.  More robust to outliers
    /// than [`PixelSelectionMethod::Mean`] at the cost of extra allocations.
    Median,
    /// Per-pixel standard deviation across all valid inputs.  Useful for
    /// change-detection visualisations.
    Stdev,
    /// Per-pixel count of valid contributions.  Primarily a QA/debug
    /// visualisation; encodes the count in the red channel.
    Count,
    /// Select the asset with the lowest `eo:cloud_cover` value from the
    /// STAC metadata, then use its pixels wherever they are valid.
    /// Falls back to [`PixelSelectionMethod::First`] ordering for assets
    /// where the field is missing.
    LowestCloudCover,
}

impl PixelSelectionMethod {
    /// Returns true when this method can stop feeding inputs once the
    /// canvas is fully opaque — enabling an early-exit optimisation in
    /// the mosaic loop.  Only [`Self::First`] and [`Self::LowestCloudCover`]
    /// are short-circuit-safe; the statistical methods need every input.
    #[must_use]
    pub const fn can_short_circuit(self) -> bool {
        matches!(self, Self::First | Self::LowestCloudCover)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[non_exhaustive]
#[serde(rename_all = "lowercase")]
pub enum SourceType {
    PMTiles,
    MBTiles,
    /// Directory of tiles on disk (`{z}/{x}/{y}.{ext}`). Zero startup cost;
    /// each fetch is a direct filesystem read.
    Dir,
    /// `.tar` (or `.tar.gz`/`.tar.br`/`.tar.zst`) archive of tiles. Builds an
    /// in-memory `(z, x, y)` index at startup, then serves via random access.
    Tar,
    #[cfg(feature = "postgres")]
    Postgres,
    #[cfg(feature = "raster")]
    Cog,
    #[cfg(feature = "raster")]
    Vrt,
    #[cfg(feature = "geoparquet")]
    GeoParquet,
    #[cfg(feature = "duckdb")]
    DuckDB,
    #[cfg(feature = "stac")]
    Stac,
    /// Digital Elevation Model source. Reads float elevation from a GDAL
    /// raster (COG / GeoTIFF, optionally referencing another already-loaded
    /// `[[sources]]` entry) and re-encodes pixels as Terrarium or Mapbox-RGB
    /// (`terrain-rgb`) PNG tiles MapLibre GL JS consumes as a `raster-dem`
    /// source. See `[[sources]]` `input_source`, `dem_encoding`, `dem_scale`,
    /// `dem_offset`, `dem_band`, `dem_nodata_color` for configuration.
    #[cfg(feature = "dem")]
    Dem,
}

/// Output RGB encoding for a DEM source. Both are MapLibre-GL-compatible
/// `raster-dem` formats:
/// - `Terrarium` (default) — `decoded = R*256 + G + B/256 - 32768`,
///   precision 1/256 m (~0.004 m).
/// - `MapboxRgb` — `decoded = -10000 + (R*65536 + G*256 + B) * 0.1`,
///   precision 0.1 m.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DemEncoding {
    #[default]
    Terrarium,
    MapboxRgb,
}

fn default_stac_asset_role() -> String {
    "visual".to_string()
}

fn default_stac_max_items() -> usize {
    100
}

fn default_stac_mosaic_max_assets() -> usize {
    // Uncapped by default: enabling a cap by default would silently change the
    // output of every existing STAC mosaic on upgrade.
    0
}

#[cfg(feature = "dem")]
fn default_dem_band() -> usize {
    1
}

/// GDAL-compatible resampling algorithm for rescaling a source raster
/// onto the output tile grid.
///
/// Each variant maps 1-to-1 onto [`gdal::raster::ResampleAlg`] and
/// matches rio-tiler / rasterio names when serialised, so titiler and
/// tileserver-rs configs are interchangeable.
///
/// # When to change the default
///
/// `Bilinear` is a good general-purpose default for continuous imagery
/// (satellite visual bands, DEMs).  Use `Nearest` for classified/
/// categorical rasters where intermediate values are meaningless
/// (land-cover codes, nominal classes).  `Cubic` / `Lanczos` give
/// sharper downsampling at the cost of CPU time.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum ResamplingMethod {
    /// Pick the closest source pixel. Preserves discrete values;
    /// correct choice for classified rasters and mandatory for any
    /// colourmap-indexed band.
    Nearest,
    /// Linear interpolation across 2×2 source pixels.  Good default
    /// for continuous imagery; balances quality and speed.
    #[default]
    Bilinear,
    /// Cubic interpolation across 4×4 source pixels.  Sharper than
    /// `Bilinear` at moderately higher CPU cost.
    Cubic,
    /// Spline-smoothed cubic.  Softer edges than `Cubic`; useful for
    /// continuous elevation data.
    CubicSpline,
    /// Lanczos windowed sinc.  Best-quality general-purpose resampler
    /// at the highest CPU cost.
    Lanczos,
    /// Pixel-value averaging.  Appropriate for heavy downsampling
    /// where aliasing would otherwise appear.
    Average,
    /// Most-frequent source value.  Use for categorical data when
    /// `Nearest` sampling alone would look noisy at low zooms.
    Mode,
}

impl std::fmt::Display for ResamplingMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ResamplingMethod::Nearest => write!(f, "nearest"),
            ResamplingMethod::Bilinear => write!(f, "bilinear"),
            ResamplingMethod::Cubic => write!(f, "cubic"),
            ResamplingMethod::CubicSpline => write!(f, "cubicspline"),
            ResamplingMethod::Lanczos => write!(f, "lanczos"),
            ResamplingMethod::Average => write!(f, "average"),
            ResamplingMethod::Mode => write!(f, "mode"),
        }
    }
}

impl std::str::FromStr for ResamplingMethod {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "nearest" => Ok(ResamplingMethod::Nearest),
            "bilinear" => Ok(ResamplingMethod::Bilinear),
            "cubic" => Ok(ResamplingMethod::Cubic),
            "cubicspline" => Ok(ResamplingMethod::CubicSpline),
            "lanczos" => Ok(ResamplingMethod::Lanczos),
            "average" => Ok(ResamplingMethod::Average),
            "mode" => Ok(ResamplingMethod::Mode),
            _ => Err(format!("unknown resampling method: {s}")),
        }
    }
}

#[cfg(feature = "raster")]
impl From<ResamplingMethod> for ResampleAlg {
    fn from(method: ResamplingMethod) -> Self {
        match method {
            ResamplingMethod::Nearest => ResampleAlg::NearestNeighbour,
            ResamplingMethod::Bilinear => ResampleAlg::Bilinear,
            ResamplingMethod::Cubic => ResampleAlg::Cubic,
            ResamplingMethod::CubicSpline => ResampleAlg::CubicSpline,
            ResamplingMethod::Lanczos => ResampleAlg::Lanczos,
            ResamplingMethod::Average => ResampleAlg::Average,
            ResamplingMethod::Mode => ResampleAlg::Mode,
        }
    }
}

#[cfg(feature = "raster")]
impl ResamplingMethod {
    /// The resampling a raster source uses when its config sets none.
    ///
    /// An explicit `resampling` always wins. Without one, a `discrete`
    /// colormap gets `Nearest`: interpolating between class values creates
    /// classes that do not exist in the source (issue #1599). Everything
    /// else gets the `Bilinear` default.
    #[must_use]
    pub fn resolve(explicit: Option<Self>, colormap: Option<&ColorMapConfig>) -> Self {
        match (explicit, colormap) {
            (Some(method), _) => method,
            (None, Some(cmap)) if cmap.map_type == ColorMapType::Discrete => Self::Nearest,
            (None, _) => Self::default(),
        }
    }
}

#[cfg(feature = "raster")]
#[non_exhaustive]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ColorMapType {
    #[default]
    Discrete,
    Continuous,
}

#[cfg(feature = "raster")]
#[non_exhaustive]
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum RescaleMode {
    #[default]
    Static,
    Dynamic,
    /// No rescaling - use raw pixel values directly for colormap lookup.
    /// Ideal for categorical/classified rasters (land cover, crop types, etc.)
    /// where pixel values represent discrete classes.
    None,
}

#[cfg(feature = "raster")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorMapEntry {
    pub value: f64,
    pub color: String,
}

#[cfg(feature = "raster")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorMapConfig {
    #[serde(default)]
    pub map_type: ColorMapType,
    #[serde(default)]
    pub rescale_mode: RescaleMode,
    pub entries: Vec<ColorMapEntry>,
    #[serde(default)]
    pub nodata_color: Option<String>,
}

#[cfg(feature = "raster")]
impl ColorMapConfig {
    #[must_use]
    pub fn parse_color(hex: &str) -> Option<[u8; 4]> {
        let hex = hex.trim_start_matches('#');
        if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some([r, g, b, 255])
        } else if hex.len() == 8 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
            Some([r, g, b, a])
        } else {
            None
        }
    }

    #[must_use]
    pub fn get_color(&self, value: f64) -> [u8; 4] {
        if self.entries.is_empty() {
            return [0, 0, 0, 0];
        }

        match self.map_type {
            ColorMapType::Discrete => {
                for entry in &self.entries {
                    if (entry.value - value).abs() < 0.5 {
                        return Self::parse_color(&entry.color).unwrap_or([0, 0, 0, 0]);
                    }
                }
                self.nodata_color
                    .as_ref()
                    .and_then(|c| Self::parse_color(c))
                    .unwrap_or([0, 0, 0, 0])
            }
            ColorMapType::Continuous => {
                let mut sorted: Vec<_> = self.entries.iter().collect();
                sorted.sort_by(|a, b| {
                    a.value
                        .partial_cmp(&b.value)
                        .unwrap_or(std::cmp::Ordering::Equal)
                });

                if value <= sorted[0].value {
                    return Self::parse_color(&sorted[0].color).unwrap_or([0, 0, 0, 0]);
                }
                if value >= sorted[sorted.len() - 1].value {
                    return Self::parse_color(&sorted[sorted.len() - 1].color)
                        .unwrap_or([0, 0, 0, 0]);
                }

                for pair in sorted.windows(2) {
                    let low = &pair[0];
                    let high = &pair[1];
                    if value >= low.value && value <= high.value {
                        let t = (value - low.value) / (high.value - low.value);
                        let c1 = Self::parse_color(&low.color).unwrap_or([0, 0, 0, 0]);
                        let c2 = Self::parse_color(&high.color).unwrap_or([0, 0, 0, 0]);
                        return [
                            (c1[0] as f64 + (c2[0] as f64 - c1[0] as f64) * t) as u8,
                            (c1[1] as f64 + (c2[1] as f64 - c1[1] as f64) * t) as u8,
                            (c1[2] as f64 + (c2[2] as f64 - c1[2] as f64) * t) as u8,
                            (c1[3] as f64 + (c2[3] as f64 - c1[3] as f64) * t) as u8,
                        ];
                    }
                }
                [0, 0, 0, 0]
            }
        }
    }
}

/// PostgreSQL connection configuration
#[cfg(feature = "postgres")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostgresConfig {
    /// Database connection string (e.g., "postgresql://user:pass@host:5432/db").
    /// `?sslmode=` takes disable, prefer (default), require, verify-ca or
    /// verify-full, with the meaning they have in libpq.
    pub connection_string: String,
    /// Maximum number of connections in the pool (default: 20)
    #[serde(default = "default_pool_size")]
    pub pool_size: usize,
    /// Timeout waiting for a connection from the pool in milliseconds (default: 30000)
    #[serde(default = "default_pool_wait_timeout_ms")]
    pub pool_wait_timeout_ms: u64,
    /// Timeout for creating a new connection in milliseconds (default: 10000)
    #[serde(default = "default_pool_create_timeout_ms")]
    pub pool_create_timeout_ms: u64,
    /// Timeout for recycling a connection in milliseconds (default: 5000)
    #[serde(default = "default_pool_recycle_timeout_ms")]
    pub pool_recycle_timeout_ms: u64,
    /// Pre-warm all connections at startup (default: true)
    #[serde(default = "default_pool_pre_warm")]
    pub pool_pre_warm: bool,
    /// Client certificate for mTLS, PEM (optional, same as PGSSLCERT).
    /// Set it together with `ssl_key`.
    pub ssl_cert: Option<PathBuf>,
    /// Private key of `ssl_cert`, PEM (optional, same as PGSSLKEY)
    pub ssl_key: Option<PathBuf>,
    /// CA that signed the server certificate, PEM (optional, same as
    /// PGSSLROOTCERT). Default: the operating system's trusted roots.
    pub ssl_root_cert: Option<PathBuf>,
    /// Function sources to publish
    #[serde(default)]
    pub functions: Vec<PostgresFunctionConfig>,
    /// Table sources to publish (generates optimized SQL with spatial filtering)
    #[serde(default)]
    pub tables: Vec<PostgresTableConfig>,
    /// Tile cache configuration (optional, disabled by default)
    #[serde(default)]
    pub cache: Option<PostgresCacheConfig>,
    /// Out-of-database raster sources (VRT/COG files referenced from PostgreSQL)
    #[cfg(feature = "raster")]
    #[serde(default)]
    pub outdb_rasters: Vec<PostgresOutDbRasterConfig>,
}

/// Tile cache configuration for PostgreSQL sources
#[cfg(feature = "postgres")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostgresCacheConfig {
    /// Maximum cache size in megabytes (default: 256)
    #[serde(default = "default_cache_size_mb")]
    pub size_mb: u64,
    /// Time-to-live for cache entries in seconds (default: 3600 = 1 hour)
    #[serde(default = "default_cache_ttl_seconds")]
    pub ttl_seconds: u64,
}

#[cfg(feature = "postgres")]
fn default_cache_size_mb() -> u64 {
    256
}

#[cfg(feature = "postgres")]
fn default_cache_ttl_seconds() -> u64 {
    3600
}

#[cfg(feature = "postgres")]
fn default_pool_size() -> usize {
    20
}

#[cfg(feature = "postgres")]
fn default_pool_wait_timeout_ms() -> u64 {
    30000
}

#[cfg(feature = "postgres")]
fn default_pool_create_timeout_ms() -> u64 {
    10000
}

#[cfg(feature = "postgres")]
fn default_pool_recycle_timeout_ms() -> u64 {
    5000
}

#[cfg(feature = "postgres")]
fn default_pool_pre_warm() -> bool {
    true
}

/// PostgreSQL function source configuration
#[cfg(feature = "postgres")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostgresFunctionConfig {
    /// Unique identifier for this source
    pub id: String,
    /// Schema name (default: public)
    #[serde(default = "default_schema")]
    pub schema: String,
    /// Function name (required)
    pub function: String,
    /// Optional display name
    pub name: Option<String>,
    /// Optional attribution text
    pub attribution: Option<String>,
    /// Optional description
    pub description: Option<String>,
    /// Minimum zoom level (default: 0)
    #[serde(default)]
    pub minzoom: u8,
    /// Maximum zoom level (default: 22)
    #[serde(default = "default_maxzoom")]
    pub maxzoom: u8,
    /// Bounds [west, south, east, north] in WGS84
    pub bounds: Option<[f64; 4]>,
    /// Per-feature CEL filter preset applied to every tile.
    #[serde(default)]
    pub filter: Option<CelFilterConfig>,
}

#[cfg(feature = "postgres")]
fn default_schema() -> String {
    "public".to_string()
}

#[cfg(feature = "postgres")]
fn default_maxzoom() -> u8 {
    22
}

#[cfg(feature = "postgres")]
fn default_extent() -> u32 {
    4096
}

#[cfg(feature = "postgres")]
fn default_buffer() -> u32 {
    64
}

/// PostgreSQL table source configuration
#[cfg(feature = "postgres")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostgresTableConfig {
    /// Unique identifier for this source
    pub id: String,
    /// Schema name (default: public)
    #[serde(default = "default_schema")]
    pub schema: String,
    /// Table name (required)
    pub table: String,
    /// Geometry column name (default: auto-detect)
    pub geometry_column: Option<String>,
    /// ID column name for feature IDs (optional)
    pub id_column: Option<String>,
    /// Columns to include in tile properties (default: all non-geometry columns)
    pub properties: Option<Vec<String>>,
    /// Optional display name
    pub name: Option<String>,
    /// Optional attribution text
    pub attribution: Option<String>,
    /// Optional description
    pub description: Option<String>,
    /// Minimum zoom level (default: 0)
    #[serde(default)]
    pub minzoom: u8,
    /// Maximum zoom level (default: 22)
    #[serde(default = "default_maxzoom")]
    pub maxzoom: u8,
    /// Bounds [west, south, east, north] in WGS84 (default: auto-detect from data)
    pub bounds: Option<[f64; 4]>,
    /// MVT extent (default: 4096)
    #[serde(default = "default_extent")]
    pub extent: u32,
    /// Buffer around tiles in pixels (default: 64)
    #[serde(default = "default_buffer")]
    pub buffer: u32,
    /// Maximum features per tile (default: unlimited)
    pub max_features: Option<u32>,
    /// Enable OGC API Features Part 4 transactions (POST/PUT/PATCH/DELETE).
    ///
    /// Defaults to `false` — mutation endpoints return `405 Method Not Allowed`
    /// unless this is explicitly set. Enable per table on trusted deployments
    /// only; there is no built-in auth.
    #[serde(default)]
    pub writable: bool,
    /// Per-feature CEL filter preset applied to every tile.
    #[serde(default)]
    pub filter: Option<CelFilterConfig>,
}

#[cfg(all(feature = "postgres", feature = "raster"))]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostgresOutDbRasterConfig {
    pub id: String,
    #[serde(default = "default_schema")]
    pub schema: String,
    pub function: Option<String>,
    pub name: Option<String>,
    pub attribution: Option<String>,
    pub description: Option<String>,
    #[serde(default)]
    pub minzoom: u8,
    #[serde(default = "default_maxzoom")]
    pub maxzoom: u8,
    pub bounds: Option<[f64; 4]>,
    #[serde(default)]
    pub resampling: Option<ResamplingMethod>,
    #[serde(default)]
    pub colormap: Option<ColorMapConfig>,
    /// Max number of open raster files this source keeps (LRU). `0` turns
    /// the cache off, so every tile opens its files again.
    #[serde(default = "default_outdb_dataset_cache_size")]
    pub dataset_cache_size: u64,
    /// Seconds an open raster file stays cached. A file that changes on
    /// disk (modified time or size) is reopened before this runs out.
    #[serde(default = "default_outdb_dataset_cache_ttl_secs")]
    pub dataset_cache_ttl_secs: u64,
}

#[cfg(all(feature = "postgres", feature = "raster"))]
fn default_outdb_dataset_cache_size() -> u64 {
    100
}

#[cfg(all(feature = "postgres", feature = "raster"))]
fn default_outdb_dataset_cache_ttl_secs() -> u64 {
    600
}

/// Configuration for a map style
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StyleConfig {
    /// Unique identifier for this style
    pub id: String,
    /// Path to the style.json file
    pub path: PathBuf,
    /// Optional display name
    pub name: Option<String>,
}

/// A named multi-source composite (issue #601). Exposes the member sources
/// under a single id at `/data/{id}` (TileJSON) and `/data/{id}/{z}/{x}/{y}`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CompositeConfig {
    /// Unique composite identifier (becomes the `/data/{id}` route).
    pub id: String,
    /// Member source ids merged into this composite.
    pub sources: Vec<String>,
}

impl CompositeConfig {
    /// Construct a composite from an id and its member source ids.
    #[must_use]
    pub fn new(id: impl Into<String>, sources: Vec<String>) -> Self {
        Self {
            id: id.into(),
            sources,
        }
    }
}

/// Configuration with source metadata and content hash.
pub struct ConfigLoadMetadata {
    pub config: Config,
    pub content_hash: String,
}

/// Shortest MCP secret accepted without a warning.
#[cfg(feature = "mcp")]
const MIN_MCP_AUTH_TOKEN_LEN: usize = 16;

/// Reject an MCP secret (`key`) that is empty or still holds a `$VAR`
/// reference. Env substitution leaves unknown variables as written, so an
/// unset `${MCP_AUTH_TOKEN}` would otherwise become the literal, public
/// secret. A short token only logs a warning, so existing setups still start.
#[cfg(feature = "mcp")]
fn validate_secret(key: &str, token: &str) -> anyhow::Result<()> {
    let unexpanded = token.char_indices().any(|(i, c)| {
        c == '$'
            && token[i + 1..].starts_with(|n: char| n == '{' || n == '_' || n.is_ascii_alphabetic())
    });
    if unexpanded {
        anyhow::bail!(
            "`{key}` contains an unexpanded environment variable; set it in the environment"
        );
    }
    if token.trim().is_empty() {
        anyhow::bail!("`{key}` is empty");
    }
    if token.len() < MIN_MCP_AUTH_TOKEN_LEN {
        tracing::warn!(
            "`{key}` is shorter than {MIN_MCP_AUTH_TOKEN_LEN} characters; use a long random value"
        );
    }
    Ok(())
}

impl Config {
    fn hash_content(content: &str) -> String {
        use std::fmt::Write;
        let mut hasher = Sha256::new();
        hasher.update(content.as_bytes());
        let digest = hasher.finalize();
        let mut hex = String::with_capacity(64);
        for b in digest {
            write!(hex, "{b:02x}").expect("write to String never fails");
        }
        hex
    }

    fn substitute_env_vars(content: &str) -> String {
        shellexpand::env_with_context_no_errors(content, |var| std::env::var(var).ok()).to_string()
    }

    fn from_file_with_metadata(path: &PathBuf) -> anyhow::Result<ConfigLoadMetadata> {
        let content = std::fs::read_to_string(path)?;
        let content = Self::substitute_env_vars(&content);
        let config: Config = match path.extension().and_then(|s| s.to_str()) {
            Some(ext) if ext.eq_ignore_ascii_case("yaml") || ext.eq_ignore_ascii_case("yml") => {
                serde_yaml_ng::from_str(&content)?
            }
            _ => toml::from_str(&content)?,
        };
        config.validate()?;
        Ok(ConfigLoadMetadata {
            config,
            content_hash: Self::hash_content(&content),
        })
    }

    /// Validate cross-field invariants the type system can't enforce.
    ///
    /// # Errors
    ///
    /// Returns an error when:
    /// - `[mcp]` enables both `auth_token` and `oauth.enabled` (mutually exclusive).
    /// - `[mcp].auth_token` is empty or still holds an unexpanded `$VAR`
    ///   reference (the environment variable was not set).
    /// - `[mcp.oauth].enabled = true` without a usable `approval_secret`.
    /// - `[mcp.oauth].enabled = true` without `issuer_url` set.
    /// - `[mcp.oauth].enabled = true` without `signing_key_path` set.
    pub fn validate(&self) -> anyhow::Result<()> {
        #[cfg(feature = "mcp")]
        {
            if self.mcp.oauth.enabled && self.mcp.auth_token.is_some() {
                anyhow::bail!(
                    "cannot enable both static bearer (`[mcp].auth_token`) and OAuth (`[mcp.oauth].enabled`); pick one"
                );
            }
            if let Some(token) = &self.mcp.auth_token {
                validate_secret("[mcp].auth_token", token)?;
            }
            if self.mcp.oauth.enabled {
                let Some(secret) = &self.mcp.oauth.approval_secret else {
                    anyhow::bail!(
                        "`[mcp.oauth].approval_secret` is required when oauth.enabled = true"
                    );
                };
                validate_secret("[mcp.oauth].approval_secret", secret)?;
            }
            if self.mcp.oauth.enabled && self.mcp.oauth.issuer_url.is_none() {
                anyhow::bail!("`[mcp.oauth].issuer_url` is required when oauth.enabled = true");
            }
            if self.mcp.oauth.enabled && self.mcp.oauth.signing_key_path.is_none() {
                anyhow::bail!(
                    "`[mcp.oauth].signing_key_path` is required when oauth.enabled = true"
                );
            }
        }
        if self.telemetry.dashboard_heatmap_zoom > 16 {
            anyhow::bail!(
                "`[telemetry].dashboard_heatmap_zoom` must be 0-16 (got {})",
                self.telemetry.dashboard_heatmap_zoom
            );
        }
        if self.telemetry.dashboard_recent_requests > 10_000 {
            anyhow::bail!(
                "`[telemetry].dashboard_recent_requests` must be at most 10000 (got {})",
                self.telemetry.dashboard_recent_requests
            );
        }
        if self.live.interval_secs == 0 {
            anyhow::bail!("`[live].interval_secs` must be at least 1");
        }
        for id in &self.live.watch {
            if id != "*" && !self.sources.iter().any(|s| &s.id == id) {
                anyhow::bail!("`[live].watch` names unknown source `{id}`");
            }
        }
        for source in &self.sources {
            let pad = source.search_bbox_pad;
            if !pad.is_finite() || !(0.0..=1.0).contains(&pad) {
                anyhow::bail!(
                    "source `{}`: `search_bbox_pad` must be between 0 and 1 degree (got {pad})",
                    source.id
                );
            }
            if source.max_total_items == Some(0) {
                anyhow::bail!(
                    "source `{}`: `max_total_items` must be at least 1 (omit it to use `max_items`)",
                    source.id
                );
            }
        }
        #[cfg(feature = "cel")]
        self.validate_filters()?;
        validate_extra_response_headers(self.server.extra_response_headers.as_ref())?;
        self.compression.validate()?;
        self.llm.validate()?;
        Ok(())
    }

    /// Compile every CEL filter preset so a bad expression fails at load time.
    #[cfg(feature = "cel")]
    fn validate_filters(&self) -> anyhow::Result<()> {
        let presets = self
            .sources
            .iter()
            .filter_map(|s| s.filter.as_ref().map(|f| (s.id.as_str(), f)));
        #[cfg(feature = "postgres")]
        let presets = presets
            .chain(self.postgres.iter().flat_map(|pg| {
                pg.tables
                    .iter()
                    .filter_map(|t| t.filter.as_ref().map(|f| (t.id.as_str(), f)))
            }))
            .chain(self.postgres.iter().flat_map(|pg| {
                pg.functions
                    .iter()
                    .filter_map(|t| t.filter.as_ref().map(|f| (t.id.as_str(), f)))
            }));
        for (id, filter) in presets {
            crate::cel_filter::CelFilter::from_config(filter)
                .map_err(|e| anyhow::anyhow!("source `{id}`: {e}"))?;
        }
        Ok(())
    }

    /// Load configuration and return metadata including the content hash.
    ///
    /// # Errors
    ///
    /// Returns an error when a config file exists but cannot be read or
    /// parsed, or fails validation.
    pub fn load_with_metadata(config_path: Option<PathBuf>) -> anyhow::Result<ConfigLoadMetadata> {
        if let Some(path) = config_path
            && path.exists()
        {
            return Self::from_file_with_metadata(&path);
        }

        let default_paths = vec![
            PathBuf::from("config.toml"),
            PathBuf::from("config.yaml"),
            PathBuf::from("config.yml"),
            PathBuf::from("/etc/tileserver-rs/config.toml"),
            PathBuf::from("/etc/tileserver-rs/config.yaml"),
            PathBuf::from("/etc/tileserver-rs/config.yml"),
        ];

        for path in default_paths {
            if path.exists() {
                return Self::from_file_with_metadata(&path);
            }
        }

        let config = Config::default();
        let content = toml::to_string(&config).unwrap_or_default();
        Ok(ConfigLoadMetadata {
            config,
            content_hash: Self::hash_content(&content),
        })
    }

    /// Load configuration from environment or file.
    ///
    /// # Errors
    ///
    /// The errors of [`Config::load_with_metadata`].
    pub fn load(config_path: Option<PathBuf>) -> anyhow::Result<Self> {
        Ok(Self::load_with_metadata(config_path)?.config)
    }

    /// Resolve the effective scratch directory. Precedence (highest first):
    /// `cli_override` (the `--cache-dir` flag, itself populated from
    /// `TILESERVER_CACHE_DIR` by clap), then `[cache].dir`, then
    /// `std::env::temp_dir().join("tileserver-rs")`.
    pub fn resolve_cache_dir(&self, cli_override: Option<&std::path::Path>) -> PathBuf {
        if let Some(p) = cli_override {
            return p.to_path_buf();
        }
        if let Some(p) = &self.cache.dir {
            return p.clone();
        }
        std::env::temp_dir().join("tileserver-rs")
    }

    /// Create the scratch directory (if missing) and verify it is writable
    /// by round-tripping a probe file. Subsystem subdirs are created lazily
    /// by their owners, not here.
    ///
    /// # Errors
    ///
    /// Returns an error when the directory cannot be created or a probe
    /// file cannot be written and removed.
    pub fn ensure_cache_dir_writable(cache_dir: &std::path::Path) -> anyhow::Result<()> {
        std::fs::create_dir_all(cache_dir).map_err(|e| {
            anyhow::anyhow!(
                "cache directory `{}` could not be created: {e}",
                cache_dir.display()
            )
        })?;
        let probe = cache_dir.join(".tileserver-rs-writable");
        std::fs::write(&probe, b"").map_err(|e| {
            anyhow::anyhow!(
                "cache directory `{}` is not writable: {e}",
                cache_dir.display()
            )
        })?;
        let _ = std::fs::remove_file(&probe);
        Ok(())
    }
}

/// Validate `[server.extra_response_headers]` against the rules documented
/// on `ServerConfig::extra_response_headers`. Pulled out as a free function
/// so unit tests can exercise it without constructing a full `Config`.
fn validate_extra_response_headers(
    headers: Option<&HashMap<String, String>>,
) -> anyhow::Result<()> {
    let Some(headers) = headers else {
        return Ok(());
    };
    // Reserved headers managed by the transport. Lowercase for the case-insensitive compare.
    const RESERVED: &[&str] = &["content-length", "transfer-encoding", "date", "connection"];
    for name in headers.keys() {
        let lower = name.to_ascii_lowercase();
        if RESERVED.contains(&lower.as_str()) {
            anyhow::bail!(
                "`[server.extra_response_headers]` cannot set reserved header `{name}` (managed by the transport)"
            );
        }
        let is_valid_token = !name.is_empty()
            && name.bytes().all(|b| {
                b.is_ascii_alphanumeric()
                    || matches!(
                        b,
                        b'!' | b'#'
                            | b'$'
                            | b'%'
                            | b'&'
                            | b'\''
                            | b'*'
                            | b'+'
                            | b'-'
                            | b'.'
                            | b'^'
                            | b'_'
                            | b'`'
                            | b'|'
                            | b'~'
                    )
            });
        if !is_valid_token {
            anyhow::bail!(
                "`[server.extra_response_headers]` has invalid header name `{name}` (must match RFC 7230 token grammar)"
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compression_defaults() {
        let c = CompressionConfig::default();
        assert_eq!(c.br_quality, 5);
        assert_eq!(c.zstd_level, 3);
        assert!(!c.minimal_recompression);
    }

    // `type = "stac"` only parses when the `stac` feature is enabled
    // (`SourceType::Stac` is behind `#[cfg(feature = "stac")]`). Without this
    // gate the test panics under the coverage matrix, which builds each group
    // with `--no-default-features`.
    #[cfg(feature = "stac")]
    #[test]
    fn mosaic_max_assets_defaults_to_uncapped_and_is_overridable() {
        // Default: uncapped, so upgrading never changes an existing mosaic's
        // output. A tile that composites 32 assets today still composites 32.
        assert_eq!(default_stac_mosaic_max_assets(), 0);

        // `0` means unlimited, and is what an unset field resolves to.
        let toml = r#"
[[sources]]
id = "s"
name = "s"
path = "x"
type = "stac"
mosaic_max_assets = 0
"#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.sources[0].mosaic_max_assets, 0);

        // Omitted entirely: still uncapped.
        let toml = r#"
[[sources]]
id = "s"
name = "s"
path = "x"
type = "stac"
"#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.sources[0].mosaic_max_assets, 0);

        // And an explicit override is honoured.
        let toml = r#"
[[sources]]
id = "s"
name = "s"
path = "x"
type = "stac"
mosaic_max_assets = 3
"#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.sources[0].mosaic_max_assets, 3);
    }

    #[test]
    fn mosaic_max_assets_has_no_effect_on_non_stac_sources() {
        // The field is on the shared SourceConfig, so it parses for any
        // source type; only the STAC dynamic path reads it.
        let toml = r#"
[[sources]]
id = "p"
name = "p"
path = "x.pmtiles"
type = "pmtiles"
mosaic_max_assets = 4
"#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.sources[0].mosaic_max_assets, 4);
    }

    fn pmtiles_source_with(extra: &str) -> Config {
        toml::from_str(&format!(
            "[[sources]]\nid = \"p\"\nname = \"p\"\npath = \"x.pmtiles\"\ntype = \"pmtiles\"\n{extra}\n"
        ))
        .unwrap()
    }

    #[test]
    fn search_bbox_pad_defaults_to_zero_and_is_overridable() {
        let config = pmtiles_source_with("");
        assert_eq!(
            config.sources[0].search_bbox_pad.to_bits(),
            0.0_f64.to_bits()
        );
        config.validate().unwrap();

        let config = pmtiles_source_with("search_bbox_pad = 0.02");
        assert_eq!(
            config.sources[0].search_bbox_pad.to_bits(),
            0.02_f64.to_bits()
        );
        config.validate().unwrap();
    }

    #[test]
    fn mosaic_seam_fill_defaults_to_off_and_is_overridable() {
        assert!(!pmtiles_source_with("").sources[0].mosaic_seam_fill);
        assert!(pmtiles_source_with("mosaic_seam_fill = true").sources[0].mosaic_seam_fill);
    }

    #[test]
    fn search_bbox_pad_outside_zero_to_one_degree_is_rejected() {
        for bad in ["-0.01", "1.5", "nan", "inf"] {
            let config = pmtiles_source_with(&format!("search_bbox_pad = {bad}"));
            let err = config.validate().unwrap_err().to_string();
            assert!(
                err.contains("source `p`: `search_bbox_pad`"),
                "{bad}: {err}"
            );
        }
        pmtiles_source_with("search_bbox_pad = 1.0")
            .validate()
            .unwrap();
    }

    #[test]
    fn datetime_filter_accepts_an_instant_or_an_interval() {
        assert_eq!(
            validate_datetime_filter(" 2024-06-01T00:00:00Z "),
            Ok("2024-06-01T00:00:00Z".to_string())
        );
        for interval in [
            "2024-06-01T00:00:00Z/2024-06-30T23:59:59Z",
            "2024-06-01T00:00:00Z/..",
            "../2024-06-30T23:59:59+05:30",
        ] {
            assert_eq!(validate_datetime_filter(interval), Ok(interval.to_string()));
        }
    }

    #[test]
    fn datetime_filter_rejects_values_that_are_not_a_stac_datetime() {
        for bad in [
            "",
            "2024",
            "2024-06",
            "../..",
            "2024-06-01T00:00:00Z/",
            "/2024-06-01T00:00:00Z",
            "2024-06-01/2024-06-30",
            "2024-06-01T00:00:00Z/2024-06-02T00:00:00Z/2024-06-03T00:00:00Z",
            "last week",
        ] {
            assert!(
                validate_datetime_filter(bad).is_err(),
                "{bad:?} must be refused"
            );
        }
    }

    /// `max_total_items = 0` would keep no item of any search, so the source
    /// would serve only empty tiles.
    #[test]
    fn max_total_items_of_zero_is_rejected() {
        let err = pmtiles_source_with("max_total_items = 0")
            .validate()
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("source `p`: `max_total_items` must be at least 1"),
            "{err}"
        );
        pmtiles_source_with("max_total_items = 1")
            .validate()
            .unwrap();
    }

    #[test]
    fn test_compression_deserialize_from_toml() {
        let toml = r#"
[compression]
br_quality = 9
zstd_level = 19
minimal_recompression = true
"#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.compression.br_quality, 9);
        assert_eq!(config.compression.zstd_level, 19);
        assert!(config.compression.minimal_recompression);
    }

    #[cfg(feature = "cel")]
    #[test]
    fn test_source_filter_preset_parses() {
        let config: Config = toml::from_str(
            r#"
            [[sources]]
            id = "land"
            type = "pmtiles"
            path = "/data/land.pmtiles"

            [sources.filter]
            expression = "type == 'residential'"
            applies_to_layers = ["landuse"]
            "#,
        )
        .expect("config parses");
        let filter = config.sources[0].filter.as_ref().expect("filter present");
        assert_eq!(filter.expression, "type == 'residential'");
        assert_eq!(
            filter.applies_to_layers.as_deref(),
            Some(&["landuse".to_string()][..])
        );
        config.validate().expect("valid preset");
    }

    #[cfg(feature = "cel")]
    #[test]
    fn test_invalid_filter_preset_fails_validation() {
        let config: Config = toml::from_str(
            r#"
            [[sources]]
            id = "land"
            type = "pmtiles"
            path = "/data/land.pmtiles"

            [sources.filter]
            expression = "type == "
            "#,
        )
        .expect("config parses");
        let err = config
            .validate()
            .expect_err("bad preset must fail")
            .to_string();
        assert!(err.contains("land"), "error should name the source: {err}");
    }

    #[cfg(all(feature = "cel", feature = "postgres"))]
    #[test]
    fn test_postgres_table_filter_preset_validated() {
        let config: Config = toml::from_str(
            r#"
            [postgres]
            connection_string = "postgresql://localhost/db"

            [[postgres.tables]]
            id = "buildings"
            table = "buildings"

            [postgres.tables.filter]
            expression = "timestamp('2024-01-01T00:00:00Z') > timestamp('2023-01-01T00:00:00Z')"
            "#,
        )
        .expect("config parses");
        let err = config
            .validate()
            .expect_err("sandbox must reject")
            .to_string();
        assert!(
            err.contains("buildings") && err.contains("not allowed"),
            "{err}"
        );
    }

    #[test]
    fn test_compression_validate_rejects_br_quality_over_11() {
        let c = CompressionConfig {
            br_quality: 12,
            ..Default::default()
        };
        assert!(c.validate().is_err());
    }

    #[test]
    fn test_compression_validate_rejects_zstd_level_out_of_range() {
        let too_low = CompressionConfig {
            zstd_level: 0,
            ..Default::default()
        };
        let too_high = CompressionConfig {
            zstd_level: 23,
            ..Default::default()
        };
        assert!(too_low.validate().is_err());
        assert!(too_high.validate().is_err());
    }

    #[test]
    fn test_compression_validate_accepts_boundaries() {
        let lo = CompressionConfig {
            br_quality: 0,
            zstd_level: 1,
            minimal_recompression: false,
        };
        let hi = CompressionConfig {
            br_quality: 11,
            zstd_level: 22,
            minimal_recompression: true,
        };
        assert!(lo.validate().is_ok());
        assert!(hi.validate().is_ok());
    }

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.server.host, "0.0.0.0");
        assert_eq!(config.server.port, 8080);
    }

    #[cfg(feature = "sftp")]
    #[test]
    fn test_sftp_config_parses_and_defaults_strict() {
        let toml = r#"
            [sftp]
            known_hosts_path = "/etc/ssh/known_hosts"
        "#;
        let config: Config = toml::from_str(toml).unwrap();
        let sftp = config.sftp.expect("sftp section present");
        assert_eq!(
            sftp.known_hosts_path,
            Some(PathBuf::from("/etc/ssh/known_hosts"))
        );
        assert!(sftp.strict_host_key, "strict_host_key defaults to true");
    }

    #[cfg(feature = "sftp")]
    #[test]
    fn test_sftp_config_strict_can_be_disabled() {
        let toml = r#"
            [sftp]
            strict_host_key = false
        "#;
        let config: Config = toml::from_str(toml).unwrap();
        assert!(!config.sftp.unwrap().strict_host_key);
    }

    #[test]
    fn test_parse_config() {
        let toml = r#"
            [server]
            host = "127.0.0.1"
            port = 3000

            [[sources]]
            id = "osm"
            type = "pmtiles"
            path = "/data/osm.pmtiles"
            name = "OpenStreetMap"

            [[styles]]
            id = "bright"
            path = "/data/styles/bright/style.json"
        "#;

        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.server.port, 3000);
        assert_eq!(config.sources.len(), 1);
        assert_eq!(config.sources[0].id, "osm");
        assert_eq!(config.sources[0].source_type, SourceType::PMTiles);
    }

    #[test]
    fn test_source_type_serialization() {
        assert_eq!(
            serde_json::to_string(&SourceType::PMTiles).unwrap(),
            "\"pmtiles\""
        );
        assert_eq!(
            serde_json::to_string(&SourceType::MBTiles).unwrap(),
            "\"mbtiles\""
        );
    }

    #[test]
    fn test_config_load_yaml() {
        use std::io::Write as _;

        let yaml_content = "\
server:
  host: 127.0.0.1
  port: 3000
sources:
  - id: osm
    type: pmtiles
    path: /data/osm.pmtiles
    name: OpenStreetMap
styles:
  - id: bright
    path: /data/styles/bright/style.json
";

        let mut tmpfile = tempfile::Builder::new()
            .suffix(".yaml")
            .tempfile()
            .expect("create temp .yaml file");
        tmpfile
            .write_all(yaml_content.as_bytes())
            .expect("write YAML content");

        let config = Config::load(Some(tmpfile.path().to_path_buf()))
            .expect("Config::load should accept .yaml files");

        assert_eq!(config.server.host, "127.0.0.1");
        assert_eq!(config.server.port, 3000);
        assert_eq!(config.sources.len(), 1);
        assert_eq!(config.sources[0].id, "osm");
        assert_eq!(config.sources[0].source_type, SourceType::PMTiles);
        assert_eq!(config.styles.len(), 1);
        assert_eq!(config.styles[0].id, "bright");
    }

    #[test]
    fn test_config_load_yml_extension() {
        use std::io::Write as _;

        let yaml_content = "server:\n  port: 4000\n";
        let mut tmpfile = tempfile::Builder::new()
            .suffix(".yml")
            .tempfile()
            .expect("create temp .yml file");
        tmpfile
            .write_all(yaml_content.as_bytes())
            .expect("write YAML content");

        let config = Config::load(Some(tmpfile.path().to_path_buf()))
            .expect("Config::load should accept .yml files");
        assert_eq!(config.server.port, 4000);
    }

    #[test]
    fn test_config_load_yaml_env_var_substitution() {
        use std::io::Write as _;

        // SAFETY: test-only env var manipulation; no concurrent threads access
        // this var elsewhere in the test suite.
        unsafe { std::env::set_var("TEST_YAML_SUB_PORT", "5678") };

        let yaml_content = "server:\n  port: ${TEST_YAML_SUB_PORT}\n";
        let mut tmpfile = tempfile::Builder::new()
            .suffix(".yaml")
            .tempfile()
            .expect("create temp .yaml file");
        tmpfile
            .write_all(yaml_content.as_bytes())
            .expect("write YAML content");

        let config = Config::load(Some(tmpfile.path().to_path_buf()))
            .expect("env-var substitution should work on YAML configs");
        assert_eq!(config.server.port, 5678);

        // SAFETY: same as above — single-threaded teardown.
        unsafe { std::env::remove_var("TEST_YAML_SUB_PORT") };
    }

    #[test]
    fn test_extra_response_headers_deserialize_toml() {
        let toml = r#"
            [server]
            host = "127.0.0.1"
            port = 8080

            [server.extra_response_headers]
            "X-Custom" = "value1"
            "Cache-Control" = "public, max-age=86400"
        "#;
        let config: Config = toml::from_str(toml).expect("parse TOML with extra_response_headers");
        let headers = config
            .server
            .extra_response_headers
            .as_ref()
            .expect("extra_response_headers should be Some when configured");
        assert_eq!(headers.get("X-Custom").map(String::as_str), Some("value1"));
        assert_eq!(
            headers.get("Cache-Control").map(String::as_str),
            Some("public, max-age=86400")
        );
    }

    #[test]
    fn test_extra_response_headers_deserialize_yaml() {
        use std::io::Write as _;

        let yaml_content = "\
server:
  extra_response_headers:
    X-Custom: value-from-yaml
    X-Robots-Tag: noindex
";
        let mut tmpfile = tempfile::Builder::new()
            .suffix(".yaml")
            .tempfile()
            .expect("create temp .yaml");
        tmpfile
            .write_all(yaml_content.as_bytes())
            .expect("write yaml");

        let config = Config::load(Some(tmpfile.path().to_path_buf()))
            .expect("YAML with extra_response_headers should load");
        let headers = config
            .server
            .extra_response_headers
            .as_ref()
            .expect("extra_response_headers should be Some");
        assert_eq!(
            headers.get("X-Custom").map(String::as_str),
            Some("value-from-yaml")
        );
        assert_eq!(
            headers.get("X-Robots-Tag").map(String::as_str),
            Some("noindex")
        );
    }

    #[test]
    fn test_extra_response_headers_validation_rejects_reserved() {
        let toml = r#"
            [server.extra_response_headers]
            "Content-Length" = "100"
        "#;
        let config: Config = toml::from_str(toml).expect("parse");
        let err = config
            .validate()
            .expect_err("should reject reserved header Content-Length");
        let msg = format!("{err:#}").to_ascii_lowercase();
        assert!(
            msg.contains("content-length"),
            "error message should name the rejected header, got: {msg}"
        );
        assert!(
            msg.contains("reserved"),
            "error message should mention 'reserved', got: {msg}"
        );
    }

    #[test]
    fn test_extra_response_headers_validation_rejects_invalid_name() {
        let mut headers = HashMap::new();
        headers.insert("Bad Header".to_string(), "value".to_string());
        let mut cfg = Config::default();
        cfg.server.extra_response_headers = Some(headers);
        let err = cfg.validate().expect_err("should reject 'Bad Header'");
        let msg = format!("{err:#}");
        assert!(
            msg.contains("Bad Header"),
            "error message should name the invalid header, got: {msg}"
        );
        assert!(
            msg.contains("RFC 7230"),
            "error message should reference RFC 7230, got: {msg}"
        );
    }

    #[test]
    fn test_extra_response_headers_validation_accepts_valid_names() {
        let toml = r#"
            [server.extra_response_headers]
            "X-Custom" = "v"
            "Cache-Control" = "v"
            "X-Robots-Tag" = "v"
            "Strict-Transport-Security" = "v"
        "#;
        let config: Config = toml::from_str(toml).expect("parse");
        config
            .validate()
            .expect("standard custom headers should validate");
    }

    #[test]
    fn test_config_toml_yaml_parity() {
        use std::io::Write as _;

        let toml_str = "[server]\nhost = \"127.0.0.1\"\nport = 3000\ncors_origins = [\"*\"]\n";
        let yaml_str = "server:\n  host: 127.0.0.1\n  port: 3000\n  cors_origins:\n    - '*'\n";

        let mut toml_file = tempfile::Builder::new()
            .suffix(".toml")
            .tempfile()
            .expect("create temp .toml file");
        toml_file
            .write_all(toml_str.as_bytes())
            .expect("write TOML content");

        let mut yaml_file = tempfile::Builder::new()
            .suffix(".yaml")
            .tempfile()
            .expect("create temp .yaml file");
        yaml_file
            .write_all(yaml_str.as_bytes())
            .expect("write YAML content");

        let toml_config = Config::load(Some(toml_file.path().to_path_buf())).expect("load TOML");
        let yaml_config = Config::load(Some(yaml_file.path().to_path_buf())).expect("load YAML");

        assert_eq!(toml_config.server.host, yaml_config.server.host);
        assert_eq!(toml_config.server.port, yaml_config.server.port);
        assert_eq!(
            toml_config.server.cors_origins,
            yaml_config.server.cors_origins
        );
    }

    #[test]
    fn test_env_var_substitution_with_default() {
        // SAFETY: test-only; no concurrent threads access env vars in this test
        unsafe { std::env::remove_var("NONEXISTENT_VAR") };
        let result = Config::substitute_env_vars("value is ${NONEXISTENT_VAR:-fallback}");
        assert_eq!(result, "value is fallback");
    }

    #[test]
    fn test_env_var_substitution_set_var_ignores_default() {
        // SAFETY: test-only; no concurrent threads access env vars in this test
        unsafe { std::env::set_var("TEST_VAR_2", "actual") };
        let result = Config::substitute_env_vars("value is ${TEST_VAR_2:-default}");
        assert_eq!(result, "value is actual");
        // SAFETY: test-only; no concurrent threads access env vars in this test
        unsafe { std::env::remove_var("TEST_VAR_2") };
    }

    #[test]
    fn test_env_var_substitution_empty_string_keeps_empty() {
        // SAFETY: test-only; no concurrent threads access env vars in this test
        unsafe { std::env::set_var("TEST_VAR_3", "") };
        let result = Config::substitute_env_vars("value is ${TEST_VAR_3:-default}");
        assert_eq!(result, "value is ");
        // SAFETY: test-only; no concurrent threads access env vars in this test
        unsafe { std::env::remove_var("TEST_VAR_3") };
    }

    #[test]
    fn test_env_var_substitution_multiple() {
        // SAFETY: test-only; no concurrent threads access env vars in this test
        unsafe { std::env::set_var("TEST_HOST", "localhost") };
        // SAFETY: test-only; no concurrent threads access env vars in this test
        unsafe { std::env::set_var("TEST_PORT", "5432") };
        let result = Config::substitute_env_vars("postgresql://${TEST_HOST}:${TEST_PORT}/db");
        assert_eq!(result, "postgresql://localhost:5432/db");
        // SAFETY: test-only; no concurrent threads access env vars in this test
        unsafe { std::env::remove_var("TEST_HOST") };
        // SAFETY: test-only; no concurrent threads access env vars in this test
        unsafe { std::env::remove_var("TEST_PORT") };
    }

    #[test]
    fn test_env_var_substitution_postgres_config() {
        // A name no other test reads: tests run in parallel, and the live
        // PostGIS tests read DATABASE_URL.
        // SAFETY: test-only; no other test reads this variable.
        unsafe {
            std::env::set_var(
                "TILESERVER_TEST_SUBST_DB_URL",
                "postgresql://user:pass@db:5432/mydb",
            )
        };

        let toml = r#"
            [server]
            host = "0.0.0.0"
            port = 3000
        "#;

        let substituted = Config::substitute_env_vars(toml);
        assert!(!substituted.contains("${TILESERVER_TEST_SUBST_DB_URL}"));

        let toml_with_env = r#"connection_string = "${TILESERVER_TEST_SUBST_DB_URL}""#;
        let substituted = Config::substitute_env_vars(toml_with_env);
        assert_eq!(
            substituted,
            r#"connection_string = "postgresql://user:pass@db:5432/mydb""#
        );

        // SAFETY: test-only; no other test reads this variable.
        unsafe { std::env::remove_var("TILESERVER_TEST_SUBST_DB_URL") };
    }

    #[test]
    fn test_metrics_label_cardinality_default_is_strict() {
        assert_eq!(
            MetricsLabelCardinality::default(),
            MetricsLabelCardinality::Strict
        );
    }

    #[test]
    fn test_metrics_label_cardinality_serde_round_trip_all_variants() {
        for (s, variant) in [
            ("strict", MetricsLabelCardinality::Strict),
            ("standard", MetricsLabelCardinality::Standard),
            ("verbose", MetricsLabelCardinality::Verbose),
        ] {
            let json = serde_json::to_string(&variant).unwrap();
            assert_eq!(json, format!("\"{}\"", s));
            let parsed: MetricsLabelCardinality = serde_json::from_str(&json).unwrap();
            assert_eq!(parsed, variant);
        }
    }

    #[test]
    fn test_telemetry_config_prometheus_fields_parse() {
        let toml = r#"
            [telemetry]
            prometheus_bind = "127.0.0.1:9100"
            prometheus_path = "/metrics"
            metrics_label_cardinality = "verbose"
        "#;
        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(
            config.telemetry.prometheus_bind,
            Some("127.0.0.1:9100".to_string())
        );
        assert_eq!(config.telemetry.prometheus_path, "/metrics");
        assert_eq!(
            config.telemetry.metrics_label_cardinality,
            MetricsLabelCardinality::Verbose
        );
    }

    #[test]
    fn test_telemetry_config_prometheus_bind_default_is_none() {
        let config = Config::default();
        assert!(config.telemetry.prometheus_bind.is_none());
        assert_eq!(config.telemetry.prometheus_path, "/metrics");
        assert_eq!(
            config.telemetry.metrics_label_cardinality,
            MetricsLabelCardinality::Strict
        );
    }

    // === Edge-branch tests: defaults, round-trips, load_with_metadata ===

    #[test]
    fn test_server_config_default_values() {
        let server = ServerConfig::default();
        assert_eq!(server.host, "0.0.0.0");
        assert_eq!(server.port, 8080);
        assert_eq!(server.cors_origins, vec!["*".to_string()]);
        assert_eq!(server.admin_bind, "127.0.0.1:0");
        assert!(server.public_url.is_none());
        assert!(server.upload_dir.is_none());
        assert_eq!(server.upload_max_size_mb, 500);
    }

    #[test]
    fn test_cache_config_default_is_disabled() {
        let cache = CacheConfig::default();
        assert!(!cache.enabled);
        assert_eq!(cache.max_size_mb, 512);
        assert_eq!(cache.ttl_seconds, 3600);
    }

    #[test]
    fn test_render_pool_config_default_values() {
        let render = RenderPoolConfig::default();
        assert_eq!(render.pool_size, 4);
        assert_eq!(render.render_timeout_secs, 30);
        assert_eq!(render.queue_size, 256);
    }

    #[test]
    fn test_config_toml_round_trip_empty() {
        let config = Config::default();
        let toml_str = toml::to_string(&config).expect("serialize default config to TOML");
        let reparsed: Config = toml::from_str(&toml_str).expect("deserialize from TOML");
        assert_eq!(reparsed.sources.len(), config.sources.len());
        assert_eq!(reparsed.styles.len(), config.styles.len());
        assert_eq!(reparsed.server.host, config.server.host);
        assert_eq!(reparsed.server.port, config.server.port);
        assert_eq!(reparsed.cache.enabled, config.cache.enabled);
    }

    #[test]
    fn test_source_config_pmtiles_round_trip() {
        let toml_str = r#"
            [[sources]]
            id = "test-pmtiles"
            type = "pmtiles"
            path = "/data/test.pmtiles"
        "#;
        let config: Config = toml::from_str(toml_str).expect("parse pmtiles source config");
        assert_eq!(config.sources.len(), 1);
        assert_eq!(config.sources[0].id, "test-pmtiles");
        assert_eq!(config.sources[0].source_type, SourceType::PMTiles);
        assert_eq!(config.sources[0].path, "/data/test.pmtiles");
        assert!(config.sources[0].name.is_none());
    }

    #[test]
    fn test_source_config_mbtiles_round_trip() {
        let toml_str = r#"
            [[sources]]
            id = "test-mbtiles"
            type = "mbtiles"
            path = "/data/test.mbtiles"
        "#;
        let config: Config = toml::from_str(toml_str).expect("parse mbtiles source config");
        assert_eq!(config.sources.len(), 1);
        assert_eq!(config.sources[0].source_type, SourceType::MBTiles);
    }

    #[test]
    fn test_source_config_with_optional_fields() {
        let toml_str = r#"
            [[sources]]
            id = "full"
            type = "pmtiles"
            path = "/data/full.pmtiles"
            name = "Full Source"
            attribution = "© Provider"
            description = "Test description"
            minzoom = 0
            maxzoom = 14
        "#;
        let config: Config = toml::from_str(toml_str).expect("parse full source config");
        let src = &config.sources[0];
        assert_eq!(src.name.as_deref(), Some("Full Source"));
        assert_eq!(src.attribution.as_deref(), Some("© Provider"));
        assert_eq!(src.description.as_deref(), Some("Test description"));
        assert_eq!(src.minzoom, Some(0));
        assert_eq!(src.maxzoom, Some(14));
    }

    #[test]
    fn test_style_config_with_name_round_trip() {
        let toml_str = r#"
            [[styles]]
            id = "my-style"
            path = "/styles/my-style/style.json"
            name = "My Style Name"
        "#;
        let config: Config = toml::from_str(toml_str).expect("parse style config with name");
        assert_eq!(config.styles.len(), 1);
        assert_eq!(config.styles[0].id, "my-style");
        assert_eq!(config.styles[0].name.as_deref(), Some("My Style Name"));
    }

    #[test]
    fn test_style_config_without_name_round_trip() {
        let toml_str = r#"
            [[styles]]
            id = "minimal-style"
            path = "/styles/minimal/style.json"
        "#;
        let config: Config = toml::from_str(toml_str).expect("parse style config without name");
        assert_eq!(config.styles.len(), 1);
        assert_eq!(config.styles[0].id, "minimal-style");
        assert!(config.styles[0].name.is_none());
    }

    #[test]
    fn test_cache_config_enabled_round_trip() {
        let toml_str = r#"
            [cache]
            enabled = true
            max_size_mb = 1024
            ttl_seconds = 7200
        "#;
        let config: Config = toml::from_str(toml_str).expect("parse cache config");
        assert!(config.cache.enabled);
        assert_eq!(config.cache.max_size_mb, 1024);
        assert_eq!(config.cache.ttl_seconds, 7200);
    }

    #[test]
    fn test_cache_config_partial_uses_defaults() {
        let toml_str = r#"
            [cache]
            enabled = true
        "#;
        let config: Config = toml::from_str(toml_str).expect("parse partial cache config");
        assert!(config.cache.enabled);
        assert_eq!(config.cache.max_size_mb, 512);
        assert_eq!(config.cache.ttl_seconds, 3600);
    }

    #[test]
    fn test_render_pool_config_round_trip() {
        let toml_str = r#"
            [render]
            pool_size = 8
            render_timeout_secs = 60
        "#;
        let config: Config = toml::from_str(toml_str).expect("parse render pool config");
        assert_eq!(config.render.pool_size, 8);
        assert_eq!(config.render.render_timeout_secs, 60);
    }

    #[test]
    fn test_render_pool_partial_uses_defaults() {
        let toml_str = r#"
            [render]
            pool_size = 2
        "#;
        let config: Config = toml::from_str(toml_str).expect("parse partial render config");
        assert_eq!(config.render.pool_size, 2);
        assert_eq!(config.render.render_timeout_secs, 30);
    }

    #[test]
    fn test_server_config_public_url_override() {
        let toml_str = r#"
            [server]
            public_url = "https://tiles.example.com"
        "#;
        let config: Config = toml::from_str(toml_str).expect("parse server public_url");
        assert_eq!(
            config.server.public_url.as_deref(),
            Some("https://tiles.example.com")
        );
    }

    #[test]
    fn test_server_config_cors_origins_round_trip() {
        let toml_str = r#"
            [server]
            cors_origins = ["https://a.com", "https://b.com"]
        "#;
        let config: Config = toml::from_str(toml_str).expect("parse cors_origins");
        assert_eq!(config.server.cors_origins.len(), 2);
        assert_eq!(config.server.cors_origins[0], "https://a.com");
    }

    #[test]
    fn test_server_config_upload_settings() {
        let toml_str = r#"
            [server]
            upload_max_size_mb = 100
            upload_dir = "/var/uploads"
        "#;
        let config: Config = toml::from_str(toml_str).expect("parse upload settings");
        assert_eq!(config.server.upload_max_size_mb, 100);
        assert_eq!(
            config
                .server
                .upload_dir
                .as_ref()
                .map(|p| p.to_str().unwrap()),
            Some("/var/uploads")
        );
    }

    #[test]
    fn test_config_fonts_and_files_paths() {
        let toml_str = r#"
            fonts = "/data/fonts"
            files = "/data/static"
        "#;
        let config: Config = toml::from_str(toml_str).expect("parse fonts/files paths");
        assert_eq!(
            config.fonts.as_ref().and_then(|p| p.to_str()),
            Some("/data/fonts")
        );
        assert_eq!(
            config.files.as_ref().and_then(|p| p.to_str()),
            Some("/data/static")
        );
    }

    #[test]
    fn test_config_content_hash_is_deterministic() {
        let content = "[server]\nport = 8080\n";
        let hash1 = Config::hash_content(content);
        let hash2 = Config::hash_content(content);
        assert_eq!(hash1, hash2);
        // SHA-256 produces 32 bytes = 64 hex characters
        assert_eq!(hash1.len(), 64);
    }

    #[test]
    fn test_config_content_hash_differs_for_different_content() {
        let hash1 = Config::hash_content("[server]\nport = 8080\n");
        let hash2 = Config::hash_content("[server]\nport = 9090\n");
        assert_ne!(hash1, hash2);
    }

    #[test]
    fn test_config_load_with_metadata_from_tempfile() {
        use std::io::Write;
        let mut tmp = tempfile::NamedTempFile::new().expect("create tempfile");
        write!(
            tmp,
            r#"
[server]
host = "127.0.0.1"
port = 8181

[[sources]]
id = "local"
type = "pmtiles"
path = "/tmp/test.pmtiles"
"#
        )
        .expect("write tempfile");
        tmp.flush().expect("flush tempfile");

        let loaded = Config::load_with_metadata(Some(tmp.path().to_path_buf()))
            .expect("load_with_metadata succeeds");
        assert_eq!(loaded.config.server.port, 8181);
        assert_eq!(loaded.config.server.host, "127.0.0.1");
        assert_eq!(loaded.config.sources.len(), 1);
        assert_eq!(loaded.config.sources[0].id, "local");
        assert_eq!(loaded.config.sources[0].source_type, SourceType::PMTiles);
        assert_eq!(loaded.content_hash.len(), 64);
    }

    #[test]
    fn test_config_load_with_metadata_missing_path_falls_back_to_default() {
        let nonexistent = PathBuf::from("/tmp/definitely-not-a-real-config-9999.toml");
        let result = Config::load_with_metadata(Some(nonexistent));
        assert!(result.is_ok());
        let loaded = result.expect("load returns ok");
        assert_eq!(loaded.content_hash.len(), 64);
    }

    #[test]
    fn test_config_load_with_metadata_invalid_toml_errors() {
        use std::io::Write;
        let mut tmp = tempfile::NamedTempFile::new().expect("create tempfile");
        write!(tmp, "this is = not = valid = toml\n[[[broken").expect("write invalid TOML");
        tmp.flush().expect("flush tempfile");

        let result = Config::load_with_metadata(Some(tmp.path().to_path_buf()));
        assert!(result.is_err(), "invalid TOML should error");
    }

    #[test]
    fn test_config_load_with_metadata_applies_env_substitution() {
        use std::io::Write;
        // SAFETY: test-only; no concurrent threads access env vars in this test
        unsafe { std::env::set_var("TEST_ENV_SUB_PORT", "7777") };
        let mut tmp = tempfile::NamedTempFile::new().expect("create tempfile");
        write!(
            tmp,
            r#"
[server]
port = ${{TEST_ENV_SUB_PORT}}
"#
        )
        .expect("write tempfile with env var");
        tmp.flush().expect("flush tempfile");

        let loaded = Config::load_with_metadata(Some(tmp.path().to_path_buf()))
            .expect("load_with_metadata succeeds");
        assert_eq!(loaded.config.server.port, 7777);

        // SAFETY: test-only; no concurrent threads access env vars in this test
        unsafe { std::env::remove_var("TEST_ENV_SUB_PORT") };
    }

    #[test]
    fn test_source_type_non_exhaustive_marker_does_not_break_serde() {
        let s = serde_json::to_string(&SourceType::PMTiles).expect("serialize");
        let back: SourceType = serde_json::from_str(&s).expect("deserialize");
        assert_eq!(back, SourceType::PMTiles);
    }

    #[cfg(feature = "postgres")]
    mod postgres_tests {
        use super::*;

        #[test]
        fn test_parse_postgres_config() {
            let toml = r#"
                [server]
                host = "127.0.0.1"
                port = 3000

                [postgres]
                connection_string = "postgresql://user:pass@localhost:5432/mydb"
                pool_size = 10

                [[postgres.functions]]
                id = "my_tiles"
                schema = "public"
                function = "tile_function"
                minzoom = 0
                maxzoom = 14
                bounds = [-180.0, -85.0, 180.0, 85.0]

                [[postgres.functions]]
                id = "other_tiles"
                function = "other_function"
                name = "Other Tiles"
                attribution = "© My Company"
            "#;

            let config: Config = toml::from_str(toml).unwrap();

            let pg = config.postgres.expect("postgres config should be present");
            assert_eq!(
                pg.connection_string,
                "postgresql://user:pass@localhost:5432/mydb"
            );
            assert_eq!(pg.pool_size, 10);
            assert_eq!(pg.functions.len(), 2);

            // First function
            let func1 = &pg.functions[0];
            assert_eq!(func1.id, "my_tiles");
            assert_eq!(func1.schema, "public");
            assert_eq!(func1.function, "tile_function");
            assert_eq!(func1.minzoom, 0);
            assert_eq!(func1.maxzoom, 14);
            assert!(func1.bounds.is_some());
            assert_eq!(func1.bounds.unwrap(), [-180.0, -85.0, 180.0, 85.0]);

            // Second function with defaults
            let func2 = &pg.functions[1];
            assert_eq!(func2.id, "other_tiles");
            assert_eq!(func2.schema, "public"); // default
            assert_eq!(func2.function, "other_function");
            assert_eq!(func2.name, Some("Other Tiles".to_string()));
            assert_eq!(func2.attribution, Some("© My Company".to_string()));
            assert_eq!(func2.minzoom, 0); // default
            assert_eq!(func2.maxzoom, 22); // default
            assert!(func2.bounds.is_none());
        }

        #[test]
        fn test_postgres_config_defaults() {
            let toml = r#"
                [postgres]
                connection_string = "postgresql://localhost/db"

                [[postgres.functions]]
                id = "tiles"
                function = "get_tiles"
            "#;

            let config: Config = toml::from_str(toml).unwrap();
            let pg = config.postgres.unwrap();

            assert_eq!(pg.pool_size, 20); // default
            assert!(pg.ssl_cert.is_none());
            assert!(pg.ssl_key.is_none());
            assert!(pg.ssl_root_cert.is_none());

            let func = &pg.functions[0];
            assert_eq!(func.schema, "public"); // default
            assert_eq!(func.minzoom, 0); // default
            assert_eq!(func.maxzoom, 22); // default
        }

        #[test]
        fn test_postgres_function_config_serialization() {
            let func = PostgresFunctionConfig {
                id: "test".to_string(),
                schema: "myschema".to_string(),
                function: "myfunc".to_string(),
                name: Some("Test Function".to_string()),
                attribution: None,
                description: Some("A test function".to_string()),
                minzoom: 0,
                maxzoom: 16,
                bounds: Some([-10.0, -10.0, 10.0, 10.0]),
                filter: None,
            };

            let json = serde_json::to_string(&func).unwrap();
            let parsed: PostgresFunctionConfig = serde_json::from_str(&json).unwrap();

            assert_eq!(parsed.id, "test");
            assert_eq!(parsed.schema, "myschema");
            assert_eq!(parsed.function, "myfunc");
            assert_eq!(parsed.name, Some("Test Function".to_string()));
            assert_eq!(parsed.maxzoom, 16);
        }

        #[test]
        fn test_source_type_postgres() {
            assert_eq!(
                serde_json::to_string(&SourceType::Postgres).unwrap(),
                "\"postgres\""
            );

            let parsed: SourceType = serde_json::from_str("\"postgres\"").unwrap();
            assert_eq!(parsed, SourceType::Postgres);
        }

        #[test]
        fn test_parse_postgres_table_config() {
            let toml = r#"
                [postgres]
                connection_string = "postgresql://user:pass@localhost:5432/mydb"

                [[postgres.tables]]
                id = "points"
                table = "my_points"
                geometry_column = "geom"
                id_column = "id"
                properties = ["name", "category"]
                minzoom = 0
                maxzoom = 14
                extent = 4096
                buffer = 64
                max_features = 10000

                [[postgres.tables]]
                id = "polygons"
                schema = "public"
                table = "my_polygons"
            "#;

            let config: Config = toml::from_str(toml).unwrap();
            let pg = config.postgres.expect("postgres config should be present");
            assert_eq!(pg.tables.len(), 2);

            let table1 = &pg.tables[0];
            assert_eq!(table1.id, "points");
            assert_eq!(table1.table, "my_points");
            assert_eq!(table1.geometry_column, Some("geom".to_string()));
            assert_eq!(table1.id_column, Some("id".to_string()));
            assert_eq!(
                table1.properties,
                Some(vec!["name".to_string(), "category".to_string()])
            );
            assert_eq!(table1.extent, 4096);
            assert_eq!(table1.buffer, 64);
            assert_eq!(table1.max_features, Some(10000));

            let table2 = &pg.tables[1];
            assert_eq!(table2.id, "polygons");
            assert_eq!(table2.schema, "public");
            assert_eq!(table2.table, "my_polygons");
            assert_eq!(table2.extent, 4096);
            assert_eq!(table2.buffer, 64);
            assert!(table2.geometry_column.is_none());
            assert!(table2.max_features.is_none());
        }

        #[cfg(feature = "raster")]
        #[test]
        fn test_parse_postgres_outdb_raster_config() {
            let toml = r#"
                [postgres]
                connection_string = "postgresql://user:pass@localhost:5432/gis"

                [[postgres.outdb_rasters]]
                id = "imagery"
                schema = "public"
                function = "get_raster_paths"
                name = "Satellite Imagery"
                minzoom = 0
                maxzoom = 18
                bounds = [-180.0, -85.0, 180.0, 85.0]

                [[postgres.outdb_rasters]]
                id = "dem"
                function = "get_dem_paths"
            "#;

            let config: Config = toml::from_str(toml).unwrap();
            let pg = config.postgres.expect("postgres config should be present");
            assert_eq!(pg.outdb_rasters.len(), 2);

            let outdb1 = &pg.outdb_rasters[0];
            assert_eq!(outdb1.id, "imagery");
            assert_eq!(outdb1.schema, "public");
            assert_eq!(outdb1.function, Some("get_raster_paths".to_string()));
            assert_eq!(outdb1.name, Some("Satellite Imagery".to_string()));
            assert_eq!(outdb1.minzoom, 0);
            assert_eq!(outdb1.maxzoom, 18);
            assert!(outdb1.bounds.is_some());
            assert_eq!(outdb1.bounds.unwrap(), [-180.0, -85.0, 180.0, 85.0]);

            let outdb2 = &pg.outdb_rasters[1];
            assert_eq!(outdb2.id, "dem");
            assert_eq!(outdb2.schema, "public");
            assert_eq!(outdb2.function, Some("get_dem_paths".to_string()));
            assert!(outdb2.name.is_none());
            assert_eq!(outdb2.minzoom, 0);
            assert_eq!(outdb2.maxzoom, 22);
        }

        #[cfg(feature = "raster")]
        #[test]
        fn test_outdb_raster_with_resampling() {
            let toml = r#"
                [postgres]
                connection_string = "postgresql://localhost/db"

                [[postgres.outdb_rasters]]
                id = "elevation"
                function = "get_dem_paths"
                resampling = "bilinear"
            "#;

            let config: Config = toml::from_str(toml).unwrap();
            let pg = config.postgres.unwrap();
            assert_eq!(pg.outdb_rasters.len(), 1);

            let outdb = &pg.outdb_rasters[0];
            assert_eq!(outdb.id, "elevation");
            assert_eq!(
                outdb.resampling,
                Some(crate::config::ResamplingMethod::Bilinear)
            );
        }

        #[cfg(feature = "raster")]
        #[test]
        fn test_outdb_raster_function_defaults_to_id() {
            let toml = r#"
                [postgres]
                connection_string = "postgresql://localhost/db"

                [[postgres.outdb_rasters]]
                id = "imagery"
            "#;

            let config: Config = toml::from_str(toml).unwrap();
            let pg = config.postgres.unwrap();
            let outdb = &pg.outdb_rasters[0];
            assert_eq!(outdb.id, "imagery");
            assert!(outdb.function.is_none());
            assert_eq!(outdb.function.as_ref().unwrap_or(&outdb.id), "imagery");
            assert_eq!(outdb.dataset_cache_size, 100);
            assert_eq!(outdb.dataset_cache_ttl_secs, 600);
        }

        #[cfg(feature = "raster")]
        #[test]
        fn test_outdb_raster_dataset_cache_settings() {
            let toml = r#"
                [postgres]
                connection_string = "postgresql://localhost/db"

                [[postgres.outdb_rasters]]
                id = "monthly"
                dataset_cache_size = 16
                dataset_cache_ttl_secs = 60
            "#;

            let config: Config = toml::from_str(toml).unwrap();
            let outdb = &config.postgres.unwrap().outdb_rasters[0];
            assert_eq!(outdb.dataset_cache_size, 16);
            assert_eq!(outdb.dataset_cache_ttl_secs, 60);
        }

        #[cfg(feature = "raster")]
        #[test]
        fn test_resampling_resolve() {
            let cmap = |map_type: ColorMapType| ColorMapConfig {
                map_type,
                rescale_mode: RescaleMode::None,
                entries: Vec::new(),
                nodata_color: None,
            };
            let discrete = cmap(ColorMapType::Discrete);
            let continuous = cmap(ColorMapType::Continuous);

            // An explicit setting always wins, also over a discrete colormap.
            assert_eq!(
                ResamplingMethod::resolve(Some(ResamplingMethod::Cubic), Some(&discrete)),
                ResamplingMethod::Cubic
            );
            // Unset + discrete colormap: never interpolate class values.
            assert_eq!(
                ResamplingMethod::resolve(None, Some(&discrete)),
                ResamplingMethod::Nearest
            );
            // Unset otherwise: the bilinear default.
            assert_eq!(
                ResamplingMethod::resolve(None, Some(&continuous)),
                ResamplingMethod::Bilinear
            );
            assert_eq!(
                ResamplingMethod::resolve(None, None),
                ResamplingMethod::Bilinear
            );
        }

        #[cfg(feature = "raster")]
        #[test]
        fn test_rescale_mode_none_parsing() {
            let toml = r##"
[postgres]
connection_string = "postgresql://localhost/db"

[[postgres.outdb_rasters]]
id = "landcover"
function = "get_landcover_paths"

[postgres.outdb_rasters.colormap]
map_type = "discrete"
rescale_mode = "none"
nodata_color = "#00000000"
entries = [
    { value = 0.0, color = "#00000000" },
    { value = 1.0, color = "#FD080C" },
    { value = 2.0, color = "#1D90FF" },
    { value = 3.0, color = "#22FDD5" },
]
"##;

            let config: Config = toml::from_str(toml).unwrap();
            let pg = config.postgres.unwrap();
            let outdb = &pg.outdb_rasters[0];
            let colormap = outdb.colormap.as_ref().unwrap();

            assert_eq!(colormap.rescale_mode, RescaleMode::None);
            assert_eq!(colormap.map_type, ColorMapType::Discrete);
            assert_eq!(colormap.entries.len(), 4);
        }

        #[cfg(feature = "raster")]
        #[test]
        fn test_rescale_mode_serialization() {
            assert_eq!(
                serde_json::to_string(&RescaleMode::Static).unwrap(),
                "\"static\""
            );
            assert_eq!(
                serde_json::to_string(&RescaleMode::Dynamic).unwrap(),
                "\"dynamic\""
            );
            assert_eq!(
                serde_json::to_string(&RescaleMode::None).unwrap(),
                "\"none\""
            );

            let parsed: RescaleMode = serde_json::from_str("\"none\"").unwrap();
            assert_eq!(parsed, RescaleMode::None);
        }

        #[cfg(feature = "raster")]
        #[test]
        fn test_discrete_colormap_with_raw_values() {
            let colormap = ColorMapConfig {
                map_type: ColorMapType::Discrete,
                rescale_mode: RescaleMode::None,
                entries: vec![
                    ColorMapEntry {
                        value: 0.0,
                        color: "#00000000".to_string(),
                    },
                    ColorMapEntry {
                        value: 1.0,
                        color: "#FF0000FF".to_string(),
                    },
                    ColorMapEntry {
                        value: 2.0,
                        color: "#00FF00FF".to_string(),
                    },
                    ColorMapEntry {
                        value: 3.0,
                        color: "#0000FFFF".to_string(),
                    },
                ],
                nodata_color: Some("#00000000".to_string()),
            };

            assert_eq!(colormap.get_color(1.0), [255, 0, 0, 255]);
            assert_eq!(colormap.get_color(2.0), [0, 255, 0, 255]);
            assert_eq!(colormap.get_color(3.0), [0, 0, 255, 255]);
            assert_eq!(colormap.get_color(0.0), [0, 0, 0, 0]);

            assert_eq!(colormap.get_color(1.2), [255, 0, 0, 255]);
            assert_eq!(colormap.get_color(0.8), [255, 0, 0, 255]);

            assert_eq!(colormap.get_color(99.0), [0, 0, 0, 0]);
        }

        #[cfg(feature = "raster")]
        #[test]
        fn test_rescale_mode_default_is_static() {
            let mode = RescaleMode::default();
            assert_eq!(mode, RescaleMode::Static);
        }

        #[test]
        fn test_resampling_method_display_round_trip() {
            for method in [
                ResamplingMethod::Nearest,
                ResamplingMethod::Bilinear,
                ResamplingMethod::Cubic,
                ResamplingMethod::CubicSpline,
                ResamplingMethod::Lanczos,
                ResamplingMethod::Average,
                ResamplingMethod::Mode,
            ] {
                let s = method.to_string();
                let parsed: ResamplingMethod = s.parse().unwrap();
                assert_eq!(parsed, method);
            }
        }

        #[test]
        fn test_resampling_method_from_str_case_insensitive() {
            assert_eq!(
                "NEAREST".parse::<ResamplingMethod>().unwrap(),
                ResamplingMethod::Nearest
            );
            assert_eq!(
                "Bilinear".parse::<ResamplingMethod>().unwrap(),
                ResamplingMethod::Bilinear
            );
            assert_eq!(
                "CUBICSPLINE".parse::<ResamplingMethod>().unwrap(),
                ResamplingMethod::CubicSpline
            );
        }

        #[test]
        fn test_resampling_method_from_str_unknown_errors() {
            let err = "garbage".parse::<ResamplingMethod>().unwrap_err();
            assert!(err.contains("unknown"));
            assert!(err.contains("garbage"));
        }

        #[test]
        fn test_resampling_method_default_is_bilinear() {
            assert_eq!(ResamplingMethod::default(), ResamplingMethod::Bilinear);
        }

        #[test]
        fn test_pixel_selection_method_short_circuit_truth_table() {
            assert!(PixelSelectionMethod::First.can_short_circuit());
            assert!(PixelSelectionMethod::LowestCloudCover.can_short_circuit());

            assert!(!PixelSelectionMethod::Highest.can_short_circuit());
            assert!(!PixelSelectionMethod::Lowest.can_short_circuit());
            assert!(!PixelSelectionMethod::Mean.can_short_circuit());
            assert!(!PixelSelectionMethod::Median.can_short_circuit());
            assert!(!PixelSelectionMethod::Stdev.can_short_circuit());
            assert!(!PixelSelectionMethod::Count.can_short_circuit());
        }

        #[test]
        fn test_pixel_selection_method_default_is_first() {
            assert_eq!(PixelSelectionMethod::default(), PixelSelectionMethod::First);
        }

        #[test]
        fn test_pixel_selection_method_serde_round_trip_all_variants() {
            for method in [
                PixelSelectionMethod::First,
                PixelSelectionMethod::Highest,
                PixelSelectionMethod::Lowest,
                PixelSelectionMethod::Mean,
                PixelSelectionMethod::Median,
                PixelSelectionMethod::Stdev,
                PixelSelectionMethod::Count,
                PixelSelectionMethod::LowestCloudCover,
            ] {
                let json = serde_json::to_string(&method).unwrap();
                let parsed: PixelSelectionMethod = serde_json::from_str(&json).unwrap();
                assert_eq!(parsed, method);
            }
        }

        #[test]
        fn test_source_type_pmtiles_mbtiles_serde() {
            assert_eq!(
                serde_json::to_string(&SourceType::PMTiles).unwrap(),
                "\"pmtiles\""
            );
            assert_eq!(
                serde_json::to_string(&SourceType::MBTiles).unwrap(),
                "\"mbtiles\""
            );

            let pmt: SourceType = serde_json::from_str("\"pmtiles\"").unwrap();
            assert_eq!(pmt, SourceType::PMTiles);
            let mbt: SourceType = serde_json::from_str("\"mbtiles\"").unwrap();
            assert_eq!(mbt, SourceType::MBTiles);
        }

        #[cfg(feature = "raster")]
        #[test]
        fn test_source_type_cog_vrt_serde() {
            assert_eq!(serde_json::to_string(&SourceType::Cog).unwrap(), "\"cog\"");
            assert_eq!(serde_json::to_string(&SourceType::Vrt).unwrap(), "\"vrt\"");
        }

        #[cfg(feature = "geoparquet")]
        #[test]
        fn test_source_type_geoparquet_serde() {
            assert_eq!(
                serde_json::to_string(&SourceType::GeoParquet).unwrap(),
                "\"geoparquet\""
            );
            let parsed: SourceType = serde_json::from_str("\"geoparquet\"").unwrap();
            assert_eq!(parsed, SourceType::GeoParquet);
        }

        #[cfg(feature = "duckdb")]
        #[test]
        fn test_source_type_duckdb_serde() {
            assert_eq!(
                serde_json::to_string(&SourceType::DuckDB).unwrap(),
                "\"duckdb\""
            );
            let parsed: SourceType = serde_json::from_str("\"duckdb\"").unwrap();
            assert_eq!(parsed, SourceType::DuckDB);
        }

        #[cfg(feature = "stac")]
        #[test]
        fn test_source_type_stac_serde() {
            assert_eq!(
                serde_json::to_string(&SourceType::Stac).unwrap(),
                "\"stac\""
            );
            let parsed: SourceType = serde_json::from_str("\"stac\"").unwrap();
            assert_eq!(parsed, SourceType::Stac);
        }

        #[test]
        fn test_source_type_unknown_string_errors() {
            let result: Result<SourceType, _> = serde_json::from_str("\"banana\"");
            assert!(result.is_err());
        }
    }

    mod composite_tests {
        use crate::config::Config;

        #[test]
        fn composite_config_roundtrip_with_minimum_fields() {
            let toml = r#"
                [[composites]]
                id = "world"
                sources = ["a", "b"]
            "#;
            let cfg: Config = toml::from_str(toml).expect("parse composites");
            assert_eq!(cfg.composites.len(), 1);
            assert_eq!(cfg.composites[0].id, "world");
            assert_eq!(cfg.composites[0].sources, vec!["a", "b"]);
        }

        #[test]
        fn composite_config_defaults_when_missing() {
            let cfg: Config = toml::from_str("").expect("parse empty");
            assert!(cfg.composites.is_empty());
        }

        #[test]
        fn composite_config_requires_id() {
            let toml = r#"
                [[composites]]
                sources = ["a"]
            "#;
            assert!(toml::from_str::<Config>(toml).is_err());
        }

        #[test]
        fn composite_config_requires_sources() {
            let toml = r#"
                [[composites]]
                id = "x"
            "#;
            assert!(toml::from_str::<Config>(toml).is_err());
        }
    }

    mod subfolder {
        use super::*;

        // ---- derive_base_path ----------------------------------------

        #[test]
        fn derive_base_path_none_is_root() {
            assert_eq!(derive_base_path(None), "");
        }

        #[test]
        fn derive_base_path_no_path_component_is_root() {
            assert_eq!(derive_base_path(Some("https://example.com")), "");
        }

        #[test]
        fn derive_base_path_bare_slash_is_root() {
            assert_eq!(derive_base_path(Some("https://example.com/")), "");
        }

        #[test]
        fn derive_base_path_strips_trailing_slash() {
            assert_eq!(derive_base_path(Some("https://example.com/maps/")), "/maps");
        }

        #[test]
        fn derive_base_path_without_scheme_treats_first_slash_as_path() {
            // No `://` — the authority-vs-path split falls back to the first
            // slash, so `example.com/maps` still yields `/maps`.
            assert_eq!(derive_base_path(Some("example.com/maps")), "/maps");
        }

        // ---- SubfolderMode -------------------------------------------

        #[test]
        fn subfolder_mode_default_is_proxy_strip() {
            assert_eq!(SubfolderMode::default(), SubfolderMode::ProxyStrip);
        }

        #[test]
        fn subfolder_mode_deserializes_kebab_case() {
            #[derive(Deserialize)]
            struct Wrap {
                mode: SubfolderMode,
            }
            let proxy: Wrap = toml::from_str(r#"mode = "proxy-strip""#).expect("parse");
            assert_eq!(proxy.mode, SubfolderMode::ProxyStrip);
            let nested: Wrap = toml::from_str(r#"mode = "nested""#).expect("parse");
            assert_eq!(nested.mode, SubfolderMode::Nested);
        }

        #[test]
        fn subfolder_mode_rejects_unknown_variant() {
            let parsed: Result<std::collections::HashMap<String, SubfolderMode>, _> =
                toml::from_str(r#"mode = "bogus""#);
            assert!(parsed.is_err());
        }

        #[test]
        fn server_config_default_subfolder_mode_is_proxy_strip() {
            assert_eq!(
                ServerConfig::default().subfolder_mode,
                SubfolderMode::ProxyStrip
            );
        }

        // ---- SubfolderMode::strip_base -------------------------------

        #[test]
        fn strip_base_nested_returns_base_path() {
            assert_eq!(SubfolderMode::Nested.strip_base("/maps"), "/maps");
        }

        #[test]
        fn strip_base_proxy_strip_returns_empty() {
            // The reverse proxy strips the prefix, so the in-server layer is a
            // no-op regardless of the derived base path.
            assert_eq!(SubfolderMode::ProxyStrip.strip_base("/maps"), "");
        }
    }
}

#[cfg(test)]
mod llm_config_tests {
    use super::{Config, LlmConfig, LlmProviderKind, is_allowed_llm_base_url};

    #[test]
    fn llm_defaults_are_disabled_and_valid() {
        let llm = LlmConfig::default();
        assert!(!llm.enabled);
        assert_eq!(llm.provider, LlmProviderKind::OpenaiCompatible);
        assert!(llm.allow_user_keys);
        assert_eq!(llm.timeout_secs, 120);
        assert_eq!(llm.max_body_bytes, 1_048_576);
        assert_eq!(llm.rate_limit_per_minute, 30);
        assert!(llm.validate().is_ok());
    }

    #[test]
    fn llm_section_parses_from_toml() {
        let config: Config = toml::from_str(
            r#"
            [llm]
            enabled = true
            provider = "anthropic"
            base_url = "https://api.anthropic.com"
            model = "claude-sonnet-4-5"
            allow_user_keys = false
            rate_limit_per_minute = 5
            "#,
        )
        .expect("parse [llm]");
        assert!(config.llm.enabled);
        assert_eq!(config.llm.provider, LlmProviderKind::Anthropic);
        assert_eq!(config.llm.model.as_deref(), Some("claude-sonnet-4-5"));
        assert!(!config.llm.allow_user_keys);
        assert_eq!(config.llm.rate_limit_per_minute, 5);
        assert!(config.llm.validate().is_ok());
    }

    #[test]
    fn llm_unknown_provider_is_rejected() {
        let parsed: Result<Config, _> = toml::from_str("[llm]\nprovider = \"gemini\"\n");
        assert!(parsed.is_err());
    }

    fn enabled(base_url: &str) -> LlmConfig {
        LlmConfig {
            enabled: true,
            base_url: Some(base_url.to_string()),
            model: Some("m".to_string()),
            ..LlmConfig::default()
        }
    }

    #[test]
    fn llm_validate_requires_safe_base_url_and_model() {
        assert!(enabled("https://openrouter.ai/api/v1").validate().is_ok());
        assert!(enabled("http://localhost:11434/v1").validate().is_ok());
        assert!(enabled("http://example.com/v1").validate().is_err());
        assert!(enabled("").validate().is_err());
        let no_model = LlmConfig {
            model: None,
            ..enabled("https://api.openai.com/v1")
        };
        assert!(no_model.validate().is_err());
        let zero_timeout = LlmConfig {
            timeout_secs: 0,
            ..enabled("https://api.openai.com/v1")
        };
        assert!(zero_timeout.validate().is_err());
    }

    #[test]
    fn llm_validate_rejects_unset_key_env() {
        let llm = LlmConfig {
            api_key_env: Some("TILESERVER_TEST_LLM_KEY_THAT_IS_NEVER_SET".to_string()),
            ..enabled("https://api.openai.com/v1")
        };
        let err = llm.validate().expect_err("unset env var must fail");
        assert!(
            err.to_string()
                .contains("TILESERVER_TEST_LLM_KEY_THAT_IS_NEVER_SET")
        );
    }

    #[test]
    fn llm_base_url_allow_list() {
        for ok in [
            "https://api.anthropic.com",
            "https://openrouter.ai/api/v1",
            "HTTPS://API.OPENAI.COM/v1",
            "http://localhost",
            "http://localhost:1234/v1",
            "http://127.0.0.1:11434/v1",
            "http://[::1]:8080",
        ] {
            assert!(is_allowed_llm_base_url(ok), "{ok} should be allowed");
        }
        for bad in [
            "http://example.com",
            "http://localhost.evil.com",
            "http://127.0.0.1.nip.io",
            "javascript:alert(1)",
            "ftp://localhost",
            "https://",
            "https:///path",
            "",
        ] {
            assert!(!is_allowed_llm_base_url(bad), "{bad} should be rejected");
        }
    }
}

#[cfg(all(test, feature = "mcp"))]
mod mcp_auth_token_tests {
    use super::Config;

    fn with_token(token: &str) -> anyhow::Result<()> {
        let mut config = Config::default();
        config.mcp.auth_token = Some(token.to_string());
        config.validate()
    }

    #[test]
    fn unset_env_reference_is_rejected() {
        let toml = "[mcp]\nauth_token = \"${TILESERVER_TEST_SURELY_UNSET_VAR}\"\n";
        let expanded = Config::substitute_env_vars(toml);
        let config: Config = toml::from_str(&expanded).unwrap();
        let err = config.validate().unwrap_err().to_string();
        assert!(err.contains("unexpanded environment variable"), "{err}");
        assert!(with_token("$MCP_TOKEN").is_err());
    }

    #[test]
    fn empty_token_is_rejected() {
        assert!(with_token("   ").unwrap_err().to_string().contains("empty"));
    }

    #[test]
    fn oauth_requires_a_usable_approval_secret() {
        let mut config = Config::default();
        config.mcp.oauth.enabled = true;
        config.mcp.oauth.issuer_url = Some("https://tiles.example".to_string());
        config.mcp.oauth.signing_key_path = Some("/tmp/key.pem".into());
        let err = config.validate().unwrap_err().to_string();
        assert!(err.contains("approval_secret"), "{err}");
        config.mcp.oauth.approval_secret = Some("${UNSET_APPROVAL}".to_string());
        assert!(config.validate().is_err());
        config.mcp.oauth.approval_secret = Some("a-long-operator-approval-code".to_string());
        config.validate().unwrap();
    }

    #[test]
    fn real_tokens_are_accepted() {
        assert!(with_token("short").is_ok(), "short tokens only warn");
        assert!(with_token("c0ffee-$-not-a-var-0123456789").is_ok());
        assert!(with_token("a3f1c9e8b7d6a5f4e3d2c1b0a9f8e7d6").is_ok());
    }
}

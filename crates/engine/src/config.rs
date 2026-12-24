use std::path::PathBuf;

/// CEF window/view runtime style selection for Phase 0 extension/UI spikes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RuntimeStyleMode {
    #[default]
    Default,
    Alloy,
    Chrome,
}

/// Configuration passed when initializing a browser engine.
#[derive(Debug, Clone)]
pub struct EngineConfig {
    /// Whether this session is ephemeral (Private Mode) with no disk persistence.
    pub private_mode: bool,
    /// Optional profile cache directory for persistent per-profile cookie/storage isolation.
    pub profile_dir: Option<PathBuf>,
    /// Optional initial URL to load on startup.
    pub initial_url: Option<String>,
    /// URL substring patterns to block in `on_before_resource_load` (Spike 2).
    pub block_patterns: Vec<String>,
    /// Optional DNS-over-HTTPS template URL (Spike 4, e.g. `https://cloudflare-dns.com/dns-query`).
    pub dns_over_https_templates: Option<String>,
    /// Optional unpacked extension directory to load (Spike 1).
    pub extension_dir: Option<PathBuf>,
    /// Optional Chrome DevTools Protocol remote debugging port.
    pub remote_debugging_port: Option<u16>,
    /// CEF runtime style mode (Default, Alloy, Chrome).
    pub runtime_style: RuntimeStyleMode,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            private_mode: false,
            profile_dir: None,
            initial_url: Some("about:blank".to_owned()),
            block_patterns: Vec::new(),
            dns_over_https_templates: None,
            extension_dir: None,
            remote_debugging_port: None,
            runtime_style: RuntimeStyleMode::Default,
        }
    }
}

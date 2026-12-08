//! Engine abstraction layer for Sylphid Browser.
//!
//! Keeps CEF (and any future engine backend) behind a clean boundary.

use std::fmt;

/// Unique identifier for a browser tab/view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TabId(pub u64);

/// Configuration passed when initializing a browser engine.
#[derive(Debug, Clone)]
pub struct EngineConfig {
    /// Whether this session is ephemeral (Private Mode) with no disk persistence.
    pub private_mode: bool,
    /// Optional initial URL to load on startup.
    pub initial_url: Option<String>,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            private_mode: false,
            initial_url: Some("about:blank".to_owned()),
        }
    }
}

/// Errors returned by an [`Engine`] implementation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    /// Engine failed to initialize.
    InitFailed(String),
    /// Requested tab was not found.
    TabNotFound(TabId),
    /// Navigation failed.
    NavigationFailed(String),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InitFailed(msg) => write!(f, "engine init failed: {msg}"),
            Self::TabNotFound(id) => write!(f, "tab not found: {}", id.0),
            Self::NavigationFailed(msg) => write!(f, "navigation failed: {msg}"),
        }
    }
}

impl std::error::Error for EngineError {}

/// Abstraction over the underlying web rendering engine (e.g. Chromium via CEF).
pub trait Engine {
    /// Returns the engine backend name (e.g. `"cef"`).
    fn name(&self) -> &'static str;

    /// Opens a new tab and optionally navigates to `url`.
    fn open_tab(&mut self, url: &str) -> Result<TabId, EngineError>;

    /// Navigates an existing tab to `url`.
    fn navigate(&mut self, tab: TabId, url: &str) -> Result<(), EngineError>;

    /// Closes an existing tab.
    fn close_tab(&mut self, tab: TabId) -> Result<(), EngineError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_non_private() {
        let cfg = EngineConfig::default();
        assert!(!cfg.private_mode);
        assert_eq!(cfg.initial_url.as_deref(), Some("about:blank"));
    }
}

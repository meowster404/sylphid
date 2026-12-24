use std::fmt;

use crate::TabId;

/// Errors returned by an [`crate::Engine`] implementation.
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

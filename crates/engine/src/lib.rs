//! Engine abstraction layer for Sylphid Browser.
//!
//! Keeps CEF (and any future engine backend) behind a clean boundary.

pub mod cef;
pub mod config;
pub mod error;

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

pub use config::{EngineConfig, RuntimeStyleMode};
pub use error::EngineError;

/// Unique identifier for a browser tab/view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TabId(pub u64);

/// Commands sent from the browser shell / UI server to the CEF UI thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineCommand {
    OpenTab { tab_id: String, url: String },
    Navigate { tab_id: String, url: String },
    SwitchTab { tab_id: String },
    CloseTab { tab_id: String },
    GoBack { tab_id: String },
    GoForward { tab_id: String },
    Reload { tab_id: String },
    StopLoading { tab_id: String },
    SetMuted { tab_id: String, muted: bool },
    SetChromeFullScreen { full: bool },
    SetChromeHeight { height: i32 },
    ShowAppMenu { x: i32, y: i32 },
    OpenPanel { panel: String },
    MinimizeWindow,
    MaximizeOrRestoreWindow,
    CloseWindow,
}

/// Events emitted from CEF web views back to the UI shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineEvent {
    AddressChanged {
        tab_id: String,
        url: String,
    },
    TitleChanged {
        tab_id: String,
        title: String,
    },
    LoadingStateChanged {
        tab_id: String,
        loading: bool,
        can_go_back: bool,
        can_go_forward: bool,
    },
    OpenPanel {
        panel: String,
    },
}

/// Thread-safe bridge handle shared between the UI HTTP server and CEF.
#[derive(Debug, Clone, Default)]
pub struct EngineBridgeHandle {
    commands: Arc<Mutex<VecDeque<EngineCommand>>>,
    events: Arc<Mutex<Vec<EngineEvent>>>,
}

impl EngineBridgeHandle {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push_command(&self, cmd: EngineCommand) {
        if let Ok(mut q) = self.commands.lock() {
            q.push_back(cmd);
        }
    }

    pub fn drain_commands(&self) -> Vec<EngineCommand> {
        let Ok(mut q) = self.commands.lock() else {
            return Vec::new();
        };
        q.drain(..).collect()
    }

    pub fn push_event(&self, event: EngineEvent) {
        if let Ok(mut evs) = self.events.lock() {
            evs.push(event);
        }
    }

    pub fn drain_events(&self) -> Vec<EngineEvent> {
        let Ok(mut evs) = self.events.lock() else {
            return Vec::new();
        };
        std::mem::take(&mut *evs)
    }
}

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
        assert!(cfg.block_patterns.is_empty());
        assert!(cfg.profile_dir.is_none());
    }

    #[test]
    fn bridge_handle_queues_and_drains_commands_and_events() {
        let bridge = EngineBridgeHandle::new();
        bridge.push_command(EngineCommand::OpenTab {
            tab_id: "tab-1".to_owned(),
            url: "https://example.com".to_owned(),
        });
        bridge.push_event(EngineEvent::TitleChanged {
            tab_id: "tab-1".to_owned(),
            title: "Example".to_owned(),
        });
        assert_eq!(bridge.drain_commands().len(), 1);
        assert!(bridge.drain_commands().is_empty());
        assert_eq!(bridge.drain_events().len(), 1);
        assert!(bridge.drain_events().is_empty());
    }
}

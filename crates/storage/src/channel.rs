use std::path::{Path, PathBuf};

/// Release channel for Sylphid, controlling install and profile isolation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseChannel {
    Stable,
    Beta,
    Nightly,
}

impl ReleaseChannel {
    /// Parses a channel name (`stable`, `beta`, `nightly`). Defaults to `Stable` if unrecognized.
    pub fn from_str_lossy(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "nightly" => Self::Nightly,
            "beta" => Self::Beta,
            _ => Self::Stable,
        }
    }

    /// Returns the human-readable application folder name for this channel.
    /// Nightly and Beta use separate install and profile folders from Stable.
    pub fn app_dir_name(self) -> &'static str {
        match self {
            Self::Stable => "Sylphid",
            Self::Beta => "Sylphid Beta",
            Self::Nightly => "Sylphid Nightly",
        }
    }

    /// Returns the channel slug (`stable`, `beta`, `nightly`).
    pub fn slug(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Beta => "beta",
            Self::Nightly => "nightly",
        }
    }
}

/// Resolves the platform-appropriate base data directory for a given channel.
pub fn default_data_dir(channel: ReleaseChannel) -> PathBuf {
    let base = if cfg!(target_os = "windows") {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME")
            .map(|h| PathBuf::from(h).join("Library/Application Support"))
            .unwrap_or_else(|| PathBuf::from("."))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(|| PathBuf::from("."))
    };

    base.join(channel.app_dir_name())
}

/// Resolves the profile directory (`<data_dir>/profiles/<profile_name>`).
pub fn profile_dir(data_dir: &Path, profile_name: &str) -> PathBuf {
    data_dir.join("profiles").join(profile_name)
}

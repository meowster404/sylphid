use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use storage::ReleaseChannel;

/// Errors returned during update manifest validation or update checks.
#[derive(Debug, PartialEq, Eq)]
pub enum UpdaterError {
    InvalidManifest(String),
    DowngradeRejected { current: String, offered: String },
    ChannelMismatch { expected: String, found: String },
    MissingPlatformAsset(String),
    InvalidSignature(String),
}

impl fmt::Display for UpdaterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidManifest(msg) => write!(f, "invalid update manifest: {msg}"),
            Self::DowngradeRejected { current, offered } => {
                write!(
                    f,
                    "downgrade rejected: current {current} >= offered {offered}"
                )
            }
            Self::ChannelMismatch { expected, found } => {
                write!(f, "channel mismatch: expected {expected}, found {found}")
            }
            Self::MissingPlatformAsset(target) => {
                write!(f, "no update asset for platform {target}")
            }
            Self::InvalidSignature(msg) => write!(f, "invalid update signature: {msg}"),
        }
    }
}

impl std::error::Error for UpdaterError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformAsset {
    pub url: String,
    pub sha256: String,
    pub size_bytes: u64,
    pub signature: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateManifest {
    pub schema_version: u32,
    pub channel: String,
    pub version: String,
    pub published_at: String,
    pub cef_version: String,
    pub assets: BTreeMap<String, PlatformAsset>,
}

/// Returns the canonical platform target key used in update manifests.
pub fn current_platform_key() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows-x86_64"
    } else if cfg!(target_os = "macos") {
        if cfg!(target_arch = "aarch64") {
            "macos-aarch64"
        } else {
            "macos-x86_64"
        }
    } else {
        "linux-x86_64"
    }
}

/// Returns the separate install directory name for a channel so Nightly, Beta, and Stable
/// never overwrite each other's binaries or profile data.
pub fn channel_install_dir_name(channel: ReleaseChannel) -> &'static str {
    channel.app_dir_name()
}

/// Compares numeric `major.minor.patch` version prefixes (ignoring `-beta.N` / `+cef.N` suffixes
/// for coarse ordering, with prerelease < release when core tuple matches).
pub fn is_newer_version(current: &str, offered: &str) -> bool {
    fn parse(v: &str) -> ((u64, u64, u64), bool) {
        let core = v.split(['-', '+']).next().unwrap_or("0.0.0");
        let mut parts = core.split('.').map(|p| p.parse::<u64>().unwrap_or(0));
        let major = parts.next().unwrap_or(0);
        let minor = parts.next().unwrap_or(0);
        let patch = parts.next().unwrap_or(0);
        let is_prerelease = v.contains('-');
        ((major, minor, patch), !is_prerelease)
    }

    parse(offered) > parse(current)
}

/// Validates a parsed `UpdateManifest` for `expected_channel`, `current_version`, and `platform_key`.
pub fn validate_manifest<'a>(
    manifest: &'a UpdateManifest,
    expected_channel: ReleaseChannel,
    current_version: &str,
    platform_key: &str,
) -> Result<&'a PlatformAsset, UpdaterError> {
    if manifest.schema_version != 1 {
        return Err(UpdaterError::InvalidManifest(format!(
            "unsupported schema_version {}",
            manifest.schema_version
        )));
    }
    if manifest.channel != expected_channel.slug() {
        return Err(UpdaterError::ChannelMismatch {
            expected: expected_channel.slug().to_owned(),
            found: manifest.channel.clone(),
        });
    }
    if !is_newer_version(current_version, &manifest.version) {
        return Err(UpdaterError::DowngradeRejected {
            current: current_version.to_owned(),
            offered: manifest.version.clone(),
        });
    }
    let asset = manifest
        .assets
        .get(platform_key)
        .ok_or_else(|| UpdaterError::MissingPlatformAsset(platform_key.to_owned()))?;

    if asset.sha256.len() != 64 || !asset.sha256.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(UpdaterError::InvalidManifest(
            "asset sha256 must be 64 hex characters".to_owned(),
        ));
    }
    if asset.signature.trim().is_empty() {
        return Err(UpdaterError::InvalidSignature(
            "missing detached signature".to_owned(),
        ));
    }

    Ok(asset)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_manifest() -> UpdateManifest {
        let mut assets = BTreeMap::new();
        assets.insert(
            "windows-x86_64".to_owned(),
            PlatformAsset {
                url: "https://updates.sylphid.dev/nightly/sylphid-windows-x86_64.zip".to_owned(),
                sha256: "a".repeat(64),
                size_bytes: 1024,
                signature: "sig-placeholder".to_owned(),
            },
        );
        UpdateManifest {
            schema_version: 1,
            channel: "nightly".to_owned(),
            version: "0.2.0-nightly.1".to_owned(),
            published_at: "2026-12-24T00:00:00Z".to_owned(),
            cef_version: "158.1.0".to_owned(),
            assets,
        }
    }

    #[test]
    fn accepts_valid_newer_nightly_manifest() {
        let manifest = sample_manifest();
        let asset = validate_manifest(
            &manifest,
            ReleaseChannel::Nightly,
            "0.1.0",
            "windows-x86_64",
        )
        .expect("valid manifest");
        assert_eq!(asset.size_bytes, 1024);
    }

    #[test]
    fn rejects_downgrade_or_same_version() {
        let manifest = sample_manifest();
        let err = validate_manifest(
            &manifest,
            ReleaseChannel::Nightly,
            "0.2.0",
            "windows-x86_64",
        )
        .unwrap_err();
        assert!(matches!(err, UpdaterError::DowngradeRejected { .. }));
    }

    #[test]
    fn rejects_channel_mismatch() {
        let manifest = sample_manifest();
        let err = validate_manifest(&manifest, ReleaseChannel::Stable, "0.1.0", "windows-x86_64")
            .unwrap_err();
        assert!(matches!(err, UpdaterError::ChannelMismatch { .. }));
    }

    #[test]
    fn rejects_missing_signature() {
        let mut manifest = sample_manifest();
        manifest
            .assets
            .get_mut("windows-x86_64")
            .unwrap()
            .signature
            .clear();
        let err = validate_manifest(
            &manifest,
            ReleaseChannel::Nightly,
            "0.1.0",
            "windows-x86_64",
        )
        .unwrap_err();
        assert!(matches!(err, UpdaterError::InvalidSignature(_)));
    }
}

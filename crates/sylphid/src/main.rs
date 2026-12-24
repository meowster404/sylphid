mod ui_server;

use std::path::PathBuf;

use engine::{EngineBridgeHandle, EngineConfig, RuntimeStyleMode, cef::CefEngine};
use storage::{ReleaseChannel, default_data_dir, profile_dir as resolve_profile_dir};

fn main() {
    let mut url: Option<String> = None;
    let mut private_mode = false;
    let mut profile_dir: Option<PathBuf> = None;
    let mut block_patterns: Vec<String> = Vec::new();
    let mut dns_over_https_templates: Option<String> = None;
    let mut extension_dir: Option<PathBuf> = None;
    let mut remote_debugging_port: Option<u16> = None;
    let mut runtime_style = RuntimeStyleMode::Default;
    let mut channel = std::env::var("SYLPHID_CHANNEL")
        .map(|v| ReleaseChannel::from_str_lossy(&v))
        .unwrap_or(ReleaseChannel::Nightly);

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--private" => private_mode = true,
            "--profile" => {
                if let Some(val) = args.next() {
                    profile_dir = Some(PathBuf::from(val));
                }
            }
            "--channel" => {
                if let Some(val) = args.next() {
                    channel = ReleaseChannel::from_str_lossy(&val);
                }
            }
            "--block" => {
                if let Some(val) = args.next() {
                    block_patterns.push(val);
                }
            }
            "--doh" => {
                if let Some(val) = args.next() {
                    dns_over_https_templates = Some(val);
                }
            }
            "--ext" => {
                if let Some(val) = args.next() {
                    extension_dir = Some(PathBuf::from(val));
                }
            }
            "--debug-port" => {
                if let Some(val) = args.next() {
                    remote_debugging_port = val.parse().ok();
                }
            }
            "--runtime" => {
                if let Some(val) = args.next() {
                    runtime_style = match val.as_str() {
                        "alloy" => RuntimeStyleMode::Alloy,
                        "chrome" => RuntimeStyleMode::Chrome,
                        _ => RuntimeStyleMode::Default,
                    };
                }
            }
            other if !other.starts_with('-') => {
                url = Some(other.to_owned());
            }
            _ => {}
        }
    }

    let resolved_profile = if private_mode {
        None
    } else {
        Some(
            profile_dir
                .unwrap_or_else(|| resolve_profile_dir(&default_data_dir(channel), "default")),
        )
    };

    let bridge = EngineBridgeHandle::new();
    let initial_url = url
        .or_else(|| {
            ui_server::start_ui_server(
                bridge.clone(),
                resolved_profile.as_deref(),
                private_mode,
                channel.slug(),
            )
        })
        .unwrap_or_else(|| "https://example.com".to_owned());

    let config = EngineConfig {
        private_mode,
        profile_dir: resolved_profile,
        initial_url: Some(initial_url),
        block_patterns,
        dns_over_https_templates,
        extension_dir,
        remote_debugging_port,
        runtime_style,
    };

    if let Err(err) = CefEngine::run_window_with_bridge(&config, bridge) {
        eprintln!("Sylphid failed to start: {err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_initializes() {
        let config = EngineConfig::default();
        assert!(!config.private_mode);
    }
}

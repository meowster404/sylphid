use std::{path::Path, time::Instant};

use cef::{
    App, BrowserProcessHandler, BrowserSettings, CefString, CommandLine, ImplApp,
    ImplBrowserProcessHandler, ImplCommandLine, RequestContext, RequestContextSettings, WrapApp,
    WrapBrowserProcessHandler, browser_view_create, rc::Rc as _, request_context_create_context,
    window_create_top_level, wrap_app, wrap_browser_process_handler,
};

use crate::{EngineBridgeHandle, EngineConfig};

use super::browser::{SylphidBrowserViewDelegate, SylphidClient, SylphidWindowDelegate};

fn clean_path_str(path: &Path) -> String {
    let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let s = canonical.to_string_lossy();
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_owned()
}

fn build_request_context(private_mode: bool, profile_dir: Option<&Path>) -> Option<RequestContext> {
    if !private_mode && profile_dir.is_none() {
        return None;
    }

    let cache_path = if private_mode {
        CefString::default()
    } else if let Some(dir) = profile_dir {
        let _ = std::fs::create_dir_all(dir);
        CefString::from(clean_path_str(dir).as_str())
    } else {
        CefString::default()
    };

    let settings = RequestContextSettings {
        size: std::mem::size_of::<cef::sys::_cef_request_context_settings_t>(),
        cache_path,
        persist_session_cookies: i32::from(!private_mode),
        accept_language_list: CefString::default(),
        cookieable_schemes_list: CefString::default(),
        cookieable_schemes_exclude_defaults: 0,
    };

    request_context_create_context(Some(&settings), None)
}

wrap_browser_process_handler! {
    pub struct SylphidBrowserProcessHandler {
        config: EngineConfig,
        started_at: Instant,
        bridge: EngineBridgeHandle,
    }

    impl BrowserProcessHandler {
        fn on_context_initialized(&self) {
            eprintln!(
                "[sylphid-metric] context_initialized_ms={}",
                self.started_at.elapsed().as_millis()
            );

            let initial_url = self
                .config
                .initial_url
                .as_deref()
                .unwrap_or("https://example.com");
            let mut client = SylphidClient::new(
                None,
                self.config.block_patterns.clone(),
                self.bridge.clone(),
            );
            let url = CefString::from(initial_url);
            let browser_settings = BrowserSettings::default();
            let mut view_delegate = SylphidBrowserViewDelegate::new(self.config.runtime_style, true);
            let mut request_context = build_request_context(
                self.config.private_mode,
                self.config.profile_dir.as_deref(),
            );

            if let Some(browser_view) = browser_view_create(
                Some(&mut client),
                Some(&url),
                Some(&browser_settings),
                None,
                request_context.as_mut(),
                Some(&mut view_delegate),
            ) {
                let mut window_delegate = SylphidWindowDelegate::new(
                    browser_view,
                    initial_url.to_owned(),
                    self.config.runtime_style,
                    self.config.block_patterns.clone(),
                    request_context,
                    self.bridge.clone(),
                );
                window_create_top_level(Some(&mut window_delegate));
            }
        }
    }
}

wrap_app! {
    pub struct SylphidApp {
        config: EngineConfig,
        started_at: Instant,
        bridge: EngineBridgeHandle,
    }

    impl App {
        fn on_before_command_line_processing(
            &self,
            process_type: Option<&CefString>,
            command_line: Option<&mut CommandLine>,
        ) {
            // Only configure browser-process switches (process_type is None/empty).
            let is_browser = process_type.is_none_or(|pt| pt.to_string().is_empty());
            if !is_browser {
                return;
            }
            let Some(cmd) = command_line else {
                return;
            };

            if let Some(templates) = self.config.dns_over_https_templates.as_deref() {
                let mode_name = CefString::from("dns-over-https-mode");
                let mode_val = CefString::from("secure");
                cmd.append_switch_with_value(Some(&mode_name), Some(&mode_val));

                let tmpl_name = CefString::from("dns-over-https-templates");
                let tmpl_val = CefString::from(templates);
                cmd.append_switch_with_value(Some(&tmpl_name), Some(&tmpl_val));
            }

            if let Some(ext_dir) = self.config.extension_dir.as_deref() {
                let ext_name = CefString::from("load-extension");
                let ext_val = CefString::from(clean_path_str(ext_dir).as_str());
                cmd.append_switch_with_value(Some(&ext_name), Some(&ext_val));
            }
        }

        fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
            Some(SylphidBrowserProcessHandler::new(
                self.config.clone(),
                self.started_at,
                self.bridge.clone(),
            ))
        }
    }
}

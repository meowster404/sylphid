pub mod app;
pub mod browser;

use std::{ptr, time::Instant};

use cef::{
    ImplTask, Settings, Task, ThreadId, WrapTask, api_hash, args::Args, execute_process,
    initialize, post_task, rc::Rc as _, run_message_loop, shutdown, sys, wrap_task,
};

use crate::{Engine, EngineBridgeHandle, EngineCommand, EngineConfig, EngineError, TabId};
use app::SylphidApp;

wrap_task! {
    struct FlushCommandsTask {
        bridge: EngineBridgeHandle,
    }

    impl Task {
        fn execute(&self) {
            browser::process_pending_commands(&self.bridge);
        }
    }
}

/// CEF-backed implementation of [`Engine`].
#[derive(Debug, Default)]
pub struct CefEngine {
    next_tab_id: u64,
}

impl CefEngine {
    pub fn new() -> Self {
        Self::default()
    }

    /// Initializes CEF, opens a top-level window at `config.initial_url`, and runs the message loop.
    pub fn run_window(config: &EngineConfig) -> Result<(), EngineError> {
        Self::run_window_with_bridge(config, EngineBridgeHandle::new())
    }

    /// Initializes CEF with an [`EngineBridgeHandle`] for live UI <-> CEF commands and events.
    pub fn run_window_with_bridge(
        config: &EngineConfig,
        bridge: EngineBridgeHandle,
    ) -> Result<(), EngineError> {
        let started_at = Instant::now();
        let _ = api_hash(sys::CEF_API_VERSION_LAST, 0);
        let args = Args::new();
        let initial_url = config
            .initial_url
            .clone()
            .unwrap_or_else(|| "https://example.com".to_owned());
        let mut run_config = config.clone();
        run_config.initial_url = Some(initial_url);

        let mut app = SylphidApp::new(run_config, started_at, bridge);

        // Sub-process execution (renderer, GPU, utility) exits immediately here.
        let exit_code = execute_process(Some(args.as_main_args()), Some(&mut app), ptr::null_mut());
        if exit_code >= 0 {
            std::process::exit(exit_code);
        }

        let settings = Settings {
            no_sandbox: 1,
            remote_debugging_port: config.remote_debugging_port.map(i32::from).unwrap_or(0),
            ..Default::default()
        };

        let ok = initialize(
            Some(args.as_main_args()),
            Some(&settings),
            Some(&mut app),
            ptr::null_mut(),
        );
        if ok == 0 {
            return Err(EngineError::InitFailed(
                "cef::initialize returned 0".to_owned(),
            ));
        }

        run_message_loop();
        shutdown();
        Ok(())
    }

    /// Queues a command and schedules execution on the CEF UI thread.
    pub fn send_command(bridge: &EngineBridgeHandle, cmd: EngineCommand) {
        bridge.push_command(cmd);
        let mut task = FlushCommandsTask::new(bridge.clone());
        let _ = post_task(ThreadId::UI, Some(&mut task));
    }
}

impl Engine for CefEngine {
    fn name(&self) -> &'static str {
        "cef"
    }

    fn open_tab(&mut self, _url: &str) -> Result<TabId, EngineError> {
        self.next_tab_id += 1;
        Ok(TabId(self.next_tab_id))
    }

    fn navigate(&mut self, _tab: TabId, _url: &str) -> Result<(), EngineError> {
        Ok(())
    }

    fn close_tab(&mut self, _tab: TabId) -> Result<(), EngineError> {
        Ok(())
    }
}

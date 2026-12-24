use std::{cell::RefCell, collections::HashMap};

use cef::{
    AxisAlignment, BoxLayout, BoxLayoutSettings, Browser, BrowserSettings, BrowserView,
    BrowserViewDelegate, Callback, CefString, Client, DisplayHandler, Frame, ImplBoxLayout,
    ImplBrowser, ImplBrowserHost, ImplBrowserView, ImplBrowserViewDelegate, ImplClient,
    ImplDisplayHandler, ImplFrame, ImplLoadHandler, ImplPanel, ImplPanelDelegate, ImplRequest,
    ImplRequestHandler, ImplResourceRequestHandler, ImplView, ImplViewDelegate, ImplWindow,
    ImplWindowDelegate, Insets, LoadHandler, Panel, PanelDelegate, Rect, Request, RequestContext,
    RequestHandler, ResourceRequestHandler, ReturnValue, RuntimeStyle, Size, View, Window,
    WindowDelegate, WrapBrowserViewDelegate, WrapClient, WrapDisplayHandler, WrapLoadHandler,
    WrapPanelDelegate, WrapRequestHandler, WrapResourceRequestHandler, WrapWindowDelegate,
    browser_view_create, panel_create, quit_message_loop, rc::Rc as _, wrap_browser_view_delegate,
    wrap_client, wrap_display_handler, wrap_load_handler, wrap_panel_delegate,
    wrap_request_handler, wrap_resource_request_handler, wrap_window_delegate,
};

use crate::{EngineBridgeHandle, EngineCommand, EngineEvent, config::RuntimeStyleMode};

const CHROME_BAR_HEIGHT: i32 = 94;

fn to_cef_runtime_style(mode: RuntimeStyleMode) -> RuntimeStyle {
    match mode {
        RuntimeStyleMode::Default => RuntimeStyle::DEFAULT,
        RuntimeStyleMode::Alloy => RuntimeStyle::ALLOY,
        RuntimeStyleMode::Chrome => RuntimeStyle::CHROME,
    }
}

pub(crate) struct CefShell {
    pub(crate) window: Window,
    pub(crate) root_layout: BoxLayout,
    pub(crate) ui_view: BrowserView,
    pub(crate) web_panel: Panel,
    pub(crate) tabs: HashMap<String, BrowserView>,
    pub(crate) active_tab_id: Option<String>,
    pub(crate) chrome_full: bool,
    pub(crate) runtime_style: RuntimeStyleMode,
    pub(crate) block_patterns: Vec<String>,
    pub(crate) request_context: Option<RequestContext>,
    pub(crate) bridge: EngineBridgeHandle,
}

thread_local! {
    static SHELL: RefCell<Option<CefShell>> = const { RefCell::new(None) };
}

pub(crate) fn init_shell(shell: CefShell) {
    SHELL.with(|cell| {
        *cell.borrow_mut() = Some(shell);
    });
}

pub fn process_pending_commands(bridge: &EngineBridgeHandle) {
    let commands = bridge.drain_commands();
    if commands.is_empty() {
        return;
    }

    SHELL.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(shell) = guard.as_mut() else {
            return;
        };
        for cmd in commands {
            apply_command(shell, cmd);
        }
    });
}

fn set_chrome_mode(shell: &mut CefShell, full: bool) {
    shell.chrome_full = full;
    let mut ui_v: View = (&shell.ui_view).into();
    let mut web_v: View = (&shell.web_panel).into();
    if full {
        web_v.set_visible(0);
        shell.root_layout.set_flex_for_view(Some(&mut ui_v), 1);
        shell.root_layout.set_flex_for_view(Some(&mut web_v), 0);
    } else {
        web_v.set_visible(1);
        shell.root_layout.set_flex_for_view(Some(&mut ui_v), 0);
        shell.root_layout.set_flex_for_view(Some(&mut web_v), 1);
    }
    shell.window.layout();
}

fn show_active_web_tab(shell: &mut CefShell) {
    let active = shell.active_tab_id.as_deref();
    for (id, bv) in &shell.tabs {
        let v: View = bv.into();
        v.set_visible(i32::from(Some(id.as_str()) == active));
    }
    shell.web_panel.layout();
}

fn open_or_navigate_web_tab(shell: &mut CefShell, tab_id: String, url: String) {
    if url.starts_with("sylphid://") || url.is_empty() {
        shell.active_tab_id = Some(tab_id);
        set_chrome_mode(shell, true);
        return;
    }

    if let Some(bv) = shell.tabs.get(&tab_id) {
        if let Some(browser) = bv.browser()
            && let Some(frame) = browser.main_frame()
        {
            let cef_url = CefString::from(url.as_str());
            frame.load_url(Some(&cef_url));
        }
    } else {
        let mut client = SylphidClient::new(
            Some(tab_id.clone()),
            shell.block_patterns.clone(),
            shell.bridge.clone(),
        );
        let cef_url = CefString::from(url.as_str());
        let browser_settings = BrowserSettings::default();
        let mut view_delegate = SylphidBrowserViewDelegate::new(shell.runtime_style, false);
        if let Some(bv) = browser_view_create(
            Some(&mut client),
            Some(&cef_url),
            Some(&browser_settings),
            None,
            shell.request_context.as_mut(),
            Some(&mut view_delegate),
        ) {
            let mut v: View = (&bv).into();
            shell.web_panel.add_child_view(Some(&mut v));
            shell.tabs.insert(tab_id.clone(), bv);
        }
    }

    shell.active_tab_id = Some(tab_id);
    show_active_web_tab(shell);
    set_chrome_mode(shell, false);
}

fn apply_command(shell: &mut CefShell, cmd: EngineCommand) {
    match cmd {
        EngineCommand::OpenTab { tab_id, url } | EngineCommand::Navigate { tab_id, url } => {
            open_or_navigate_web_tab(shell, tab_id, url);
        }
        EngineCommand::SwitchTab { tab_id } => {
            shell.active_tab_id = Some(tab_id);
            show_active_web_tab(shell);
        }
        EngineCommand::CloseTab { tab_id } => {
            if let Some(bv) = shell.tabs.remove(&tab_id) {
                if let Some(browser) = bv.browser()
                    && let Some(host) = browser.host()
                {
                    host.close_browser(1);
                }
                let mut v: View = (&bv).into();
                shell.web_panel.remove_child_view(Some(&mut v));
            }
            if shell.active_tab_id.as_deref() == Some(tab_id.as_str()) {
                shell.active_tab_id = None;
            }
            show_active_web_tab(shell);
        }
        EngineCommand::GoBack { tab_id } => {
            if let Some(browser) = shell.tabs.get(&tab_id).and_then(|bv| bv.browser()) {
                browser.go_back();
            }
        }
        EngineCommand::GoForward { tab_id } => {
            if let Some(browser) = shell.tabs.get(&tab_id).and_then(|bv| bv.browser()) {
                browser.go_forward();
            }
        }
        EngineCommand::Reload { tab_id } => {
            if let Some(browser) = shell.tabs.get(&tab_id).and_then(|bv| bv.browser()) {
                browser.reload();
            }
        }
        EngineCommand::StopLoading { tab_id } => {
            if let Some(browser) = shell.tabs.get(&tab_id).and_then(|bv| bv.browser()) {
                browser.stop_load();
            }
        }
        EngineCommand::SetMuted { tab_id, muted } => {
            if let Some(host) = shell
                .tabs
                .get(&tab_id)
                .and_then(|bv| bv.browser())
                .and_then(|b| b.host())
            {
                host.set_audio_muted(i32::from(muted));
            }
        }
        EngineCommand::SetChromeFullScreen { full } => {
            set_chrome_mode(shell, full);
        }
    }
}

wrap_resource_request_handler! {
    pub struct SylphidResourceRequestHandler {
        block_patterns: Vec<String>,
    }

    impl ResourceRequestHandler {
        fn on_before_resource_load(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            request: Option<&mut Request>,
            _callback: Option<&mut Callback>,
        ) -> ReturnValue {
            if let Some(req) = request {
                let url = CefString::from(&req.url()).to_string();
                if self.block_patterns.iter().any(|pat| url.contains(pat)) {
                    eprintln!("[sylphid-block] canceled: {url}");
                    return ReturnValue::CANCEL;
                }
            }
            ReturnValue::CONTINUE
        }
    }
}

wrap_request_handler! {
    pub struct SylphidRequestHandler {
        block_patterns: Vec<String>,
    }

    impl RequestHandler {
        fn resource_request_handler(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            _request: Option<&mut Request>,
            _is_navigation: ::std::os::raw::c_int,
            _is_download: ::std::os::raw::c_int,
            _request_initiator: Option<&CefString>,
            _disable_default_handling: Option<&mut ::std::os::raw::c_int>,
        ) -> Option<ResourceRequestHandler> {
            if self.block_patterns.is_empty() {
                return None;
            }
            Some(SylphidResourceRequestHandler::new(self.block_patterns.clone()))
        }
    }
}

wrap_display_handler! {
    pub struct SylphidDisplayHandler {
        tab_id: String,
        bridge: EngineBridgeHandle,
    }

    impl DisplayHandler {
        fn on_address_change(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            url: Option<&CefString>,
        ) {
            if let Some(f) = frame
                && f.is_main() != 0
                && let Some(u) = url
            {
                self.bridge.push_event(EngineEvent::AddressChanged {
                    tab_id: self.tab_id.clone(),
                    url: u.to_string(),
                });
            }
        }

        fn on_title_change(&self, _browser: Option<&mut Browser>, title: Option<&CefString>) {
            if let Some(t) = title {
                self.bridge.push_event(EngineEvent::TitleChanged {
                    tab_id: self.tab_id.clone(),
                    title: t.to_string(),
                });
            }
        }
    }
}

wrap_load_handler! {
    pub struct SylphidLoadHandler {
        tab_id: String,
        bridge: EngineBridgeHandle,
    }

    impl LoadHandler {
        fn on_loading_state_change(
            &self,
            _browser: Option<&mut Browser>,
            is_loading: ::std::os::raw::c_int,
            can_go_back: ::std::os::raw::c_int,
            can_go_forward: ::std::os::raw::c_int,
        ) {
            self.bridge.push_event(EngineEvent::LoadingStateChanged {
                tab_id: self.tab_id.clone(),
                loading: is_loading != 0,
                can_go_back: can_go_back != 0,
                can_go_forward: can_go_forward != 0,
            });
        }
    }
}

wrap_client! {
    pub struct SylphidClient {
        tab_id: Option<String>,
        block_patterns: Vec<String>,
        bridge: EngineBridgeHandle,
    }

    impl Client {
        fn request_handler(&self) -> Option<RequestHandler> {
            if self.block_patterns.is_empty() {
                return None;
            }
            Some(SylphidRequestHandler::new(self.block_patterns.clone()))
        }

        fn display_handler(&self) -> Option<DisplayHandler> {
            self.tab_id
                .as_ref()
                .map(|id| SylphidDisplayHandler::new(id.clone(), self.bridge.clone()))
        }

        fn load_handler(&self) -> Option<LoadHandler> {
            self.tab_id
                .as_ref()
                .map(|id| SylphidLoadHandler::new(id.clone(), self.bridge.clone()))
        }
    }
}

wrap_panel_delegate! {
    pub struct SylphidWebPanelDelegate {}

    impl ViewDelegate {}

    impl PanelDelegate {}
}

wrap_browser_view_delegate! {
    pub struct SylphidBrowserViewDelegate {
        runtime_style: RuntimeStyleMode,
        is_ui_chrome: bool,
    }

    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            if self.is_ui_chrome {
                Size {
                    width: 1280,
                    height: CHROME_BAR_HEIGHT,
                }
            } else {
                Size {
                    width: 1280,
                    height: 706,
                }
            }
        }
    }

    impl BrowserViewDelegate {
        fn on_popup_browser_view_created(
            &self,
            _browser_view: Option<&mut BrowserView>,
            popup_browser_view: Option<&mut BrowserView>,
            is_devtools: ::std::os::raw::c_int,
        ) -> ::std::os::raw::c_int {
            if is_devtools != 0 {
                return 0;
            }
            if let Some(popup_view) = popup_browser_view {
                let mut delegate = SylphidPopupWindowDelegate::new(popup_view.clone(), self.runtime_style);
                cef::window_create_top_level(Some(&mut delegate));
                return 1;
            }
            0
        }

        fn browser_runtime_style(&self) -> RuntimeStyle {
            to_cef_runtime_style(self.runtime_style)
        }
    }
}

wrap_window_delegate! {
    pub struct SylphidPopupWindowDelegate {
        browser_view: BrowserView,
        runtime_style: RuntimeStyleMode,
    }

    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            Size {
                width: 960,
                height: 680,
            }
        }
    }

    impl PanelDelegate {}

    impl WindowDelegate {
        fn on_window_created(&self, window: Option<&mut Window>) {
            let Some(window) = window else {
                return;
            };
            let title = CefString::from("Sylphid");
            window.set_title(Some(&title));
            let mut view: View = (&self.browser_view).into();
            window.add_child_view(Some(&mut view));
            window.show();
        }

        fn window_runtime_style(&self) -> RuntimeStyle {
            to_cef_runtime_style(self.runtime_style)
        }
    }
}

wrap_window_delegate! {
    pub struct SylphidWindowDelegate {
        ui_view: BrowserView,
        runtime_style: RuntimeStyleMode,
        block_patterns: Vec<String>,
        request_context: Option<RequestContext>,
        bridge: EngineBridgeHandle,
    }

    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            Size {
                width: 1280,
                height: 800,
            }
        }
    }

    impl PanelDelegate {}

    impl WindowDelegate {
        fn on_window_created(&self, window: Option<&mut Window>) {
            let Some(window) = window else {
                return;
            };
            let title = CefString::from("Sylphid");
            window.set_title(Some(&title));

            let layout_settings = BoxLayoutSettings {
                size: std::mem::size_of::<BoxLayoutSettings>(),
                horizontal: 0,
                inside_border_horizontal_spacing: 0,
                inside_border_vertical_spacing: 0,
                inside_border_insets: Insets::default(),
                between_child_spacing: 0,
                main_axis_alignment: AxisAlignment::START,
                cross_axis_alignment: AxisAlignment::STRETCH,
                minimum_cross_axis_size: 0,
                default_flex: 0,
            };

            let mut panel_delegate = SylphidWebPanelDelegate::new();
            let web_panel = panel_create(Some(&mut panel_delegate)).expect("create web panel");
            let _ = web_panel.set_to_fill_layout();

            let mut ui_v: View = (&self.ui_view).into();
            let mut web_v: View = (&web_panel).into();
            web_v.set_visible(0);

            if let Some(root_layout) = window.set_to_box_layout(Some(&layout_settings)) {
                window.add_child_view(Some(&mut ui_v));
                window.add_child_view(Some(&mut web_v));
                root_layout.set_flex_for_view(Some(&mut ui_v), 1);
                root_layout.set_flex_for_view(Some(&mut web_v), 0);

                init_shell(CefShell {
                    window: window.clone(),
                    root_layout,
                    ui_view: self.ui_view.clone(),
                    web_panel,
                    tabs: HashMap::new(),
                    active_tab_id: None,
                    chrome_full: true,
                    runtime_style: self.runtime_style,
                    block_patterns: self.block_patterns.clone(),
                    request_context: self.request_context.clone(),
                    bridge: self.bridge.clone(),
                });
            } else {
                window.add_child_view(Some(&mut ui_v));
            }

            window.show();
        }

        fn on_window_destroyed(&self, _window: Option<&mut Window>) {
            SHELL.with(|cell| {
                *cell.borrow_mut() = None;
            });
            quit_message_loop();
        }

        fn can_close(&self, _window: Option<&mut Window>) -> ::std::os::raw::c_int {
            1
        }

        fn initial_bounds(&self, _window: Option<&mut Window>) -> Rect {
            Rect {
                x: 100,
                y: 100,
                width: 1280,
                height: 800,
            }
        }

        fn window_runtime_style(&self) -> RuntimeStyle {
            to_cef_runtime_style(self.runtime_style)
        }
    }
}

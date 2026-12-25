use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    time::{Duration, Instant},
};

use cef::{
    AxisAlignment, BoxLayout, BoxLayoutSettings, Browser, BrowserSettings, BrowserView,
    BrowserViewDelegate, Callback, CefString, Client, DisplayHandler, DragHandler, DraggableRegion,
    Frame, ImplBoxLayout, ImplBrowser, ImplBrowserHost, ImplBrowserView, ImplBrowserViewDelegate,
    ImplClient, ImplDisplayHandler, ImplDragHandler, ImplFrame, ImplLoadHandler, ImplPanel,
    ImplPanelDelegate, ImplRequest, ImplRequestHandler, ImplResourceRequestHandler, ImplView,
    ImplViewDelegate, ImplWindow, ImplWindowDelegate, Insets, LoadHandler, Panel, PanelDelegate,
    Rect, Request, RequestContext, RequestHandler, ResourceRequestHandler, ReturnValue,
    RuntimeStyle, Size, View, Window, WindowDelegate, WrapBrowserViewDelegate, WrapClient,
    WrapDisplayHandler, WrapDragHandler, WrapLoadHandler, WrapPanelDelegate, WrapRequestHandler,
    WrapResourceRequestHandler, WrapWindowDelegate, browser_view_create, panel_create,
    quit_message_loop, rc::Rc as _, wrap_browser_view_delegate, wrap_client, wrap_display_handler,
    wrap_drag_handler, wrap_load_handler, wrap_panel_delegate, wrap_request_handler,
    wrap_resource_request_handler, wrap_window_delegate,
};

use crate::{EngineBridgeHandle, EngineCommand, EngineEvent, config::RuntimeStyleMode};

const DEFAULT_CHROME_BAR_HEIGHT: i32 = 82;

thread_local! {
    static CHROME_BAR_HEIGHT: Cell<i32> = const { Cell::new(DEFAULT_CHROME_BAR_HEIGHT) };
}

#[cfg(target_os = "windows")]
fn apply_windows_rounded_corners(window: &Window) {
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: cef::sys::cef_window_handle_t,
            dw_attribute: u32,
            pv_attribute: *const u32,
            cb_attribute: u32,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(lp_module_name: *const u16) -> *mut std::ffi::c_void;
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn LoadIconW(
            h_instance: *mut std::ffi::c_void,
            lp_icon_name: *const u16,
        ) -> *mut std::ffi::c_void;
        fn SendMessageW(
            h_wnd: cef::sys::cef_window_handle_t,
            msg: u32,
            w_param: usize,
            l_param: isize,
        ) -> isize;
    }

    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWCP_ROUND: u32 = 2;
    const WM_SETICON: u32 = 0x0080;
    const ICON_SMALL: usize = 0;
    const ICON_BIG: usize = 1;

    let hwnd = window.window_handle();
    if !hwnd.0.is_null() {
        let pref = DWMWCP_ROUND;
        unsafe {
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &pref,
                std::mem::size_of::<u32>() as u32,
            );
            let h_instance = GetModuleHandleW(std::ptr::null());
            // winresource embeds the primary application icon at resource ID 1 (and/or 32512).
            let h_icon = LoadIconW(h_instance, std::ptr::without_provenance::<u16>(1));
            if !h_icon.is_null() {
                let icon_param = h_icon as isize;
                let _ = SendMessageW(hwnd, WM_SETICON, ICON_BIG, icon_param);
                let _ = SendMessageW(hwnd, WM_SETICON, ICON_SMALL, icon_param);
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn apply_windows_rounded_corners(_window: &Window) {}

fn to_cef_runtime_style(mode: RuntimeStyleMode) -> RuntimeStyle {
    match mode {
        RuntimeStyleMode::Default | RuntimeStyleMode::Alloy => RuntimeStyle::ALLOY,
        RuntimeStyleMode::Chrome => RuntimeStyle::CHROME,
    }
}

pub(crate) struct CefShell {
    pub(crate) window: Window,
    pub(crate) root_layout: BoxLayout,
    pub(crate) ui_view: BrowserView,
    pub(crate) web_panel: Panel,
    pub(crate) ui_origin: String,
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
    static MENU_POPUP: RefCell<Option<(Window, Instant)>> = const { RefCell::new(None) };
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
    ui_v.invalidate_layout();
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
        EngineCommand::SetChromeHeight { height } => {
            CHROME_BAR_HEIGHT.with(|c| c.set(height.max(40)));
            set_chrome_mode(shell, false);
        }
        EngineCommand::ShowAppMenu { x: _, y } => {
            show_app_menu_popup(shell, y);
        }
        EngineCommand::OpenPanel { panel } => {
            MENU_POPUP.with(|cell| {
                if let Some((popup, _)) = cell.borrow_mut().take() {
                    popup.close();
                }
            });
            shell.bridge.push_event(EngineEvent::OpenPanel { panel });
        }
        EngineCommand::MinimizeWindow => {
            shell.window.minimize();
        }
        EngineCommand::MaximizeOrRestoreWindow => {
            if shell.window.is_maximized() != 0 {
                shell.window.restore();
            } else {
                shell.window.maximize();
            }
        }
        EngineCommand::CloseWindow => {
            MENU_POPUP.with(|cell| {
                if let Some((popup, _)) = cell.borrow_mut().take() {
                    popup.close();
                }
            });
            shell.window.close();
        }
    }
}

wrap_window_delegate! {
    pub struct SylphidMenuPopupWindowDelegate {
        browser_view: BrowserView,
        parent: Window,
        runtime_style: RuntimeStyleMode,
        bounds: Rect,
        opened_at: Instant,
        was_activated: Cell<bool>,
    }

    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            Size {
                width: self.bounds.width,
                height: self.bounds.height,
            }
        }
    }

    impl PanelDelegate {}

    impl WindowDelegate {
        fn on_window_created(&self, window: Option<&mut Window>) {
            let Some(window) = window else {
                return;
            };
            let mut view: View = (&self.browser_view).into();
            window.add_child_view(Some(&mut view));
            window.set_bounds(Some(&self.bounds));
            apply_windows_rounded_corners(window);
            window.show();
            window.activate();
            MENU_POPUP.with(|cell| {
                *cell.borrow_mut() = Some((window.clone(), self.opened_at));
            });
        }

        fn on_window_destroyed(&self, _window: Option<&mut Window>) {
            MENU_POPUP.with(|cell| {
                *cell.borrow_mut() = None;
            });
        }

        fn on_window_activation_changed(
            &self,
            window: Option<&mut Window>,
            active: ::std::os::raw::c_int,
        ) {
            if active != 0 {
                self.was_activated.set(true);
                return;
            }
            if self.was_activated.get()
                && self.opened_at.elapsed() > Duration::from_millis(250)
                && let Some(w) = window
            {
                w.close();
            }
        }

        fn can_resize(&self, _window: Option<&mut Window>) -> ::std::os::raw::c_int {
            0
        }

        fn is_frameless(&self, _window: Option<&mut Window>) -> ::std::os::raw::c_int {
            1
        }

        fn parent_window(
            &self,
            _window: Option<&mut Window>,
            is_menu: Option<&mut ::std::os::raw::c_int>,
            can_activate_menu: Option<&mut ::std::os::raw::c_int>,
        ) -> Option<Window> {
            if let Some(m) = is_menu {
                *m = 1;
            }
            if let Some(a) = can_activate_menu {
                *a = 1;
            }
            Some(self.parent.clone())
        }

        fn initial_bounds(&self, _window: Option<&mut Window>) -> Rect {
            self.bounds.clone()
        }

        fn window_runtime_style(&self) -> RuntimeStyle {
            to_cef_runtime_style(self.runtime_style)
        }
    }
}

fn show_app_menu_popup(shell: &mut CefShell, top_offset: i32) {
    let was_open = MENU_POPUP.with(|cell| {
        if let Some((existing, _)) = cell.borrow_mut().take() {
            existing.close();
            true
        } else {
            false
        }
    });
    if was_open {
        return;
    }

    let popup_url = format!("{}?popup=menu", shell.ui_origin.trim_end_matches('/'));
    let mut client = SylphidClient::new(None, Vec::new(), shell.bridge.clone());
    let cef_url = CefString::from(popup_url.as_str());
    let browser_settings = BrowserSettings::default();
    let mut view_delegate = SylphidBrowserViewDelegate::new(shell.runtime_style, false);

    let Some(bv) = browser_view_create(
        Some(&mut client),
        Some(&cef_url),
        Some(&browser_settings),
        None,
        shell.request_context.as_mut(),
        Some(&mut view_delegate),
    ) else {
        return;
    };

    let win_bounds = shell.window.bounds();
    let popup_w = 216;
    let popup_h = 210;
    let popup_bounds = Rect {
        x: win_bounds.x + win_bounds.width - popup_w - 14,
        y: win_bounds.y + top_offset.clamp(40, 120),
        width: popup_w,
        height: popup_h,
    };

    let mut delegate = SylphidMenuPopupWindowDelegate::new(
        bv,
        shell.window.clone(),
        shell.runtime_style,
        popup_bounds,
        Instant::now(),
        Cell::new(false),
    );
    cef::window_create_top_level(Some(&mut delegate));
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

wrap_drag_handler! {
    pub struct SylphidDragHandler {}

    impl DragHandler {
        fn on_draggable_regions_changed(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            regions: Option<&[DraggableRegion]>,
        ) {
            SHELL.with(|cell| {
                if let Some(shell) = cell.borrow().as_ref() {
                    shell.window.set_draggable_regions(regions);
                }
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
        fn drag_handler(&self) -> Option<DragHandler> {
            if self.tab_id.is_none() {
                Some(SylphidDragHandler::new())
            } else {
                None
            }
        }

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
                    height: CHROME_BAR_HEIGHT.with(|c| c.get()),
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
            apply_windows_rounded_corners(window);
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
        ui_origin: String,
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
                    ui_origin: self.ui_origin.clone(),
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

            apply_windows_rounded_corners(window);
            window.show();
        }

        fn on_window_bounds_changed(&self, _window: Option<&mut Window>, _new_bounds: Option<&Rect>) {
            MENU_POPUP.with(|cell| {
                let should_close = cell
                    .borrow()
                    .as_ref()
                    .is_some_and(|(_, opened)| opened.elapsed() > Duration::from_millis(250));
                if should_close && let Some((popup, _)) = cell.borrow_mut().take() {
                    popup.close();
                }
            });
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

        fn is_frameless(&self, _window: Option<&mut Window>) -> ::std::os::raw::c_int {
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

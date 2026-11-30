mod browser;
mod prefs;
mod server;

use browser::{BrowserManager, TabInfo, MENU_POPUP_DEFAULT_HEIGHT, MENU_POPUP_WIDTH};
use prefs::{
    downloads_dir, ui_webview_profile_dir, BookmarkItem, BrowserSettings, HistoryEntry,
    PrefsSnapshot, PrefsStore,
};
use server::{LanInterfaceInfo, ProctorServer, SessionSnapshot};
use std::sync::Arc;
use tauri::webview::{ScrollBarStyle, WebviewBuilder};
use tauri::window::WindowBuilder;
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, State, Theme, WebviewUrl,
    WindowEvent,
};

pub struct AppState {
    pub browser: Arc<BrowserManager>,
    pub proctor: Arc<ProctorServer>,
    pub prefs: Arc<PrefsStore>,
}

// ---------------------------------------------------------------------------
// Native Multi-Tab Browser Commands
// ---------------------------------------------------------------------------

#[tauri::command]
fn list_tabs(state: State<'_, AppState>) -> Vec<TabInfo> {
    state.browser.list_tabs()
}

#[tauri::command]
async fn create_tab(
    app: AppHandle,
    state: State<'_, AppState>,
    url: Option<String>,
    activate: Option<bool>,
) -> Result<TabInfo, String> {
    state.browser.create_tab(&app, url, activate.unwrap_or(true))
}

#[tauri::command]
async fn navigate_tab(
    app: AppHandle,
    state: State<'_, AppState>,
    tab_id: Option<String>,
    input: String,
) -> Result<TabInfo, String> {
    match tab_id {
        Some(id) => state.browser.navigate_tab(&app, &id, &input),
        None => state.browser.navigate_active(&app, &input),
    }
}

#[tauri::command]
fn activate_tab(app: AppHandle, state: State<'_, AppState>, tab_id: String) -> Result<(), String> {
    state.browser.activate_tab(&app, &tab_id)
}

#[tauri::command]
fn close_tab(app: AppHandle, state: State<'_, AppState>, tab_id: String) -> Result<(), String> {
    state.browser.close_tab(&app, &tab_id)
}

#[tauri::command]
fn go_back(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    state.browser.go_back(&app)
}

#[tauri::command]
fn go_forward(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    state.browser.go_forward(&app)
}

#[tauri::command]
fn reload_tab(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    state.browser.reload_active(&app)
}

#[tauri::command]
fn set_tab_zoom(app: AppHandle, state: State<'_, AppState>, zoom: f64) -> Result<f64, String> {
    state.browser.set_active_tab_zoom(&app, zoom)
}

#[tauri::command]
fn set_viewport_layout(
    app: AppHandle,
    state: State<'_, AppState>,
    top_inset: Option<f64>,
    left_inset: Option<f64>,
    right_inset: Option<f64>,
    hide_content: Option<bool>,
) {
    state
        .browser
        .set_layout(&app, top_inset, left_inset, right_inset, hide_content);
}

#[tauri::command]
fn win_minimize(app: AppHandle) {
    if let Some(w) = app.get_window("main") {
        let _ = w.minimize();
    }
}

#[tauri::command]
fn win_toggle_maximize(app: AppHandle) -> bool {
    if let Some(w) = app.get_window("main") {
        let is_max = w.is_maximized().unwrap_or(false);
        if is_max {
            let _ = w.unmaximize();
        } else {
            let _ = w.maximize();
        }
        return w.is_maximized().unwrap_or(!is_max);
    }
    false
}

#[tauri::command]
fn win_is_maximized(app: AppHandle) -> bool {
    app.get_window("main")
        .and_then(|w| w.is_maximized().ok())
        .unwrap_or(false)
}

#[tauri::command]
fn win_close(app: AppHandle) {
    app.exit(0);
}

#[tauri::command]
fn win_start_dragging(app: AppHandle) {
    if let Some(w) = app.get_window("main") {
        let _ = w.start_dragging();
    }
}

#[tauri::command]
fn set_browser_menu_open(
    app: AppHandle,
    state: State<'_, AppState>,
    open: bool,
    anchor_right: Option<f64>,
    anchor_top: Option<f64>,
) -> bool {
    state
        .browser
        .set_browser_menu_open(&app, open, anchor_right, anchor_top)
}

#[tauri::command]
fn set_menu_content_height(app: AppHandle, state: State<'_, AppState>, height: f64) {
    state.browser.set_menu_content_height(&app, height);
}

// ---------------------------------------------------------------------------
// Global Theme, Settings, Cache Cleaner, Bookmarks & History Commands
// ---------------------------------------------------------------------------

#[tauri::command]
fn get_prefs_snapshot(app: AppHandle, state: State<'_, AppState>) -> PrefsSnapshot {
    PrefsSnapshot {
        settings: state.prefs.settings(),
        effective_theme: state.browser.effective_theme(&app),
        bookmarks: state.prefs.bookmarks(),
        history: state.prefs.history(),
    }
}

#[tauri::command]
fn update_browser_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: BrowserSettings,
) -> PrefsSnapshot {
    let prev = state.prefs.settings();
    let prev_zoom = prev.default_zoom;
    let prev_theme = prev.theme_mode;
    let saved = state.prefs.update_settings(settings);
    let theme_changed = saved.theme_mode != prev_theme;
    let effective_theme =
        state
            .browser
            .apply_global_theme(&app, &saved.theme_mode, theme_changed);
    if (saved.default_zoom - prev_zoom).abs() > 0.005 {
        state
            .browser
            .apply_default_zoom_to_all(&app, saved.default_zoom);
    }
    let snap = PrefsSnapshot {
        settings: saved,
        effective_theme,
        bookmarks: state.prefs.bookmarks(),
        history: state.prefs.history(),
    };
    let _ = app.emit("prefs-updated", &snap);
    snap
}

#[tauri::command]
fn toggle_bookmark(
    app: AppHandle,
    state: State<'_, AppState>,
    title: String,
    url: String,
) -> (bool, Vec<BookmarkItem>) {
    let (added, list) = state.prefs.toggle_bookmark(title, url);
    let _ = app.emit("bookmarks-updated", &list);
    (added, list)
}

#[tauri::command]
fn remove_bookmark(app: AppHandle, state: State<'_, AppState>, id: String) -> Vec<BookmarkItem> {
    let list = state.prefs.remove_bookmark(&id);
    let _ = app.emit("bookmarks-updated", &list);
    list
}

#[tauri::command]
fn delete_history_item(state: State<'_, AppState>, id: String) -> Vec<HistoryEntry> {
    state.prefs.delete_history_item(&id)
}

#[tauri::command]
fn clear_history(state: State<'_, AppState>) -> Vec<HistoryEntry> {
    state.prefs.clear_history()
}

#[tauri::command]
fn clear_site_cache(
    app: AppHandle,
    state: State<'_, AppState>,
    reload_active: Option<bool>,
) -> Result<String, String> {
    let msg = state
        .browser
        .clear_site_cache(&app, reload_active.unwrap_or(true))?;
    let _ = app.emit("settings-notice", &msg);
    Ok(msg)
}

#[tauri::command]
fn clear_all_browsing_data(app: AppHandle, state: State<'_, AppState>) -> Result<String, String> {
    state.browser.clear_all_browsing_data(&app)
}

#[tauri::command]
fn open_downloads_folder() -> Result<(), String> {
    let dir = downloads_dir();
    let _ = std::fs::create_dir_all(&dir);
    #[cfg(windows)]
    {
        std::process::Command::new("explorer.exe")
            .arg(&dir)
            .spawn()
            .map_err(|e| format!("Gagal membuka folder Downloads: {e}"))?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// LAN Proctor & QR Session Commands
// ---------------------------------------------------------------------------

#[tauri::command]
fn list_lan_ips() -> Vec<LanInterfaceInfo> {
    ProctorServer::list_lan_ips()
}

#[tauri::command]
fn get_session_snapshot(state: State<'_, AppState>) -> SessionSnapshot {
    state.proctor.snapshot()
}

#[tauri::command]
fn start_exam_session(
    app: AppHandle,
    state: State<'_, AppState>,
    title: String,
    exam_url: String,
    host_ip: String,
    custom_pin: Option<String>,
) -> Result<SessionSnapshot, String> {
    let pin_digits = state.prefs.settings().default_pin_digits;
    state
        .proctor
        .start_session(&app, title, exam_url, host_ip, custom_pin, pin_digits)
}

#[tauri::command]
fn update_session_host_ip(
    app: AppHandle,
    state: State<'_, AppState>,
    host_ip: String,
) -> Result<SessionSnapshot, String> {
    state.proctor.update_host_ip(&app, host_ip)
}

#[tauri::command]
fn stop_exam_session(app: AppHandle, state: State<'_, AppState>) -> SessionSnapshot {
    state.proctor.stop_session(&app)
}

#[tauri::command]
fn approve_student_exit(
    app: AppHandle,
    state: State<'_, AppState>,
    client_id: String,
) -> Result<SessionSnapshot, String> {
    state.proctor.approve_exit(&app, &client_id)
}

#[tauri::command]
fn deny_student_exit(
    app: AppHandle,
    state: State<'_, AppState>,
    client_id: String,
) -> Result<SessionSnapshot, String> {
    state.proctor.deny_exit(&app, &client_id)
}

#[tauri::command]
fn approve_all_exits(app: AppHandle, state: State<'_, AppState>) -> SessionSnapshot {
    state.proctor.approve_all_exits(&app)
}

#[tauri::command]
async fn export_session_csv(state: State<'_, AppState>) -> Result<String, String> {
    let (default_name, csv) = state.proctor.build_csv_export()?;
    let picked = rfd::AsyncFileDialog::new()
        .set_title("Simpan Rekap Kehadiran dan Pelanggaran eXambat")
        .set_file_name(&default_name)
        .add_filter("CSV Spreadsheet", &["csv"])
        .save_file()
        .await;
    let Some(file_handle) = picked else {
        return Ok(String::new());
    };
    let path = file_handle.path().to_path_buf();
    std::fs::write(&path, csv).map_err(|e| format!("Gagal menyimpan berkas CSV: {e}"))?;
    Ok(path.to_string_lossy().into_owned())
}

// ---------------------------------------------------------------------------
// Application Bootstrap
// ---------------------------------------------------------------------------

pub fn run() {
    let prefs = Arc::new(PrefsStore::load());
    let browser = Arc::new(BrowserManager::new(Arc::clone(&prefs)));
    let proctor = ProctorServer::new();

    let app_state = AppState {
        browser: Arc::clone(&browser),
        proctor: Arc::clone(&proctor),
        prefs: Arc::clone(&prefs),
    };

    tauri::Builder::default()
        .manage(app_state)
        .setup(move |app| {
            let handle = app.handle().clone();
            let init_w = 1320.0;
            let init_h = 840.0;

            let initial_mode = prefs.settings().theme_mode;
            let init_win_theme = match initial_mode.as_str() {
                "light" => Some(Theme::Light),
                "dark" => Some(Theme::Dark),
                _ => None,
            };

            let main_win = WindowBuilder::new(app, "main")
                .title("eXambat")
                .inner_size(init_w, init_h)
                .min_inner_size(960.0, 620.0)
                .theme(init_win_theme)
                .decorations(false)
                .shadow(true)
                .visible(true)
                .center()
                .build()?;

            let _ = main_win.show();
            let _ = main_win.set_focus();

            let menu_win = WindowBuilder::new(app, "menu")
                .title("Menu eXambat")
                .parent(&main_win)?
                .inner_size(MENU_POPUP_WIDTH, MENU_POPUP_DEFAULT_HEIGHT)
                .decorations(false)
                .resizable(false)
                .minimizable(false)
                .maximizable(false)
                .skip_taskbar(true)
                .shadow(true)
                .visible(false)
                .focused(false)
                .theme(init_win_theme)
                .build()?;

            let browser_menu_ev = Arc::clone(&browser);
            let handle_menu_ev = handle.clone();
            menu_win.on_window_event(move |event| {
                if matches!(event, WindowEvent::Focused(false)) {
                    browser_menu_ev.on_menu_focus_lost(&handle_menu_ev);
                }
            });

            let browser_resize = Arc::clone(&browser);
            let prefs_theme = Arc::clone(&prefs);
            let handle_resize = handle.clone();
            let win_for_events = main_win.clone();
            main_win.on_window_event(move |event| match event {
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                    browser_resize.close_browser_menu(&handle_resize);
                    browser_resize.sync_webviews(&handle_resize);
                    let _ = handle_resize.emit(
                        "window-maximized",
                        win_for_events.is_maximized().unwrap_or(false),
                    );
                }
                WindowEvent::Moved(_) => {
                    browser_resize.close_browser_menu(&handle_resize);
                }
                WindowEvent::CloseRequested { .. } | WindowEvent::Destroyed => {
                    handle_resize.exit(0);
                }
                WindowEvent::ThemeChanged(os_theme) => {
                    if prefs_theme.settings().theme_mode == "system" {
                        let eff = if matches!(os_theme, Theme::Dark) {
                            "dark"
                        } else {
                            "light"
                        };
                        let _ = browser_resize.apply_global_theme(&handle_resize, "system", true);
                        let _ = handle_resize.emit("effective-theme-changed", eff);
                    }
                }
                _ => {}
            });

            let _ = browser.create_tab(&handle, Some("cbt://home".into()), true);

            // Spawn child chrome and menu webviews off main thread to avoid Win32 dispatch deadlock
            let win_for_child = main_win.clone();
            let menu_for_child = menu_win.clone();
            let browser_init = Arc::clone(&browser);
            let prefs_init = Arc::clone(&prefs);
            let handle_init = handle.clone();
            std::thread::spawn(move || {
                let chrome_builder =
                    WebviewBuilder::new("chrome", WebviewUrl::App("index.html".into()))
                        .data_directory(ui_webview_profile_dir())
                        .scroll_bar_style(ScrollBarStyle::FluentOverlay);

                let _ = win_for_child.add_child(
                    chrome_builder,
                    LogicalPosition::new(0.0, 0.0),
                    LogicalSize::new(init_w, init_h),
                );

                let menu_builder =
                    WebviewBuilder::new("menu", WebviewUrl::App("index.html?surface=menu".into()))
                        .data_directory(ui_webview_profile_dir())
                        .scroll_bar_style(ScrollBarStyle::FluentOverlay);

                let _ = menu_for_child.add_child(
                    menu_builder,
                    LogicalPosition::new(0.0, 0.0),
                    LogicalSize::new(MENU_POPUP_WIDTH, MENU_POPUP_DEFAULT_HEIGHT),
                );

                let mode = prefs_init.settings().theme_mode;
                let _ = browser_init.apply_global_theme(&handle_init, &mode, false);
                browser_init.sync_webviews(&handle_init);
            });

            proctor.spawn_http_ws_server(handle);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_tabs,
            create_tab,
            navigate_tab,
            activate_tab,
            close_tab,
            go_back,
            go_forward,
            reload_tab,
            set_tab_zoom,
            set_viewport_layout,
            win_minimize,
            win_toggle_maximize,
            win_is_maximized,
            win_close,
            win_start_dragging,
            set_browser_menu_open,
            set_menu_content_height,
            get_prefs_snapshot,
            update_browser_settings,
            toggle_bookmark,
            remove_bookmark,
            delete_history_item,
            clear_history,
            clear_site_cache,
            clear_all_browsing_data,
            open_downloads_folder,
            list_lan_ips,
            get_session_snapshot,
            start_exam_session,
            update_session_host_ip,
            stop_exam_session,
            approve_student_exit,
            deny_student_exit,
            approve_all_exits,
            export_session_csv,
        ])
        .run(tauri::generate_context!())
        .expect("Gagal menjalankan eXambat Konsol Guru");
}

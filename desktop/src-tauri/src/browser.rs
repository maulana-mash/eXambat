use crate::prefs::{browser_webview_profile_dir, PrefsStore};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::webview::{NewWindowResponse, PageLoadEvent, ScrollBarStyle, WebviewBuilder};
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, PhysicalPosition, PhysicalSize,
    Rect, Theme, Webview, WebviewUrl,
};
use url::Url;
use uuid::Uuid;

pub const DEFAULT_TOP_INSET: f64 = 44.0;
pub const DEFAULT_LEFT_INSET: f64 = 216.0;
pub const DEFAULT_RIGHT_INSET: f64 = 380.0;
pub const MENU_POPUP_WIDTH: f64 = 298.0;
pub const MENU_POPUP_DEFAULT_HEIGHT: f64 = 390.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TabInfo {
    pub id: String,
    pub title: String,
    pub url: String,
    pub is_internal: bool,
    pub loading: bool,
    pub active: bool,
    pub zoom: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct ViewportLayout {
    pub top_inset: f64,
    pub left_inset: f64,
    pub right_inset: f64,
    pub hide_content: bool,
}

impl Default for ViewportLayout {
    fn default() -> Self {
        Self {
            top_inset: DEFAULT_TOP_INSET,
            left_inset: DEFAULT_LEFT_INSET,
            right_inset: DEFAULT_RIGHT_INSET,
            hide_content: false,
        }
    }
}

struct MenuPopupState {
    open: bool,
    height: f64,
    opened_at: Option<Instant>,
}

impl Default for MenuPopupState {
    fn default() -> Self {
        Self {
            open: false,
            height: MENU_POPUP_DEFAULT_HEIGHT,
            opened_at: None,
        }
    }
}

pub struct BrowserManager {
    tabs: RwLock<Vec<TabInfo>>,
    active_id: RwLock<Option<String>>,
    layout: RwLock<ViewportLayout>,
    menu: RwLock<MenuPopupState>,
    prefs: Arc<PrefsStore>,
}

impl BrowserManager {
    pub fn new(prefs: Arc<PrefsStore>) -> Self {
        Self {
            tabs: RwLock::new(Vec::new()),
            active_id: RwLock::new(None),
            layout: RwLock::new(ViewportLayout::default()),
            menu: RwLock::new(MenuPopupState::default()),
            prefs,
        }
    }

    pub fn list_tabs(&self) -> Vec<TabInfo> {
        let active = self.active_id.read().clone();
        self.tabs
            .read()
            .iter()
            .map(|t| {
                let mut cloned = t.clone();
                cloned.active = active.as_deref() == Some(t.id.as_str());
                cloned
            })
            .collect()
    }

    pub fn emit_tabs(&self, app: &AppHandle) {
        let _ = app.emit("tabs-updated", self.list_tabs());
    }

    pub fn emit_history(&self, app: &AppHandle) {
        let _ = app.emit("history-updated", self.prefs.history());
    }

    pub fn effective_theme(&self, app: &AppHandle) -> String {
        let mode = self.prefs.settings().theme_mode;
        match mode.as_str() {
            "light" => "light".to_string(),
            "dark" => "dark".to_string(),
            _ => {
                if let Some(win) = app.get_window("main") {
                    if matches!(win.theme(), Ok(Theme::Dark)) {
                        return "dark".to_string();
                    }
                }
                "light".to_string()
            }
        }
    }

    pub fn apply_global_theme(&self, app: &AppHandle, mode: &str, theme_changed: bool) -> String {
        let win_theme = match mode {
            "light" => Some(Theme::Light),
            "dark" => Some(Theme::Dark),
            _ => None,
        };
        if let Some(window) = app.get_window("main") {
            let _ = window.set_theme(win_theme);
        }
        if let Some(menu_win) = app.get_window("menu") {
            let _ = menu_win.set_theme(win_theme);
        }
        let effective = self.effective_theme(app);
        let force_dark_web = effective == "dark" && self.prefs.settings().force_dark_web;

        if let Some(chrome) = app.get_webview("chrome") {
            apply_webview2_color_scheme(&chrome, mode, false, false);
        }
        if let Some(menu_wv) = app.get_webview("menu") {
            apply_webview2_color_scheme(&menu_wv, mode, false, false);
        }
        let ext_tabs: Vec<(String, String)> = self
            .tabs
            .read()
            .iter()
            .filter(|t| !t.is_internal)
            .map(|t| (t.id.clone(), t.url.clone()))
            .collect();
        for (tid, turl) in ext_tabs {
            if let Some(wv) = app.get_webview(&tid) {
                let should_reload = theme_changed && is_safe_theme_reload_url(&turl);
                apply_webview2_color_scheme(&wv, mode, force_dark_web, should_reload);
            }
        }
        effective
    }

    pub fn set_menu_content_height(&self, app: &AppHandle, height: f64) {
        let clamped = height.clamp(220.0, 560.0);
        let is_open = {
            let mut m = self.menu.write();
            m.height = clamped;
            m.open
        };
        if is_open {
            if let (Some(main_win), Some(menu_win), Some(menu_wv)) = (
                app.get_window("main"),
                app.get_window("menu"),
                app.get_webview("menu"),
            ) {
                let scale = main_win.scale_factor().unwrap_or(1.0);
                let w_phys = (MENU_POPUP_WIDTH * scale).round() as u32;
                let h_phys = (clamped * scale).round() as u32;
                let _ = menu_win.set_size(PhysicalSize::new(w_phys, h_phys));
                let _ = menu_wv.set_bounds(Rect {
                    position: LogicalPosition::new(0.0, 0.0).into(),
                    size: LogicalSize::new(MENU_POPUP_WIDTH, clamped).into(),
                });
            }
        }
    }

    pub fn set_browser_menu_open(
        &self,
        app: &AppHandle,
        open: bool,
        anchor_right: Option<f64>,
        anchor_top: Option<f64>,
    ) -> bool {
        if !open {
            self.close_browser_menu(app);
            return false;
        }

        let (Some(main_win), Some(menu_win), Some(menu_wv)) = (
            app.get_window("main"),
            app.get_window("menu"),
            app.get_webview("menu"),
        ) else {
            return false;
        };

        let scale = main_win.scale_factor().unwrap_or(1.0);
        let Ok(inner_pos) = main_win.inner_position() else {
            return false;
        };
        let Ok(inner_size) = main_win.inner_size() else {
            return false;
        };

        let h_log = {
            let mut m = self.menu.write();
            m.open = true;
            m.opened_at = Some(Instant::now());
            m.height
        };

        let right_pad = anchor_right.unwrap_or(10.0).max(4.0);
        let top_off = anchor_top.unwrap_or(46.0).max(36.0);

        let w_phys = (MENU_POPUP_WIDTH * scale).round() as u32;
        let h_phys = (h_log * scale).round() as u32;
        let x_phys = inner_pos.x + (inner_size.width as i32)
            - (w_phys as i32)
            - (right_pad * scale).round() as i32;
        let y_phys = inner_pos.y + (top_off * scale).round() as i32;

        let _ = menu_win.set_size(PhysicalSize::new(w_phys, h_phys));
        let _ = menu_win.set_position(PhysicalPosition::new(x_phys, y_phys));
        let _ = menu_wv.set_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(MENU_POPUP_WIDTH, h_log).into(),
        });
        let _ = menu_win.show();
        let _ = menu_win.set_focus();
        let _ = menu_wv.set_focus();
        let _ = app.emit("browser-menu-state", true);
        true
    }

    pub fn close_browser_menu(&self, app: &AppHandle) {
        let was_open = {
            let mut m = self.menu.write();
            let prev = m.open;
            m.open = false;
            m.opened_at = None;
            prev
        };
        if let Some(menu_win) = app.get_window("menu") {
            let _ = menu_win.hide();
        }
        if was_open {
            let _ = app.emit("browser-menu-state", false);
        }
    }

    pub fn on_menu_focus_lost(&self, app: &AppHandle) {
        let should_close = {
            let mut m = self.menu.write();
            if !m.open {
                false
            } else if m
                .opened_at
                .map(|t| t.elapsed() < Duration::from_millis(180))
                .unwrap_or(false)
            {
                false
            } else {
                m.open = false;
                m.opened_at = None;
                true
            }
        };
        if should_close {
            if let Some(menu_win) = app.get_window("menu") {
                let _ = menu_win.hide();
            }
            let _ = app.emit("browser-menu-state", false);
        }
    }

    pub fn set_layout(
        &self,
        app: &AppHandle,
        top_inset: Option<f64>,
        left_inset: Option<f64>,
        right_inset: Option<f64>,
        hide_content: Option<bool>,
    ) {
        {
            let mut l = self.layout.write();
            if let Some(t) = top_inset {
                l.top_inset = t.max(36.0);
            }
            if let Some(li) = left_inset {
                l.left_inset = li.max(0.0);
            }
            if let Some(r) = right_inset {
                l.right_inset = r.max(0.0);
            }
            if let Some(h) = hide_content {
                l.hide_content = h;
            }
        }
        self.sync_child_tabs_only(app);
    }

    pub fn sync_webviews(&self, app: &AppHandle) {
        let Some(window) = app.get_window("main") else {
            return;
        };
        let scale = window.scale_factor().unwrap_or(1.0);
        let Ok(inner) = window.inner_size() else {
            return;
        };
        let win_w = inner.width as f64 / scale;
        let win_h = inner.height as f64 / scale;

        if let Some(chrome) = app.get_webview("chrome") {
            let _ = chrome.set_bounds(Rect {
                position: LogicalPosition::new(0.0, 0.0).into(),
                size: LogicalSize::new(win_w.max(1.0), win_h.max(1.0)).into(),
            });
        }
        self.sync_child_tabs_with_size(app, win_w, win_h);
    }

    fn sync_child_tabs_only(&self, app: &AppHandle) {
        let Some(window) = app.get_window("main") else {
            return;
        };
        let scale = window.scale_factor().unwrap_or(1.0);
        let Ok(inner) = window.inner_size() else {
            return;
        };
        let win_w = inner.width as f64 / scale;
        let win_h = inner.height as f64 / scale;
        self.sync_child_tabs_with_size(app, win_w, win_h);
    }

    fn sync_child_tabs_with_size(&self, app: &AppHandle, win_w: f64, win_h: f64) {
        let layout = *self.layout.read();
        let active_id = self.active_id.read().clone();
        let tabs = self.tabs.read().clone();

        let content_w = (win_w - layout.left_inset - layout.right_inset).max(120.0);
        let content_h = (win_h - layout.top_inset).max(120.0);

        for tab in tabs {
            if tab.is_internal {
                continue;
            }
            if let Some(wv) = app.get_webview(&tab.id) {
                let should_show = !layout.hide_content && active_id.as_deref() == Some(&tab.id);
                if should_show {
                    let _ = wv.set_bounds(Rect {
                        position: LogicalPosition::new(layout.left_inset, layout.top_inset).into(),
                        size: LogicalSize::new(content_w, content_h).into(),
                    });
                    let _ = wv.show();
                } else {
                    let _ = wv.hide();
                }
            }
        }
    }

    pub fn resolve_input_url(&self, input: &str) -> String {
        let trimmed = input.trim();
        if trimmed.is_empty() || trimmed == "cbt://home" {
            return "cbt://home".to_string();
        }
        if trimmed == "cbt://settings" || trimmed == "chrome://settings" {
            return "cbt://settings".to_string();
        }
        if trimmed == "cbt://history" || trimmed == "chrome://history" {
            return "cbt://history".to_string();
        }
        if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            return trimmed.to_string();
        }
        let looks_like_host = !trimmed.contains(' ')
            && (trimmed.starts_with("localhost")
                || trimmed.starts_with("127.0.0.1")
                || trimmed.contains('.'));
        if looks_like_host {
            let scheme = if trimmed.starts_with("localhost") || trimmed.starts_with("127.0.0.1") {
                "http"
            } else {
                "https"
            };
            return format!("{scheme}://{trimmed}");
        }
        let encoded = urlencoding_query(trimmed);
        match self.prefs.settings().search_engine.as_str() {
            "bing" => format!("https://www.bing.com/search?q={encoded}"),
            "duckduckgo" => format!("https://duckduckgo.com/?q={encoded}"),
            _ => format!("https://www.google.com/search?q={encoded}"),
        }
    }

    pub fn create_tab(
        self: &Arc<Self>,
        app: &AppHandle,
        raw_url: Option<String>,
        activate: bool,
    ) -> Result<TabInfo, String> {
        let resolved = match raw_url {
            Some(u) if !u.trim().is_empty() => self.resolve_input_url(&u),
            _ => "cbt://home".to_string(),
        };

        // Focus existing singleton internal tab for Settings or History
        if (resolved == "cbt://settings" || resolved == "cbt://history") && activate {
            if let Some(existing) = self
                .tabs
                .read()
                .iter()
                .find(|t| t.url == resolved)
                .cloned()
            {
                let _ = self.activate_tab(app, &existing.id);
                return Ok(existing);
            }
        }

        let tab_id = format!(
            "tab-{}",
            Uuid::new_v4().to_string().split('-').next().unwrap_or("0")
        );
        let is_internal = resolved.starts_with("cbt://");
        let title = if is_internal {
            internal_tab_title(&resolved)
        } else {
            host_or_url(&resolved)
        };
        let default_zoom = self.prefs.settings().default_zoom;

        let info = TabInfo {
            id: tab_id.clone(),
            title,
            url: resolved.clone(),
            is_internal,
            loading: !is_internal,
            active: activate,
            zoom: default_zoom,
        };

        self.tabs.write().push(info.clone());
        if activate || self.active_id.read().is_none() {
            *self.active_id.write() = Some(tab_id.clone());
        }

        if !is_internal {
            self.spawn_child_webview(app, &tab_id, &resolved, default_zoom)?;
        }

        self.sync_webviews(app);
        self.emit_tabs(app);
        Ok(info)
    }

    pub fn navigate_active(
        self: &Arc<Self>,
        app: &AppHandle,
        raw_input: &str,
    ) -> Result<TabInfo, String> {
        let Some(active_id) = self.active_id.read().clone() else {
            return self.create_tab(app, Some(raw_input.to_string()), true);
        };
        self.navigate_tab(app, &active_id, raw_input)
    }

    pub fn navigate_tab(
        self: &Arc<Self>,
        app: &AppHandle,
        tab_id: &str,
        raw_input: &str,
    ) -> Result<TabInfo, String> {
        let resolved = self.resolve_input_url(raw_input);
        let is_internal = resolved.starts_with("cbt://");

        let updated = {
            let mut tabs = self.tabs.write();
            let tab = tabs
                .iter_mut()
                .find(|t| t.id == tab_id)
                .ok_or_else(|| "Tab tidak ditemukan.".to_string())?;
            tab.url = resolved.clone();
            tab.is_internal = is_internal;
            tab.loading = !is_internal;
            tab.title = if is_internal {
                internal_tab_title(&resolved)
            } else {
                host_or_url(&resolved)
            };
            tab.clone()
        };

        if is_internal {
            if let Some(wv) = app.get_webview(tab_id) {
                let _ = wv.hide();
            }
        } else if let Some(wv) = app.get_webview(tab_id) {
            let parsed = Url::parse(&resolved).map_err(|e| format!("URL tidak valid: {e}"))?;
            wv.navigate(parsed).map_err(|e| e.to_string())?;
            let _ = wv.set_zoom(updated.zoom);
        } else {
            self.spawn_child_webview(app, tab_id, &resolved, updated.zoom)?;
        }

        self.sync_webviews(app);
        self.emit_tabs(app);
        Ok(updated)
    }

    pub fn activate_tab(&self, app: &AppHandle, tab_id: &str) -> Result<(), String> {
        if !self.tabs.read().iter().any(|t| t.id == tab_id) {
            return Err("Tab tidak ditemukan.".into());
        }
        *self.active_id.write() = Some(tab_id.to_string());
        self.sync_webviews(app);
        self.emit_tabs(app);
        Ok(())
    }

    pub fn close_tab(self: &Arc<Self>, app: &AppHandle, tab_id: &str) -> Result<(), String> {
        if let Some(wv) = app.get_webview(tab_id) {
            let _ = wv.close();
        }
        let next_active = {
            let mut tabs = self.tabs.write();
            let idx = tabs.iter().position(|t| t.id == tab_id);
            if let Some(i) = idx {
                tabs.remove(i);
            }
            let current = self.active_id.read().clone();
            if current.as_deref() == Some(tab_id) {
                if tabs.is_empty() {
                    None
                } else {
                    let pick = idx.unwrap_or(0).min(tabs.len() - 1);
                    Some(tabs[pick].id.clone())
                }
            } else {
                current
            }
        };
        *self.active_id.write() = next_active.clone();

        if next_active.is_none() {
            let _ = self.create_tab(app, Some("cbt://home".into()), true);
            return Ok(());
        }
        self.sync_webviews(app);
        self.emit_tabs(app);
        Ok(())
    }

    pub fn go_back(&self, app: &AppHandle) -> Result<(), String> {
        if let Some(wv) = self.active_external_webview(app) {
            wv.eval("window.history.back()").map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn go_forward(&self, app: &AppHandle) -> Result<(), String> {
        if let Some(wv) = self.active_external_webview(app) {
            wv.eval("window.history.forward()")
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn reload_active(&self, app: &AppHandle) -> Result<(), String> {
        if let Some(wv) = self.active_external_webview(app) {
            wv.reload().map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn set_active_tab_zoom(&self, app: &AppHandle, zoom: f64) -> Result<f64, String> {
        let clamped = (zoom * 100.0).round() / 100.0;
        let clamped = clamped.clamp(0.75, 1.75);
        let Some(active_id) = self.active_id.read().clone() else {
            return Ok(clamped);
        };
        {
            let mut tabs = self.tabs.write();
            if let Some(t) = tabs.iter_mut().find(|t| t.id == active_id) {
                t.zoom = clamped;
            }
        }
        if let Some(wv) = app.get_webview(&active_id) {
            let _ = wv.set_zoom(clamped);
        }
        self.emit_tabs(app);
        Ok(clamped)
    }

    pub fn apply_default_zoom_to_all(&self, app: &AppHandle, zoom: f64) {
        let clamped = zoom.clamp(0.75, 1.5);
        let ids: Vec<String> = {
            let mut tabs = self.tabs.write();
            for t in tabs.iter_mut() {
                t.zoom = clamped;
            }
            tabs.iter()
                .filter(|t| !t.is_internal)
                .map(|t| t.id.clone())
                .collect()
        };
        for id in ids {
            if let Some(wv) = app.get_webview(&id) {
                let _ = wv.set_zoom(clamped);
            }
        }
        self.emit_tabs(app);
    }

    /// Clears Disk Cache, CacheStorage, IndexedDB, ServiceWorkers, and WebSQL without removing Cookies.
    pub fn clear_site_cache(&self, app: &AppHandle, reload_active: bool) -> Result<String, String> {
        let ext_ids: Vec<String> = self
            .tabs
            .read()
            .iter()
            .filter(|t| !t.is_internal)
            .map(|t| t.id.clone())
            .collect();

        let mut cleared_via_engine = false;
        for tid in &ext_ids {
            if let Some(wv) = app.get_webview(tid) {
                clear_webview2_site_cache_keep_cookies(&wv);
                cleared_via_engine = true;
            }
        }

        if !cleared_via_engine {
            let default_dir = browser_webview_profile_dir()
                .join("EBWebView")
                .join("Default");
            for sub in [
                "Cache",
                "Code Cache",
                "GPUCache",
                "IndexedDB",
                "Service Worker",
                "CacheStorage",
            ] {
                let target = default_dir.join(sub);
                if target.exists() {
                    let _ = std::fs::remove_dir_all(&target);
                }
            }
        }

        if reload_active {
            let _ = self.reload_active(app);
        }
        Ok("Cache, IndexedDB, dan Service Worker berhasil dibersihkan tanpa menghapus login akun.".to_string())
    }

    /// Clears all browsing data including Cookies (logs out of Google and all websites).
    pub fn clear_all_browsing_data(&self, app: &AppHandle) -> Result<String, String> {
        let ext_ids: Vec<String> = self
            .tabs
            .read()
            .iter()
            .filter(|t| !t.is_internal)
            .map(|t| t.id.clone())
            .collect();

        let mut cleared_via_engine = false;
        for tid in &ext_ids {
            if let Some(wv) = app.get_webview(tid) {
                let _ = wv.clear_all_browsing_data();
                cleared_via_engine = true;
            }
        }

        if !cleared_via_engine {
            let eb_dir = browser_webview_profile_dir().join("EBWebView");
            if eb_dir.exists() {
                let _ = std::fs::remove_dir_all(&eb_dir);
            }
        }

        let _ = self.reload_active(app);
        Ok("Seluruh data browser dan cookie login web berhasil dihapus.".to_string())
    }

    fn active_external_webview(&self, app: &AppHandle) -> Option<Webview> {
        let active_id = self.active_id.read().clone()?;
        let is_internal = self
            .tabs
            .read()
            .iter()
            .find(|t| t.id == active_id)
            .map(|t| t.is_internal)
            .unwrap_or(true);
        if is_internal {
            return None;
        }
        app.get_webview(&active_id)
    }

    fn spawn_child_webview(
        self: &Arc<Self>,
        app: &AppHandle,
        tab_id: &str,
        url_str: &str,
        initial_zoom: f64,
    ) -> Result<(), String> {
        let window = app
            .get_window("main")
            .ok_or_else(|| "Jendela utama tidak ditemukan.".to_string())?;
        let parsed = Url::parse(url_str).map_err(|e| format!("URL tidak valid: {e}"))?;

        let scale = window.scale_factor().unwrap_or(1.0);
        let inner = window.inner_size().map_err(|e| e.to_string())?;
        let win_w = inner.width as f64 / scale;
        let win_h = inner.height as f64 / scale;
        let layout = *self.layout.read();

        let mgr_title = Arc::clone(self);
        let app_title = app.clone();
        let tid_title = tab_id.to_string();

        let mgr_nav = Arc::clone(self);
        let app_nav = app.clone();
        let tid_nav = tab_id.to_string();

        let mgr_load = Arc::clone(self);
        let app_load = app.clone();
        let tid_load = tab_id.to_string();

        let mgr_new = Arc::clone(self);
        let app_new = app.clone();

        let blank_url = Url::parse("about:blank").expect("valid about:blank");
        let builder = WebviewBuilder::new(tab_id, WebviewUrl::External(blank_url))
            .data_directory(browser_webview_profile_dir())
            .scroll_bar_style(ScrollBarStyle::FluentOverlay)
            .zoom_hotkeys_enabled(true)
            .on_document_title_changed(move |_wv, title| {
                let mut record_pair: Option<(String, String)> = None;
                {
                    let mut tabs = mgr_title.tabs.write();
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == tid_title) {
                        if !title.trim().is_empty() {
                            t.title = title.clone();
                        }
                        t.loading = false;
                        record_pair = Some((t.title.clone(), t.url.clone()));
                    }
                }
                if let Some((ttl, u)) = record_pair {
                    mgr_title.prefs.record_history(&ttl, &u);
                    mgr_title.emit_history(&app_title);
                }
                mgr_title.emit_tabs(&app_title);
            })
            .on_page_load(move |wv, payload| {
                let settings = mgr_load.prefs.settings();
                let effective = mgr_load.effective_theme(&app_load);
                let force_dark = effective == "dark" && settings.force_dark_web;
                apply_webview2_color_scheme(&wv, &settings.theme_mode, force_dark, false);

                let mut finished_pair: Option<(String, String)> = None;
                {
                    let mut tabs = mgr_load.tabs.write();
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == tid_load) {
                        let u = payload.url().as_str().to_string();
                        if u.starts_with("http://") || u.starts_with("https://") {
                            t.url = u;
                        }
                        let is_started = matches!(payload.event(), PageLoadEvent::Started);
                        t.loading = is_started;
                        if !is_started {
                            finished_pair = Some((t.title.clone(), t.url.clone()));
                        }
                    }
                }
                if let Some((ttl, u)) = finished_pair {
                    mgr_load.prefs.record_history(&ttl, &u);
                    mgr_load.emit_history(&app_load);
                }
                mgr_load.emit_tabs(&app_load);
            })
            .on_navigation(move |url| {
                let u = url.as_str().to_string();
                if u.starts_with("http://") || u.starts_with("https://") {
                    let mut tabs = mgr_nav.tabs.write();
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == tid_nav) {
                        if t.url != u {
                            t.url = u;
                            t.loading = true;
                        }
                    }
                    drop(tabs);
                    mgr_nav.emit_tabs(&app_nav);
                }
                true
            })
            .on_new_window(move |url, _features| {
                let mgr_c = Arc::clone(&mgr_new);
                let app_c = app_new.clone();
                let target = url.to_string();
                tauri::async_runtime::spawn(async move {
                    let _ = mgr_c.create_tab(&app_c, Some(target), true);
                });
                NewWindowResponse::Deny
            });

        let wv = window
            .add_child(
                builder,
                LogicalPosition::new(layout.left_inset, layout.top_inset),
                LogicalSize::new(
                    (win_w - layout.left_inset - layout.right_inset).max(120.0),
                    (win_h - layout.top_inset).max(120.0),
                ),
            )
            .map_err(|e| format!("Gagal membuka tab browser WebView2: {e}"))?;

        let settings = self.prefs.settings();
        let force_dark = self.effective_theme(app) == "dark" && settings.force_dark_web;
        init_clean_external_webview_and_navigate(
            &wv,
            &settings.theme_mode,
            force_dark,
            parsed.as_str(),
        );
        if (initial_zoom - 1.0).abs() > 0.01 {
            let _ = wv.set_zoom(initial_zoom);
        }

        Ok(())
    }
}

#[cfg(windows)]
fn init_clean_external_webview_and_navigate(
    wv: &Webview,
    mode: &str,
    force_auto_dark: bool,
    target_url: &str,
) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_13, COREWEBVIEW2_PREFERRED_COLOR_SCHEME_AUTO,
        COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK, COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT,
    };
    use webview2_com::{
        AddScriptToExecuteOnDocumentCreatedCompletedHandler,
        CallDevToolsProtocolMethodCompletedHandler,
    };
    use windows_core::{w, Interface, HSTRING};

    let scheme = match mode {
        "dark" => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK,
        "light" => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT,
        _ => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_AUTO,
    };
    let url_owned = target_url.to_string();

    let _ = wv.with_webview(move |platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            if let Ok(w13) = core.cast::<ICoreWebView2_13>() {
                if let Ok(profile) = w13.Profile() {
                    let _ = profile.SetPreferredColorScheme(scheme);
                }
            }
            let cdp_params = if force_auto_dark {
                w!(r#"{"enabled":true}"#)
            } else {
                w!(r#"{}"#)
            };
            let cdp_handler =
                CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(())));
            let _ = core.CallDevToolsProtocolMethod(
                w!("Emulation.setAutoDarkModeOverride"),
                cdp_params,
                &cdp_handler,
            );

            // External browser tabs do not use Tauri IPC. Removing wry/Tauri's document-created
            // scripts prevents `Object.defineProperty(window, 'ipc', ...)` from colliding with
            // Google Forms Closure Compiler's top-level `ipc` identifier (`SyntaxError`).
            let core_cb = core.clone();
            let nav_url = url_owned.clone();
            let handler = AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(
                move |_res, id_str: String| {
                    let max_id = id_str.trim().parse::<u32>().unwrap_or(32).min(128);
                    for i in 0..=max_id {
                        let s = HSTRING::from(i.to_string());
                        let _ = core_cb.RemoveScriptToExecuteOnDocumentCreated(&s);
                    }
                    if !id_str.is_empty() {
                        let _ = core_cb
                            .RemoveScriptToExecuteOnDocumentCreated(&HSTRING::from(id_str));
                    }
                    let _ = core_cb.Navigate(&HSTRING::from(nav_url.as_str()));
                    Ok(())
                },
            ));
            if core
                .AddScriptToExecuteOnDocumentCreated(w!(""), &handler)
                .is_err()
            {
                for i in 0..=32u32 {
                    let s = HSTRING::from(i.to_string());
                    let _ = core.RemoveScriptToExecuteOnDocumentCreated(&s);
                }
                let _ = core.Navigate(&HSTRING::from(url_owned.as_str()));
            }
        }
    });
}

#[cfg(not(windows))]
fn init_clean_external_webview_and_navigate(
    wv: &Webview,
    _mode: &str,
    _force_auto_dark: bool,
    target_url: &str,
) {
    if let Ok(parsed) = Url::parse(target_url) {
        let _ = wv.navigate(parsed);
    }
}

fn is_safe_theme_reload_url(raw: &str) -> bool {
    let Ok(u) = Url::parse(raw) else {
        return false;
    };
    let host = u.host_str().unwrap_or("").to_ascii_lowercase();
    let path = u.path();
    let is_google_search =
        (host == "www.google.com" || host == "google.com" || host.starts_with("www.google."))
            && (path == "/" || path == "/webhp" || path == "/search");
    let is_bing_or_ddg = host.ends_with("bing.com") || host.ends_with("duckduckgo.com");
    is_google_search || is_bing_or_ddg
}

#[cfg(windows)]
fn apply_webview2_color_scheme(
    wv: &Webview,
    mode: &str,
    force_auto_dark: bool,
    reload_after: bool,
) {
    use webview2_com::CallDevToolsProtocolMethodCompletedHandler;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_13, COREWEBVIEW2_PREFERRED_COLOR_SCHEME_AUTO,
        COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK, COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT,
    };
    use windows_core::{w, Interface};

    let scheme = match mode {
        "dark" => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK,
        "light" => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT,
        _ => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_AUTO,
    };
    let _ = wv.with_webview(move |platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            if let Ok(w13) = core.cast::<ICoreWebView2_13>() {
                if let Ok(profile) = w13.Profile() {
                    let _ = profile.SetPreferredColorScheme(scheme);
                }
            }
            let cdp_params = if force_auto_dark {
                w!(r#"{"enabled":true}"#)
            } else {
                w!(r#"{}"#)
            };
            let handler =
                CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(())));
            let _ = core.CallDevToolsProtocolMethod(
                w!("Emulation.setAutoDarkModeOverride"),
                cdp_params,
                &handler,
            );
            if reload_after {
                let _ = core.Reload();
            }
        }
    });
}

#[cfg(not(windows))]
fn apply_webview2_color_scheme(
    _wv: &Webview,
    _mode: &str,
    _force_auto_dark: bool,
    _reload_after: bool,
) {
}

#[cfg(windows)]
fn clear_webview2_site_cache_keep_cookies(wv: &Webview) {
    use webview2_com::ClearBrowsingDataCompletedHandler;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2Profile2, ICoreWebView2_13, COREWEBVIEW2_BROWSING_DATA_KINDS,
        COREWEBVIEW2_BROWSING_DATA_KINDS_CACHE_STORAGE,
        COREWEBVIEW2_BROWSING_DATA_KINDS_DISK_CACHE,
        COREWEBVIEW2_BROWSING_DATA_KINDS_FILE_SYSTEMS,
        COREWEBVIEW2_BROWSING_DATA_KINDS_INDEXED_DB,
        COREWEBVIEW2_BROWSING_DATA_KINDS_SERVICE_WORKERS,
        COREWEBVIEW2_BROWSING_DATA_KINDS_WEB_SQL,
    };
    use windows_core::Interface;

    let kinds = COREWEBVIEW2_BROWSING_DATA_KINDS(
        COREWEBVIEW2_BROWSING_DATA_KINDS_DISK_CACHE.0
            | COREWEBVIEW2_BROWSING_DATA_KINDS_CACHE_STORAGE.0
            | COREWEBVIEW2_BROWSING_DATA_KINDS_INDEXED_DB.0
            | COREWEBVIEW2_BROWSING_DATA_KINDS_SERVICE_WORKERS.0
            | COREWEBVIEW2_BROWSING_DATA_KINDS_WEB_SQL.0
            | COREWEBVIEW2_BROWSING_DATA_KINDS_FILE_SYSTEMS.0,
    );
    let _ = wv.with_webview(move |platform_wv| unsafe {
        if let Ok(core) = platform_wv.controller().CoreWebView2() {
            if let Ok(w13) = core.cast::<ICoreWebView2_13>() {
                if let Ok(profile) = w13.Profile() {
                    if let Ok(p2) = profile.cast::<ICoreWebView2Profile2>() {
                        let handler =
                            ClearBrowsingDataCompletedHandler::create(Box::new(|_| Ok(())));
                        let _ = p2.ClearBrowsingData(kinds, &handler);
                    }
                }
            }
        }
    });
}

#[cfg(not(windows))]
fn clear_webview2_site_cache_keep_cookies(_wv: &Webview) {}

fn internal_tab_title(url: &str) -> String {
    match url {
        "cbt://settings" => "Setelan".to_string(),
        "cbt://history" => "Riwayat".to_string(),
        _ => "Beranda Guru".to_string(),
    }
}

fn host_or_url(raw: &str) -> String {
    Url::parse(raw)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_string()))
        .unwrap_or_else(|| raw.to_string())
}

fn urlencoding_query(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() * 2);
    for b in raw.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

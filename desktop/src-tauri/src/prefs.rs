use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

pub fn app_config_dir() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("exambat-teacher");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn ui_webview_profile_dir() -> PathBuf {
    let dir = app_config_dir().join("ui-webview2");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn browser_webview_profile_dir() -> PathBuf {
    let dir = app_config_dir().join("browser-webview2");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn downloads_dir() -> PathBuf {
    dirs::download_dir().unwrap_or_else(|| app_config_dir().join("downloads"))
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BrowserSettings {
    /// "light" | "dark" | "system"
    pub theme_mode: String,
    /// Applies Chromium Auto Dark Mode to light-only websites (Google Drive, Google Forms, etc.) when dark theme is active
    pub force_dark_web: bool,
    /// Collapses the left vertical bookmarks/tabs sidebar into a compact 54px icon rail
    pub left_rail_compact: bool,
    /// 0.8 ..= 1.5
    pub default_zoom: f64,
    pub show_bookmarks_bar: bool,
    /// "google" | "bing" | "duckduckgo"
    pub search_engine: String,
    pub sound_alerts: bool,
    /// 4 | 6 | 8
    pub default_pin_digits: usize,
}

impl Default for BrowserSettings {
    fn default() -> Self {
        Self {
            theme_mode: "light".to_string(),
            force_dark_web: true,
            left_rail_compact: false,
            default_zoom: 1.0,
            show_bookmarks_bar: true,
            search_engine: "google".to_string(),
            sound_alerts: true,
            default_pin_digits: 6,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookmarkItem {
    pub id: String,
    pub title: String,
    pub url: String,
    pub created_at_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: String,
    pub title: String,
    pub url: String,
    pub visited_at_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrefsSnapshot {
    pub settings: BrowserSettings,
    pub effective_theme: String,
    pub bookmarks: Vec<BookmarkItem>,
    pub history: Vec<HistoryEntry>,
}

pub struct PrefsStore {
    settings: RwLock<BrowserSettings>,
    bookmarks: RwLock<Vec<BookmarkItem>>,
    history: RwLock<Vec<HistoryEntry>>,
}

impl PrefsStore {
    pub fn load() -> Self {
        let settings_path = app_config_dir().join("settings.json");
        let bookmarks_path = app_config_dir().join("bookmarks.json");
        let history_path = app_config_dir().join("history.json");

        let settings: BrowserSettings = std::fs::read_to_string(&settings_path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

        let bookmarks: Vec<BookmarkItem> = if bookmarks_path.exists() {
            std::fs::read_to_string(&bookmarks_path)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default()
        } else {
            let seeded = Self::default_bookmarks();
            let _ = Self::write_json(&bookmarks_path, &seeded);
            seeded
        };

        let history: Vec<HistoryEntry> = std::fs::read_to_string(&history_path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

        Self {
            settings: RwLock::new(Self::sanitize_settings(settings)),
            bookmarks: RwLock::new(bookmarks),
            history: RwLock::new(history),
        }
    }

    fn default_bookmarks() -> Vec<BookmarkItem> {
        let ts = now_ms();
        vec![
            BookmarkItem {
                id: "bm-gforms".to_string(),
                title: "Google Forms".to_string(),
                url: "https://docs.google.com/forms/".to_string(),
                created_at_ms: ts,
            },
            BookmarkItem {
                id: "bm-gdrive".to_string(),
                title: "Google Drive".to_string(),
                url: "https://drive.google.com/".to_string(),
                created_at_ms: ts,
            },
            BookmarkItem {
                id: "bm-gsearch".to_string(),
                title: "Google Search".to_string(),
                url: "https://www.google.com/".to_string(),
                created_at_ms: ts,
            },
        ]
    }

    fn sanitize_settings(mut s: BrowserSettings) -> BrowserSettings {
        if !matches!(s.theme_mode.as_str(), "light" | "dark" | "system") {
            s.theme_mode = "light".to_string();
        }
        s.default_zoom = s.default_zoom.clamp(0.75, 1.5);
        if !matches!(s.search_engine.as_str(), "google" | "bing" | "duckduckgo") {
            s.search_engine = "google".to_string();
        }
        if !matches!(s.default_pin_digits, 4 | 6 | 8) {
            s.default_pin_digits = 6;
        }
        s
    }

    fn write_json<T: Serialize>(path: &PathBuf, val: &T) -> Result<(), String> {
        let json = serde_json::to_string_pretty(val).map_err(|e| e.to_string())?;
        std::fs::write(path, json).map_err(|e| e.to_string())
    }

    pub fn settings(&self) -> BrowserSettings {
        self.settings.read().clone()
    }

    pub fn update_settings(&self, next: BrowserSettings) -> BrowserSettings {
        let clean = Self::sanitize_settings(next);
        *self.settings.write() = clean.clone();
        let _ = Self::write_json(&app_config_dir().join("settings.json"), &clean);
        clean
    }

    pub fn bookmarks(&self) -> Vec<BookmarkItem> {
        self.bookmarks.read().clone()
    }

    pub fn toggle_bookmark(&self, title: String, url: String) -> (bool, Vec<BookmarkItem>) {
        let norm = url.trim().to_string();
        let mut list = self.bookmarks.write();
        let added = if let Some(idx) = list.iter().position(|b| b.url == norm) {
            list.remove(idx);
            false
        } else {
            let clean_title = if title.trim().is_empty() {
                norm.clone()
            } else {
                title.trim().chars().take(48).collect()
            };
            list.push(BookmarkItem {
                id: format!(
                    "bm-{}",
                    Uuid::new_v4().to_string().split('-').next().unwrap_or("1")
                ),
                title: clean_title,
                url: norm,
                created_at_ms: now_ms(),
            });
            true
        };
        let cloned = list.clone();
        let _ = Self::write_json(&app_config_dir().join("bookmarks.json"), &cloned);
        (added, cloned)
    }

    pub fn remove_bookmark(&self, id: &str) -> Vec<BookmarkItem> {
        let mut list = self.bookmarks.write();
        list.retain(|b| b.id != id);
        let cloned = list.clone();
        let _ = Self::write_json(&app_config_dir().join("bookmarks.json"), &cloned);
        cloned
    }

    pub fn history(&self) -> Vec<HistoryEntry> {
        self.history.read().clone()
    }

    pub fn record_history(&self, title: &str, url: &str) {
        let trimmed_url = url.trim();
        if !trimmed_url.starts_with("http://") && !trimmed_url.starts_with("https://") {
            return;
        }
        let clean_title = if title.trim().is_empty() {
            trimmed_url.to_string()
        } else {
            title.trim().chars().take(120).collect()
        };
        let ts = now_ms();

        let mut list = self.history.write();
        if let Some(first) = list.first_mut() {
            if first.url == trimmed_url && ts.saturating_sub(first.visited_at_ms) < 25_000 {
                first.title = clean_title;
                first.visited_at_ms = ts;
                let cloned = list.clone();
                let _ = Self::write_json(&app_config_dir().join("history.json"), &cloned);
                return;
            }
        }

        list.insert(
            0,
            HistoryEntry {
                id: format!(
                    "h-{}",
                    Uuid::new_v4().to_string().split('-').next().unwrap_or("1")
                ),
                title: clean_title,
                url: trimmed_url.to_string(),
                visited_at_ms: ts,
            },
        );
        if list.len() > 300 {
            list.truncate(300);
        }
        let cloned = list.clone();
        let _ = Self::write_json(&app_config_dir().join("history.json"), &cloned);
    }

    pub fn delete_history_item(&self, id: &str) -> Vec<HistoryEntry> {
        let mut list = self.history.write();
        list.retain(|h| h.id != id);
        let cloned = list.clone();
        let _ = Self::write_json(&app_config_dir().join("history.json"), &cloned);
        cloned
    }

    pub fn clear_history(&self) -> Vec<HistoryEntry> {
        let mut list = self.history.write();
        list.clear();
        let _ = Self::write_json(&app_config_dir().join("history.json"), &Vec::<HistoryEntry>::new());
        Vec::new()
    }
}

pub mod qr_svg;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use url::Url;

pub const PROTOCOL_VERSION: u8 = 1;
pub const CBT_SESSION_TYPE: &str = "cbt-session";
pub const CBT_EXIT_TYPE: &str = "cbt-exit";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SessionQrPayload {
    pub r#type: String,
    pub v: u8,
    pub sid: String,
    pub title: String,
    pub url: String,
    pub ws: String,
    pub pin_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ExitQrPayload {
    pub r#type: String,
    pub sid: String,
    pub pin: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "mode", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ParsedLaunchTarget {
    Managed {
        sid: String,
        title: String,
        url: String,
        ws: String,
        pin_hash: String,
    },
    Standalone {
        url: String,
    },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StudentState {
    Working,
    Submitted,
    ExitRequested,
    Violation,
    ExitedApproved,
    ExitedOfflinePin,
    Disconnected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudentRecord {
    pub client_id: String,
    pub name: String,
    pub absen: String,
    pub state: StudentState,
    pub violations: u32,
    pub last_violation_reason: Option<String>,
    pub form_submitted: bool,
    pub joined_at_ms: u64,
    pub last_seen_ms: u64,
    pub connected: bool,
}

/// Messages sent from Student Android APK -> Teacher Desktop Server over LAN WebSocket.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    Join {
        sid: String,
        client_id: String,
        name: String,
        absen: String,
    },
    Heartbeat {
        client_id: String,
    },
    Violation {
        client_id: String,
        reason: String,
        count: u32,
    },
    RequestExit {
        client_id: String,
        form_submitted: bool,
    },
    FormSubmitted {
        client_id: String,
    },
    ExitedOffline {
        client_id: String,
    },
}

/// Messages sent from Teacher Desktop Server -> Student Android APK over LAN WebSocket.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    Joined {
        sid: String,
        session_title: String,
    },
    ExitApproved {
        reason: String,
    },
    ExitDenied {
        reason: String,
    },
    SessionClosed {
        reason: String,
    },
    Error {
        message: String,
    },
}

/// Compute SHA-256 hex digest of "<sid>:<pin>" so QR payloads never expose the raw PIN.
pub fn compute_pin_hash(sid: &str, pin: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(sid.trim().as_bytes());
    hasher.update(b":");
    hasher.update(pin.trim().as_bytes());
    hex::encode(hasher.finalize())
}

/// Constant-time-style equality check for offline PIN verification.
pub fn verify_pin(sid: &str, candidate_pin: &str, expected_hash: &str) -> bool {
    let clean_pin = candidate_pin.trim();
    let expected = expected_hash.trim();
    if clean_pin.is_empty() || expected.len() != 64 {
        return false;
    }
    let computed = compute_pin_hash(sid, clean_pin);
    if computed.len() != expected.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in computed.as_bytes().iter().zip(expected.as_bytes().iter()) {
        diff |= a ^ b;
    }
    diff == 0
}

pub fn build_session_qr_json(
    sid: &str,
    title: &str,
    exam_url: &str,
    ws_url: &str,
    exit_pin: &str,
) -> Result<String, String> {
    let normalized = normalize_exam_url(exam_url)?;
    let payload = SessionQrPayload {
        r#type: CBT_SESSION_TYPE.to_string(),
        v: PROTOCOL_VERSION,
        sid: sid.trim().to_string(),
        title: title.trim().to_string(),
        url: normalized,
        ws: ws_url.trim().to_string(),
        pin_hash: compute_pin_hash(sid, exit_pin),
    };
    serde_json::to_string(&payload).map_err(|e| format!("Gagal menyerialisasi payload QR: {e}"))
}

pub fn build_exit_qr_json(sid: &str, exit_pin: &str) -> Result<String, String> {
    let payload = ExitQrPayload {
        r#type: CBT_EXIT_TYPE.to_string(),
        sid: sid.trim().to_string(),
        pin: exit_pin.trim().to_string(),
    };
    serde_json::to_string(&payload).map_err(|e| format!("Gagal menyerialisasi QR keluar: {e}"))
}

/// Parse an offline Exit QR or raw PIN string and verify against active session.
pub fn verify_exit_input(sid: &str, raw_input: &str, expected_hash: &str) -> bool {
    let trimmed = raw_input.trim();
    if trimmed.starts_with('{') {
        if let Ok(exit_qr) = serde_json::from_str::<ExitQrPayload>(trimmed) {
            if exit_qr.r#type == CBT_EXIT_TYPE && exit_qr.sid.trim() == sid.trim() {
                return verify_pin(sid, &exit_qr.pin, expected_hash);
            }
            return false;
        }
    }
    verify_pin(sid, trimmed, expected_hash)
}

/// Normalize user-entered or QR-scanned URLs into valid http/https links.
pub fn normalize_exam_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Tautan ujian tidak boleh kosong.".to_string());
    }
    if trimmed.contains(char::is_whitespace) {
        return Err("Tautan tidak boleh mengandung spasi.".to_string());
    }
    let with_scheme = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let parsed = Url::parse(&with_scheme).map_err(|_| "Format tautan web tidak valid.".to_string())?;
    match parsed.scheme() {
        "http" | "https" => {
            if parsed.host_str().is_none() {
                return Err("Domain tautan tidak valid.".to_string());
            }
            Ok(parsed.to_string())
        }
        _ => Err("Hanya tautan http atau https yang diizinkan.".to_string()),
    }
}

/// Automatically detects whether scanned QR / pasted input is a Teacher Managed Session
/// or a plain Standalone web URL.
pub fn parse_launch_input(raw: &str) -> Result<ParsedLaunchTarget, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Kode QR atau tautan kosong.".to_string());
    }

    if trimmed.starts_with('{') {
        let payload: SessionQrPayload = serde_json::from_str(trimmed)
            .map_err(|_| "Format QR sesi eXambat tidak dikenali.".to_string())?;
        if payload.r#type != CBT_SESSION_TYPE {
            return Err("QR ini bukan QR Sesi Ujian eXambat.".to_string());
        }
        if payload.sid.trim().is_empty() {
            return Err("ID Sesi pada QR kosong.".to_string());
        }
        let url = normalize_exam_url(&payload.url)?;
        if payload.pin_hash.trim().len() != 64 {
            return Err("Hash PIN pengaman pada QR tidak valid.".to_string());
        }
        return Ok(ParsedLaunchTarget::Managed {
            sid: payload.sid.trim().to_string(),
            title: if payload.title.trim().is_empty() {
                "Sesi Ujian eXambat".to_string()
            } else {
                payload.title.trim().to_string()
            },
            url,
            ws: payload.ws.trim().to_string(),
            pin_hash: payload.pin_hash.trim().to_string(),
        });
    }

    let url = normalize_exam_url(trimmed)?;
    Ok(ParsedLaunchTarget::Standalone { url })
}

/// Detects whether a quiz or form URL has reached a known completion/result screen
/// across Google Forms, Kahoot, Quizizz/Wayground, Moodle, Wordwall, Blooket, and Liveworksheets.
pub fn is_exam_completed_url(url_str: &str) -> bool {
    let Ok(parsed) = Url::parse(url_str) else {
        return false;
    };
    let Some(host_raw) = parsed.host_str() else {
        return false;
    };
    let host = host_raw.to_ascii_lowercase();
    let path = parsed.path().to_ascii_lowercase();

    // Google Forms intentionally NOT matched by URL alone:
    // multi-section forms POST to `/formResponse` on every "Next" / "Back" section transition.
    // Final submission for Google Forms is verified via DOM structure in ExamLockActivity.kt.

    // Kahoot
    if (host == "kahoot.it" || host.ends_with(".kahoot.it"))
        && (path.contains("/ranking") || path.contains("/podium") || path.contains("/gameover"))
    {
        return true;
    }

    // Quizizz / Wayground
    if (host == "quizizz.com"
        || host.ends_with(".quizizz.com")
        || host == "wayground.com"
        || host.ends_with(".wayground.com"))
        && (path.contains("/summary") || path.contains("/result") || path.contains("/finished"))
    {
        return true;
    }

    // Moodle / common LMS quiz review page
    if path.contains("/mod/quiz/review.php") {
        return true;
    }

    // Wordwall / Blooket / Liveworksheets
    if (host.contains("wordwall.net")
        || host.contains("blooket.com")
        || host.contains("liveworksheets.com"))
        && (path.contains("/result")
            || path.contains("/leaderboard")
            || path.contains("/finish")
            || path.contains("/score"))
    {
        return true;
    }

    false
}

/// Backward-compatible alias for completion check.
pub fn is_google_form_submitted(url_str: &str) -> bool {
    is_exam_completed_url(url_str)
}

/// Blocks navigation escapes to web search, AI assistants, or unrelated sites during an exam.
/// Permits the exam target host, Google OAuth chains, and companion auth/redirect hosts
/// for popular classroom quiz platforms (Google Forms, Kahoot, Quizizz, Microsoft Forms, etc.).
pub fn is_navigation_allowed(target_url: &str, exam_root_url: &str) -> bool {
    let Ok(target) = Url::parse(target_url) else {
        return false;
    };
    if !matches!(target.scheme(), "http" | "https") {
        return false;
    }
    let Some(target_host) = target.host_str().map(|h| h.to_ascii_lowercase()) else {
        return false;
    };
    let target_path = target.path().to_ascii_lowercase();

    // Always block known search/AI/social escape destinations
    const BLOCKED_HOSTS: &[&str] = &[
        "gemini.google.com",
        "chatgpt.com",
        "chat.openai.com",
        "claude.ai",
        "perplexity.ai",
        "copilot.microsoft.com",
        "youtube.com",
        "www.youtube.com",
        "m.youtube.com",
        "bing.com",
        "www.bing.com",
        "duckduckgo.com",
        "wikipedia.org",
        "id.wikipedia.org",
        "en.wikipedia.org",
        "brainly.co.id",
        "brainly.com",
        "roboguru.ruangguru.com",
        "translate.google.com",
        "tiktok.com",
        "instagram.com",
        "x.com",
        "twitter.com",
        "facebook.com",
        "whatsapp.com",
    ];
    if BLOCKED_HOSTS
        .iter()
        .any(|b| target_host == *b || target_host.ends_with(&format!(".{b}")))
    {
        return false;
    }

    // Block Google Search/Images/WebHP explicitly, while permitting Google OAuth/reCAPTCHA paths
    if target_host == "www.google.com"
        || target_host == "google.com"
        || target_host == "www.google.co.id"
        || target_host == "google.co.id"
    {
        if target_path.starts_with("/accounts/")
            || target_path.starts_with("/recaptcha/")
            || target_path.starts_with("/signin/")
        {
            return true;
        }
        return false;
    }

    // Always allow standard Google & Microsoft OAuth identity endpoints (used by G-Form, Quizizz, MS Forms, LMS)
    let is_oauth_host = target_host == "accounts.google.com"
        || target_host.starts_with("accounts.google.")
        || target_host == "accounts.youtube.com"
        || target_host == "myaccount.google.com"
        || target_host == "gds.google.com"
        || target_host == "consent.google.com"
        || target_host == "ogs.google.com"
        || target_host == "gstatic.com"
        || target_host.ends_with(".gstatic.com")
        || target_host == "login.microsoftonline.com"
        || target_host == "login.live.com"
        || target_host == "account.live.com";
    if is_oauth_host {
        return true;
    }

    let Ok(root) = Url::parse(exam_root_url) else {
        return false;
    };
    let root_host = root
        .host_str()
        .map(|h| h.to_ascii_lowercase())
        .unwrap_or_default();

    // Same host, subdomain, or shared root domain (e.g. play.kahoot.it <-> kahoot.it)
    if target_host == root_host || target_host.ends_with(&format!(".{root_host}")) {
        return true;
    }

    // Google Forms / Google Classroom / Drive companion hosts
    if root_host == "docs.google.com"
        || root_host == "forms.gle"
        || root_host == "classroom.google.com"
        || root_host.ends_with(".google.com")
    {
        if target_host == "docs.google.com"
            || target_host == "forms.gle"
            || target_host == "drive.google.com"
            || target_host == "classroom.google.com"
            || target_host.ends_with(".googleusercontent.com")
        {
            return true;
        }
    }

    // Quizizz <-> Wayground rebrand/redirect companion hosts
    if root_host.contains("quizizz.com") || root_host.contains("wayground.com") {
        if target_host.contains("quizizz.com") || target_host.contains("wayground.com") {
            return true;
        }
    }

    // Kahoot companion hosts
    if root_host.contains("kahoot.it") || root_host.contains("kahoot.com") {
        if target_host.contains("kahoot.it") || target_host.contains("kahoot.com") {
            return true;
        }
    }

    // Microsoft Forms companion hosts
    if root_host.contains("forms.office.com") || root_host.contains("forms.cloud.microsoft") {
        if target_host.contains("forms.office.com")
            || target_host.contains("forms.cloud.microsoft")
            || target_host.ends_with(".office.com")
        {
            return true;
        }
    }

    // Common shorteners redirecting into exam platforms
    let shorteners = ["forms.gle", "bit.ly", "s.id", "tinyurl.com", "gg.gg", "qrco.de"];
    if shorteners.contains(&root_host.as_str()) {
        return true;
    }

    false
}

/// Format attendance & violation log into RFC 4180 CSV for teacher export.
pub fn format_students_csv(session_id: &str, session_title: &str, students: &[StudentRecord]) -> String {
    let mut out = String::from("Sesi,Judul,Absen,Nama,Status,Selesai_Kuis,Pelanggaran,Alasan_Terakhir\n");
    for s in students {
        let status = match s.state {
            StudentState::Working => "Mengerjakan",
            StudentState::Submitted => "Sudah Selesai",
            StudentState::ExitRequested => "Minta Izin Keluar",
            StudentState::Violation => "Pelanggaran",
            StudentState::ExitedApproved => "Keluar Disetujui",
            StudentState::ExitedOfflinePin => "Keluar PIN Offline",
            StudentState::Disconnected => "Terputus",
        };
        let submitted = if s.form_submitted { "Ya" } else { "Belum" };
        let reason = s.last_violation_reason.as_deref().unwrap_or("");
        out.push_str(&format!(
            "{},{},{},{},{},{},{},{}\n",
            csv_escape(session_id),
            csv_escape(session_title),
            csv_escape(&s.absen),
            csv_escape(&s.name),
            csv_escape(status),
            submitted,
            s.violations,
            csv_escape(reason)
        ));
    }
    out
}

fn csv_escape(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') || field.contains('\r') {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pin_hash_verification_matches_and_rejects() {
        let hash = compute_pin_hash("UJI-991A", "482910");
        assert_eq!(hash.len(), 64);
        assert!(verify_pin("UJI-991A", "482910", &hash));
        assert!(verify_pin("UJI-991A", " 482910 ", &hash));
        assert!(!verify_pin("UJI-991A", "482911", &hash));
        assert!(!verify_pin("UJI-OTHER", "482910", &hash));
    }

    #[test]
    fn parsed_launch_target_serializes_pin_hash_in_camel_case() {
        let qr = build_session_qr_json(
            "UJI-44AB",
            "UH Fisika XI",
            "docs.google.com/forms/d/e/1FAIpQL/viewform",
            "ws://192.168.137.1:8787/ws",
            "739201",
        )
        .expect("should encode session qr");
        assert!(!qr.contains("739201"), "raw PIN must never leak in QR");

        let parsed = parse_launch_input(&qr).expect("should parse managed qr");
        let serialized_for_jni = serde_json::to_string(&parsed).unwrap();
        assert!(
            serialized_for_jni.contains("\"pinHash\":"),
            "JNI JSON must use camelCase pinHash, got: {serialized_for_jni}"
        );
        assert!(serialized_for_jni.contains("\"mode\":\"managed\""));

        match parsed {
            ParsedLaunchTarget::Managed {
                sid,
                pin_hash,
                ..
            } => {
                let exit_qr = build_exit_qr_json(&sid, "739201").unwrap();
                assert!(verify_exit_input(&sid, &exit_qr, &pin_hash));
                assert!(verify_exit_input(&sid, "739201", &pin_hash));
                assert!(!verify_exit_input(&sid, "000000", &pin_hash));
            }
            _ => panic!("expected managed target"),
        }
    }

    #[test]
    fn multi_platform_quiz_completion_detection() {
        // Multi-section Google Forms also navigate to /formResponse on section transitions,
        // so URL-only check must not mark Google Forms as completed prematurely.
        assert!(!is_exam_completed_url(
            "https://docs.google.com/forms/d/e/1FAIpQLScTest/formResponse"
        ));
        assert!(!is_exam_completed_url(
            "https://docs.google.com/forms/d/e/1FAIpQLScTest/viewform"
        ));
        assert!(is_exam_completed_url("https://kahoot.it/v2/ranking"));
        assert!(is_exam_completed_url("https://quizizz.com/join/game/summary?id=123"));
        assert!(is_exam_completed_url("https://wayground.com/join/game/result"));
        assert!(is_exam_completed_url("https://lms.sekolah.sch.id/mod/quiz/review.php?attempt=4"));
        assert!(is_exam_completed_url("https://wordwall.net/play/123/result"));
    }

    #[test]
    fn navigation_allows_oauth_and_quiz_platforms_blocks_search_ai() {
        let gform = "https://docs.google.com/forms/d/e/1FAIpQLScTest/viewform";
        assert!(is_navigation_allowed("https://accounts.google.com/v3/signin/identifier", gform));
        assert!(is_navigation_allowed("https://accounts.google.co.id/ServiceLogin", gform));
        assert!(is_navigation_allowed("https://www.google.com/accounts/SetOSID", gform));
        assert!(is_navigation_allowed("https://www.google.com/recaptcha/api2/anchor", gform));
        assert!(!is_navigation_allowed("https://www.google.com/search?q=jawaban", gform));
        assert!(!is_navigation_allowed("https://gemini.google.com/app", gform));
        assert!(!is_navigation_allowed("https://chatgpt.com/", gform));
        assert!(!is_navigation_allowed("https://brainly.co.id/tugas/123", gform));

        assert!(is_navigation_allowed(
            "https://wayground.com/join/game/123",
            "https://quizizz.com/join"
        ));
        assert!(is_navigation_allowed(
            "https://login.microsoftonline.com/common/oauth2/authorize",
            "https://forms.office.com/r/abc"
        ));
    }

    #[test]
    fn csv_export_escapes_commas_and_quotes() {
        let csv = format_students_csv(
            "UJI-1",
            "Matematika, Bab 2",
            &[StudentRecord {
                client_id: "c1".into(),
                name: "Budi \"Santoso\"".into(),
                absen: "07".into(),
                state: StudentState::Violation,
                violations: 2,
                last_violation_reason: Some("Keluar layar, split screen".into()),
                form_submitted: false,
                joined_at_ms: 1,
                last_seen_ms: 2,
                connected: true,
            }],
        );
        assert!(csv.contains("\"Matematika, Bab 2\""));
        assert!(csv.contains("\"Budi \"\"Santoso\"\"\""));
        assert!(csv.contains("\"Keluar layar, split screen\""));
    }
}

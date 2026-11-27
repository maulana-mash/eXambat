use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State as AxumState;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use cbt_core::{
    build_exit_qr_json, build_session_qr_json, format_students_csv, normalize_exam_url,
    qr_svg::render_qr_svg, ClientMessage, ServerMessage, StudentRecord, StudentState,
};
use futures_util::{SinkExt, StreamExt};
use parking_lot::RwLock;
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};
use tokio::net::TcpListener;
use tokio::sync::mpsc;

pub const DEFAULT_LAN_PORT: u16 = 8787;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanInterfaceInfo {
    pub name: String,
    pub ip: String,
    pub recommended: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveSessionInfo {
    pub sid: String,
    pub title: String,
    pub exam_url: String,
    pub host_ip: String,
    pub port: u16,
    pub ws_url: String,
    pub exit_pin: String,
    pub session_qr_svg: String,
    pub exit_qr_svg: String,
    pub started_at_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionSnapshot {
    pub active: Option<ActiveSessionInfo>,
    pub server_port: u16,
    pub students: Vec<StudentRecord>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProctorAlert {
    pub kind: String,
    pub student_name: String,
    pub absen: String,
    pub message: String,
}

struct InnerProctor {
    session: Option<ActiveSessionInfo>,
    students: HashMap<String, StudentRecord>,
    peers: HashMap<String, mpsc::UnboundedSender<String>>,
    port: u16,
}

pub struct ProctorServer {
    inner: Arc<RwLock<InnerProctor>>,
}

#[derive(Clone)]
struct WsContext {
    proctor: Arc<ProctorServer>,
    app: AppHandle,
}

impl ProctorServer {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            inner: Arc::new(RwLock::new(InnerProctor {
                session: None,
                students: HashMap::new(),
                peers: HashMap::new(),
                port: DEFAULT_LAN_PORT,
            })),
        })
    }

    pub fn spawn_http_ws_server(self: &Arc<Self>, app: AppHandle) {
        let proctor = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            let mut chosen_port = DEFAULT_LAN_PORT;
            let mut listener_opt = None;
            for offset in 0..10u16 {
                let p = DEFAULT_LAN_PORT + offset;
                if let Ok(l) = TcpListener::bind(("0.0.0.0", p)).await {
                    chosen_port = p;
                    listener_opt = Some(l);
                    break;
                }
            }

            let Some(listener) = listener_opt else {
                let _ = app.emit(
                    "proctor-error",
                    "Port server LAN 8787 sampai 8796 sedang dipakai aplikasi lain.",
                );
                return;
            };

            proctor.inner.write().port = chosen_port;
            let ctx = WsContext {
                proctor: Arc::clone(&proctor),
                app: app.clone(),
            };

            let router = Router::new()
                .route("/health", get(health_handler))
                .route("/ws", get(ws_handler))
                .with_state(ctx);

            let _ = app.emit("session-updated", proctor.snapshot());
            let _ = axum::serve(listener, router).await;
        });
    }

    pub fn list_lan_ips() -> Vec<LanInterfaceInfo> {
        let mut results: Vec<LanInterfaceInfo> = Vec::new();
        if let Ok(ifaces) = local_ip_address::list_afinet_netifas() {
            for (name, ip) in ifaces {
                if let IpAddr::V4(v4) = ip {
                    if v4.is_loopback() || v4.is_link_local() {
                        continue;
                    }
                    let ip_s = v4.to_string();
                    let lower = name.to_ascii_lowercase();
                    let is_virtual = lower.contains("vethernet")
                        || lower.contains("wsl")
                        || lower.contains("virtualbox")
                        || lower.contains("vmware")
                        || lower.contains("docker")
                        || lower.contains("tailscale")
                        || lower.contains("zerotier");
                    let recommended = !is_virtual
                        && (ip_s.starts_with("192.168.")
                            || ip_s.starts_with("10.")
                            || lower.contains("wi-fi")
                            || lower.contains("wifi")
                            || lower.contains("wireless")
                            || lower.contains("local area connection*"));
                    results.push(LanInterfaceInfo {
                        name,
                        ip: ip_s,
                        recommended,
                    });
                }
            }
        }
        results.sort_by(|a, b| b.recommended.cmp(&a.recommended).then(a.ip.cmp(&b.ip)));
        if results.is_empty() {
            results.push(LanInterfaceInfo {
                name: "Loopback (Offline)".to_string(),
                ip: "127.0.0.1".to_string(),
                recommended: false,
            });
        }
        results
    }

    pub fn snapshot(&self) -> SessionSnapshot {
        let guard = self.inner.read();
        let mut students: Vec<StudentRecord> = guard.students.values().cloned().collect();
        students.sort_by(|a, b| {
            let a_prio = priority_rank(a.state);
            let b_prio = priority_rank(b.state);
            a_prio
                .cmp(&b_prio)
                .then_with(|| nat_absen_key(&a.absen).cmp(&nat_absen_key(&b.absen)))
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        SessionSnapshot {
            active: guard.session.clone(),
            server_port: guard.port,
            students,
        }
    }

    pub fn start_session(
        &self,
        app: &AppHandle,
        title: String,
        exam_url: String,
        host_ip: String,
        custom_pin: Option<String>,
        default_pin_digits: usize,
    ) -> Result<SessionSnapshot, String> {
        let normalized_url = normalize_exam_url(&exam_url)?;
        let clean_title = if title.trim().is_empty() {
            "Tugas Google Form".to_string()
        } else {
            title.trim().to_string()
        };
        let clean_ip = host_ip.trim().to_string();
        if clean_ip.is_empty() {
            return Err("Pilih alamat IP LAN atau Hotspot terlebih dahulu.".to_string());
        }

        let mut rng = rand::rng();
        let sid = format!("UJI-{:04X}", rng.random_range(0x1000u16..=0xFFFFu16));
        let exit_pin = match custom_pin.map(|p| p.trim().to_string()).filter(|p| !p.is_empty()) {
            Some(pin) => {
                if pin.len() < 4 || pin.len() > 8 || !pin.chars().all(|c| c.is_ascii_digit()) {
                    return Err("PIN keluar harus terdiri dari 4 sampai 8 digit angka.".to_string());
                }
                pin
            }
            None => match default_pin_digits {
                4 => format!("{:04}", rng.random_range(1_000u32..=9_999u32)),
                8 => format!("{:08}", rng.random_range(10_000_000u32..=99_999_999u32)),
                _ => format!("{:06}", rng.random_range(100_000u32..=999_999u32)),
            },
        };

        let port = self.inner.read().port;
        let ws_url = format!("ws://{clean_ip}:{port}/ws");
        let session_qr_payload =
            build_session_qr_json(&sid, &clean_title, &normalized_url, &ws_url, &exit_pin)?;
        let session_qr_svg = render_qr_svg(&session_qr_payload)?;
        let exit_qr_payload = build_exit_qr_json(&sid, &exit_pin)?;
        let exit_qr_svg = render_qr_svg(&exit_qr_payload)?;

        let info = ActiveSessionInfo {
            sid,
            title: clean_title,
            exam_url: normalized_url,
            host_ip: clean_ip,
            port,
            ws_url,
            exit_pin,
            session_qr_svg,
            exit_qr_svg,
            started_at_ms: now_unix_ms(),
        };

        {
            let mut guard = self.inner.write();
            // Notify any old connected students if a previous session was still active
            if let Ok(close_text) = serde_json::to_string(&ServerMessage::SessionClosed {
                reason: "Guru memulai sesi ujian baru.".to_string(),
            }) {
                for tx in guard.peers.values() {
                    let _ = tx.send(close_text.clone());
                }
            }
            guard.peers.clear();
            guard.students.clear();
            guard.session = Some(info);
        }

        let snap = self.snapshot();
        let _ = app.emit("session-updated", &snap);
        Ok(snap)
    }

    pub fn update_host_ip(&self, app: &AppHandle, host_ip: String) -> Result<SessionSnapshot, String> {
        let clean_ip = host_ip.trim().to_string();
        if clean_ip.is_empty() {
            return Err("Alamat IP LAN kosong.".to_string());
        }
        {
            let mut guard = self.inner.write();
            let port = guard.port;
            let Some(sess) = guard.session.as_mut() else {
                return Err("Belum ada sesi ujian aktif.".to_string());
            };
            sess.host_ip = clean_ip.clone();
            sess.ws_url = format!("ws://{clean_ip}:{port}/ws");
            let payload = build_session_qr_json(
                &sess.sid,
                &sess.title,
                &sess.exam_url,
                &sess.ws_url,
                &sess.exit_pin,
            )?;
            sess.session_qr_svg = render_qr_svg(&payload)?;
        }
        let snap = self.snapshot();
        let _ = app.emit("session-updated", &snap);
        Ok(snap)
    }

    pub fn stop_session(&self, app: &AppHandle) -> SessionSnapshot {
        {
            let mut guard = self.inner.write();
            if let Ok(msg) = serde_json::to_string(&ServerMessage::SessionClosed {
                reason: "Sesi ujian telah diakhiri oleh guru.".to_string(),
            }) {
                for tx in guard.peers.values() {
                    let _ = tx.send(msg.clone());
                }
            }
            guard.peers.clear();
            guard.session = None;
        }
        let snap = self.snapshot();
        let _ = app.emit("session-updated", &snap);
        snap
    }

    pub fn approve_exit(&self, app: &AppHandle, client_id: &str) -> Result<SessionSnapshot, String> {
        {
            let mut guard = self.inner.write();
            let Some(student) = guard.students.get_mut(client_id) else {
                return Err("Data siswa tidak ditemukan.".to_string());
            };
            student.state = StudentState::ExitedApproved;
            student.last_seen_ms = now_unix_ms();
            if let Some(tx) = guard.peers.get(client_id) {
                if let Ok(text) = serde_json::to_string(&ServerMessage::ExitApproved {
                    reason: "Guru menyetujui izin keluar Anda.".to_string(),
                }) {
                    let _ = tx.send(text);
                }
            }
        }
        let snap = self.snapshot();
        let _ = app.emit("session-updated", &snap);
        Ok(snap)
    }

    pub fn deny_exit(&self, app: &AppHandle, client_id: &str) -> Result<SessionSnapshot, String> {
        {
            let mut guard = self.inner.write();
            let Some(student) = guard.students.get_mut(client_id) else {
                return Err("Data siswa tidak ditemukan.".to_string());
            };
            student.state = if student.form_submitted {
                StudentState::Submitted
            } else {
                StudentState::Working
            };
            student.last_seen_ms = now_unix_ms();
            if let Some(tx) = guard.peers.get(client_id) {
                if let Ok(text) = serde_json::to_string(&ServerMessage::ExitDenied {
                    reason: "Permintaan keluar belum disetujui. Lanjutkan pekerjaan Anda.".to_string(),
                }) {
                    let _ = tx.send(text);
                }
            }
        }
        let snap = self.snapshot();
        let _ = app.emit("session-updated", &snap);
        Ok(snap)
    }

    pub fn approve_all_exits(&self, app: &AppHandle) -> SessionSnapshot {
        {
            let mut guard = self.inner.write();
            let inner = &mut *guard;
            let msg = serde_json::to_string(&ServerMessage::ExitApproved {
                reason: "Waktu selesai. Guru mengizinkan seluruh siswa keluar.".to_string(),
            })
            .ok();
            let now = now_unix_ms();
            for (cid, student) in inner.students.iter_mut() {
                if !matches!(
                    student.state,
                    StudentState::ExitedApproved | StudentState::ExitedOfflinePin
                ) {
                    student.state = StudentState::ExitedApproved;
                    student.last_seen_ms = now;
                }
                if let (Some(tx), Some(text)) = (inner.peers.get(cid), &msg) {
                    let _ = tx.send(text.clone());
                }
            }
        }
        let snap = self.snapshot();
        let _ = app.emit("session-updated", &snap);
        snap
    }

    pub fn build_csv_export(&self) -> Result<(String, String), String> {
        let snap = self.snapshot();
        let (sid, title) = match &snap.active {
            Some(a) => (a.sid.clone(), a.title.clone()),
            None => ("SESI-TERAKHIR".to_string(), "Rekap Ujian eXambat".to_string()),
        };
        if snap.students.is_empty() {
            return Err("Belum ada data siswa untuk diekspor.".to_string());
        }
        let csv = format_students_csv(&sid, &title, &snap.students);
        let default_name = format!("Rekap_{sid}.csv");
        Ok((default_name, csv))
    }

    fn handle_client_message(
        &self,
        app: &AppHandle,
        msg: ClientMessage,
        tx: &mpsc::UnboundedSender<String>,
        bound_client: &mut Option<String>,
    ) {
        let now = now_unix_ms();
        let mut alert_to_emit: Option<ProctorAlert> = None;

        match msg {
            ClientMessage::Join {
                sid,
                client_id,
                name,
                absen,
            } => {
                let mut guard = self.inner.write();
                let Some(active) = guard.session.clone() else {
                    if let Ok(err) = serde_json::to_string(&ServerMessage::Error {
                        message: "Tidak ada sesi ujian yang aktif di laptop guru.".to_string(),
                    }) {
                        let _ = tx.send(err);
                    }
                    return;
                };
                if active.sid != sid.trim() {
                    if let Ok(err) = serde_json::to_string(&ServerMessage::Error {
                        message: "Kode sesi sudah kedaluwarsa. Pindai ulang QR dari layar guru."
                            .to_string(),
                    }) {
                        let _ = tx.send(err);
                    }
                    return;
                }

                *bound_client = Some(client_id.clone());
                guard.peers.insert(client_id.clone(), tx.clone());
                let entry = guard
                    .students
                    .entry(client_id.clone())
                    .or_insert_with(|| StudentRecord {
                        client_id: client_id.clone(),
                        name: name.trim().to_string(),
                        absen: absen.trim().to_string(),
                        state: StudentState::Working,
                        violations: 0,
                        last_violation_reason: None,
                        form_submitted: false,
                        joined_at_ms: now,
                        last_seen_ms: now,
                        connected: true,
                    });
                entry.name = name.trim().to_string();
                entry.absen = absen.trim().to_string();
                entry.connected = true;
                entry.last_seen_ms = now;
                if entry.state == StudentState::Disconnected {
                    entry.state = if entry.form_submitted {
                        StudentState::Submitted
                    } else {
                        StudentState::Working
                    };
                }

                if let Ok(ok_msg) = serde_json::to_string(&ServerMessage::Joined {
                    sid: active.sid,
                    session_title: active.title,
                }) {
                    let _ = tx.send(ok_msg);
                }
            }
            ClientMessage::Heartbeat { client_id } => {
                let mut guard = self.inner.write();
                if let Some(s) = guard.students.get_mut(&client_id) {
                    s.last_seen_ms = now;
                    s.connected = true;
                }
                return;
            }
            ClientMessage::Violation {
                client_id,
                reason,
                count,
            } => {
                let mut guard = self.inner.write();
                if let Some(s) = guard.students.get_mut(&client_id) {
                    s.violations = s.violations.max(count).max(s.violations + 1);
                    s.last_violation_reason = Some(reason.clone());
                    s.state = StudentState::Violation;
                    s.last_seen_ms = now;
                    alert_to_emit = Some(ProctorAlert {
                        kind: "violation".to_string(),
                        student_name: s.name.clone(),
                        absen: s.absen.clone(),
                        message: format!(
                            "Absen {} ({}) mencoba keluar layar: {}",
                            s.absen, s.name, reason
                        ),
                    });
                }
            }
            ClientMessage::RequestExit {
                client_id,
                form_submitted,
            } => {
                let mut guard = self.inner.write();
                if let Some(s) = guard.students.get_mut(&client_id) {
                    s.form_submitted = s.form_submitted || form_submitted;
                    s.state = StudentState::ExitRequested;
                    s.last_seen_ms = now;
                    alert_to_emit = Some(ProctorAlert {
                        kind: "exit_request".to_string(),
                        student_name: s.name.clone(),
                        absen: s.absen.clone(),
                        message: format!(
                            "Absen {} ({}) meminta izin keluar aplikasi.",
                            s.absen, s.name
                        ),
                    });
                }
            }
            ClientMessage::FormSubmitted { client_id } => {
                let mut guard = self.inner.write();
                if let Some(s) = guard.students.get_mut(&client_id) {
                    s.form_submitted = true;
                    if s.state == StudentState::Working {
                        s.state = StudentState::Submitted;
                    }
                    s.last_seen_ms = now;
                }
            }
            ClientMessage::ExitedOffline { client_id } => {
                let mut guard = self.inner.write();
                if let Some(s) = guard.students.get_mut(&client_id) {
                    s.state = StudentState::ExitedOfflinePin;
                    s.connected = false;
                    s.last_seen_ms = now;
                }
            }
        }

        let snap = self.snapshot();
        let _ = app.emit("session-updated", &snap);
        if let Some(alert) = alert_to_emit {
            let _ = app.emit("student-alert", &alert);
        }
    }

    fn handle_disconnect(&self, app: &AppHandle, client_id: &str) {
        {
            let mut guard = self.inner.write();
            guard.peers.remove(client_id);
            if let Some(s) = guard.students.get_mut(client_id) {
                s.connected = false;
                if !matches!(
                    s.state,
                    StudentState::ExitedApproved | StudentState::ExitedOfflinePin
                ) {
                    s.state = StudentState::Disconnected;
                }
            }
        }
        let _ = app.emit("session-updated", self.snapshot());
    }
}

async fn health_handler(AxumState(ctx): AxumState<WsContext>) -> impl IntoResponse {
    let snap = ctx.proctor.snapshot();
    Json(json!({
        "ok": true,
        "port": snap.server_port,
        "activeSid": snap.active.map(|a| a.sid),
        "studentCount": snap.students.len(),
    }))
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    AxumState(ctx): AxumState<WsContext>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, ctx))
}

async fn handle_socket(socket: WebSocket, ctx: WsContext) {
    let (mut sender, mut receiver) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();

    let write_task = tokio::spawn(async move {
        while let Some(text) = rx.recv().await {
            if sender.send(Message::Text(text.into())).await.is_err() {
                break;
            }
        }
    });

    let mut bound_client: Option<String> = None;

    while let Some(Ok(frame)) = receiver.next().await {
        if let Message::Text(text) = frame {
            if let Ok(parsed) = serde_json::from_str::<ClientMessage>(text.as_str()) {
                ctx.proctor
                    .handle_client_message(&ctx.app, parsed, &tx, &mut bound_client);
            }
        }
    }

    write_task.abort();
    if let Some(cid) = bound_client {
        ctx.proctor.handle_disconnect(&ctx.app, &cid);
    }
}

fn priority_rank(state: StudentState) -> u8 {
    match state {
        StudentState::Violation => 0,
        StudentState::ExitRequested => 1,
        StudentState::Working => 2,
        StudentState::Submitted => 3,
        StudentState::Disconnected => 4,
        StudentState::ExitedApproved => 5,
        StudentState::ExitedOfflinePin => 6,
    }
}

fn nat_absen_key(absen: &str) -> (u32, String) {
    let digits: String = absen.chars().filter(|c| c.is_ascii_digit()).collect();
    let num = digits.parse::<u32>().unwrap_or(u32::MAX);
    (num, absen.to_lowercase())
}

fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

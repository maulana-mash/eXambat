use cbt_core::{ClientMessage, ServerMessage};
use futures_util::{SinkExt, StreamExt};
use jni::objects::{GlobalRef, JValue};
use jni::JavaVM;
use once_cell::sync::Lazy;
use serde_json::json;
use std::sync::Mutex;
use std::time::Duration;
use tokio::runtime::Runtime;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::Message;

static RUNTIME: Lazy<Runtime> = Lazy::new(|| {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("Failed to initialize Tokio runtime")
});

struct ActiveSession {
    tx: mpsc::UnboundedSender<String>,
    handle: JoinHandle<()>,
}

static SESSION: Lazy<Mutex<Option<ActiveSession>>> = Lazy::new(|| Mutex::new(None));

fn emit_to_kotlin(vm: &JavaVM, callback: &GlobalRef, payload: serde_json::Value) {
    let text = payload.to_string();
    let Ok(mut env) = vm.attach_current_thread() else {
        return;
    };
    let Ok(jstr) = env.new_string(&text) else {
        return;
    };
    let _ = env.call_method(
        callback.as_obj(),
        "onRustEvent",
        "(Ljava/lang/String;)V",
        &[JValue::Object(&jstr)],
    );
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
}

pub fn start_client(
    vm: JavaVM,
    callback: GlobalRef,
    ws_url: String,
    sid: String,
    client_id: String,
    name: String,
    absen: String,
) {
    stop_client();

    let (tx, mut rx) = mpsc::unbounded_channel::<String>();

    let handle = RUNTIME.spawn(async move {
        let mut backoff_secs = 2u64;

        loop {
            match tokio::time::timeout(
                Duration::from_secs(6),
                tokio_tungstenite::connect_async(&ws_url),
            )
            .await
            {
                Ok(Ok((ws_stream, _))) => {
                    backoff_secs = 2;
                    emit_to_kotlin(&vm, &callback, json!({ "event": "connected" }));

                    let (mut write, mut read) = ws_stream.split();

                    let join_msg = ClientMessage::Join {
                        sid: sid.clone(),
                        client_id: client_id.clone(),
                        name: name.clone(),
                        absen: absen.clone(),
                    };
                    if let Ok(text) = serde_json::to_string(&join_msg) {
                        if write.send(Message::Text(text.into())).await.is_err() {
                            emit_to_kotlin(&vm, &callback, json!({ "event": "disconnected" }));
                            tokio::time::sleep(Duration::from_secs(backoff_secs)).await;
                            continue;
                        }
                    }

                    let mut hb = tokio::time::interval(Duration::from_secs(6));
                    hb.tick().await;

                    loop {
                        tokio::select! {
                            Some(outgoing) = rx.recv() => {
                                if write.send(Message::Text(outgoing.into())).await.is_err() {
                                    break;
                                }
                            }
                            _ = hb.tick() => {
                                let ping = ClientMessage::Heartbeat {
                                    client_id: client_id.clone(),
                                };
                                if let Ok(text) = serde_json::to_string(&ping) {
                                    if write.send(Message::Text(text.into())).await.is_err() {
                                        break;
                                    }
                                }
                            }
                            incoming = read.next() => {
                                match incoming {
                                    Some(Ok(Message::Text(text))) => {
                                        if let Ok(srv) = serde_json::from_str::<ServerMessage>(text.as_str()) {
                                            match srv {
                                                ServerMessage::Joined { sid, session_title } => {
                                                    emit_to_kotlin(&vm, &callback, json!({
                                                        "event": "joined",
                                                        "sid": sid,
                                                        "title": session_title
                                                    }));
                                                }
                                                ServerMessage::ExitApproved { reason } => {
                                                    emit_to_kotlin(&vm, &callback, json!({
                                                        "event": "exit_approved",
                                                        "reason": reason
                                                    }));
                                                }
                                                ServerMessage::ExitDenied { reason } => {
                                                    emit_to_kotlin(&vm, &callback, json!({
                                                        "event": "exit_denied",
                                                        "reason": reason
                                                    }));
                                                }
                                                ServerMessage::SessionClosed { reason } => {
                                                    emit_to_kotlin(&vm, &callback, json!({
                                                        "event": "session_closed",
                                                        "reason": reason
                                                    }));
                                                }
                                                ServerMessage::Error { message } => {
                                                    emit_to_kotlin(&vm, &callback, json!({
                                                        "event": "error",
                                                        "message": message
                                                    }));
                                                }
                                            }
                                        }
                                    }
                                    Some(Ok(Message::Ping(data))) => {
                                        let _ = write.send(Message::Pong(data)).await;
                                    }
                                    Some(Ok(Message::Close(_))) | Some(Err(_)) | None => {
                                        break;
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }

                    emit_to_kotlin(&vm, &callback, json!({ "event": "disconnected" }));
                }
                _ => {
                    emit_to_kotlin(&vm, &callback, json!({ "event": "disconnected" }));
                }
            }

            tokio::time::sleep(Duration::from_secs(backoff_secs)).await;
            backoff_secs = (backoff_secs + 2).min(10);
        }
    });

    if let Ok(mut guard) = SESSION.lock() {
        *guard = Some(ActiveSession { tx, handle });
    }
}

pub fn send_raw_json(msg: String) -> bool {
    if let Ok(guard) = SESSION.lock() {
        if let Some(active) = guard.as_ref() {
            return active.tx.send(msg).is_ok();
        }
    }
    false
}

pub fn stop_client() {
    if let Ok(mut guard) = SESSION.lock() {
        if let Some(active) = guard.take() {
            active.handle.abort();
        }
    }
}

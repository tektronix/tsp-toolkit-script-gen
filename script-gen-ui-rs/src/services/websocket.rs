//! WebSocket link to the `kic-script-gen` backend, equivalent to
//! `websocket.service.ts` plus the message handling in `app.component.ts`.

use dioxus::prelude::*;
use futures::{SinkExt, StreamExt};
use gloo_net::websocket::{futures::WebSocket, Message, State, WebSocketError};

use crate::model::{IpcData, ServerData, StatusMsg, StatusType, SweepConfig, SweepModel};
use crate::services::{status::StatusState, vscode};

const WS_URL: &str = "ws://localhost:27950/ws";
const CHUNK_SIZE: usize = 30 * 1024;
const NOT_CONNECTED_MSG: &str =
    "WebSocket connection failed. Please close and relaunch the TSP Script Generation webView UI";

/// Application-wide sweep configuration received from the backend.
#[derive(Clone, Copy)]
pub struct AppData {
    pub sweep_config: Signal<Option<SweepConfig>>,
    pub empty_system_config: Signal<bool>,
    /// Bumped each time new configuration data arrives from the server.
    pub revision: Signal<u64>,
}

/// Handle used by components to send requests to the backend.
#[derive(Clone, Copy)]
pub struct Backend {
    tx: Coroutine<String>,
}

impl Backend {
    pub fn send(&self, data: &IpcData) {
        match serde_json::to_string(data) {
            Ok(json) => self.tx.send(json),
            Err(e) => log_error(&format!("Failed to serialise IpcData: {e}")),
        }
    }

    /// Sends `evaluate_data` with the whole sweep configuration.
    pub fn evaluate(&self, config: &SweepConfig) {
        self.send_config("evaluate_data", "", config);
    }

    /// Sends `reallocation` (add/remove/update channel) with the sweep configuration.
    pub fn reallocate(&self, additional_info: &str, config: &SweepConfig) {
        self.send_config("reallocation", additional_info, config);
    }

    pub fn open_script(&self) {
        self.send(&IpcData::new("open_script", "", "{}".to_string()));
    }

    /// Save As step 1: ask the extension for a destination. It replies with
    /// `save_as_target`, which is forwarded via [`Backend::save_as`].
    pub fn request_save_as_location() {
        vscode::post_message("save_as_generated_script", None);
    }

    /// Save As step 2: have the backend generate straight into `path`. This is
    /// a one-time override and does not change the session's output path.
    pub fn save_as(&self, path: &str) {
        self.send(&IpcData::new(
            "save_as_generated_script",
            path,
            "{}".to_string(),
        ));
    }

    fn send_config(&self, request_type: &str, info: &str, config: &SweepConfig) {
        let model = SweepModel {
            sweep_config: config.clone(),
        };
        match IpcData::with_payload(request_type, info, &model) {
            Ok(data) => self.send(&data),
            Err(e) => log_error(&format!("Failed to serialise payload: {e}")),
        }
    }
}

fn log(msg: &str) {
    web_sys::console::log_1(&msg.into());
}

fn log_error(msg: &str) {
    web_sys::console::error_1(&msg.into());
}

/// Connects to the backend and provides `AppData` and `Backend` via context.
/// Call once from the root component.
pub fn provide_backend(mut status: StatusState) -> (AppData, Backend) {
    let data = use_context_provider(|| AppData {
        sweep_config: Signal::new(None),
        empty_system_config: Signal::new(false),
        revision: Signal::new(0),
    });

    let tx = use_coroutine(move |mut rx: UnboundedReceiver<String>| async move {
        let mut socket = match WebSocket::open(WS_URL) {
            Ok(s) => s,
            Err(e) => {
                log_error(&format!("WebSocket error: {e:?}"));
                status.show_error(NOT_CONNECTED_MSG);
                while rx.next().await.is_some() {
                    status.show_error(NOT_CONNECTED_MSG);
                }
                return;
            }
        };

        // `open` returns while the handshake is still in flight. The backend
        // only replies on a session it registers at handshake time, so asking
        // for the initial configuration earlier would lose the reply. Wait for
        // the socket to leave CONNECTING (the Angular UI waited for `onopen`).
        futures::future::poll_fn(|cx| socket.poll_ready_unpin(cx))
            .await
            .ok();
        if !matches!(socket.state(), State::Open) {
            log_error("WebSocket connection could not be established");
            status.show_error(NOT_CONNECTED_MSG);
            while rx.next().await.is_some() {
                status.show_error(NOT_CONNECTED_MSG);
            }
            return;
        }

        let (mut write, read) = socket.split();
        let mut read = read.fuse();
        let mut open = true;

        log("WebSocket connection established");
        vscode::post_message("get_initial_configuration", None);

        loop {
            futures::select! {
                outgoing = rx.next() => {
                    let Some(msg) = outgoing else { break };
                    if !open {
                        log_error("WebSocket is not open");
                        status.show_error(NOT_CONNECTED_MSG);
                        continue;
                    }
                    if let Err(e) = send_message(&mut write, &msg).await {
                        log_error(&format!("WebSocket send failed: {e:?}"));
                        status.show_error(NOT_CONNECTED_MSG);
                        open = false;
                    }
                }
                incoming = read.next() => {
                    match incoming {
                        Some(Ok(Message::Text(text))) => process_server_data(&text, data, status),
                        Some(Ok(Message::Bytes(bytes))) => {
                            if let Ok(text) = String::from_utf8(bytes) {
                                process_server_data(&text, data, status);
                            }
                        }
                        Some(Err(e)) => {
                            log_error(&format!("WebSocket error: {e:?}"));
                            open = false;
                        }
                        None => {
                            log("WebSocket connection closed");
                            open = false;
                        }
                    }
                }
            }
        }
    });

    let backend = use_context_provider(|| Backend { tx });
    (data, backend)
}

async fn send_message<S>(write: &mut S, message: &str) -> Result<(), WebSocketError>
where
    S: futures::Sink<Message, Error = WebSocketError> + Unpin,
{
    log(&format!(
        "Input size is: {:.2} MB",
        message.len() as f64 / (1024.0 * 1024.0)
    ));
    if message.len() <= CHUNK_SIZE {
        return write.send(Message::Text(message.to_string())).await;
    }

    let chunks = chunk_string(message, CHUNK_SIZE);
    let total_chunks = chunks.len();
    let msg_id = new_message_id();
    log(&format!("Sending large message in {total_chunks} chunks"));
    for (chunk_index, data) in chunks.into_iter().enumerate() {
        let chunk = serde_json::json!({
            "type": "chunk",
            "msg_id": msg_id,
            "chunk_index": chunk_index,
            "total_chunks": total_chunks,
            "data": data,
        });
        write.send(Message::Text(chunk.to_string())).await?;
    }
    Ok(())
}

/// Splits on byte boundaries without breaking UTF-8 sequences.
fn chunk_string(s: &str, size: usize) -> Vec<&str> {
    let mut chunks = Vec::new();
    let mut start = 0;
    while start < s.len() {
        let mut end = (start + size).min(s.len());
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        chunks.push(&s[start..end]);
        start = end;
    }
    chunks
}

fn new_message_id() -> String {
    let mut bytes = [0u8; 16];
    for b in &mut bytes {
        *b = (js_sys::Math::random() * 256.0) as u8;
    }
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex: Vec<String> = bytes.iter().map(|b| format!("{b:02x}")).collect();
    let h = hex.concat();
    format!(
        "{}-{}-{}-{}-{}",
        &h[0..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..32]
    )
}

fn process_server_data(message: &str, mut data: AppData, mut status: StatusState) {
    let loading_entry = status.add(StatusMsg::new(StatusType::Info, "Loading data..."));
    process_server_data_inner(message, &mut data, &mut status);
    status.remove(&loading_entry);
}

fn process_server_data_inner(message: &str, data: &mut AppData, status: &mut StatusState) {
    let ipc: IpcData = match serde_json::from_str(message) {
        Ok(ipc) => ipc,
        Err(e) => {
            log_error(&format!("Error parsing server data: {e}"));
            status.clear();
            return;
        }
    };

    // Shows the backend's status message, or clears the banner when there is none.
    let show_status = |status: &mut StatusState, msg: Option<StatusMsg>| match msg {
        Some(msg) => {
            status.add(msg);
        }
        None => status.clear(),
    };

    match ipc.request_type.as_str() {
        "initial_response" | "evaluated_response" | "reset_response" => {
            match ipc.request_type.as_str() {
                "initial_response" => vscode::post_message("create_new_session", Some(message)),
                "reset_response" => vscode::post_message("get_initial_configuration", None),
                _ => vscode::post_message("update_session", Some(message)),
            }
            match serde_json::from_str::<ServerData>(&ipc.json_value) {
                Ok(server) => {
                    let config = server.sweep_model.sweep_config;
                    status.set_conditions(config.active_statuses.clone());
                    show_status(status, config.status_msg.clone());
                    if !config.device_list.is_empty() {
                        data.empty_system_config.set(false);
                    }
                    data.sweep_config.set(Some(config));
                    *data.revision.write() += 1;
                }
                Err(e) => {
                    log_error(&format!("sweep_model missing or invalid: {e}"));
                    status.set_conditions(Vec::new());
                    status.clear();
                }
            }
        }
        "open_script" => {
            vscode::post_message("open_script", None);
            let msg = data
                .sweep_config
                .peek()
                .as_ref()
                .and_then(|c| c.status_msg.clone());
            show_status(status, msg);
        }
        "save_as_generated_script" => {
            // Generation into the chosen file finished; have the host open it.
            vscode::post_message("open_saved_script", Some(&ipc.additional_info));
            status.clear();
        }
        "script_generation_error" => match serde_json::from_str::<StatusMsg>(&ipc.json_value) {
            Ok(msg) => {
                status.add(msg);
            }
            Err(e) => {
                log_error(&format!("script_generation_error payload invalid: {e}"));
                status.show_error("Script generation failed");
            }
        },
        "empty_system_config_error" => {
            log("Empty system config error received");
            data.empty_system_config.set(true);
            status.set_conditions(Vec::new());
            status.clear();
        }
        other => {
            log(&format!("Unhandled request_type: {other}"));
            status.clear();
        }
    }
}

pub fn use_app_data() -> AppData {
    use_context::<AppData>()
}

pub fn use_backend() -> Backend {
    use_context::<Backend>()
}

#[cfg(test)]
mod tests {
    use super::chunk_string;

    #[test]
    fn chunks_respect_char_boundaries() {
        let s = "aµbµcµdµ";
        let chunks = chunk_string(s, 3);
        assert_eq!(chunks.concat(), s);
        assert!(chunks.iter().all(|c| c.len() <= 3));
    }
}

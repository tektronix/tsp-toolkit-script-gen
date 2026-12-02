//! Bridge to the VS Code webview host API (`acquireVsCodeApi`).

use std::cell::RefCell;

use js_sys::{Function, Reflect};
use wasm_bindgen::prelude::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::MessageEvent;

/// Messages the extension host posts back to the webview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostMessage {
    /// The file chosen in the native Save As dialog.
    SaveAsTarget(String),
    /// Whether the generated script is open in an editor tab the host owns.
    ScriptEditorState(bool),
}

impl HostMessage {
    fn parse(data: &JsValue) -> Option<Self> {
        if !data.is_object() {
            return None;
        }
        let field = |name: &str| Reflect::get(data, &JsValue::from_str(name)).ok();
        match field("command")?.as_string()?.as_str() {
            "save_as_target" => field("path")?
                .as_string()
                .filter(|p| !p.is_empty())
                .map(Self::SaveAsTarget),
            "script_editor_state" => field("isOpen")?.as_bool().map(Self::ScriptEditorState),
            _ => None,
        }
    }
}

/// Subscribes to `window` `message` events for the lifetime of the page. The
/// Angular UI handled both host replies in one listener; so do we, because
/// separate listeners caused Save As replies to be dropped.
pub fn listen(mut handler: impl FnMut(HostMessage) + 'static) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let closure = Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
        if let Some(message) = HostMessage::parse(&event.data()) {
            handler(message);
        }
    });
    let _ = window.add_event_listener_with_callback("message", closure.as_ref().unchecked_ref());
    closure.forget();
}

/// Cached result of `acquireVsCodeApi`.
enum Api {
    Unknown,
    Missing,
    Ready(JsValue),
}

thread_local! {
    static VSCODE_API: RefCell<Api> = const { RefCell::new(Api::Unknown) };
}

/// Returns the cached VS Code API object, acquiring it on first use. Yields
/// `None` when running outside a webview (plain browser).
fn api() -> Option<JsValue> {
    VSCODE_API.with(|cell| {
        let mut cached = cell.borrow_mut();
        match &*cached {
            Api::Ready(value) => return Some(value.clone()),
            Api::Missing => return None,
            Api::Unknown => {}
        }
        let acquired = web_sys::window()
            .and_then(|w| Reflect::get(&w, &JsValue::from_str("acquireVsCodeApi")).ok())
            .and_then(|f| f.dyn_into::<Function>().ok())
            .and_then(|f| f.call0(&JsValue::NULL).ok());
        *cached = acquired.clone().map_or(Api::Missing, Api::Ready);
        acquired
    })
}

/// Sends `{ command, payload? }` to the extension host. No-op outside VS Code.
pub fn post_message(command: &str, payload: Option<&str>) {
    let Some(vscode) = api() else {
        web_sys::console::log_1(
            &format!("vscode.postMessage({command}) skipped: not in webview").into(),
        );
        return;
    };
    let msg = js_sys::Object::new();
    let _ = Reflect::set(&msg, &"command".into(), &command.into());
    if let Some(payload) = payload {
        let _ = Reflect::set(&msg, &"payload".into(), &payload.into());
    }
    if let Ok(post) = Reflect::get(&vscode, &"postMessage".into()) {
        if let Ok(post) = post.dyn_into::<Function>() {
            let _ = post.call1(&vscode, &msg);
        }
    }
}

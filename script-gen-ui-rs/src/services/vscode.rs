//! Bridge to the VS Code webview host API (`acquireVsCodeApi`).

use std::cell::RefCell;

use js_sys::{Function, Reflect};
use wasm_bindgen::{JsCast, JsValue};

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

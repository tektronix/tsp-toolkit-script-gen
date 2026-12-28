use dioxus::prelude::*;

use crate::components::banner::{Banner, EmptyConfig};
use crate::components::main_sweep::MainSweep;
use crate::services::vscode::{self, HostMessage};
use crate::services::{status::provide_status, websocket::provide_backend};

const MAIN_CSS: Asset = asset!("/assets/main.css");
const FAVICON: Asset = asset!("/assets/favicon.ico");

/// Root component, equivalent to `app.component`.
#[component]
pub fn App() -> Element {
    let status = provide_status();
    let (data, backend) = provide_backend(status);
    // Whether the host has confirmed the generated script is open in a tab it
    // owns; drives the Open Script button highlight.
    let mut is_script_open = use_signal(|| false);

    use_hook(move || {
        vscode::listen(move |message| match message {
            HostMessage::SaveAsTarget(path) => backend.save_as(&path),
            HostMessage::ScriptEditorState(open) => is_script_open.set(open),
        });
        // Restore only the host's button-owned tab state, not whether the
        // file happens to be open elsewhere.
        vscode::post_message("get_script_editor_state", Some(""));
    });

    let config = data.sweep_config.read().clone();

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Stylesheet { href: MAIN_CSS }
        div {
            div { class: "global-banner", Banner {} }
            match config {
                Some(config) if !config.device_list.is_empty() => rsx! {
                    MainSweep { config, is_script_open: *is_script_open.read() }
                },
                Some(_) => rsx! {
                    EmptyConfig {}
                },
                None if *data.empty_system_config.read() => rsx! {
                    EmptyConfig {}
                },
                None => rsx! {},
            }
        }
    }
}

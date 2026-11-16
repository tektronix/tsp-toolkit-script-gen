use dioxus::prelude::*;

use crate::components::banner::{Banner, EmptyConfig};
use crate::components::main_sweep::MainSweep;
use crate::services::{status::provide_status, websocket::provide_backend};

const MAIN_CSS: Asset = asset!("/assets/main.css");
const FAVICON: Asset = asset!("/assets/favicon.ico");

/// Root component, equivalent to `app.component`.
#[component]
pub fn App() -> Element {
    let status = provide_status();
    let (data, _backend) = provide_backend(status);

    let config = data.sweep_config.read().clone();

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Stylesheet { href: MAIN_CSS }
        div {
            div { class: "global-banner", Banner {} }
            match config {
                Some(config) if !config.device_list.is_empty() => rsx! {
                    MainSweep { config }
                },
                Some(_) => rsx! {
                    EmptyConfig {}
                },
                None => rsx! {},
            }
        }
    }
}

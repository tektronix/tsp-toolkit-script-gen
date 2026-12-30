#![allow(non_snake_case)]

mod components;
mod model;
mod services;
mod util;

use components::app::App;

fn main() {
    dioxus::launch(App);
}

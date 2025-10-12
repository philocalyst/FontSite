// src/main.rs
use leptos::*;
use leptos_meta::*;
use leptos_router::*;

mod components;
mod models;
mod routes;
mod state;
mod utils;

use components::app::App;

fn main() {
    mount_to_body(|| {
        view! {
            <App/>
        }
    })
}

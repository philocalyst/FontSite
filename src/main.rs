// src/main.rs
use leptos::mount::mount_to_body;
use leptos::*;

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

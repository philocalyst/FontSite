// src/routes/mod.rs
use leptos::{prelude::*, *};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::use_params_map;
use leptos_router::path;

use crate::components::{font_detail_page::FontDetailPage, font_list_page::FontListPage};
use crate::models::FontSlug;

#[component]
pub fn Routes() -> impl IntoView {
    view! {
        <Router>
            <Routes>
                <Route path="/" view=FontListPage/>
                <Route path="/:slug" view=FontDetailRoute/>
            </Routes>
        </Router>
    }
}

#[component]
fn FontDetailRoute() -> impl IntoView {
    let params = use_params_map();
    let slug = move || params.with(|p| p.get("slug").and_then(|s| s.parse::<FontSlug>().ok()));

    view! {
        <Show
            when=move || slug().is_some()
            fallback=|| view! { <div>"Font not found"</div> }
        >
            <FontDetailPage slug=Signal::derive(move || slug().unwrap())/>
        </Show>
    }
}

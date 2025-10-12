// src/routes/mod.rs
use leptos::{prelude::*, *};
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::use_params_map;
use leptos_router::path;

use crate::components::{font_detail_page::FontDetailPage, font_list_page::FontListPage};
use crate::models::FontSlug;

#[component]
pub fn AppRoutes() -> impl IntoView {
    view! {
        <Router>
            <main>
                <Routes fallback=|| view! { <div>"Route not found"</div> }>
                    <Route path=path!("/") view=FontListPage/>
                    <Route path=path!("/:slug") view=FontDetailRoute/>
                </Routes>
            </main>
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

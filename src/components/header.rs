// src/components/header.rs
use leptos::{prelude::*, *};
use leptos_router::components::A;
use web_sys::KeyboardEvent;

use crate::components::filters_sidebar::FiltersSidebar;
use crate::state::use_app_state;

#[component]
pub fn Header(#[prop(default = false)] sticky: bool) -> impl IntoView {
    let state = use_app_state();
    let search_input_ref: NodeRef<html::Input> = NodeRef::new();

    // Handle "/" keyboard shortcut
    let handle_slash = window_event_listener(ev::keydown, move |ev: KeyboardEvent| {
        if ev.key() == "/" && !ev.ctrl_key() && !ev.meta_key() {
            ev.prevent_default();
            if let Some(input) = search_input_ref.get() {
                let _ = input.focus();
            }
        }
    });

    let on_search_input = move |ev| {
        let value = event_target_value(&ev);
        state.set_search_query.set(value);
    };

    let toggle_filters = move |_| {
        state.set_filters_open.update(|open| *open = !*open);
    };

    let class = if sticky { "header sticky" } else { "header" };

    view! {
        <header class=class>
            <div class="header-content">
                <A href="/" attr:class="logo">
                    <h1>"Baladi"</h1>
                </A>

                <div class="search-container">
                    <input
                        type="search"
                        placeholder="Search fonts (Press / to focus)"
                        class="search-input"
                        node_ref=search_input_ref
                        on:input=on_search_input
                        prop:value=move || state.search_query.get()
                    />
                </div>

                <button
                    class="filters-button"
                    on:click=toggle_filters
                    aria-label="Toggle filters"
                >
                    <FilterIcon/>
                    <Show when=move || !state.filters.get().is_empty()>
                        <span class="filter-count">
                            {move || state.filters.get().count()}
                        </span>
                    </Show>
                </button>
            </div>

            <FiltersSidebar
                open=state.filters_open
                filters=state.filters
                set_filters=state.set_filters
                on_close=move || state.set_filters_open.set(false)
            />
        </header>
    }
}

#[component]
fn FilterIcon() -> impl IntoView {
    view! {
        <svg
            xmlns="http://www.w3.org/2000/svg"
            width="24"
            height="24"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
        >
            <polygon points="22 3 2 3 10 12.46 10 19 14 21 14 12.46 22 3"/>
        </svg>
    }
}

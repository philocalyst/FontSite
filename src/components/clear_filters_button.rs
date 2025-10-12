// src/components/clear_filters_button.rs
use leptos::{prelude::*, *};

use crate::state::use_app_state;

#[component]
pub fn ClearFiltersButton() -> impl IntoView {
    let state = use_app_state();

    let has_filters = move || !state.filters.get().is_empty();

    let clear = move |_| {
        state.set_filters.set(Default::default());
    };

    view! {
        <Show when=has_filters>
            <button class="clear-filters-button" on:click=clear>
                "Clear Filters"
            </button>
        </Show>
    }
}

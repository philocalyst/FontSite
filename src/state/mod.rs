// src/state/mod.rs
//! Global application state

use crate::models::{ActiveFilters, LoadedFontFamily};
use leptos::prelude::{create_signal, expect_context, provide_context, ReadSignal, WriteSignal};
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub fonts: ReadSignal<Vec<Arc<LoadedFontFamily>>>,
    pub set_fonts: WriteSignal<Vec<Arc<LoadedFontFamily>>>,
    pub filters: ReadSignal<ActiveFilters>,
    pub set_filters: WriteSignal<ActiveFilters>,
    pub search_query: ReadSignal<String>,
    pub set_search_query: WriteSignal<String>,
    pub filters_open: ReadSignal<bool>,
    pub set_filters_open: WriteSignal<bool>,
}

impl AppState {
    pub fn new() -> Self {
        let (fonts, set_fonts) = create_signal(Vec::new());
        let (filters, set_filters) = create_signal(ActiveFilters::default());
        let (search_query, set_search_query) = create_signal(String::new());
        let (filters_open, set_filters_open) = create_signal(false);

        Self {
            fonts,
            set_fonts,
            filters,
            set_filters,
            search_query,
            set_search_query,
            filters_open,
            set_filters_open,
        }
    }

    pub fn filtered_fonts(&self) -> Vec<Arc<LoadedFontFamily>> {
        let fonts = self.fonts.get();
        let filters = self.filters.get();
        let query = self.search_query.get().to_lowercase();

        fonts
            .into_iter()
            .filter(|font| {
                let matches_search = if query.is_empty() {
                    true
                } else {
                    font.name.to_lowercase().contains(&query)
                        || font.summary.to_lowercase().contains(&query)
                };

                let matches_filters = filters.matches(font);

                matches_search && matches_filters
            })
            .collect()
    }
}

pub fn provide_app_state() {
    provide_context(AppState::new());
}

pub fn use_app_state() -> AppState {
    expect_context::<AppState>()
}

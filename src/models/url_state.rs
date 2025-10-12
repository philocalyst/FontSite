// src/models/url_state.rs
//! URL state management

use super::filter::ActiveFilters;
use super::playground::PlaygroundState;
use leptos_router::params::ParamsMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UrlState {
    pub query: Option<String>,
    pub filters: ActiveFilters,
    pub playground: Option<PlaygroundState>,
}

impl UrlState {
    pub fn from_query_map(params: &ParamsMap) -> Self {
        // Stub: In real implementation, parse all params
        Self {
            query: params.get("q").map(|s| s.to_string()),
            filters: ActiveFilters::default(),
            playground: None,
        }
    }

    pub fn to_query_string(&self) -> String {
        // Stub: In real implementation, serialize to query params
        let mut parts = Vec::new();

        if let Some(q) = &self.query {
            parts.push(format!("q={}", urlencoding::encode(q)));
        }

        if !parts.is_empty() {
            format!("?{}", parts.join("&"))
        } else {
            String::new()
        }
    }
}

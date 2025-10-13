// src/components/atoms/weight_toggle.rs
use crate::models::font::WeightValue;
use leptos::{prelude::*, view};

#[component]
pub fn WeightToggle(
    weights: Vec<WeightValue>,
    current_weight: Signal<WeightValue>,
    on_change: impl Fn(WeightValue) + 'static + Send + Sync,
) -> impl IntoView {
    let cycle = move |_| {
        let current = current_weight.get();
        if let Some(idx) = weights.iter().position(|w| *w == current) {
            let next_idx = (idx + 1) % weights.len();
            on_change(weights[next_idx]);
        }
    };

    view! {
        <button
            class="weight-toggle"
            on:click=cycle
            title=move || format!("Weight: {}", current_weight.get().value())
        >
            <div
                class="weight-dot"
                style:width=move || format!("{}px", current_weight.get().dot_size())
                style:height=move || format!("{}px", current_weight.get().dot_size())
            />
        </button>
    }
}

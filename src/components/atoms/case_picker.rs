// src/components/atoms/case_picker.rs
use crate::models::playground::CaseMode;
use leptos::{prelude::*, view};

#[component]
pub fn CasePicker(
    case_mode: Signal<CaseMode>,
    on_change: impl Fn(CaseMode) + 'static + Copy,
) -> impl IntoView {
    let cycle = move |_| {
        let current = case_mode.get();
        on_change(current.next());
    };

    view! {
        <button
            class="case-picker"
            on:click=cycle
            title=move || format!("Case: {}", case_mode.get().display_name())
        >
            {move || match case_mode.get() {
                CaseMode::Normal => "Aa",
                CaseMode::Lowercase => "aa",
                CaseMode::Uppercase => "AA",
                CaseMode::TitleCase => "Aa",
                CaseMode::WonkyCase => "aA",
            }}
        </button>
    }
}

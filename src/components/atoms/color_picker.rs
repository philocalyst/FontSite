// src/components/atoms/color_picker.rs
use crate::models::playground::Color;
use leptos::{prelude::*, view};

#[component]
pub fn ColorPicker(
    color: Signal<Color>,
    on_change: impl Fn(Color) + 'static + Copy,
) -> impl IntoView {
    let handle_change = move |ev| {
        let hex = event_target_value(&ev);
        if let Ok(new_color) = Color::from_hex(&hex) {
            on_change(new_color);
        }
    };

    view! {
        <div class="color-picker">
            <input
                type="color"
                class="color-input"
                prop:value=move || color.get().to_hex()
                on:input=handle_change
                aria-label="Text color"
            />
        </div>
    }
}

// src/components/atoms/slider.rs
use leptos::{prelude::*, view, Show};

#[component]
pub fn Slider(
    label: &'static str,
    value: Signal<f32>,
    on_change: impl Fn(f32) + 'static + Copy,
    min: f32,
    max: f32,
    step: f32,
    #[prop(optional)] unit: Option<&'static str>,
) -> impl IntoView {
    let handle_input = move |ev| {
        if let Ok(val) = event_target_value(&ev).parse::<f32>() {
            on_change(val);
        }
    };

    view! {
        <div class="slider-container">
            <label class="slider-label">
                {label}
                <Show when=move || unit.is_some()>
                    <span class="slider-value">
                        {move || format!("{:.2}{}", value.get(), unit.unwrap())}
                    </span>
                </Show>
            </label>
            <input
                type="range"
                class="slider"
                min=min
                max=max
                step=step
                prop:value=move || value.get()
                on:input=handle_input
            />
        </div>
    }
}

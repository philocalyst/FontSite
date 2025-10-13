// src/components/font_card.rs
use leptos::{prelude::*, view};

use leptos_router::components::A;
use std::sync::Arc;

use super::atoms::*;
use crate::models::{LoadedFontFamily, PlaygroundState, WeightValue};

#[component]
pub fn FontCard(font: Arc<LoadedFontFamily>) -> impl IntoView {
    let (playground, set_playground) = signal(PlaygroundState::default());
    let (current_weight_idx, set_current_weight_idx) = signal(0usize);

    let f = font.clone();
    let weights: Memo<Vec<WeightValue>> =
        Memo::new(move |_| f.members.iter().map(|m| m.weight).collect());

    let current_weight: Signal<WeightValue> = Signal::derive(move || {
        let idx = current_weight_idx.get();
        weights
            .get()
            .get(idx)
            .copied()
            .unwrap_or(WeightValue::new(400).unwrap())
    });

    let displayed_text = move || {
        let state = playground.get();
        state.apply_text(&state.text)
    };

    let f = font.clone();
    let font_style = move || {
        let state = playground.get();
        format!(
            "font-family: '{}'; font-size: {}; line-height: {}; letter-spacing: {}; color: {}; font-weight: {};",
            f.name,
            state.font_size.as_px(),
            state.line_spacing.value(),
            state.letter_spacing.as_em(),
            state.color.to_rgb(),
            current_weight.get().value()
        )
    };

    view! {
        <A href=format!("/{}" , font.slug) attr:class="font-card">
            <div class="font-card-header">
                <div class="font-card-title">
                    <h2>{font.name.clone()}</h2>
                    <span class="font-form">{font.form.as_str()}</span>
                </div>

                <div class="font-card-controls">
                    <color_picker::ColorPicker
                        color=Signal::derive(move || playground.get().color)
                        on_change=move |color| {
                            set_playground.update(|p| p.color = color);
                        }
                    />

                    <case_picker::CasePicker
                        case_mode=Signal::derive(move || playground.get().case_mode)
                        on_change=move |case| {
                            set_playground.update(|p| p.case_mode = case);
                        }
                    />

                    <weight_toggle::WeightToggle
                        weights=weights.get()
                        current_weight=current_weight
                        on_change=move |weight| {
                            if let Some(idx) = weights.get().iter().position(|w| *w == weight) {
                                set_current_weight_idx.set(idx);
                            }
                        }
                    />
                </div>
            </div>

            <div class="font-playground" contenteditable="true" style=font_style>
                {displayed_text}
            </div>

            <div class="font-card-sliders">
                <slider::Slider
                    label="Size"
                    value=Signal::derive(move || playground.get().font_size.value())
                    on_change=move |val| {
                        set_playground.update(|p| p.font_size = crate::models::playground::FontSize::new(val));
                    }
                    min=crate::models::playground::FontSize::min()
                    max=crate::models::playground::FontSize::max()
                    step=1.0
                    unit="px"
                />

                <slider::Slider
                    label="Line Spacing"
                    value=Signal::derive(move || playground.get().line_spacing.value())
                    on_change=move |val| {
                        set_playground.update(|p| p.line_spacing = crate::models::playground::LineSpacing::new(val));
                    }
                    min=crate::models::playground::LineSpacing::min()
                    max=crate::models::playground::LineSpacing::max()
                    step=0.05
                />

                <slider::Slider
                    label="Letter Spacing"
                    value=Signal::derive(move || playground.get().letter_spacing.value())
                    on_change=move |val| {
                        set_playground.update(|p| p.letter_spacing = crate::models::playground::LetterSpacing::new(val));
                    }
                    min=crate::models::playground::LetterSpacing::min()
                    max=crate::models::playground::LetterSpacing::max()
                    step=0.01
                    unit="em"
                />
            </div>
        </A>
    }
}

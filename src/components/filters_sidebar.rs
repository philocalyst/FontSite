// src/components/filters_sidebar.rs
use leptos::{prelude::*, *};

use crate::components::atoms::multi_select::*;
use crate::models::{
    ActiveFilters, Appearance, Calligraphy, Feeling, FontForm, Technology, WritingSystem,
};

#[component]
pub fn FiltersSidebar(
    open: ReadSignal<bool>,
    filters: ReadSignal<ActiveFilters>,
    set_filters: WriteSignal<ActiveFilters>,
    on_close: impl Fn() + 'static + Copy + Send + Sync,
) -> impl IntoView {
    let backdrop_click = move |_| {
        on_close();
    };

    let sidebar_click = move |ev: ev::MouseEvent| {
        ev.stop_propagation();
    };

    view! {
        <Show when=move || open.get()>
            <div class="filters-overlay" on:click=backdrop_click>
                <aside class="filters-sidebar" on:click=sidebar_click>
                    <div class="filters-header">
                        <h2>"Filters"</h2>
                        <button class="close-button" on:click=move |_| on_close()>
                            "×"
                        </button>
                    </div>

                    <div class="filters-content">
                        <FilterSection title="Font Form">
                            <MultiSelect
                                options=FontForm::all().to_vec()
                                selected=Signal::derive(move || filters.get().font_forms.clone())
                                on_change=move |forms| {
                                    set_filters.update(|f| f.font_forms = forms);
                                }
                                display=|form| form.as_str()
                            />
                        </FilterSection>

                        <FilterSection title="Writing System">
                            <MultiSelect
                                options=WritingSystem::all_common().to_vec()
                                selected=Signal::derive(move || filters.get().writing_systems.clone())
                                on_change=move |systems| {
                                    set_filters.update(|f| f.writing_systems = systems);
                                }
                                display=|ws| ws.display_name()
                            />
                        </FilterSection>

                        <FilterSection title="Feeling">
                            <MultiSelect
                                options=Feeling::all().to_vec()
                                selected=Signal::derive(move || filters.get().feelings.clone())
                                on_change=move |feelings| {
                                    set_filters.update(|f| f.feelings = feelings);
                                }
                                display=|f| f.display_name()
                            />
                        </FilterSection>

                        <FilterSection title="Appearance">
                            <MultiSelect
                                options=Appearance::all().to_vec()
                                selected=Signal::derive(move || filters.get().appearances.clone())
                                on_change=move |appearances| {
                                    set_filters.update(|f| f.appearances = appearances);
                                }
                                display=|a| a.display_name()
                            />
                        </FilterSection>

                        <FilterSection title="Calligraphy">
                            <MultiSelect
                                options=Calligraphy::all().to_vec()
                                selected=Signal::derive(move || filters.get().calligraphies.clone())
                                on_change=move |cals| {
                                    set_filters.update(|f| f.calligraphies = cals);
                                }
                                display=|c| c.display_name()
                            />
                        </FilterSection>

                        <FilterSection title="Technology">
                            <MultiSelect
                                options=Technology::all().to_vec()
                                selected=Signal::derive(move || filters.get().technologies.clone())
                                on_change=move |techs| {
                                    set_filters.update(|f| f.technologies = techs);
                                }
                                display=|t| t.display_name()
                            />
                        </FilterSection>
                    </div>
                </aside>
            </div>
        </Show>
    }
}

#[component]
fn FilterSection(title: &'static str, children: Children) -> impl IntoView {
    view! {
        <section class="filter-section">
            <h3 class="filter-section-title">{title}</h3>
            <div class="filter-section-content">{children()}</div>
        </section>
    }
}

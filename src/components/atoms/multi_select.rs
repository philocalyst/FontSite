// src/components/atoms/multi_select.rs
use leptos::{prelude::*, view};
use std::collections::HashSet;
use std::hash::Hash;

#[component]
pub fn MultiSelect<T>(
    options: Vec<T>,
    selected: Signal<HashSet<T>>,
    on_change: impl Fn(HashSet<T>) + 'static + Copy + Send + Sync,
    display: impl Fn(&T) -> &str + 'static + Copy + Send + Sync,
) -> impl IntoView
where
    T: Clone + PartialEq + Eq + Hash + 'static + Send + Sync,
{
    let toggle = move |option: T| {
        let mut new_selected = selected.get();
        if new_selected.contains(&option) {
            new_selected.remove(&option);
        } else {
            new_selected.insert(option);
        }
        on_change(new_selected);
    };

    view! {
        <div class="multi-select">
            <For
                each=move || options.clone()
                key=move |opt| display(opt).to_string()
                children=move |option: T| {
                    // Prepare owned data up front
                    let label: String = display(&option).to_string();
                    let option_for_toggle = option.clone();
                    let option_for_selected = option.clone();

                    // reactive selected predicate captures an owned T clone
                    let is_selected = move || selected.get().contains(&option_for_selected);

                    view! {
                        <button
                            class="multi-select-option"
                            class:selected=is_selected
                            on:click=move |_| toggle(option_for_toggle.clone())
                        >
                            {label.clone()}
                        </button>
                    }
                }
            />
        </div>
    }
}

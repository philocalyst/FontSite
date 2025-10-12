// src/components/atoms/multi_select.rs
use leptos::{prelude::*, view, For};
use std::collections::HashSet;
use std::hash::Hash;

#[component]
pub fn MultiSelect<T>(
    options: Vec<T>,
    selected: Signal<HashSet<T>>,
    on_change: impl Fn(HashSet<T>) + 'static + Copy,
    display: impl Fn(&T) -> &str + 'static + Copy,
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
                key=|opt| display(opt).to_string()
                children=move |option: T| {
                    let opt_clone = option.clone();
                    let is_selected = move || selected.get().contains(&opt_clone);

                    view! {
                        <button
                            class="multi-select-option"
                            class:selected=is_selected
                            on:click=move |_| toggle(option.clone())
                        >
                            {display(&option)}
                        </button>
                    }
                }
            />
        </div>
    }
}

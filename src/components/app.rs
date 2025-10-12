// src/components/app.rs
use leptos::prelude::ElementChild;
use leptos::*;
use leptos_meta::*;

use crate::routes::AppRoutes;
use crate::state::provide_app_state;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    provide_app_state();

    view! {
        <Html lang="en"/>
        <Meta charset="utf-8"/>
        <Meta name="viewport" content="width=device-width, initial-scale=1"/>
        <Title text="Baladi - Font Discovery"/>

        <main class="app">
            <Routes/>
        </main>
    }
}

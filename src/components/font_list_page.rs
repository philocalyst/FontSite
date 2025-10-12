// src/components/font_list_page.rs
use leptos::{prelude::*, *};

use super::clear_filters_button::ClearFiltersButton;
use super::font_card::FontCard;
use super::footer::Footer;
use super::header::Header;
use crate::state::use_app_state;

#[component]
pub fn FontListPage() -> impl IntoView {
    let state = use_app_state();
    let filtered_fonts = create_memo(move |_| state.filtered_fonts());

    view! {
        <div class="font-list-page">
            <Header sticky=false/>

            <div class="font-grid">
                <For
                    each=move || filtered_fonts.get()
                    key=|font| font.slug.clone()
                    children=move |font| {
                        view! { <FontCard font=font/> }
                    }
                />
            </div>

            <ClearFiltersButton/>
            <Footer/>
        </div>
    }
}

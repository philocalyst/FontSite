// src/components/font_detail_page.rs
use leptos::{prelude::*, *};
use std::rc::Rc;
use std::sync::Arc;

use super::atoms::slider::Slider;
use super::download_modal::DownloadModal;
use super::footer::Footer;
use super::header::Header;
use crate::models::{FontSlug, LoadedFontFamily, PlaygroundState};
use crate::state::use_app_state;

#[component]
pub fn FontDetailPage(slug: Signal<FontSlug>) -> impl IntoView {
    let state = use_app_state();
    let (download_open, set_download_open) = create_signal(false);
    let (global_playground, set_global_playground) = create_signal(PlaygroundState::default());

    let font = create_memo(move |_| state.fonts.get().into_iter().find(|f| f.slug == slug.get()));

    view! {
        <div class="font-detail-page">
            <Header sticky=true/>

            <Show
                when=move || font.get().is_some()
                fallback=|| view! { <div class="not-found">"Font not found"</div> }
            >
                {move || {
                    let f = font.get().unwrap();

                    let f_mems = f.clone();
                    view! {
                        <div class="font-detail-content">
                            <FontDetailHeader
                                font=f.clone()
                                on_download=move || set_download_open.set(true)
                            />

                            <section class="weights-section">
                                <h2>"Available Weights"</h2>
                                <div class="global-controls">
                                    <Slider
                                        label="Size"
                                        value=Signal::derive(move || global_playground.get().font_size.value())
                                        on_change=move |val| {
                                            set_global_playground.update(|p| {
                                                p.font_size = crate::models::playground::FontSize::new(val);
                                            });
                                        }
                                        min=crate::models::playground::FontSize::min()
                                        max=crate::models::playground::FontSize::max()
                                        step=1.0
                                        unit="px"
                                    />
                                    <Slider
                                        label="Line Spacing"
                                        value=Signal::derive(move || global_playground.get().line_spacing.value())
                                        on_change=move |val| {
                                            set_global_playground.update(|p| {
                                                p.line_spacing = crate::models::playground::LineSpacing::new(val);
                                            });
                                        }
                                        min=crate::models::playground::LineSpacing::min()
                                        max=crate::models::playground::LineSpacing::max()
                                        step=0.05
                                    />
                                    <Slider
                                        label="Letter Spacing"
                                        value=Signal::derive(move || global_playground.get().letter_spacing.value())
                                        on_change=move |val| {
                                            set_global_playground.update(|p| {
                                                p.letter_spacing = crate::models::playground::LetterSpacing::new(val);
                                            });
                                        }
                                        min=crate::models::playground::LetterSpacing::min()
                                        max=crate::models::playground::LetterSpacing::max()
                                        step=0.01
                                        unit="em"
                                    />
                                </div>

                                <div class="weight-list">
                                    <For
                                        each=move || f.members.clone()
                                        key=|m| m.style_name.clone()
                                        children=move |member| {
                                            view! {
                                                <WeightPlayground
                                                    member=member
                                                    playground=global_playground
                                                />
                                            }
                                        }
                                    />
                                </div>
                            </section>

                            <FontMetadata font=f_mems.clone()/>
                            <FontAbout font=f_mems.clone()/>
                            <FontContributors font=f_mems.as_ref().clone()/>

                            <DownloadModal
                                open=download_open
                                font=f_mems.clone()
                                on_close=move || set_download_open.set(false)
                            />
                        </div>
                    }
                }}
            </Show>

            <Footer/>
        </div>
    }
}

#[component]
fn FontDetailHeader(
    font: Arc<LoadedFontFamily>,
    on_download: impl Fn() + 'static + Copy,
) -> impl IntoView {
    view! {
        <header class="font-detail-header">
            <div>
                <h1>{font.name.clone()}</h1>
                <p class="font-form">{font.form.as_str()}</p>
            </div>
            <button class="download-button" on:click=move |_| on_download()>
                "Download"
            </button>
        </header>
    }
}

#[component]
fn WeightPlayground(
    member: crate::models::font::FontMember,
    playground: ReadSignal<PlaygroundState>,
) -> impl IntoView {
    let font_style = move || {
        let p = playground.get();
        format!(
            "font-size: {}; line-height: {}; letter-spacing: {}; font-weight: {};",
            p.font_size.as_px(),
            p.line_spacing.value(),
            p.letter_spacing.as_em(),
            member.weight.value()
        )
    };

    view! {
        <div class="weight-item">
            <div class="weight-info">
                <span class="weight-name">{member.style_name.clone()}</span>
                <span class="weight-value">{member.weight.value()}</span>
            </div>
            <div class="weight-playground" contenteditable="true" style=font_style>
                {move || {
                    let p = playground.get();
                    p.apply_text(&p.text)
                }}
            </div>
        </div>
    }
}

#[component]
fn FontMetadata(font: Arc<LoadedFontFamily>) -> impl IntoView {
    let website = font.website.clone();
    view! {
        <section class="font-metadata">
            <h2>"Metadata"</h2>
            <dl>
                <dt>"License"</dt>
                <dd>{font.license.clone()}</dd>
                <dt>"Publication Date"</dt>
                <dd>{font.publication_date.clone()}</dd>
                <Show when=move || website.is_some()>
                    <dt>"Website"</dt>
                    <dd>
                        <a href=font.website.clone().unwrap() target="_blank">
                            {font.website.clone().unwrap()}
                        </a>
                    </dd>
                </Show>
            </dl>
        </section>
    }
}

#[component]
fn FontAbout(font: Arc<LoadedFontFamily>) -> impl IntoView {
    let description = font.description.clone();
    view! {
        <section class="font-about">
            <h2>"About"</h2>
            <p class="summary">{font.summary.clone()}</p>
            <Show when=move || description.is_some()>
                <p class="description">{font.description.clone().unwrap()}</p>
            </Show>
        </section>
    }
}

#[component]
fn FontContributors(font: LoadedFontFamily) -> impl IntoView {
    let foundry_name = font.foundry.name.clone();
    let foundry_website = Memo::new(move |_| font.foundry.website.clone());
    let designers = Memo::new(move |_| font.designers.clone());
    let contributors = Memo::new(move |_| font.contributors.clone());

    view! {
        <section class="font-contributors">
            <h2>"Contributors"</h2>

            <div class="foundry">
                <h3>"Foundry"</h3>
                <p>{foundry_name}</p>
                <Show when=move || foundry_website.get().is_some()>
                    <a href=foundry_website.get().clone().unwrap() target="_blank">
                        "Website"
                    </a>
                </Show>
            </div>

            <Show when=move || !designers.get().is_empty()>
                <div class="designers">
                    <h3>"Designers"</h3>
                    <ul>
                        <For
                            each=move || designers.get()
                            key=|p| p.name.clone()
                            children=move |person| {
                                view! { <PersonCard person=person/> }
                            }
                        />
                    </ul>
                </div>
            </Show>

            <Show when=move || !contributors.get().is_empty()>
                <div class="contributors">
                    <h3>"Contributors"</h3>
                    <ul>
                        <For
                            each=move || contributors.get()
                            key=|p| p.name.clone()
                            children=move |person| {
                                view! { <PersonCard person=person/> }
                            }
                        />
                    </ul>
                </div>
            </Show>
        </section>
    }
}

#[component]
fn PersonCard(person: crate::models::Person) -> impl IntoView {
    let role = person.role.clone();
    let website = person.website.clone();
    view! {
        <li class="person-card">
            <span class="person-name">{person.name.clone()}</span>
            <Show when=move || role.is_some()>
                <span class="person-role">{person.role.clone().unwrap()}</span>
            </Show>
            <Show when=move || website.is_some()>
                <a href=person.website.clone().unwrap() target="_blank">
                    "Website"
                </a>
            </Show>
        </li>
    }
}

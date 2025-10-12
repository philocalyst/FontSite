// src/components/download_modal.rs
use leptos::{prelude::*, *};
use std::sync::Arc;

use crate::models::LoadedFontFamily;

#[component]
pub fn DownloadModal(
    open: ReadSignal<bool>,
    font: Arc<LoadedFontFamily>,
    on_close: impl Fn() + 'static + Copy,
) -> impl IntoView {
    let backdrop_click = move |_| {
        on_close();
    };

    let modal_click = move |ev: ev::MouseEvent| {
        ev.stop_propagation();
    };

    // Stub: Generate download links and embed code
    let download_ttf = move || format!("/downloads/{}.ttf", font.slug);
    let download_woff2 = move || format!("/downloads/{}.woff2", font.slug);

    let css_embed = move || {
        format!(
            "@font-face {{\n  font-family: '{}';\n  src: url('{}') format('woff2');\n}}",
            font.name,
            download_woff2()
        )
    };

    view! {
        <Show when=move || open.get()>
            <div class="modal-overlay" on:click=backdrop_click>
                <div class="modal download-modal" on:click=modal_click>
                    <div class="modal-header">
                        <h2>"Download " {font.name.clone()}</h2>
                        <button class="close-button" on:click=move |_| on_close()>
                            "×"
                        </button>
                    </div>

                    <div class="modal-content">
                        <section class="download-section">
                            <h3>"Direct Download"</h3>
                            <div class="download-links">
                                <a href=download_ttf() download class="download-link">
                                    "TTF"
                                </a>
                                <a href=download_woff2() download class="download-link">
                                    "WOFF2"
                                </a>
                            </div>
                        </section>

                        <section class="embed-section">
                            <h3>"CSS Embed"</h3>
                            <pre class="code-block">
                                <code>{css_embed}</code>
                            </pre>
                            <button class="copy-button">"Copy to Clipboard"</button>
                        </section>
                    </div>
                </div>
            </div>
        </Show>
    }
}

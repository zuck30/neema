use leptos::prelude::*;

use crate::updater::{UpdateState, UpdateStatus};

#[component]
pub fn UpdateBanner() -> impl IntoView {
    let update = expect_context::<UpdateState>();
    move || {
        if update.dismissed.get() {
            return None;
        }
        match update.status.get() {
            UpdateStatus::Available => Some(
                view! {
                    <div class="update-card" role="status">
                        <div class="update-card-head">
                            <div class="update-card-title">
                                <img class="flaticon" src="/flaticon-apply.png" alt="" />
                                <span>"Update available"</span>
                            </div>
                            <button
                                type="button"
                                class="icon-btn small update-dismiss"
                                aria-label="dismiss update"
                                on:click=move |_| update.dismiss()
                            >
                                "×"
                            </button>
                        </div>
                        <p class="update-card-text">
                            {move || {
                                update
                                    .version
                                    .get()
                                    .map(|version| format!("neema v{version} is ready to download."))
                                    .unwrap_or_default()
                            }}
                        </p>
                        <div class="update-card-actions">
                            <button
                                type="button"
                                class="btn subtle small"
                                on:click=move |_| update.dismiss()
                            >
                                "Later"
                            </button>
                            <button
                                type="button"
                                class="btn primary small"
                                on:click=move |_| update.install()
                            >
                                "Install update"
                            </button>
                        </div>
                    </div>
                }
                .into_any(),
            ),
            UpdateStatus::Downloading => Some(
                view! {
                    <div class="update-card" role="status">
                        <div class="update-card-head">
                            <div class="update-card-title">
                                <img class="flaticon" src="/flaticon-retry.png" alt="" />
                                <span>{move || update.progress_label.get()}</span>
                            </div>
                        </div>
                        <div class="update-progress">
                            <div
                                class="update-progress-fill"
                                style=move || {
                                    format!(
                                        "width: {:.0}%",
                                        update.progress.get().clamp(0.0, 1.0) * 100.0,
                                    )
                                }
                            ></div>
                        </div>
                        <p class="update-card-text">
                            {move || {
                                format!("{:.0}%", update.progress.get().clamp(0.0, 1.0) * 100.0)
                            }}
                        </p>
                    </div>
                }
                .into_any(),
            ),
            UpdateStatus::Ready => Some(
                view! {
                    <div class="update-card" role="status">
                        <div class="update-card-head">
                            <div class="update-card-title">
                                <img class="flaticon" src="/flaticon-apply.png" alt="" />
                                <span>"Update ready"</span>
                            </div>
                        </div>
                        <p class="update-card-text">
                            {move || {
                                update
                                    .version
                                    .get()
                                    .map(|version| {
                                        format!("neema v{version} is installed. Restart to use it.")
                                    })
                                    .unwrap_or_default()
                            }}
                        </p>
                        <div class="update-card-actions">
                            <button
                                type="button"
                                class="btn subtle small"
                                on:click=move |_| update.dismiss()
                            >
                                "Later"
                            </button>
                            <button
                                type="button"
                                class="btn primary small"
                                on:click=move |_| update.restart()
                            >
                                "Restart neema"
                            </button>
                        </div>
                    </div>
                }
                .into_any(),
            ),
            UpdateStatus::Failed => Some(
                view! {
                    <div class="update-card" role="alert">
                        <div class="update-card-head">
                            <div class="update-card-title">
                                <img class="flaticon" src="/flaticon-delete.png" alt="" />
                                <span>"Update failed"</span>
                            </div>
                            <button
                                type="button"
                                class="icon-btn small update-dismiss"
                                aria-label="dismiss update"
                                on:click=move |_| update.dismiss()
                            >
                                "×"
                            </button>
                        </div>
                        <p class="update-card-text">
                            "Could not install the update. Check your connection and try again."
                        </p>
                        <div class="update-card-actions">
                            <button
                                type="button"
                                class="btn subtle small"
                                on:click=move |_| update.dismiss()
                            >
                                "Dismiss"
                            </button>
                            <button
                                type="button"
                                class="btn primary small"
                                on:click=move |_| update.install()
                            >
                                "Try again"
                            </button>
                        </div>
                    </div>
                }
                .into_any(),
            ),
            UpdateStatus::Idle | UpdateStatus::Checking => None,
        }
    }
}

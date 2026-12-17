use leptos::prelude::*;

use crate::store::{AppStore, ToastKind};

#[component]
pub fn ToastView() -> impl IntoView {
    let store = expect_context::<AppStore>();

    view! {
        {move || {
            store.toast.get().map(|toast| {
                let class = match toast.kind {
                    ToastKind::Info => "toast info",
                    ToastKind::Success => "toast success",
                    ToastKind::Warning => "toast warning",
                    ToastKind::Error => "toast error",
                };
                view! {
                    <div class=class role="status">
                        <span class="toast-message">{toast.message}</span>
                        <button
                            class="toast-close"
                            aria-label="dismiss"
                            on:click=move |_| store.dismiss_toast()
                        >
                            "×"
                        </button>
                    </div>
                }
            })
        }}
    }
}

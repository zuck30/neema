use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{spawn_local, JsFuture};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    Available,
    Downloading,
    Ready,
    Failed,
}

#[derive(Clone, Copy)]
pub struct UpdateState {
    pub status: RwSignal<UpdateStatus>,
    pub version: RwSignal<Option<String>>,
    pub progress: RwSignal<f32>,
    pub progress_label: RwSignal<String>,
    pub dismissed: RwSignal<bool>,
}

impl UpdateState {
    pub fn new() -> Self {
        Self {
            status: RwSignal::new(UpdateStatus::Idle),
            version: RwSignal::new(None),
            progress: RwSignal::new(0.0),
            progress_label: RwSignal::new("Downloading update".into()),
            dismissed: RwSignal::new(false),
        }
    }

    pub fn start_check(self) {
        if self.status.get_untracked() != UpdateStatus::Idle {
            return;
        }
        self.status.set(UpdateStatus::Checking);
        spawn_local(async move {
            match JsFuture::from(crate::bridge::check_for_update()).await {
                Ok(value) => {
                    let version = value.as_string().unwrap_or_default();
                    if version.trim().is_empty() {
                        self.status.set(UpdateStatus::Idle);
                    } else {
                        self.version.set(Some(version));
                        self.status.set(UpdateStatus::Available);
                    }
                }
                Err(error) => {
                    tracing::debug!(?error, "update check failed");
                    self.status.set(UpdateStatus::Idle);
                }
            }
        });
    }

    pub fn install(self) {
        if !matches!(
            self.status.get_untracked(),
            UpdateStatus::Available | UpdateStatus::Failed
        ) {
            return;
        }
        self.status.set(UpdateStatus::Downloading);
        self.progress.set(0.0);
        self.progress_label.set("Downloading update".into());
        spawn_local(async move {
            let progress_signal = self.progress;
            let label_signal = self.progress_label;
            let callback =
                Closure::<dyn FnMut(f64, String)>::new(move |fraction: f64, label: String| {
                    progress_signal.set(fraction.clamp(0.0, 1.0) as f32);
                    if !label.is_empty() {
                        label_signal.set(label);
                    }
                });
            let result = JsFuture::from(crate::bridge::install_update(
                callback.as_ref().unchecked_ref(),
            ))
            .await;
            drop(callback);
            match result {
                Ok(value) if value.as_bool() == Some(true) => {
                    self.progress.set(1.0);
                    self.status.set(UpdateStatus::Ready);
                }
                _ => {
                    self.status.set(UpdateStatus::Failed);
                }
            }
        });
    }

    pub fn restart(self) {
        spawn_local(async move {
            let _ = JsFuture::from(crate::bridge::relaunch_app()).await;
        });
    }

    pub fn dismiss(self) {
        self.dismissed.set(true);
    }
}

impl Default for UpdateState {
    fn default() -> Self {
        Self::new()
    }
}

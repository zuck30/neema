use leptos::prelude::*;

use crate::bridge;
use crate::layout::{LayoutState, WallpaperFit};
use crate::tauri_api::WallpaperInfo;

pub fn wallpaper_url(info: &WallpaperInfo) -> String {
    format!("{}?v={}", bridge::asset_url(&info.path), info.version)
}

pub fn wallpaper_css(url: &str, fit: WallpaperFit) -> String {
    format!(
        "background-image: url(\"{url}\"); background-size: {}; background-repeat: {};",
        fit.css_size(),
        fit.css_repeat()
    )
}

/// Full-window wallpaper behind the workbench, with the theme scrim above it.
#[component]
pub fn WallpaperLayer() -> impl IntoView {
    let layout = expect_context::<LayoutState>();
    move || {
        let info = layout.wallpaper_file.get()?;
        let settings = layout.layout.with(|current| current.wallpaper.clone());
        if !settings.enabled {
            return None;
        }
        let url = wallpaper_url(&info);
        Some(view! {
            <div class="wallpaper-layer" aria-hidden="true">
                <div class="wallpaper-image" style=wallpaper_css(&url, settings.fit)></div>
                <div class="wallpaper-scrim"></div>
            </div>
        })
    }
}

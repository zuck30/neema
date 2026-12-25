use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = invoke)]
    pub fn invoke(command: &str, args: JsValue) -> js_sys::Promise;

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = listen)]
    pub fn listen(event: &str, handler: &js_sys::Function) -> js_sys::Promise;

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = mountTerminal)]
    pub fn mount_terminal(
        key: u32,
        container: &web_sys::HtmlElement,
        on_data: &js_sys::Function,
        on_resize: &js_sys::Function,
        on_alternate: &js_sys::Function,
    ) -> bool;

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = attachTerminal)]
    pub fn attach_terminal(key: u32, container: &web_sys::HtmlElement) -> bool;

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = writeBase64)]
    pub fn write_base64(key: u32, data: &str);

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = clearTerminal)]
    pub fn clear_terminal(key: u32);

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = resetTerminal)]
    pub fn reset_terminal(key: u32);

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = focusTerminal)]
    pub fn focus_terminal(key: u32);

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = disposeTerminal)]
    pub fn dispose_terminal(key: u32);

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = closeWindow)]
    pub fn close_window();

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = assetUrl)]
    pub fn asset_url(path: &str) -> String;

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = terminalSize)]
    pub fn terminal_size(key: u32) -> js_sys::Array;

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = isAlternate)]
    pub fn is_alternate(key: u32) -> bool;

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = applyTerminalTheme)]
    pub fn apply_terminal_theme(
        theme_json: &str,
        font_family: &str,
        font_size: u8,
        line_height: f32,
    );

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = scheduleTerminalFit)]
    pub fn schedule_terminal_fit();

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = blurTerminal)]
    pub fn blur_terminal();

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = setTerminalInputEnabled)]
    pub fn set_terminal_input_enabled(enabled: bool);

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = zoomIn)]
    pub fn zoom_in() -> f64;

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = zoomOut)]
    pub fn zoom_out() -> f64;

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = zoomReset)]
    pub fn zoom_reset() -> f64;

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = checkForUpdate)]
    pub fn check_for_update() -> js_sys::Promise;

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = installUpdate)]
    pub fn install_update(on_progress: &js_sys::Function) -> js_sys::Promise;

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = relaunchApp)]
    pub fn relaunch_app() -> js_sys::Promise;
}

/// Read one terminal viewport size as a `(cols, rows)` pair.
pub fn current_terminal_size(key: u32) -> (u16, u16) {
    let size = terminal_size(key);
    let cols = size
        .get(0)
        .as_f64()
        .unwrap_or(80.0)
        .clamp(1.0, u16::MAX as f64) as u16;
    let rows = size
        .get(1)
        .as_f64()
        .unwrap_or(24.0)
        .clamp(1.0, u16::MAX as f64) as u16;
    (cols, rows)
}

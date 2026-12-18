use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = invoke)]
    pub fn invoke(command: &str, args: JsValue) -> js_sys::Promise;

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = listen)]
    pub fn listen(event: &str, handler: &js_sys::Function) -> js_sys::Promise;

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = mountTerminal)]
    pub fn mount_terminal(
        container: &web_sys::HtmlElement,
        on_data: &js_sys::Function,
        on_resize: &js_sys::Function,
        on_alternate: &js_sys::Function,
    ) -> bool;

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = writeBase64)]
    pub fn write_base64(data: &str);

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = clearTerminal)]
    pub fn clear_terminal();

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = resetTerminal)]
    pub fn reset_terminal();

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = focusTerminal)]
    pub fn focus_terminal();

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = closeWindow)]
    pub fn close_window();

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = assetUrl)]
    pub fn asset_url(path: &str) -> String;

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = terminalSize)]
    pub fn terminal_size() -> js_sys::Array;

    #[wasm_bindgen(js_namespace = ["window", "__neema"], js_name = isAlternate)]
    pub fn is_alternate() -> bool;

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
}

/// Read the current xterm viewport size as a `(cols, rows)` pair.
pub fn current_terminal_size() -> (u16, u16) {
    let size = terminal_size();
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

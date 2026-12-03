//! Fenêtre de décompte du retardateur.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

const COUNTDOWN: &str = "countdown";

/// Petit décompte qui ne prend pas le focus : on peut préparer l'écran pendant ce temps.
pub fn show_countdown(app: &AppHandle, seconds: u32) -> tauri::Result<()> {
    hide_countdown(app);
    WebviewWindowBuilder::new(
        app,
        COUNTDOWN,
        WebviewUrl::App(format!("countdown.html?seconds={seconds}").into()),
    )
    .title("SnapScreen — retardateur")
    .position(24.0, 48.0)
    .inner_size(200.0, 64.0)
    .decorations(false)
    .resizable(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .focused(false)
    .accept_first_mouse(true)
    .build()?;
    Ok(())
}

pub fn hide_countdown(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(COUNTDOWN)
        && let Err(e) = window.destroy()
    {
        eprintln!("retardateur : {e}");
    }
}

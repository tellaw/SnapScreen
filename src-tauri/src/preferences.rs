//! Fenêtre des réglages. Au premier lancement, ou tant que la capture d'écran
//! n'est pas autorisée, elle sert d'accueil.

use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_opener::OpenerExt;

use crate::{
    platform,
    settings::{self, Mode, Settings},
    shortcuts::{self, Binding, Failure, Shortcuts},
    updates,
};

pub const LABEL: &str = "preferences";

const SCREEN_PANE: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture";
const ACCESSIBILITY_PANE: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";

#[derive(Default)]
pub struct State {
    welcome: AtomicBool,
}

pub fn show(app: &AppHandle) -> tauri::Result<()> {
    let window = match app.get_webview_window(LABEL) {
        Some(window) => window,
        None => {
            let window =
                WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("preferences.html".into()))
                    .title("SnapScreen — réglages")
                    .inner_size(620.0, 780.0)
                    .min_inner_size(520.0, 420.0)
                    .visible(false)
                    .build()?;
            let handle = app.clone();
            // Fermée pendant la saisie d'un raccourci : ils sont rétablis.
            window.on_window_event(move |event| {
                if matches!(event, WindowEvent::Destroyed) {
                    handle
                        .state::<State>()
                        .welcome
                        .store(false, Ordering::SeqCst);
                    shortcuts::apply(&handle);
                }
            });
            window
        }
    };
    platform::present(&window)
}

/// À appeler au lancement : l'accueil ne s'impose qu'au premier, ou quand
/// SnapScreen ne peut pas encore capturer.
pub fn welcome_if_needed(app: &AppHandle) {
    let first = !settings::load(app).welcomed;
    if !first && snapscreen_capture::has_permission() {
        return;
    }
    app.state::<State>().welcome.store(true, Ordering::SeqCst);
    if let Err(e) = show(app)
        .map_err(|e| e.to_string())
        .and_then(|()| settings::update(app, |s| s.welcomed = true))
    {
        eprintln!("accueil : {e}");
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preferences {
    settings: Settings,
    welcome: bool,
    failures: Vec<Failure>,
    /// Absent en développement : on n'inscrit pas un binaire de travail à la session.
    autostart: Option<bool>,
    screen_allowed: bool,
    accessibility_allowed: bool,
    version: String,
    development: bool,
}

fn read(app: &AppHandle) -> Preferences {
    let development = cfg!(debug_assertions);
    Preferences {
        settings: settings::load(app),
        welcome: app.state::<State>().welcome.load(Ordering::SeqCst),
        failures: shortcuts::failures(app),
        autostart: (!development).then(|| app.autolaunch().is_enabled().unwrap_or(false)),
        screen_allowed: snapscreen_capture::has_permission(),
        accessibility_allowed: snapscreen_capture::can_scroll(false),
        version: app.package_info().version.to_string(),
        development,
    }
}

#[tauri::command]
pub fn get_preferences(app: AppHandle) -> Preferences {
    read(&app)
}

#[tauri::command]
pub fn show_preferences(app: AppHandle) -> Result<(), String> {
    show(&app).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_shortcut(app: AppHandle, mode: Mode, binding: Binding) -> Result<Preferences, String> {
    let next = settings::load(&app).shortcuts.with(mode, binding);
    let saved = next.and_then(|next| settings::update(&app, |s| s.shortcuts = next));
    // Rétablis dans tous les cas : la saisie les avait libérés.
    shortcuts::apply(&app);
    saved.map(|()| read(&app))
}

#[tauri::command]
pub fn reset_shortcuts(app: AppHandle) -> Result<Preferences, String> {
    settings::update(&app, |s| s.shortcuts = Shortcuts::default())?;
    shortcuts::apply(&app);
    Ok(read(&app))
}

#[tauri::command]
pub fn record_shortcut(app: AppHandle, active: bool) {
    if active {
        shortcuts::suspend(&app);
    } else {
        shortcuts::apply(&app);
    }
}

#[tauri::command]
pub fn set_check_updates(app: AppHandle, enabled: bool) -> Result<Preferences, String> {
    settings::update(&app, |s| s.check_updates = enabled)?;
    Ok(read(&app))
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<Preferences, String> {
    if cfg!(debug_assertions) {
        return Err("Disponible dans l'application installée.".to_string());
    }
    let launcher = app.autolaunch();
    if enabled {
        launcher.enable()
    } else {
        launcher.disable()
    }
    .map_err(|e| e.to_string())?;
    Ok(read(&app))
}

#[tauri::command]
pub fn close_preferences(app: AppHandle) -> Result<(), String> {
    match app.get_webview_window(LABEL) {
        Some(window) => window.close().map_err(|e| e.to_string()),
        None => Ok(()),
    }
}

/// Demande l'autorisation au système, qui n'affiche sa fenêtre qu'une fois, puis
/// ouvre le panneau des réglages correspondant.
#[tauri::command]
pub fn allow(app: AppHandle, permission: String) -> Result<(), String> {
    let pane = match permission.as_str() {
        "screen" => {
            snapscreen_capture::request_permission();
            SCREEN_PANE
        }
        "accessibility" => {
            snapscreen_capture::can_scroll(true);
            ACCESSIBILITY_PANE
        }
        _ => return Err("autorisation inconnue".to_string()),
    };
    app.opener()
        .open_url(pane, None::<&str>)
        .map_err(|e| e.to_string())
}

/// L'enregistrement de l'écran ne prend effet qu'au lancement suivant.
#[tauri::command]
pub fn restart_app(app: AppHandle) {
    app.restart();
}

#[tauri::command]
pub fn check_updates_now(app: AppHandle) {
    updates::check_now(&app);
}

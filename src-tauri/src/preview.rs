//! Aperçu flottant de la capture avec défilement, en haut à droite de l'écran :
//! l'image assemblée y grandit à chaque pas, et un bouton termine la capture. La
//! fenêtre est laissée hors des images capturées.

use std::{
    io::Cursor,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

use image::{
    ImageEncoder,
    codecs::png::{CompressionType, FilterType, PngEncoder},
};
use serde::Serialize;
use snapscreen_capture::Area;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder, ipc::Response};

use crate::{platform, scrolling::Stitcher};

const LABEL: &str = "scroll-preview";
const WIDTH: f64 = 248.0;
const HEIGHT: f64 = 440.0;
const MARGIN: f64 = 16.0;

#[derive(Default)]
pub struct State {
    image: Mutex<Vec<u8>>,
    status: Mutex<Status>,
    /// Bouton « Terminer la capture ».
    finish: AtomicBool,
}

#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct Status {
    /// Hauteur de l'image assemblée, en pixels.
    height: u32,
    /// Pas de défilement déjà raccordés.
    steps: u32,
    /// La souris a bougé : le défilement attend qu'on termine.
    paused: bool,
}

/// Ouvre l'aperçu sur l'écran de la zone. Renvoie le numéro de sa fenêtre pour
/// l'exclure des captures, `None` s'il n'a pas pu s'ouvrir.
pub fn show(app: &AppHandle, area: Area) -> Option<u32> {
    hide(app);
    let state = app.state::<State>();
    *state.image.lock().unwrap() = Vec::new();
    *state.status.lock().unwrap() = Status::default();
    state.finish.store(false, Ordering::SeqCst);
    let (cx, cy) = area.center();
    let monitors = snapscreen_capture::monitors().ok()?;
    let monitor = monitors.iter().find(|m| {
        let (x, y) = (f64::from(m.x), f64::from(m.y));
        cx >= x && cx < x + f64::from(m.width) && cy >= y && cy < y + f64::from(m.height)
    })?;
    let x = f64::from(monitor.x) + f64::from(monitor.width) - WIDTH - MARGIN;
    let y = f64::from(monitor.y) + 40.0;
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("scroll.html".into()))
        .title("SnapScreen — défilement")
        .position(x, y)
        .inner_size(WIDTH, HEIGHT)
        .decorations(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        // Un clic sur « Terminer » agit sans d'abord activer la fenêtre.
        .accept_first_mouse(true)
        .shadow(true)
        .build()
        .map_err(|e| eprintln!("aperçu : {e}"))
        .ok()?;
    let (send, receive) = mpsc::channel();
    let target = window.clone();
    app.run_on_main_thread(move || {
        let _ = send.send(platform::window_number(&target));
    })
    .ok()?;
    receive.recv().ok().flatten()
}

/// Montre l'état de l'assemblage.
pub fn update(app: &AppHandle, stitcher: &Stitcher, steps: u32) {
    // Deux pixels par point : l'aperçu reste net sur un écran Retina.
    let thumbnail = stitcher.thumbnail((WIDTH as u32 - 20) * 2);
    let mut png = Vec::new();
    let encoder = PngEncoder::new_with_quality(
        Cursor::new(&mut png),
        CompressionType::Fast,
        FilterType::NoFilter,
    );
    if let Err(e) = encoder.write_image(
        thumbnail.as_raw(),
        thumbnail.width(),
        thumbnail.height(),
        image::ExtendedColorType::Rgba8,
    ) {
        eprintln!("aperçu : {e}");
        return;
    }
    let state = app.state::<State>();
    *state.image.lock().unwrap() = png;
    let status = Status {
        height: stitcher.height(),
        steps,
        paused: false,
    };
    *state.status.lock().unwrap() = status;
    let _ = app.emit_to(LABEL, "scroll-progress", status);
}

/// Le défilement s'est arrêté : l'aperçu propose de terminer.
pub fn pause(app: &AppHandle) {
    let state = app.state::<State>();
    let status = {
        let mut status = state.status.lock().unwrap();
        status.paused = true;
        *status
    };
    let _ = app.emit_to(LABEL, "scroll-progress", status);
}

pub fn finish_requested(app: &AppHandle) -> bool {
    app.state::<State>().finish.load(Ordering::SeqCst)
}

#[tauri::command]
pub fn finish_scroll(state: tauri::State<State>) {
    state.finish.store(true, Ordering::SeqCst);
}

pub fn hide(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL)
        && let Err(e) = window.destroy()
    {
        eprintln!("aperçu : {e}");
    }
}

#[tauri::command]
pub fn scroll_status(state: tauri::State<State>) -> Status {
    *state.status.lock().unwrap()
}

/// Dernière image d'aperçu, en PNG ; vide avant le premier pas.
#[tauri::command]
pub fn scroll_preview(state: tauri::State<State>) -> Response {
    Response::new(state.image.lock().unwrap().clone())
}

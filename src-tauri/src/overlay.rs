//! Déroulement d'une capture : image figée, fenêtres de sélection (une par
//! écran) avec la barre de réglages, retardateur puis enregistrement.

use std::{
    path::PathBuf,
    sync::{Arc, Mutex, mpsc},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use image::RgbaImage;
use serde::{Deserialize, Serialize};
use snapscreen_capture::{Area, Frame, Monitor, Window};
use tauri::{
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, ipc::Response,
};
use tauri_plugin_clipboard_manager::ClipboardExt;

use crate::{
    editor, launcher, library,
    metadata::{self, Kind, Metadata},
    platform, preferences, presence, preview, scrolling,
    settings::{self, Mode},
    watermark,
};

pub struct State {
    /// `true` : les fenêtres sont créées au démarrage et seulement masquées ensuite.
    pub prewarm: bool,
    session: Mutex<Option<Session>>,
    counter: Mutex<u64>,
    /// Fenêtre masquée le temps de la capture, à remontrer ensuite.
    hidden: Mutex<Option<String>>,
    /// Utilisé par le banc de mesure pour attendre la fin d'un affichage.
    pub painted: Mutex<Option<mpsc::Sender<Timings>>>,
}

impl State {
    pub fn from_env() -> Self {
        Self {
            prewarm: std::env::var("SNAPSCREEN_OVERLAY").as_deref() != Ok("ondemand"),
            session: Mutex::new(None),
            counter: Mutex::new(0),
            hidden: Mutex::new(None),
            painted: Mutex::new(None),
        }
    }
}

struct Session {
    id: u64,
    started: Instant,
    /// Vide tant que la capture est en cours.
    frames: Vec<Arc<Frame>>,
    /// Ce que chaque fenêtre de sélection doit afficher, dans l'ordre des écrans.
    infos: Vec<FrameInfo>,
    timings: Timings,
    painted: Vec<usize>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Timings {
    pub capture_ms: f64,
    pub transfer_ms: f64,
    pub draw_ms: f64,
    /// Du déclenchement à l'image affichée sur tous les écrans.
    pub total_ms: f64,
}

#[derive(Clone, Serialize)]
pub struct FrameInfo {
    session: u64,
    width: u32,
    height: u32,
    mode: Mode,
    /// La barre de réglages n'est affichée que sur un écran.
    bar: bool,
    /// Fenêtres sélectionnables, de la plus proche à la plus lointaine.
    targets: Vec<Target>,
}

/// Fenêtre située en pixels dans l'image d'un écran.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Target {
    id: u32,
    app: String,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

/// `scale` : pixels de l'image par unité du repère des écrans.
fn targets(windows: &[Window], monitor: &Monitor, scale: f64) -> Vec<Target> {
    let pixels = |v: i32| (f64::from(v) * scale).round() as i32;
    windows
        .iter()
        .filter(|w| {
            w.x < monitor.x + monitor.width as i32
                && w.y < monitor.y + monitor.height as i32
                && w.x + w.width as i32 > monitor.x
                && w.y + w.height as i32 > monitor.y
        })
        .map(|w| Target {
            id: w.id,
            app: w.app.clone(),
            x: pixels(w.x - monitor.x),
            y: pixels(w.y - monitor.y),
            width: pixels(w.width as i32) as u32,
            height: pixels(w.height as i32) as u32,
        })
        .collect()
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct PixelRect {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

fn label(index: usize) -> String {
    format!("overlay-{index}")
}

fn create_window(app: &AppHandle, index: usize, m: &Monitor) -> tauri::Result<()> {
    // Le constructeur attend des points : exact sur macOS, corrigé par `place` ailleurs.
    let divisor = if cfg!(target_os = "macos") {
        1.0
    } else {
        f64::from(m.scale)
    };
    let window = WebviewWindowBuilder::new(
        app,
        label(index),
        WebviewUrl::App(format!("overlay.html?monitor={index}").into()),
    )
    .title("SnapScreen — sélection")
    .position(f64::from(m.x) / divisor, f64::from(m.y) / divisor)
    .inner_size(f64::from(m.width) / divisor, f64::from(m.height) / divisor)
    .decorations(false)
    .resizable(false)
    .shadow(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .accept_first_mouse(true)
    .visible(false)
    .build()?;
    place(&window, m)
}

fn place(window: &WebviewWindow, m: &Monitor) -> tauri::Result<()> {
    platform::raise_overlay(window)?;
    // macOS exprime les écrans en points, Windows en pixels physiques.
    if cfg!(target_os = "macos") {
        window.set_position(tauri::LogicalPosition::new(m.x, m.y))?;
        window.set_size(tauri::LogicalSize::new(m.width, m.height))?;
    } else {
        window.set_position(tauri::PhysicalPosition::new(m.x, m.y))?;
        window.set_size(tauri::PhysicalSize::new(m.width, m.height))?;
    }
    Ok(())
}

pub fn create_windows(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    for (index, m) in snapscreen_capture::monitors()?.iter().enumerate() {
        create_window(app, index, m)?;
    }
    Ok(())
}

/// Démarre une capture. La sélection et sa barre sont aussitôt présentées, pour
/// désigner une zone, une fenêtre ou un écran ; le retardateur s'applique une fois
/// le choix fait. Rien n'est masqué ni déplacé : on
/// capture ce qui est à l'écran, fenêtres de SnapScreen comprises.
pub fn trigger(app: &AppHandle, mode: Mode) {
    start(app, mode, None);
}

/// Comme `trigger`, en écartant la fenêtre depuis laquelle la capture est demandée.
pub fn trigger_without(app: &AppHandle, mode: Mode, window: &str) {
    start(app, mode, Some(window));
}

fn start(app: &AppHandle, mode: Mode, aside: Option<&str>) {
    // Sans cette autorisation, l'image ne montrerait pas l'écran : l'accueil l'explique.
    if !snapscreen_capture::has_permission() {
        preferences::welcome_if_needed(app);
        return;
    }
    let state = app.state::<State>();
    let id = {
        let mut session = state.session.lock().unwrap();
        if session.is_some() {
            drop(session);
            // Sélection déjà ouverte : le raccourci agit comme le bouton de la barre.
            if mode != Mode::Repeat {
                set_mode(app.clone(), mode);
            }
            return;
        }
        // La sélection doit pouvoir couvrir une application en plein écran.
        presence::leave_dock(app);
        let mut counter = state.counter.lock().unwrap();
        *counter += 1;
        *session = Some(Session {
            id: *counter,
            started: Instant::now(),
            frames: Vec::new(),
            infos: Vec::new(),
            timings: Timings::default(),
            painted: Vec::new(),
        });
        *counter
    };
    let hidden = aside.is_some_and(|label| hide(app, label));
    let app = app.clone();
    std::thread::spawn(move || {
        let result = match mode {
            Mode::Repeat => repeat(&app, id, hidden),
            Mode::Region | Mode::Window | Mode::Screen | Mode::Scroll => {
                if hidden {
                    settle();
                }
                capture_and_present(&app, id, mode)
            }
        };
        if let Err(e) = result {
            eprintln!("capture impossible : {e}");
            close(&app);
        }
    });
}

/// Laisse à l'OS le temps de retirer nos fenêtres de l'écran.
fn settle() {
    std::thread::sleep(Duration::from_millis(250));
}

/// Affiche le décompte et attend. `false` si la capture a été annulée entre-temps.
fn countdown(app: &AppHandle, id: u64, seconds: u32) -> bool {
    if let Err(e) = launcher::show_countdown(app, seconds) {
        eprintln!("retardateur : {e}");
    }
    if !wait(app, id, seconds) {
        return false;
    }
    launcher::hide_countdown(app);
    settle();
    is_current(app, id)
}

fn is_current(app: &AppHandle, id: u64) -> bool {
    let state = app.state::<State>();
    let session = state.session.lock().unwrap();
    session.as_ref().is_some_and(|s| s.id == id)
}

/// Attend la fin du retardateur. `false` si la capture a été annulée entre-temps.
fn wait(app: &AppHandle, id: u64, seconds: u32) -> bool {
    let end = Instant::now() + Duration::from_secs(u64::from(seconds));
    while Instant::now() < end {
        if !is_current(app, id) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    if let Some(s) = app.state::<State>().session.lock().unwrap().as_mut() {
        s.started = Instant::now();
    }
    is_current(app, id)
}

/// Masque la fenêtre. `true` si elle était visible.
fn hide(app: &AppHandle, label: &str) -> bool {
    let hidden = app
        .get_webview_window(label)
        .is_some_and(|w| w.is_visible().unwrap_or(false) && w.hide().is_ok());
    *app.state::<State>().hidden.lock().unwrap() = hidden.then(|| label.to_string());
    hidden
}

/// Remontre la fenêtre écartée, que la capture ait réussi ou non.
fn restore(app: &AppHandle) {
    let hidden = app.state::<State>().hidden.lock().unwrap().take();
    if let Some(window) = hidden.and_then(|label| app.get_webview_window(&label))
        && let Err(e) = platform::present(&window)
    {
        eprintln!("réaffichage : {e}");
    }
}

fn pointer(app: &AppHandle) -> Option<(i32, i32)> {
    snapscreen_capture::pointer().or_else(|| {
        let p = app.cursor_position().ok()?;
        Some((p.x as i32, p.y as i32))
    })
}

/// Écran contenant le point, à défaut l'écran principal.
pub fn monitor_at(monitors: &[&Monitor], point: Option<(i32, i32)>) -> Option<usize> {
    point
        .and_then(|(x, y)| {
            monitors.iter().position(|m| {
                x >= m.x && y >= m.y && x < m.x + m.width as i32 && y < m.y + m.height as i32
            })
        })
        .or_else(|| monitors.iter().position(|m| m.primary))
        .or_else(|| (!monitors.is_empty()).then_some(0))
}

fn capture_and_present(
    app: &AppHandle,
    id: u64,
    mode: Mode,
) -> Result<(), Box<dyn std::error::Error>> {
    let frames: Vec<Arc<Frame>> = snapscreen_capture::capture_all()?
        .into_iter()
        .map(Arc::new)
        .collect();
    // Listées dans les deux modes : la barre permet de passer de l'un à l'autre.
    let windows = snapscreen_capture::windows().unwrap_or_else(|e| {
        eprintln!("fenêtres : {e}");
        Vec::new()
    });
    let monitors: Vec<&Monitor> = frames.iter().map(|f| &f.monitor).collect();
    let bar = monitor_at(&monitors, pointer(app));
    let infos: Vec<(Monitor, FrameInfo)> = frames
        .iter()
        .enumerate()
        .map(|(index, f)| {
            // macOS situe écrans et fenêtres en points, Windows en pixels.
            let scale = if cfg!(target_os = "macos") {
                f64::from(f.image.width()) / f64::from(f.monitor.width)
            } else {
                1.0
            };
            let info = FrameInfo {
                session: id,
                width: f.image.width(),
                height: f.image.height(),
                mode,
                bar: bar == Some(index),
                targets: targets(&windows, &f.monitor, scale),
            };
            (f.monitor.clone(), info)
        })
        .collect();
    {
        let state = app.state::<State>();
        let mut guard = state.session.lock().unwrap();
        let Some(session) = guard.as_mut().filter(|s| s.id == id) else {
            return Ok(());
        };
        session.timings.capture_ms = session.started.elapsed().as_secs_f64() * 1000.0;
        session.frames = frames;
        session.infos = infos.iter().map(|(_, info)| info.clone()).collect();
    }
    for (index, (monitor, info)) in infos.into_iter().enumerate() {
        let handle = app.clone();
        app.run_on_main_thread(move || {
            let result = match handle.get_webview_window(&label(index)) {
                Some(window) => place(&window, &monitor)
                    .and_then(|()| window.emit_to(window.label(), "frame-ready", info)),
                // La page réclamera l'image avec `overlay_ready` une fois chargée.
                None => create_window(&handle, index, &monitor),
            };
            if let Err(e) = result {
                eprintln!("fenêtre de sélection : {e}");
                close(&handle);
            }
        })?;
    }
    Ok(())
}

fn frame_of(state: &State, session: u64, monitor: usize) -> Result<Arc<Frame>, String> {
    state
        .session
        .lock()
        .unwrap()
        .as_ref()
        .filter(|s| s.id == session)
        .and_then(|s| s.frames.get(monitor).cloned())
        .ok_or_else(|| "capture expirée".to_string())
}

#[tauri::command]
pub fn overlay_ready(state: tauri::State<State>, monitor: usize) -> Option<FrameInfo> {
    let guard = state.session.lock().unwrap();
    guard.as_ref()?.infos.get(monitor).cloned()
}

/// Pixels RGBA bruts, transmis en binaire.
#[tauri::command(async)]
pub fn frame_pixels(
    state: tauri::State<State>,
    session: u64,
    monitor: usize,
) -> Result<Response, String> {
    let frame = frame_of(&state, session, monitor)?;
    Ok(Response::new(frame.image.as_raw().clone()))
}

#[tauri::command]
pub fn overlay_drawn(
    window: WebviewWindow,
    state: tauri::State<State>,
    session: u64,
    monitor: usize,
) -> Result<(), String> {
    let frame = frame_of(&state, session, monitor)?;
    window.show().map_err(|e| e.to_string())?;
    // macOS peut déplacer une fenêtre au moment de l'afficher : on la replace ensuite.
    place(&window, &frame.monitor).map_err(|e| e.to_string())?;
    window.set_focus().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn overlay_painted(
    window: WebviewWindow,
    state: tauri::State<State>,
    session: u64,
    monitor: usize,
    transfer_ms: f64,
    draw_ms: f64,
) {
    let mut guard = state.session.lock().unwrap();
    let Some(s) = guard.as_mut().filter(|s| s.id == session) else {
        return;
    };
    if s.painted.contains(&monitor) {
        return;
    }
    s.painted.push(monitor);
    s.timings.transfer_ms = s.timings.transfer_ms.max(transfer_ms);
    s.timings.draw_ms = s.timings.draw_ms.max(draw_ms);
    if s.painted.len() < s.frames.len() {
        return;
    }
    s.timings.total_ms = s.started.elapsed().as_secs_f64() * 1000.0;
    let timings = s.timings.clone();
    drop(guard);
    eprintln!(
        "overlay prêt : total {:.0} ms (capture {:.0}, transfert {:.0}, dessin {:.0})",
        timings.total_ms, timings.capture_ms, timings.transfer_ms, timings.draw_ms
    );
    if let Some(sender) = state.painted.lock().unwrap().as_ref() {
        match platform::describe_window(&window) {
            Ok(d) => eprintln!("fenêtre {monitor} : {d}"),
            Err(e) => eprintln!("fenêtre {monitor} : {e}"),
        }
        let _ = sender.send(timings);
    }
}

/// Termine la capture : ferme la sélection et libère les images.
pub fn is_capturing(app: &AppHandle) -> bool {
    app.state::<State>().session.lock().unwrap().is_some()
}

pub fn close(app: &AppHandle) {
    app.state::<State>().session.lock().unwrap().take();
    launcher::hide_countdown(app);
    preview::hide(app);
    hide_overlays(app);
    restore(app);
    presence::settle(app);
}

fn hide_overlays(app: &AppHandle) {
    let prewarm = app.state::<State>().prewarm;
    for (name, window) in app.webview_windows() {
        if name.starts_with("overlay-") {
            let result = if prewarm {
                window
                    .hide()
                    .and_then(|()| window.emit_to(window.label(), "frame-released", ()))
            } else {
                window.destroy()
            };
            if let Err(e) = result {
                eprintln!("fermeture de {name} : {e}");
            }
        }
    }
}

#[tauri::command]
pub fn cancel_selection(app: AppHandle) {
    close(&app);
}

/// Change de mode sur la sélection ouverte.
#[tauri::command]
pub fn set_mode(app: AppHandle, mode: Mode) {
    if mode == Mode::Repeat {
        return;
    }
    if let Some(s) = app.state::<State>().session.lock().unwrap().as_mut() {
        for info in &mut s.infos {
            info.mode = mode;
        }
    }
    if let Err(e) = app.emit("mode-changed", mode) {
        eprintln!("mode : {e}");
    }
}

/// Ce que l'utilisateur a désigné dans la sélection.
#[derive(Clone, Serialize, Deserialize)]
enum Shot {
    Region(PixelRect),
    /// La zone ou la fenêtre (son application), qu'on fait défiler.
    Scroll(PixelRect, Option<String>),
    Window(Target),
    Screen,
}

/// Ce que la bibliothèque retiendra de la capture.
fn origin(shot: &Shot) -> Metadata {
    let (kind, app) = match shot {
        Shot::Region(_) => (Kind::Region, None),
        Shot::Scroll(_, app) => (Kind::Scroll, app.clone()),
        Shot::Window(target) => (Kind::Window, Some(target.app.clone())),
        Shot::Screen => (Kind::Screen, None),
    };
    Metadata {
        kind: Some(kind),
        app: app.filter(|a| !a.is_empty()),
        ..Metadata::default()
    }
}

/// Image correspondant au choix, à partir d'une capture de son écran.
fn take(frame: &Frame, shot: &Shot) -> RgbaImage {
    match shot {
        Shot::Region(rect) | Shot::Scroll(rect, _) => crop(&frame.image, rect),
        Shot::Screen => frame.image.clone(),
        // La fenêtre seule ; à défaut, sa place sur l'image de l'écran.
        Shot::Window(target) => snapscreen_capture::capture_window(target.id).unwrap_or_else(|e| {
            eprintln!("capture de la fenêtre : {e}");
            crop(&frame.image, &visible_part(target))
        }),
    }
}

fn visible_part(target: &Target) -> PixelRect {
    let x = target.x.max(0);
    let y = target.y.max(0);
    PixelRect {
        x: x as u32,
        y: y as u32,
        width: target.width.saturating_sub((x - target.x) as u32),
        height: target.height.saturating_sub((y - target.y) as u32),
    }
}

/// Applique les réglages en vigueur au moment du choix. Sans retardateur, l'image
/// figée est utilisée ; sinon la sélection se ferme et l'écran est repris après le
/// décompte, ce qui laisse le temps d'ouvrir un menu.
fn complete(app: &AppHandle, session: u64, monitor: usize, shot: Shot) -> Result<(), String> {
    let state = app.state::<State>();
    let frame = frame_of(&state, session, monitor)?;
    remember(app, frame.monitor.id, &shot);
    let delay = settings::load(app).delay_seconds;
    if let Shot::Scroll(rect, window) = &shot {
        return scroll(app, session, &frame, rect, window.clone(), delay);
    }
    if delay == 0 {
        let image = take(&frame, &shot);
        close(app);
        return deliver(app, &image, origin(&shot));
    }
    {
        let mut guard = state.session.lock().unwrap();
        let Some(s) = guard.as_mut().filter(|s| s.id == session) else {
            return Ok(());
        };
        // Un second choix pendant le décompte ne trouve plus d'image.
        s.frames.clear();
        s.infos.clear();
    }
    hide_overlays(app);
    let app = app.clone();
    std::thread::spawn(move || {
        if !countdown(&app, session, delay) {
            return;
        }
        let result = snapscreen_capture::capture_all()
            .map_err(|e| e.to_string())
            .and_then(|frames| {
                let frame = frames.get(monitor).ok_or("écran disparu")?;
                if !is_current(&app, session) {
                    return Ok(());
                }
                let image = take(frame, &shot);
                close(&app);
                deliver(&app, &image, origin(&shot))
            });
        if let Err(e) = result {
            eprintln!("capture impossible : {e}");
            close(&app);
        }
    });
    Ok(())
}

/// La dernière capture demandée : ce qui a été désigné, et sur quel écran.
#[derive(Serialize, Deserialize)]
struct Last {
    monitor: u32,
    shot: Shot,
}

fn last_path(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app.path().app_config_dir().map_err(|e| e.to_string())?;
    Ok(directory.join("last-capture.json"))
}

/// Un échec n'empêche pas la capture en cours : seule sa répétition sera perdue.
fn remember(app: &AppHandle, monitor: u32, shot: &Shot) {
    let last = Last {
        monitor,
        shot: shot.clone(),
    };
    let result = last_path(app).and_then(|path| {
        let parent = path
            .parent()
            .ok_or("dossier de configuration introuvable")?;
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let json = serde_json::to_string(&last).map_err(|e| e.to_string())?;
        std::fs::write(path, json).map_err(|e| e.to_string())
    });
    if let Err(e) = result {
        eprintln!("dernière capture : {e}");
    }
}

fn recall(app: &AppHandle) -> Option<Last> {
    let json = std::fs::read_to_string(last_path(app).ok()?).ok()?;
    serde_json::from_str(&json).ok()
}

/// La même fenêtre, à défaut une autre de la même application.
fn same_window<'a>(windows: &'a [Window], target: &Target) -> Option<&'a Window> {
    windows
        .iter()
        .find(|w| w.id == target.id && w.app == target.app)
        .or_else(|| windows.iter().find(|w| w.app == target.app))
}

/// Refait la dernière capture, retardateur compris. Sans capture précédente, ou si
/// sa fenêtre ou son écran ont disparu, la sélection est proposée.
fn repeat(app: &AppHandle, id: u64, hidden: bool) -> Result<(), Box<dyn std::error::Error>> {
    let fallback = |mode| {
        if hidden {
            settle();
        }
        capture_and_present(app, id, mode)
    };
    let Some(Last { monitor, shot }) = recall(app) else {
        return fallback(Mode::Region);
    };
    let window = match &shot {
        Shot::Window(target) => match same_window(&snapscreen_capture::windows()?, target) {
            Some(w) => Some(w.id),
            None => return fallback(Mode::Window),
        },
        _ => None,
    };
    if !snapscreen_capture::monitors()?
        .iter()
        .any(|m| m.id == monitor)
    {
        return fallback(Mode::Region);
    }
    let delay = settings::load(app).delay_seconds;
    // Le défilement gère lui-même son retardateur.
    if delay > 0 && !matches!(shot, Shot::Scroll(..)) {
        if !countdown(app, id, delay) {
            return Ok(());
        }
    } else if hidden {
        settle();
    }
    if let Some(window) = window {
        let image = snapscreen_capture::capture_window(window)?;
        if is_current(app, id) {
            close(app);
            deliver(app, &image, origin(&shot))?;
        }
        return Ok(());
    }
    let frames = snapscreen_capture::capture_all()?;
    if !is_current(app, id) {
        return Ok(());
    }
    let frame = frames
        .iter()
        .find(|f| f.monitor.id == monitor)
        .ok_or("écran disparu")?;
    if let Shot::Scroll(rect, window) = &shot {
        scroll(app, id, frame, rect, window.clone(), delay)?;
    } else {
        let image = take(frame, &shot);
        close(app);
        deliver(app, &image, origin(&shot))?;
    }
    Ok(())
}

/// Capture avec défilement : la sélection se ferme, la zone défile sous le pointeur
/// jusqu'à la fin du contenu, ou jusqu'à ce que l'utilisateur bouge la souris.
fn scroll(
    app: &AppHandle,
    session: u64,
    frame: &Frame,
    rect: &PixelRect,
    window: Option<String>,
    delay: u32,
) -> Result<(), String> {
    let rect = clamp(rect, &frame.image);
    let scale = f64::from(frame.monitor.scale);
    let area = Area {
        x: f64::from(frame.monitor.x) + f64::from(rect.x) / scale,
        y: f64::from(frame.monitor.y) + f64::from(rect.y) / scale,
        width: f64::from(rect.width) / scale,
        height: f64::from(rect.height) / scale,
    };
    let fallback = crop(&frame.image, &rect);
    {
        let state = app.state::<State>();
        let mut guard = state.session.lock().unwrap();
        let Some(s) = guard.as_mut().filter(|s| s.id == session) else {
            return Ok(());
        };
        s.frames.clear();
        s.infos.clear();
    }
    hide_overlays(app);
    let app = app.clone();
    std::thread::spawn(move || {
        let ready = if delay > 0 {
            countdown(&app, session, delay)
        } else {
            settle();
            is_current(&app, session)
        };
        if !ready {
            return;
        }
        // Sans l'autorisation, seule la zone visible sera prise : le réglage à
        // changer est ouvert, plutôt qu'un échec silencieux.
        if !snapscreen_capture::can_scroll(true) {
            open_accessibility_settings(&app);
        }
        let above = preview::show(&app, area);
        // Le temps que l'aperçu existe pour le serveur de fenêtres.
        settle();
        let mut steps = 0;
        let image = scrolling::capture(scrolling::Options {
            area,
            above,
            current: || is_current(&app, session),
            finish: || preview::finish_requested(&app),
            pause: || preview::pause(&app),
            progress: |stitcher: &scrolling::Stitcher| {
                preview::update(&app, stitcher, steps);
                steps += 1;
            },
        })
        .unwrap_or_else(|e| {
            eprintln!("capture avec défilement : {e}");
            fallback
        });
        if !is_current(&app, session) {
            return;
        }
        close(&app);
        if let Err(e) = deliver(&app, &image, origin(&Shot::Scroll(rect, window))) {
            eprintln!("capture impossible : {e}");
        }
    });
    Ok(())
}

fn mode_of(app: &AppHandle, monitor: usize) -> Option<Mode> {
    app.state::<State>()
        .session
        .lock()
        .unwrap()
        .as_ref()
        .and_then(|s| s.infos.get(monitor))
        .map(|info| info.mode)
}

/// Le rectangle ramené à l'écran : une fenêtre peut en dépasser.
fn clamp(rect: &PixelRect, image: &RgbaImage) -> PixelRect {
    let x = rect.x.min(image.width().saturating_sub(1));
    let y = rect.y.min(image.height().saturating_sub(1));
    PixelRect {
        x,
        y,
        width: rect.width.clamp(1, image.width() - x),
        height: rect.height.clamp(1, image.height() - y),
    }
}

fn open_accessibility_settings(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    {
        use tauri_plugin_opener::OpenerExt;
        const PANE: &str =
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";
        if let Err(e) = app.opener().open_url(PANE, None::<&str>) {
            eprintln!("réglages d'accessibilité : {e}");
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}

#[tauri::command(async)]
pub fn finish_selection(
    app: AppHandle,
    session: u64,
    monitor: usize,
    rect: PixelRect,
) -> Result<(), String> {
    let shot = if mode_of(&app, monitor) == Some(Mode::Scroll) {
        Shot::Scroll(rect, None)
    } else {
        Shot::Region(rect)
    };
    complete(&app, session, monitor, shot)
}

/// Capture la fenêtre désignée dans la sélection.
#[tauri::command(async)]
pub fn finish_window(
    app: AppHandle,
    session: u64,
    monitor: usize,
    window: u32,
) -> Result<(), String> {
    let target = app
        .state::<State>()
        .session
        .lock()
        .unwrap()
        .as_ref()
        .and_then(|s| s.infos.get(monitor))
        .and_then(|i| i.targets.iter().find(|t| t.id == window).cloned())
        .ok_or("fenêtre inconnue")?;
    let shot = if mode_of(&app, monitor) == Some(Mode::Scroll) {
        Shot::Scroll(visible_part(&target), Some(target.app))
    } else {
        Shot::Window(target)
    };
    complete(&app, session, monitor, shot)
}

/// Le pointeur est-il sur cet écran ? La page le demande plutôt que d'attendre un
/// survol : macOS ne le signale qu'à la fenêtre active, qui suit donc le pointeur.
#[tauri::command]
pub fn pointer_over(
    window: WebviewWindow,
    state: tauri::State<State>,
    session: u64,
    monitor: usize,
) -> Result<bool, String> {
    let frames: Vec<Arc<Frame>> = state
        .session
        .lock()
        .unwrap()
        .as_ref()
        .filter(|s| s.id == session)
        .map(|s| s.frames.clone())
        .ok_or("capture expirée")?;
    let monitors: Vec<&Monitor> = frames.iter().map(|f| &f.monitor).collect();
    let over = monitor_at(&monitors, self::pointer(window.app_handle())) == Some(monitor);
    if over && !window.is_focused().map_err(|e| e.to_string())? {
        window.set_focus().map_err(|e| e.to_string())?;
    }
    Ok(over)
}

/// L'écran entier, désigné dans la sélection.
#[tauri::command(async)]
pub fn finish_screen(app: AppHandle, session: u64, monitor: usize) -> Result<(), String> {
    complete(&app, session, monitor, Shot::Screen)
}

fn crop(image: &RgbaImage, rect: &PixelRect) -> RgbaImage {
    let x = rect.x.min(image.width().saturating_sub(1));
    let y = rect.y.min(image.height().saturating_sub(1));
    let width = rect.width.clamp(1, image.width() - x);
    let height = rect.height.clamp(1, image.height() - y);
    image::imageops::crop_imm(image, x, y, width, height).to_image()
}

/// Enregistre la capture dans la bibliothèque puis applique les actions choisies.
fn deliver(app: &AppHandle, image: &RgbaImage, details: Metadata) -> Result<(), String> {
    let directory = library::directory(app)?;
    std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_millis();
    let name = format!("Capture-{stamp}.png");
    let path = directory.join(&name);
    image.save(&path).map_err(|e| e.to_string())?;
    eprintln!("enregistré : {}", path.display());
    metadata::record(app, &name, &details);
    library::notify_changed(app);

    // La capture est enregistrée : l'échec d'une action ne la fait pas échouer.
    let settings = settings::load(app);
    if settings.copy {
        let mut marked = image.clone();
        watermark::apply(app, &mut marked);
        let copied = tauri::image::Image::new(marked.as_raw(), marked.width(), marked.height());
        if let Err(e) = app.clipboard().write_image(&copied) {
            eprintln!("copie : {e}");
        }
    }
    if settings.open_editor
        && let Err(e) = editor::open(app, &name)
    {
        eprintln!("éditeur : {e}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monitor(x: i32, primary: bool) -> Monitor {
        Monitor {
            id: 1,
            name: String::new(),
            x,
            y: 0,
            width: 1000,
            height: 800,
            scale: 2.0,
            primary,
        }
    }

    #[test]
    fn targets_are_expressed_in_pixels_of_their_monitor() {
        let window = |id, x| Window {
            id,
            app: "App".into(),
            x,
            y: 10,
            width: 200,
            height: 100,
        };
        let found = targets(
            &[window(1, 900), window(2, 1100)],
            &monitor(1000, false),
            2.0,
        );
        // La première chevauche le bord gauche, la seconde est entièrement sur l'écran.
        assert_eq!(found.len(), 2);
        assert_eq!((found[0].x, found[0].y, found[0].width), (-200, 20, 400));
        assert_eq!(found[1].x, 200);
        assert!(targets(&[window(3, 0)], &monitor(1000, false), 2.0).is_empty());
    }

    #[test]
    fn a_closed_window_is_replaced_by_one_of_its_application() {
        let window = |id, app: &str| Window {
            id,
            app: app.into(),
            x: 0,
            y: 0,
            width: 10,
            height: 10,
        };
        let target = Target {
            id: 2,
            app: "App".into(),
            x: 0,
            y: 0,
            width: 10,
            height: 10,
        };
        let open = [window(1, "App"), window(2, "App")];
        assert_eq!(same_window(&open, &target).map(|w| w.id), Some(2));
        assert_eq!(same_window(&open[..1], &target).map(|w| w.id), Some(1));
        assert!(same_window(&[window(2, "Autre")], &target).is_none());
    }

    #[test]
    fn screen_capture_follows_the_pointer() {
        let (a, b) = (monitor(0, true), monitor(1000, false));
        let monitors = [&a, &b];
        assert_eq!(monitor_at(&monitors, Some((1500, 5))), Some(1));
        assert_eq!(monitor_at(&monitors, Some((-50, 5))), Some(0));
        assert_eq!(monitor_at(&monitors, None), Some(0));
        assert_eq!(monitor_at(&[], None), None);
    }
}

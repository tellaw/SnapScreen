//! Présence dans le Dock, `⌘Tab` et la barre des menus : tant qu'une bibliothèque,
//! un éditeur ou les réglages sont ouverts.
//!
//! macOS range les nouvelles fenêtres d'une application du Dock sur un autre
//! bureau que celui d'une application en plein écran. SnapScreen redevient donc
//! « accessoire » le temps d'afficher une fenêtre ou de capturer, puis reprend sa
//! place dans le Dock une fois la fenêtre posée là où l'on regarde — sauf sur un
//! espace en plein écran, qu'il ferait quitter.

use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

use tauri::{AppHandle, Manager, WebviewWindow};

use crate::{library, overlay, preferences};

/// Le temps que la fenêtre soit installée sur l'espace affiché.
const SETTLE: Duration = Duration::from_millis(400);

/// Un retour au Dock demandé avant un nouveau départ est abandonné.
static REQUEST: AtomicU64 = AtomicU64::new(0);

fn is_document(label: &str) -> bool {
    label == library::LABEL || label == preferences::LABEL || is_editor(label)
}

fn is_editor(label: &str) -> bool {
    label.starts_with("editor-")
}

/// Ouvrir un éditeur remplace toute autre fenêtre de travail ; revenir à la
/// bibliothèque ferme les éditeurs.
fn replaces(opened: &str, other: &str) -> bool {
    if is_editor(opened) {
        other != opened && is_document(other)
    } else {
        opened == library::LABEL && is_editor(other)
    }
}

/// À appeler une fois `opened` affichée. Les éditeurs enregistrent au fil de l'eau :
/// les fermer ne perd pas les annotations.
pub fn close_replaced(app: &AppHandle, opened: &str) {
    for (label, window) in app.webview_windows() {
        if replaces(opened, &label)
            && let Err(e) = window.close()
        {
            eprintln!("fermeture de {label} : {e}");
        }
    }
}

/// L'éditeur ouvert, s'il y en a un.
pub fn editor(app: &AppHandle) -> Option<WebviewWindow> {
    app.webview_windows()
        .into_iter()
        .find_map(|(label, window)| is_editor(&label).then_some(window))
}

fn wants_dock<'a>(mut open: impl Iterator<Item = &'a str>, capturing: bool) -> bool {
    !capturing && open.any(is_document)
}

/// Avant d'afficher une fenêtre ou de couvrir l'écran.
pub fn leave_dock(app: &AppHandle) {
    REQUEST.fetch_add(1, Ordering::SeqCst);
    set(app, false);
}

/// Après coup : le Dock reprend SnapScreen s'il reste une fenêtre.
pub fn settle(app: &AppHandle) {
    let ticket = REQUEST.fetch_add(1, Ordering::SeqCst) + 1;
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(SETTLE);
        if REQUEST.load(Ordering::SeqCst) != ticket {
            return;
        }
        let handle = app.clone();
        if let Err(e) = app.run_on_main_thread(move || update(&handle)) {
            eprintln!("présence dans le Dock : {e}");
        }
    });
}

fn update(app: &AppHandle) {
    let windows = app.webview_windows();
    let open = windows
        .iter()
        // Une fenêtre réduite dans le Dock compte : sans lui, elle serait perdue.
        .filter(|(_, window)| {
            window.is_visible().unwrap_or(false) || window.is_minimized().unwrap_or(false)
        })
        .map(|(label, _)| label.as_str());
    if !wants_dock(open, overlay::is_capturing(app)) {
        set(app, false);
    } else if !macos::on_full_screen_space() && !macos::in_dock() {
        set(app, true);
        macos::restore_icon();
        macos::refresh_menu_bar(app);
    }
}

#[cfg(target_os = "macos")]
fn set(app: &AppHandle, in_dock: bool) {
    use tauri::ActivationPolicy;

    let policy = if in_dock {
        ActivationPolicy::Regular
    } else {
        ActivationPolicy::Accessory
    };
    if let Err(e) = app.set_activation_policy(policy) {
        eprintln!("présence dans le Dock : {e}");
    }
}

#[cfg(not(target_os = "macos"))]
fn set(_: &AppHandle, _: bool) {}

#[cfg(target_os = "macos")]
mod macos {
    use std::time::Duration;

    use objc2::MainThreadMarker;
    use objc2_app_kit::{
        NSApplication, NSApplicationActivationOptions, NSApplicationActivationPolicy, NSImage,
        NSRunningApplication,
    };
    use objc2_foundation::{NSData, ns_string};
    use tauri::AppHandle;

    // Interface privée du serveur de fenêtres : l'interface publique ne dit pas
    // si l'espace affiché est celui d'une application en plein écran.
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGSMainConnectionID() -> i32;
        fn CGSGetActiveSpace(connection: i32) -> u64;
        fn CGSSpaceGetType(connection: i32, space: u64) -> i32;
    }

    pub fn on_full_screen_space() -> bool {
        const FULL_SCREEN: i32 = 4;
        // SAFETY : trois lectures sans pointeur, avec la connexion du processus.
        unsafe {
            let connection = CGSMainConnectionID();
            CGSSpaceGetType(connection, CGSGetActiveSpace(connection)) == FULL_SCREEN
        }
    }

    pub fn in_dock() -> bool {
        MainThreadMarker::new().is_some_and(|mtm| {
            NSApplication::sharedApplication(mtm).activationPolicy()
                == NSApplicationActivationPolicy::Regular
        })
    }

    /// Lancée hors d'un paquet (`npm run tauri dev`), l'application revient dans le
    /// Dock avec l'icône de son dossier : le logo est reposé. Installée, elle garde
    /// celle de son paquet.
    pub fn restore_icon() {
        if !cfg!(debug_assertions) {
            return;
        }
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let bytes = NSData::with_bytes(include_bytes!("../icons/icon.png"));
        if let Some(icon) = NSImage::initWithData(mtm.alloc(), &bytes) {
            // SAFETY : une image valide, posée depuis le fil principal.
            unsafe { NSApplication::sharedApplication(mtm).setApplicationIconImage(Some(&icon)) };
        }
    }

    /// Une application qui rejoint le Dock en cours de route garde le menu de la
    /// précédente tant qu'elle n'est pas réactivée : le Dock prend la main un
    /// instant, puis la rend.
    pub fn refresh_menu_bar(app: &AppHandle) {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        if !NSApplication::sharedApplication(mtm).isActive() {
            return;
        }
        let docks = NSRunningApplication::runningApplicationsWithBundleIdentifier(ns_string!(
            "com.apple.dock"
        ));
        let Some(dock) = docks.firstObject() else {
            return;
        };
        dock.activateWithOptions(NSApplicationActivationOptions::empty());
        let app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(120));
            let _ = app.run_on_main_thread(|| {
                if let Some(mtm) = MainThreadMarker::new() {
                    NSApplication::sharedApplication(mtm).activate();
                }
            });
        });
    }
}

#[cfg(not(target_os = "macos"))]
mod macos {
    pub fn on_full_screen_space() -> bool {
        false
    }
    pub fn in_dock() -> bool {
        false
    }
    pub fn restore_icon() {}
    pub fn refresh_menu_bar(_: &tauri::AppHandle) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_library_or_editor_stays_open() {
        assert!(replaces("editor-61", "library"));
        assert!(replaces("editor-61", "editor-62"));
        assert!(replaces("editor-61", "preferences"));
        assert!(!replaces("editor-61", "editor-61"));
        assert!(!replaces("editor-61", "overlay-0"));
        assert!(replaces("library", "editor-61"));
        assert!(!replaces("library", "preferences"));
        assert!(!replaces("preferences", "editor-61"));
    }

    #[test]
    fn only_document_windows_put_the_app_in_the_dock() {
        let wants = |open: &[&str], capturing| wants_dock(open.iter().copied(), capturing);
        assert!(wants(&["overlay-0", "library"], false));
        assert!(wants(&["editor-61"], false));
        assert!(wants(&["preferences"], false));
        assert!(!wants(&["overlay-0", "countdown", "scroll-preview"], false));
        assert!(!wants(&["library"], true));
    }
}

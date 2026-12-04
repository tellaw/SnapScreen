use crate::presence;
use tauri::{Manager, WebviewWindow};

/// Place la fenêtre de sélection au-dessus de la barre des menus, du Dock et des
/// applications en plein écran. À appeler depuis le fil principal.
#[cfg(target_os = "macos")]
pub fn raise_overlay(window: &WebviewWindow) -> tauri::Result<()> {
    use objc2_app_kit::{NSScreenSaverWindowLevel, NSWindow, NSWindowCollectionBehavior};

    let pointer = window.ns_window()?.cast::<NSWindow>();
    // SAFETY : pointeur fourni par Tauri pour une fenêtre vivante, utilisé sur le fil principal.
    let ns_window = unsafe { &*pointer };
    ns_window.setLevel(NSScreenSaverWindowLevel);
    ns_window.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary,
    );
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn raise_overlay(_: &WebviewWindow) -> tauri::Result<()> {
    Ok(())
}

/// Une bibliothèque ou un éditeur s'ouvre ou revient **sur l'espace qu'on
/// regarde**, y compris celui d'une application en plein écran, au lieu d'emmener
/// l'utilisateur vers un autre bureau. Cela n'est possible que parce que
/// SnapScreen reste une application « accessoire », sans icône dans le Dock.
/// À appeler depuis le fil principal, avant d'afficher.
#[cfg(target_os = "macos")]
fn follow_user(window: &WebviewWindow) -> tauri::Result<()> {
    use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior};

    // SAFETY : voir `raise_overlay`.
    let ns_window = unsafe { &*window.ns_window()?.cast::<NSWindow>() };
    ns_window.setCollectionBehavior(
        NSWindowCollectionBehavior::MoveToActiveSpace
            | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn follow_user(_: &WebviewWindow) -> tauri::Result<()> {
    Ok(())
}

/// Passe SnapScreen au premier plan, pour qu'une boîte de dialogue ne s'ouvre pas
/// derrière l'application active.
pub fn bring_forward(app: &tauri::AppHandle) {
    #[cfg(target_os = "macos")]
    {
        let (send, receive) = std::sync::mpsc::channel();
        let sent = app.run_on_main_thread(move || {
            if let Some(mtm) = objc2::MainThreadMarker::new() {
                objc2_app_kit::NSApplication::sharedApplication(mtm).activate();
            }
            let _ = send.send(());
        });
        if sent.is_ok() {
            let _ = receive.recv();
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}

/// Numéro de la fenêtre pour le serveur de fenêtres. Depuis le fil principal.
#[cfg(target_os = "macos")]
pub fn window_number(window: &WebviewWindow) -> Option<u32> {
    use objc2_app_kit::NSWindow;

    // SAFETY : voir `raise_overlay`.
    let ns_window = unsafe { &*window.ns_window().ok()?.cast::<NSWindow>() };
    u32::try_from(ns_window.windowNumber()).ok()
}

#[cfg(not(target_os = "macos"))]
pub fn window_number(_: &WebviewWindow) -> Option<u32> {
    None
}

/// Affiche une fenêtre de travail et lui donne la main.
pub fn present(window: &WebviewWindow) -> tauri::Result<()> {
    let target = window.clone();
    window.app_handle().run_on_main_thread(move || {
        let app = target.app_handle();
        presence::leave_dock(app);
        let result = follow_user(&target)
            .and_then(|()| target.show())
            .and_then(|()| target.set_focus());
        if let Err(e) = result {
            eprintln!("affichage de {} : {e}", target.label());
        }
        presence::settle(app);
    })
}

/// Géométrie réelle de la fenêtre (x, y, largeur, hauteur) en points, pour vérification.
#[cfg(target_os = "macos")]
pub fn describe_window(window: &WebviewWindow) -> tauri::Result<String> {
    use objc2_app_kit::NSWindow;

    // SAFETY : voir `raise_overlay`.
    let ns_window = unsafe { &*window.ns_window()?.cast::<NSWindow>() };
    let f = ns_window.frame();
    Ok(format!(
        "{} {} {} {} niveau {} visible {}",
        f.origin.x,
        f.origin.y,
        f.size.width,
        f.size.height,
        ns_window.level(),
        ns_window.isVisible()
    ))
}

#[cfg(not(target_os = "macos"))]
pub fn describe_window(window: &WebviewWindow) -> tauri::Result<String> {
    Ok(format!(
        "{:?} {:?}",
        window.outer_position()?,
        window.outer_size()?
    ))
}

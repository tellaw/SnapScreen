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

/// Fait glisser un fichier depuis la fenêtre, `preview` (PNG) suivant le pointeur.
/// Sans effet si le bouton de la souris a déjà été relâché. Depuis le fil principal.
#[cfg(target_os = "macos")]
pub fn drag_file(
    window: &WebviewWindow,
    path: &std::path::Path,
    preview: &[u8],
) -> Result<(), String> {
    use objc2::{
        MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained,
        runtime::ProtocolObject,
    };
    use objc2_app_kit::{
        NSDragOperation, NSDraggingContext, NSDraggingItem, NSDraggingSession, NSDraggingSource,
        NSEvent, NSEventModifierFlags, NSEventType, NSImage, NSView,
    };
    use objc2_foundation::{
        NSArray, NSData, NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, NSURL,
    };

    define_class!(
        // SAFETY : NSObject n'impose rien à ses sous-classes, et celle-ci n'a pas de `Drop`.
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "SnapScreenDragSource"]
        struct Source;

        unsafe impl NSObjectProtocol for Source {}

        unsafe impl NSDraggingSource for Source {
            #[unsafe(method(draggingSession:sourceOperationMaskForDraggingContext:))]
            fn operations(&self, _: &NSDraggingSession, _: NSDraggingContext) -> NSDragOperation {
                NSDragOperation::Copy
            }
        }
    );

    thread_local! {
        /// Gardée tant que le glissement peut durer.
        static SOURCE: std::cell::RefCell<Option<Retained<Source>>> = const { std::cell::RefCell::new(None) };
    }

    let mtm = MainThreadMarker::new().ok_or("glissement hors du fil principal")?;
    if NSEvent::pressedMouseButtons() & 1 == 0 {
        return Ok(());
    }
    // SAFETY : pointeurs fournis par Tauri pour une fenêtre vivante, sur le fil principal.
    let view = unsafe {
        &*window
            .ns_view()
            .map_err(|e| e.to_string())?
            .cast::<NSView>()
    };
    let ns_window = view.window().ok_or("fenêtre introuvable")?;
    let pointer = ns_window.mouseLocationOutsideOfEventStream();
    // La demande arrive après coup : l'évènement de glissement est reconstitué.
    let event = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
        NSEventType::LeftMouseDragged,
        pointer,
        NSEventModifierFlags::empty(),
        0.0,
        ns_window.windowNumber(),
        None,
        0,
        1,
        1.0,
    )
    .ok_or("évènement de glissement refusé")?;

    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    let item =
        NSDraggingItem::initWithPasteboardWriter(mtm.alloc(), ProtocolObject::from_ref(&*url));
    let image = NSImage::initWithData(mtm.alloc(), &NSData::with_bytes(preview))
        .ok_or("aperçu illisible")?;
    let size = image.size();
    let at = view.convertPoint_fromView(pointer, None);
    let frame = NSRect::new(
        NSPoint::new(at.x - size.width / 2.0, at.y - size.height / 2.0),
        NSSize::new(size.width, size.height),
    );
    // SAFETY : une image est un contenu de glissement admis.
    unsafe { item.setDraggingFrame_contents(frame, Some(&image)) };

    let source: Retained<Source> = {
        let this = Source::alloc(mtm).set_ivars(());
        // SAFETY : initialisation de NSObject.
        unsafe { msg_send![super(this), init] }
    };
    view.beginDraggingSessionWithItems_event_source(
        &NSArray::from_retained_slice(&[item]),
        &event,
        ProtocolObject::from_ref(&*source),
    );
    SOURCE.set(Some(source));
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn drag_file(_: &WebviewWindow, _: &std::path::Path, _: &[u8]) -> Result<(), String> {
    Err("le glisser-déposer n'est disponible que sur macOS".to_string())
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
            .and_then(|()| target.unminimize())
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

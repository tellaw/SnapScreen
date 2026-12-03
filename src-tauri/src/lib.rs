mod bench;
mod editor;
mod export;
mod folders;
mod launcher;
mod library;
mod metadata;
mod overlay;
mod platform;
mod preview;
mod scrolling;
mod settings;
mod updates;

use tauri::{
    Manager, RunEvent,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, ShortcutState};

use settings::Mode;

const SHORTCUTS: [(Mode, &str, Code, &str); 4] = [
    (
        Mode::Region,
        "Ctrl+Shift+1",
        Code::Digit1,
        "Capturer une zone",
    ),
    (
        Mode::Window,
        "Ctrl+Shift+2",
        Code::Digit2,
        "Capturer une fenêtre",
    ),
    (
        Mode::Screen,
        "Ctrl+Shift+3",
        Code::Digit3,
        "Capturer l'écran",
    ),
    (
        Mode::Scroll,
        "Ctrl+Shift+4",
        Code::Digit4,
        "Capturer avec défilement",
    ),
];

pub fn run() {
    let app = tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed
                        && let Some((mode, ..)) = SHORTCUTS
                            .iter()
                            .find(|(_, _, code, _)| *code == shortcut.key)
                    {
                        overlay::trigger(app, *mode);
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(overlay::State::from_env())
        .manage(preview::State::default())
        .invoke_handler(tauri::generate_handler![
            overlay::overlay_ready,
            overlay::frame_pixels,
            overlay::overlay_drawn,
            overlay::overlay_painted,
            overlay::finish_selection,
            overlay::finish_window,
            overlay::finish_screen,
            overlay::set_mode,
            settings::get_settings,
            settings::set_settings,
            library::new_capture,
            library::show_library,
            library::open_library_folder,
            library::quit_app,
            library::about,
            preview::scroll_status,
            preview::scroll_preview,
            preview::finish_scroll,
            overlay::cancel_selection,
            library::list_captures,
            library::capture_image,
            library::capture_document,
            editor::editor_title,
            export::export_image,
            export::reveal_export,
            library::describe_capture,
            library::capture_thumbnail,
            library::open_capture,
            editor::editor_capture,
            editor::editor_image,
            editor::load_document,
            editor::save_document,
            editor::copy_image,
            editor::save_copy,
            library::reveal_capture,
            library::trash_capture,
            library::import_image,
            folders::list_folders,
            folders::create_folder,
            folders::rename_folder,
            folders::delete_folder,
            folders::move_capture,
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let item = |id: &str, text: &str, shortcut: Option<&str>| {
                MenuItem::with_id(app, id, text, true, shortcut)
            };
            let menu = Menu::new(app)?;
            for (index, (_, shortcut, _, text)) in SHORTCUTS.iter().enumerate() {
                menu.append(&item(&index.to_string(), text, Some(shortcut))?)?;
            }
            menu.append(&PredefinedMenuItem::separator(app)?)?;
            menu.append(&item("library", "Bibliothèque…", None)?)?;
            menu.append(&item("updates", "Rechercher une mise à jour…", None)?)?;
            menu.append(&PredefinedMenuItem::separator(app)?)?;
            menu.append(&item("quit", "Quitter", None)?)?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().expect("icône manquante").clone())
                .tooltip("SnapScreen")
                .menu(&menu)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "library" => {
                        if let Err(e) = library::show(app) {
                            eprintln!("bibliothèque : {e}");
                        }
                    }
                    "updates" => updates::check_now(app),
                    "quit" => app.exit(0),
                    id => {
                        if let Some((mode, ..)) =
                            id.parse().ok().and_then(|i: usize| SHORTCUTS.get(i))
                        {
                            overlay::trigger(app, *mode);
                        }
                    }
                })
                .build(app)?;

            for (_, shortcut, ..) in SHORTCUTS {
                if let Err(e) = app.global_shortcut().register(shortcut) {
                    eprintln!("raccourci {shortcut} indisponible : {e}");
                }
            }
            if !snapscreen_capture::has_permission() {
                eprintln!("autorisation d'enregistrement de l'écran manquante");
                snapscreen_capture::request_permission();
            }
            if app.state::<overlay::State>().prewarm {
                overlay::create_windows(app.handle())?;
            }
            bench::start_if_requested(app.handle());
            updates::check_on_launch(app.handle());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("erreur au démarrage de SnapScreen");

    app.run(|app, event| match event {
        // Application de barre des menus : elle survit à la fermeture de ses fenêtres.
        RunEvent::ExitRequested {
            code: None, api, ..
        } => api.prevent_exit(),
        // Relance de l'application déjà ouverte (Finder, Spotlight).
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => {
            if let Err(e) = library::show(app) {
                eprintln!("bibliothèque : {e}");
            }
        }
        _ => {}
    });
}

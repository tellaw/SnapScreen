mod bench;
mod editor;
mod export;
mod folders;
mod launcher;
mod library;
mod license;
mod menu;
mod metadata;
mod ocr;
mod overlay;
mod platform;
mod preferences;
mod presence;
mod preview;
mod scrolling;
mod settings;
mod shortcuts;
mod updates;
mod watermark;

use tauri::{
    Manager, RunEvent, WindowEvent,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
};
use tauri_plugin_global_shortcut::ShortcutState;

pub fn run() {
    let mut builder = tauri::Builder::default();
    // Une seule instance de l'application installée : la relancer ouvre la
    // bibliothèque. En développement, elle peut cohabiter avec la version installée.
    if !cfg!(debug_assertions) {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Err(e) = library::show(app) {
                eprintln!("bibliothèque : {e}");
            }
        }));
    }
    let app = builder
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed
                        && let Some(mode) = shortcuts::mode_for(app, shortcut)
                    {
                        overlay::trigger(app, mode);
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(overlay::State::from_env())
        .manage(editor::State::default())
        .manage(menu::State::default())
        .manage(preview::State::default())
        .manage(shortcuts::State::default())
        .manage(preferences::State::default())
        .invoke_handler(tauri::generate_handler![
            overlay::overlay_ready,
            overlay::frame_pixels,
            overlay::overlay_drawn,
            overlay::overlay_painted,
            overlay::finish_selection,
            overlay::finish_window,
            overlay::finish_screen,
            overlay::pointer_over,
            overlay::set_mode,
            settings::get_settings,
            settings::set_settings,
            preferences::get_preferences,
            preferences::show_preferences,
            preferences::close_preferences,
            preferences::set_shortcut,
            preferences::reset_shortcuts,
            preferences::record_shortcut,
            preferences::set_check_updates,
            preferences::set_autostart,
            preferences::allow,
            preferences::restart_app,
            preferences::check_updates_now,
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
            export::drag_image,
            ocr::recognize_text,
            ocr::copy_text,
            watermark::watermark_required,
            library::describe_capture,
            library::capture_thumbnail,
            library::open_capture,
            editor::editor_capture,
            editor::switch_capture,
            editor::editor_image,
            editor::load_document,
            editor::save_document,
            editor::crop_capture,
            editor::resize_capture,
            editor::clipboard_image,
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

            let item = |id: &str, text: &str| MenuItem::with_id(app, id, text, true, None::<&str>);
            let menu = Menu::new(app)?;
            let mut captures = Vec::new();
            for (index, (mode, text)) in shortcuts::ACTIONS.into_iter().enumerate() {
                let entry = item(&index.to_string(), text)?;
                menu.append(&entry)?;
                captures.push((mode, entry));
            }
            menu.append(&PredefinedMenuItem::separator(app)?)?;
            menu.append(&item("library", "Bibliothèque…")?)?;
            menu.append(&item("preferences", "Réglages…")?)?;
            menu.append(&item("updates", "Rechercher une mise à jour…")?)?;
            menu.append(&PredefinedMenuItem::separator(app)?)?;
            menu.append(&item("quit", "Quitter")?)?;
            TrayIconBuilder::new()
                // Sans la marge de l'icône d'application : elle paraîtrait petite.
                .icon(tauri::include_image!("icons/tray.png"))
                .tooltip("SnapScreen")
                .menu(&menu)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "library" => {
                        if let Err(e) = library::show(app) {
                            eprintln!("bibliothèque : {e}");
                        }
                    }
                    "preferences" => {
                        if let Err(e) = preferences::show(app) {
                            eprintln!("réglages : {e}");
                        }
                    }
                    "updates" => updates::check_now(app),
                    "folder" => {
                        if let Err(e) = library::open_library_folder(app.clone()) {
                            eprintln!("dossier des captures : {e}");
                        }
                    }
                    "quit" => app.exit(0),
                    id if menu::dispatch(app, id) => {}
                    id => {
                        if let Some((mode, _)) = id
                            .parse()
                            .ok()
                            .and_then(|i: usize| shortcuts::ACTIONS.get(i))
                        {
                            overlay::trigger(app, *mode);
                        }
                    }
                })
                .build(app)?;

            // Ailleurs que sur macOS, ce menu s'afficherait dans chaque fenêtre, sélection comprise.
            if cfg!(target_os = "macos") {
                captures.extend(menu::install(app.handle())?);
            }
            shortcuts::attach_menu(app.handle(), captures);
            shortcuts::apply(app.handle());
            if app.state::<overlay::State>().prewarm {
                overlay::create_windows(app.handle())?;
            }
            if std::env::vars_os().all(|(k, _)| !k.to_string_lossy().starts_with("SNAPSCREEN_")) {
                preferences::welcome_if_needed(app.handle());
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
        RunEvent::WindowEvent {
            label,
            event: WindowEvent::Focused(true),
            ..
        } => menu::focused(app, &label),
        RunEvent::WindowEvent {
            event: WindowEvent::Destroyed,
            ..
        } => presence::settle(app),
        // Clic sur l'icône du Dock, ou relance de l'application déjà ouverte.
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => {
            // Un éditeur ouvert revient au premier plan : la bibliothèque le fermerait.
            let result = match presence::editor(app) {
                Some(window) => platform::present(&window),
                None => library::show(app),
            };
            if let Err(e) = result {
                eprintln!("réouverture : {e}");
            }
        }
        _ => {}
    });
}

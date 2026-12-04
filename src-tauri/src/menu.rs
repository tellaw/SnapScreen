//! Menu en haut de l'écran, visible quand SnapScreen est dans le Dock. Ses entrées
//! portent les identifiants de celles de la barre des menus : un seul gestionnaire.

use tauri::{
    AppHandle, Wry,
    menu::{AboutMetadata, Menu, MenuItem, PredefinedMenuItem, Submenu},
};

use crate::{settings::Mode, shortcuts};

/// Rend les entrées de capture, dont les raccourcis suivent les réglages.
pub fn install(app: &AppHandle) -> tauri::Result<Vec<(Mode, MenuItem<Wry>)>> {
    let item = |id: &str, text: &str, accelerator: Option<&str>| {
        MenuItem::with_id(app, id, text, true, accelerator)
    };
    let separator = || PredefinedMenuItem::separator(app);

    let about = AboutMetadata {
        name: Some("SnapScreen".into()),
        version: Some(app.package_info().version.to_string()),
        ..Default::default()
    };
    let application = Submenu::with_items(
        app,
        "SnapScreen",
        true,
        &[
            &PredefinedMenuItem::about(app, Some("À propos de SnapScreen"), Some(about))?,
            &separator()?,
            &item("preferences", "Réglages…", Some("Cmd+,"))?,
            &item("updates", "Rechercher une mise à jour…", None)?,
            &separator()?,
            &PredefinedMenuItem::hide(app, Some("Masquer SnapScreen"))?,
            &PredefinedMenuItem::hide_others(app, Some("Masquer les autres"))?,
            &PredefinedMenuItem::show_all(app, Some("Tout afficher"))?,
            &separator()?,
            &item("quit", "Quitter SnapScreen", Some("Cmd+Q"))?,
        ],
    )?;

    let file = Submenu::new(app, "Fichier", true)?;
    let mut captures = Vec::new();
    for (index, (mode, text)) in shortcuts::ACTIONS.into_iter().enumerate() {
        let entry = item(&index.to_string(), text, None)?;
        file.append(&entry)?;
        captures.push((mode, entry));
    }
    file.append(&separator()?)?;
    file.append(&item("library", "Bibliothèque", None)?)?;
    file.append(&PredefinedMenuItem::close_window(
        app,
        Some("Fermer la fenêtre"),
    )?)?;

    // Sans ces entrées, couper, copier et coller manqueraient dans les champs.
    let edit = Submenu::with_items(
        app,
        "Édition",
        true,
        &[
            &PredefinedMenuItem::undo(app, Some("Annuler"))?,
            &PredefinedMenuItem::redo(app, Some("Rétablir"))?,
            &separator()?,
            &PredefinedMenuItem::cut(app, Some("Couper"))?,
            &PredefinedMenuItem::copy(app, Some("Copier"))?,
            &PredefinedMenuItem::paste(app, Some("Coller"))?,
            &PredefinedMenuItem::select_all(app, Some("Tout sélectionner"))?,
        ],
    )?;

    let window = Submenu::with_items(
        app,
        "Fenêtre",
        true,
        &[
            &PredefinedMenuItem::minimize(app, Some("Réduire"))?,
            &PredefinedMenuItem::maximize(app, Some("Agrandir"))?,
        ],
    )?;

    app.set_menu(Menu::with_items(
        app,
        &[&application, &file, &edit, &window],
    )?)?;
    Ok(captures)
}

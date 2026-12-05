//! Menu en haut de l'écran, visible quand SnapScreen est dans le Dock. Ses entrées
//! portent les identifiants de celles de la barre des menus : un seul gestionnaire.
//! Celles de l'éditeur et de la bibliothèque sont transmises à la page au premier
//! plan, et grisées quand elle ne sait pas les exécuter.

use std::sync::Mutex;

use tauri::{
    AppHandle, Manager, Wry,
    menu::{AboutMetadata, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
};

use crate::{library, settings::Mode, shortcuts};

/// Début des identifiants destinés à une page.
const PAGE: &str = "page:";

/// Quelles fenêtres savent exécuter une entrée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Editor,
    Library,
    Both,
}

impl Scope {
    fn allows(self, label: &str) -> bool {
        let editor = label.starts_with("editor-");
        let library = label == library::LABEL;
        match self {
            Scope::Editor => editor,
            Scope::Library => library,
            Scope::Both => editor || library,
        }
    }
}

#[derive(Default)]
pub struct State(Mutex<Vec<(Scope, MenuItem<Wry>)>>);

/// Une entrée : action, texte, raccourci. `None` : un trait de séparation.
type Entry = Option<(Scope, &'static str, &'static str, Option<&'static str>)>;

const fn entry(scope: Scope, action: &'static str, text: &'static str) -> Entry {
    Some((scope, action, text, None))
}

// Un raccourci que la page traite elle-même n'arrive pas jusqu'au menu : il n'est
// jamais exécuté deux fois.
const fn keyed(
    scope: Scope,
    action: &'static str,
    text: &'static str,
    accelerator: &'static str,
) -> Entry {
    Some((scope, action, text, Some(accelerator)))
}

use Scope::{Both, Editor, Library};

const FILE: &[Entry] = &[
    keyed(Library, "import", "Importer des images…", "Cmd+O"),
    None,
    entry(Both, "copy", "Copier l'image"),
    keyed(Both, "export-png", "Exporter en PNG", "Cmd+S"),
    entry(Both, "export-jpg", "Exporter en JPG"),
    entry(Both, "export-webp", "Exporter en WebP"),
];

const IMAGE: &[Entry] = &[
    entry(Editor, "undo", "Annuler la modification"),
    entry(Editor, "redo", "Rétablir la modification"),
    None,
    entry(Editor, "resize", "Redimensionner…"),
    entry(Editor, "tool-crop", "Recadrer"),
    None,
    entry(Editor, "text-zone", "Lire le texte d'une zone"),
    entry(Editor, "text-all", "Lire le texte de toute l'image"),
    None,
    entry(Editor, "keep-copy", "Dupliquer dans la bibliothèque"),
];

const TOOLS: &[Entry] = &[
    entry(Editor, "tool-select", "Sélection"),
    None,
    entry(Editor, "tool-arrow", "Flèche"),
    entry(Editor, "tool-line", "Ligne"),
    entry(Editor, "tool-rect", "Rectangle"),
    entry(Editor, "tool-ellipse", "Ellipse"),
    entry(Editor, "tool-bubble", "Bulle de texte"),
    entry(Editor, "shapes", "Toutes les formes et bulles"),
    None,
    entry(Editor, "tool-text", "Texte"),
    entry(Editor, "tool-step", "Numéro"),
    entry(Editor, "tool-stamp", "Tampons"),
    entry(Editor, "tool-pen", "Crayon"),
    entry(Editor, "tool-highlighter", "Surligneur"),
    None,
    entry(Editor, "tool-spotlight", "Spotlight"),
    entry(Editor, "tool-blur", "Flouter"),
    entry(Editor, "tool-magnifier", "Loupe"),
];

const OBJECT: &[Entry] = &[
    keyed(Editor, "duplicate", "Dupliquer", "Cmd+D"),
    entry(Editor, "delete", "Supprimer"),
    None,
    entry(Editor, "front", "Mettre au premier plan"),
    entry(Editor, "back", "Mettre à l'arrière-plan"),
];

const CAPTURE: &[Entry] = &[
    entry(Library, "open", "Ouvrir dans l'éditeur"),
    entry(Library, "favorite", "Ajouter ou retirer des favoris"),
    entry(Library, "reveal", "Afficher dans le Finder"),
    None,
    entry(Library, "trash", "Mettre à la corbeille"),
];

const VIEW: &[Entry] = &[
    keyed(Library, "search", "Rechercher", "Cmd+F"),
    keyed(Editor, "fit", "Ajuster à la fenêtre", "Cmd+0"),
    keyed(Editor, "actual", "Taille réelle", "Cmd+1"),
    entry(Editor, "zoom-in", "Zoom avant"),
    entry(Editor, "zoom-out", "Zoom arrière"),
    None,
    entry(Library, "sidebar", "Barre latérale"),
    entry(Both, "panel", "Panneau de droite"),
    entry(Editor, "thumbnails", "Miniatures"),
];

/// Ajoute les entrées à `menu` et les retient pour les griser.
fn fill(
    app: &AppHandle,
    menu: &Submenu<Wry>,
    entries: &[Entry],
    kept: &mut Vec<(Scope, MenuItem<Wry>)>,
) -> tauri::Result<()> {
    for entry in entries {
        let Some((scope, action, text, accelerator)) = *entry else {
            menu.append(&PredefinedMenuItem::separator(app)?)?;
            continue;
        };
        // Grisée tant qu'aucune fenêtre n'a pris le premier plan.
        let item = MenuItem::with_id(app, format!("{PAGE}{action}"), text, false, accelerator)?;
        menu.append(&item)?;
        kept.push((scope, item));
    }
    Ok(())
}

/// La fenêtre `label` passe au premier plan.
pub fn focused(app: &AppHandle, label: &str) {
    for (scope, item) in app.state::<State>().0.lock().unwrap().iter() {
        if let Err(e) = item.set_enabled(scope.allows(label)) {
            eprintln!("menu : {e}");
        }
    }
}

/// Transmet à la page au premier plan l'entrée choisie. `false` : `id` n'en est
/// pas une.
pub fn dispatch(app: &AppHandle, id: &str) -> bool {
    let Some(action) = id.strip_prefix(PAGE) else {
        return false;
    };
    let window = app
        .webview_windows()
        .into_values()
        .find(|window| window.is_focused().unwrap_or(false));
    if let Some(window) = window {
        // Évalué plutôt qu'émis : la page garde le droit d'ouvrir le choix de fichiers.
        let script = format!(
            "window.dispatchEvent(new CustomEvent('snapscreen-menu', {{ detail: {action:?} }}))"
        );
        if let Err(e) = window.eval(script) {
            eprintln!("menu : {e}");
        }
    }
    true
}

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
    file.append(&item("folder", "Ouvrir le dossier des captures", None)?)?;
    file.append(&separator()?)?;
    let mut kept = Vec::new();
    fill(app, &file, FILE, &mut kept)?;
    file.append(&separator()?)?;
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

    let mut page = |title: &str, entries: &[Entry]| -> tauri::Result<Submenu<Wry>> {
        let menu = Submenu::new(app, title, true)?;
        fill(app, &menu, entries, &mut kept)?;
        Ok(menu)
    };
    let image = page("Image", IMAGE)?;
    let tools = page("Outils", TOOLS)?;
    let object = page("Objet", OBJECT)?;
    let capture = page("Capture", CAPTURE)?;
    let view = page("Présentation", VIEW)?;

    let window = Submenu::with_items(
        app,
        "Fenêtre",
        true,
        &[
            &PredefinedMenuItem::minimize(app, Some("Réduire"))?,
            &PredefinedMenuItem::maximize(app, Some("Agrandir"))?,
        ],
    )?;

    let menus: [&dyn IsMenuItem<Wry>; 9] = [
        &application,
        &file,
        &edit,
        &view,
        &image,
        &tools,
        &object,
        &capture,
        &window,
    ];
    app.set_menu(Menu::with_items(app, &menus)?)?;
    *app.state::<State>().0.lock().unwrap() = kept;
    Ok(captures)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_follow_the_window_in_front() {
        assert!(Editor.allows("editor-3") && !Editor.allows("library"));
        assert!(Library.allows("library") && !Library.allows("editor-3"));
        assert!(Both.allows("library") && Both.allows("editor-3"));
        assert!(!Both.allows("preferences"));
    }

    #[test]
    fn every_action_has_its_own_identifier() {
        let mut seen = std::collections::HashSet::new();
        for (_, action, _, _) in [FILE, IMAGE, TOOLS, OBJECT, CAPTURE, VIEW]
            .into_iter()
            .flatten()
            .flatten()
        {
            assert!(seen.insert(action), "{action} en double");
        }
    }
}

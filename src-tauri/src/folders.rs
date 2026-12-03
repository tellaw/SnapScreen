//! Dossiers de la bibliothèque. Ce sont des classements : les images restent
//! toutes au même endroit sur le disque, si bien qu'aucune annotation ne se perd
//! quand on range. Un dossier est un chemin « Projet/Client ».

use std::{collections::BTreeSet, path::PathBuf};

use tauri::{AppHandle, Manager};

use crate::{library, metadata};

const NAME_LENGTH: usize = 60;
const DEPTH: usize = 8;

/// Chemin de dossier propre, ou la raison du refus.
pub fn normalize(path: &str) -> Result<String, String> {
    let parts: Vec<&str> = path.split('/').map(str::trim).collect();
    if parts.iter().any(|p| p.is_empty()) {
        return Err("un nom de dossier ne peut pas être vide".to_string());
    }
    if parts.iter().any(|p| p.chars().count() > NAME_LENGTH) {
        return Err(format!(
            "nom de dossier trop long ({NAME_LENGTH} caractères)"
        ));
    }
    if parts.len() > DEPTH {
        return Err(format!("pas plus de {DEPTH} niveaux de dossiers"));
    }
    Ok(parts.join("/"))
}

fn parent(path: &str) -> Option<&str> {
    path.rsplit_once('/').map(|(parent, _)| parent)
}

/// Le dossier et tous ceux qui le contiennent.
fn with_ancestors(path: &str, into: &mut BTreeSet<String>) {
    let mut current = Some(path);
    while let Some(folder) = current {
        into.insert(folder.to_string());
        current = parent(folder);
    }
}

/// Nouvel emplacement de `path` quand `from` devient `to` ; `None` : la racine.
/// Les chemins hors de `from` ne changent pas.
fn remap(path: &str, from: &str, to: Option<&str>) -> Option<String> {
    let rest = if path == from {
        ""
    } else {
        match path.strip_prefix(from).and_then(|r| r.strip_prefix('/')) {
            Some(rest) => rest,
            None => return Some(path.to_string()),
        }
    };
    match (to, rest) {
        (Some(to), "") => Some(to.to_string()),
        (Some(to), rest) => Some(format!("{to}/{rest}")),
        (None, "") => None,
        (None, rest) => Some(rest.to_string()),
    }
}

fn file(app: &AppHandle) -> Result<PathBuf, String> {
    let data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    Ok(data.join("folders.json"))
}

/// Dossiers créés, y compris vides, et dossiers des captures.
fn all(app: &AppHandle) -> Result<BTreeSet<String>, String> {
    let mut folders = BTreeSet::new();
    let stored: Vec<String> = match std::fs::read_to_string(file(app)?) {
        Ok(json) => serde_json::from_str(&json)
            .map_err(|e| format!("liste des dossiers illisible : {e}"))?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(e.to_string()),
    };
    let details = metadata::directory(app)?;
    let used = library::names(app)?
        .into_iter()
        .filter_map(|name| metadata::read(&details, &name).folder);
    for folder in stored.into_iter().chain(used) {
        with_ancestors(&folder, &mut folders);
    }
    Ok(folders)
}

fn store(app: &AppHandle, folders: &BTreeSet<String>) -> Result<(), String> {
    let path = file(app)?;
    let parent = path.parent().ok_or("dossier des données introuvable")?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let temporary = path.with_extension("tmp");
    let json = serde_json::to_string(folders).map_err(|e| e.to_string())?;
    std::fs::write(&temporary, json).map_err(|e| e.to_string())?;
    std::fs::rename(temporary, path).map_err(|e| e.to_string())
}

/// Déplace les captures rangées dans `from` ou ses sous-dossiers.
fn relocate(app: &AppHandle, from: &str, to: Option<&str>) -> Result<(), String> {
    let details = metadata::directory(app)?;
    for name in library::names(app)? {
        let mut known = metadata::read(&details, &name);
        let Some(folder) = &known.folder else {
            continue;
        };
        let next = remap(folder, from, to);
        if next != known.folder {
            known.folder = next;
            metadata::write(&details, &name, &known)?;
        }
    }
    Ok(())
}

#[tauri::command(async)]
pub fn list_folders(app: AppHandle) -> Result<Vec<String>, String> {
    Ok(all(&app)?.into_iter().collect())
}

#[tauri::command(async)]
pub fn create_folder(app: AppHandle, path: String) -> Result<String, String> {
    let path = normalize(&path)?;
    let mut folders = all(&app)?;
    if folders.contains(&path) {
        return Err(format!("le dossier « {path} » existe déjà"));
    }
    with_ancestors(&path, &mut folders);
    store(&app, &folders)?;
    library::notify_changed(&app);
    Ok(path)
}

/// Renomme ou déplace un dossier, avec son contenu.
#[tauri::command(async)]
pub fn rename_folder(app: AppHandle, from: String, to: String) -> Result<String, String> {
    let to = normalize(&to)?;
    let folders = all(&app)?;
    if !folders.contains(&from) {
        return Err(format!("dossier introuvable : {from}"));
    }
    if to == from {
        return Ok(to);
    }
    if to.starts_with(&format!("{from}/")) {
        return Err("un dossier ne peut pas être rangé dans lui-même".to_string());
    }
    if folders.contains(&to) {
        return Err(format!("le dossier « {to} » existe déjà"));
    }
    let mut next = BTreeSet::new();
    for folder in &folders {
        if let Some(folder) = remap(folder, &from, Some(&to)) {
            normalize(&folder)?;
            with_ancestors(&folder, &mut next);
        }
    }
    relocate(&app, &from, Some(&to))?;
    store(&app, &next)?;
    library::notify_changed(&app);
    Ok(to)
}

/// Supprime le classement : captures et sous-dossiers remontent d'un niveau.
#[tauri::command(async)]
pub fn delete_folder(app: AppHandle, path: String) -> Result<(), String> {
    let folders = all(&app)?;
    let up = parent(&path);
    let mut next = BTreeSet::new();
    for folder in &folders {
        if let Some(folder) = remap(folder, &path, up) {
            with_ancestors(&folder, &mut next);
        }
    }
    relocate(&app, &path, up)?;
    store(&app, &next)?;
    library::notify_changed(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn move_capture(app: AppHandle, name: String, folder: Option<String>) -> Result<(), String> {
    library::path_of(&app, &name)?;
    let folder = folder.map(|f| normalize(&f)).transpose()?;
    // Le dossier quitté reste, même vide.
    let mut folders = all(&app)?;
    if let Some(folder) = &folder {
        with_ancestors(folder, &mut folders);
    }
    store(&app, &folders)?;
    let details = metadata::directory(&app)?;
    let mut known = metadata::read(&details, &name);
    known.folder = folder;
    metadata::write(&details, &name, &known)?;
    library::notify_changed(&app);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_paths_are_cleaned_or_refused() {
        assert_eq!(normalize(" Projet / Client ").unwrap(), "Projet/Client");
        assert!(normalize("").is_err());
        assert!(normalize("a//b").is_err());
        assert!(normalize(&"x".repeat(61)).is_err());
        assert!(normalize("a/b/c/d/e/f/g/h/i").is_err());
    }

    #[test]
    fn moving_a_folder_moves_what_it_contains_only() {
        let to = |path, from, to| remap(path, from, to);
        assert_eq!(to("a/b", "a", Some("z")).as_deref(), Some("z/b"));
        assert_eq!(to("a", "a", Some("z")).as_deref(), Some("z"));
        assert_eq!(to("ab", "a", Some("z")).as_deref(), Some("ab"));
        // Suppression d'un dossier de premier niveau.
        assert_eq!(to("a", "a", None), None);
        assert_eq!(to("a/b", "a", None).as_deref(), Some("b"));
    }
}

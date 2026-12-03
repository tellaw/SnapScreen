//! Ce qu'on sait d'une capture en plus de son image : un petit fichier JSON par
//! capture, dans le dossier de données de l'application.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Region,
    Window,
    Screen,
    /// Capture avec défilement.
    Scroll,
    /// Copie annotée enregistrée depuis l'éditeur.
    Copy,
    /// Image venue d'ailleurs.
    Import,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Metadata {
    /// Inconnu pour les captures faites avant l'ajout de cette information.
    pub kind: Option<Kind>,
    /// Application de la fenêtre capturée.
    pub app: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub favorite: bool,
    /// Classement « Projet/Client » ; absent : aucun dossier.
    pub folder: Option<String>,
}

/// Ce que l'utilisateur saisit dans la bibliothèque.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Edits {
    title: String,
    description: String,
    tags: Vec<String>,
    favorite: bool,
}

const TITLE_LENGTH: usize = 200;
const DESCRIPTION_LENGTH: usize = 4000;
const TAG_LENGTH: usize = 40;
const TAGS: usize = 30;

fn text(value: &str, length: usize) -> Option<String> {
    let value: String = value.trim().chars().take(length).collect();
    (!value.is_empty()).then_some(value)
}

impl Metadata {
    /// Applique la saisie ; l'origine de la capture est conservée.
    pub fn edit(&mut self, edits: Edits) {
        self.title = text(&edits.title, TITLE_LENGTH);
        self.description = text(&edits.description, DESCRIPTION_LENGTH);
        self.favorite = edits.favorite;
        self.tags.clear();
        for tag in edits.tags.iter().filter_map(|t| text(t, TAG_LENGTH)) {
            let known = self
                .tags
                .iter()
                .any(|t| t.to_lowercase() == tag.to_lowercase());
            if !known && self.tags.len() < TAGS {
                self.tags.push(tag);
            }
        }
    }
}

pub fn directory(app: &AppHandle) -> Result<PathBuf, String> {
    let data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    Ok(data.join("metadata"))
}

fn path(directory: &Path, name: &str) -> PathBuf {
    directory.join(format!("{name}.json"))
}

/// Des informations absentes ou illisibles ne masquent pas la capture.
pub fn read(directory: &Path, name: &str) -> Metadata {
    std::fs::read_to_string(path(directory, name))
        .ok()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

/// Écriture atomique : fichier temporaire puis renommage.
pub fn write(directory: &Path, name: &str, metadata: &Metadata) -> Result<(), String> {
    std::fs::create_dir_all(directory).map_err(|e| e.to_string())?;
    let json = serde_json::to_string(metadata).map_err(|e| e.to_string())?;
    let target = path(directory, name);
    let temporary = target.with_extension("tmp");
    std::fs::write(&temporary, json).map_err(|e| e.to_string())?;
    std::fs::rename(temporary, target).map_err(|e| e.to_string())
}

/// Note l'origine d'une nouvelle capture. Un échec n'annule pas la capture.
pub fn record(app: &AppHandle, name: &str, metadata: &Metadata) {
    if let Err(e) = directory(app).and_then(|d| write(&d, name, metadata)) {
        eprintln!("informations de la capture : {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_are_cleaned_and_keep_the_origin() {
        let mut metadata = Metadata {
            kind: Some(Kind::Region),
            ..Metadata::default()
        };
        metadata.edit(Edits {
            title: "  ".into(),
            description: " Détail ".into(),
            tags: ["Été", " été ", "", "bug"].map(String::from).to_vec(),
            favorite: true,
        });
        assert_eq!(metadata.title, None);
        assert_eq!(metadata.description.as_deref(), Some("Détail"));
        assert_eq!(metadata.tags, ["Été", "bug"]);
        assert_eq!(metadata.kind, Some(Kind::Region));
    }

    #[test]
    fn written_metadata_is_read_back_and_damage_is_ignored() {
        let dir = std::env::temp_dir().join(format!("snapscreen-meta-{}", std::process::id()));
        let metadata = Metadata {
            kind: Some(Kind::Window),
            app: Some("Safari".into()),
            title: Some("Facture".into()),
            description: Some("Deux\nlignes".into()),
            tags: vec!["maison".into()],
            favorite: true,
            folder: Some("a/b".into()),
        };
        write(&dir, "a.png", &metadata).unwrap();
        assert_eq!(read(&dir, "a.png"), metadata);
        std::fs::write(path(&dir, "b.png"), "abîmé").unwrap();
        assert_eq!(read(&dir, "b.png"), Metadata::default());
        assert_eq!(read(&dir, "absent.png"), Metadata::default());
        std::fs::remove_dir_all(dir).unwrap();
    }
}

//! Réglages, dans `settings.json` du dossier de configuration.

use std::{path::PathBuf, sync::Mutex};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::shortcuts::Shortcuts;

/// En secondes.
const MAX_DELAY: u32 = 60;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Region,
    Window,
    Screen,
    /// Zone dont le contenu défile, recollée en une image haute.
    Scroll,
    /// La dernière capture, refaite à l'identique.
    Repeat,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub delay_seconds: u32,
    pub open_editor: bool,
    pub copy: bool,
    pub shortcuts: Shortcuts,
    /// Vérification des mises à jour au lancement.
    pub check_updates: bool,
    /// L'accueil du premier lancement a été montré.
    pub welcomed: bool,
}

/// Ce que la barre de capture modifie : le reste des réglages n'est pas touché.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureSettings {
    pub delay_seconds: u32,
    pub open_editor: bool,
    pub copy: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            delay_seconds: 0,
            open_editor: true,
            copy: false,
            shortcuts: Shortcuts::default(),
            check_updates: true,
            welcomed: false,
        }
    }
}

impl Settings {
    /// Un fichier absent, abîmé ou modifié à la main ne bloque jamais la capture.
    fn parse(json: &str) -> Self {
        let mut settings: Self = serde_json::from_str(json).unwrap_or_default();
        settings.delay_seconds = settings.delay_seconds.min(MAX_DELAY);
        settings
    }
}

fn path(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app.path().app_config_dir().map_err(|e| e.to_string())?;
    Ok(directory.join("settings.json"))
}

pub fn load(app: &AppHandle) -> Settings {
    path(app)
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|json| Settings::parse(&json))
        .unwrap_or_default()
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> Settings {
    load(&app)
}

/// Modifie les réglages : une écriture à la fois, et jamais de fichier à moitié écrit.
pub fn update(app: &AppHandle, change: impl FnOnce(&mut Settings)) -> Result<(), String> {
    static WRITING: Mutex<()> = Mutex::new(());
    let _writing = WRITING.lock().unwrap();
    let mut settings = load(app);
    change(&mut settings);
    let path = path(app)?;
    let parent = path
        .parent()
        .ok_or("dossier de configuration introuvable")?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, json).map_err(|e| e.to_string())?;
    std::fs::rename(temporary, path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_settings(app: AppHandle, settings: CaptureSettings) -> Result<(), String> {
    update(&app, |s| {
        s.delay_seconds = settings.delay_seconds;
        s.open_editor = settings.open_editor;
        s.copy = settings.copy;
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_settings_fall_back_to_defaults() {
        assert_eq!(Settings::parse("abîmé"), Settings::default());
        assert_eq!(Settings::parse(r#"{"delaySeconds":7}"#).delay_seconds, 7);
        assert_eq!(Settings::parse(r#"{"delaySeconds":999}"#).delay_seconds, 60);
        // Les clés inconnues, d'une autre version, sont ignorées.
        let partial = Settings::parse(r#"{"mode":"window","delaySeconds":5}"#);
        assert_eq!(partial.delay_seconds, 5);
        assert!(partial.open_editor);
        // Un fichier d'avant les raccourcis réglables garde ceux par défaut.
        assert_eq!(partial.shortcuts, Shortcuts::default());
        assert!(partial.check_updates);
        assert!(!partial.welcomed);
    }
}

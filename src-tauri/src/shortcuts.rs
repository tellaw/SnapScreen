//! Raccourcis globaux des captures : réglables, enregistrés auprès du système et
//! reportés dans le menu de la barre des menus.

use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, Wry, menu::MenuItem};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};

use crate::settings::{self, Mode};

pub const ACTIONS: [(Mode, &str); 5] = [
    (Mode::Region, "Capturer une zone"),
    (Mode::Window, "Capturer une fenêtre"),
    (Mode::Screen, "Capturer l'écran"),
    (Mode::Scroll, "Capturer avec défilement"),
    (Mode::Repeat, "Répéter la dernière capture"),
];

/// `keys` désigne des touches physiques (« Ctrl+Shift+KeyQ ») ; `key` est ce que
/// la touche porte sur le clavier de l'utilisateur (« A » en AZERTY).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Binding {
    pub keys: String,
    pub key: String,
}

impl Binding {
    fn digit(n: u8) -> Self {
        Self {
            keys: format!("Ctrl+Shift+{n}"),
            key: n.to_string(),
        }
    }

    /// Sans touches : aucun raccourci pour cette action.
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// Un raccourci global sans ⌃, ⌥ ni ⌘ volerait la touche à toutes les applications.
    fn parse(&self) -> Result<Shortcut, String> {
        let shortcut: Shortcut = self
            .keys
            .parse()
            .map_err(|_| "Cette combinaison n'est pas prise en charge.".to_string())?;
        let strong = Modifiers::CONTROL | Modifiers::ALT | Modifiers::SUPER;
        if !shortcut.mods.intersects(strong) && !is_function_key(shortcut.key) {
            return Err("Ajoutez ⌃, ⌥ ou ⌘ à la touche.".to_string());
        }
        Ok(shortcut)
    }

    /// Écriture attendue par les menus, avec la lettre réellement inscrite sur la touche.
    fn accelerator(&self) -> Option<String> {
        let (modifiers, code) = self.keys.rsplit_once('+').unwrap_or(("", &self.keys));
        if code.is_empty() {
            return None;
        }
        let printed = self.key.len() == 1 && self.key.chars().all(|c| c.is_ascii_alphanumeric());
        let key = if printed { &self.key } else { code };
        Some(if modifiers.is_empty() {
            key.to_string()
        } else {
            format!("{modifiers}+{key}")
        })
    }
}

fn is_function_key(code: Code) -> bool {
    let name = code.to_string();
    name.strip_prefix('F')
        .is_some_and(|n| n.parse::<u8>().is_ok())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Shortcuts {
    pub region: Binding,
    pub window: Binding,
    pub screen: Binding,
    pub scroll: Binding,
    pub repeat: Binding,
}

impl Default for Shortcuts {
    fn default() -> Self {
        Self {
            region: Binding::digit(1),
            window: Binding::digit(2),
            screen: Binding::digit(3),
            scroll: Binding::digit(4),
            repeat: Binding::digit(5),
        }
    }
}

impl Shortcuts {
    pub fn get(&self, mode: Mode) -> &Binding {
        match mode {
            Mode::Region => &self.region,
            Mode::Window => &self.window,
            Mode::Screen => &self.screen,
            Mode::Scroll => &self.scroll,
            Mode::Repeat => &self.repeat,
        }
    }

    fn set(&mut self, mode: Mode, binding: Binding) {
        *match mode {
            Mode::Region => &mut self.region,
            Mode::Window => &mut self.window,
            Mode::Screen => &mut self.screen,
            Mode::Scroll => &mut self.scroll,
            Mode::Repeat => &mut self.repeat,
        } = binding;
    }

    /// La même liste avec un raccourci changé, s'il est valable et libre.
    pub fn with(&self, mode: Mode, binding: Binding) -> Result<Self, String> {
        if !binding.is_empty() {
            let wanted = binding.parse()?;
            if let Some((_, label)) = ACTIONS
                .iter()
                .find(|(other, _)| *other != mode && self.get(*other).parse() == Ok(wanted))
            {
                return Err(format!("Déjà utilisé par « {label} »."));
            }
        }
        let mut next = self.clone();
        next.set(mode, binding);
        Ok(next)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Failure {
    pub mode: Mode,
    pub message: String,
}

#[derive(Default)]
pub struct State {
    active: Mutex<Vec<(Shortcut, Mode)>>,
    failures: Mutex<Vec<Failure>>,
    items: Mutex<Vec<(Mode, MenuItem<Wry>)>>,
}

/// L'action liée au raccourci que le système vient de signaler.
pub fn mode_for(app: &AppHandle, shortcut: &Shortcut) -> Option<Mode> {
    let state = app.state::<State>();
    let active = state.active.lock().unwrap();
    active.iter().find(|(s, _)| s == shortcut).map(|(_, m)| *m)
}

pub fn failures(app: &AppHandle) -> Vec<Failure> {
    app.state::<State>().failures.lock().unwrap().clone()
}

/// Les entrées du menu qui affichent un raccourci.
pub fn attach_menu(app: &AppHandle, items: Vec<(Mode, MenuItem<Wry>)>) {
    *app.state::<State>().items.lock().unwrap() = items;
}

/// Libère tous les raccourcis, le temps que l'utilisateur en saisisse un.
pub fn suspend(app: &AppHandle) {
    if let Err(e) = app.global_shortcut().unregister_all() {
        eprintln!("raccourcis : {e}");
    }
    app.state::<State>().active.lock().unwrap().clear();
}

/// Enregistre les raccourcis des réglages, et prévient le menu et les fenêtres.
pub fn apply(app: &AppHandle) {
    suspend(app);
    let shortcuts = settings::load(app).shortcuts;
    let mut active = Vec::new();
    let mut failures = Vec::new();
    for (mode, _) in ACTIONS {
        let binding = shortcuts.get(mode);
        if binding.is_empty() {
            continue;
        }
        let registered = binding.parse().and_then(|shortcut| {
            app.global_shortcut()
                .register(shortcut)
                .map(|()| shortcut)
                .map_err(|_| "Indisponible : une autre application l'utilise.".to_string())
        });
        match registered {
            Ok(shortcut) => active.push((shortcut, mode)),
            Err(message) => {
                eprintln!("raccourci {} : {message}", binding.keys);
                failures.push(Failure { mode, message });
            }
        }
    }
    let state = app.state::<State>();
    *state.active.lock().unwrap() = active;
    *state.failures.lock().unwrap() = failures;
    for (mode, item) in state.items.lock().unwrap().iter() {
        if let Err(e) = item.set_accelerator(shortcuts.get(*mode).accelerator()) {
            eprintln!("menu : {e}");
        }
    }
    if let Err(e) = app.emit("shortcuts-changed", &shortcuts) {
        eprintln!("raccourcis : {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn binding(keys: &str, key: &str) -> Binding {
        Binding {
            keys: keys.into(),
            key: key.into(),
        }
    }

    #[test]
    fn a_shortcut_needs_a_real_modifier_unless_it_is_a_function_key() {
        assert!(binding("Ctrl+Shift+1", "1").parse().is_ok());
        assert!(binding("Cmd+Alt+KeyQ", "A").parse().is_ok());
        assert!(binding("F6", "F6").parse().is_ok());
        assert!(binding("Shift+KeyA", "A").parse().is_err());
        assert!(binding("KeyF", "F").parse().is_err());
        assert!(binding("Ctrl+Rien", "?").parse().is_err());
    }

    #[test]
    fn two_actions_cannot_share_a_shortcut() {
        let defaults = Shortcuts::default();
        let error = defaults
            .with(Mode::Window, binding("Control+Shift+Digit1", "1"))
            .unwrap_err();
        assert!(error.contains("zone"));
        // Reprendre le sien, en changer, ou le retirer.
        assert!(defaults.with(Mode::Region, Binding::digit(1)).is_ok());
        let freed = defaults.with(Mode::Region, Binding::default()).unwrap();
        assert!(freed.with(Mode::Window, Binding::digit(1)).is_ok());
    }

    #[test]
    fn menus_show_the_printed_letter() {
        assert_eq!(
            binding("Ctrl+Shift+KeyQ", "A").accelerator().as_deref(),
            Some("Ctrl+Shift+A")
        );
        assert_eq!(
            binding("Cmd+ArrowUp", "↑").accelerator().as_deref(),
            Some("Cmd+ArrowUp")
        );
        assert_eq!(binding("F6", "F6").accelerator().as_deref(), Some("F6"));
        assert_eq!(Binding::default().accelerator(), None);
    }
}

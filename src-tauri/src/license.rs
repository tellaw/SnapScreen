//! Version payante. **Point unique à brancher** pour le déblocage : tout ce qui
//! en dépend passe par ici.

use tauri::AppHandle;

/// `true` une fois la version payante activée. Pas encore de moyen de l'activer.
pub fn unlocked(_app: &AppHandle) -> bool {
    false
}

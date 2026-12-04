//! Mises à jour : au lancement, SnapScreen regarde la dernière version publiée sur
//! GitHub et propose de l'installer. Le menu permet aussi de vérifier à la main.
//!
//! L'archive téléchargée est signée par la clé de publication : le module de
//! Tauri la refuse si la signature ne correspond pas à la clé publique intégrée.

use tauri::AppHandle;
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tauri_plugin_updater::UpdaterExt;

use crate::{platform, settings};

/// Vérification silencieuse au lancement : rien n'est affiché sans nouveauté. Une
/// version de développement ne se compare pas aux versions publiées.
pub fn check_on_launch(app: &AppHandle) {
    if cfg!(debug_assertions) || !settings::load(app).check_updates {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move { check(app, false).await });
}

/// Depuis le menu : le résultat est toujours annoncé.
pub fn check_now(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move { check(app, true).await });
}

async fn check(app: AppHandle, asked: bool) {
    let found = match app.updater() {
        Ok(updater) => updater.check().await,
        Err(e) => Err(e),
    };
    let update = match found {
        Ok(Some(update)) => update,
        Ok(None) => {
            if asked {
                tell(&app, "SnapScreen est à jour.", MessageDialogKind::Info);
            }
            return;
        }
        Err(e) => {
            eprintln!("mise à jour : {e}");
            if asked {
                tell(
                    &app,
                    &format!("Impossible de vérifier les mises à jour.\n\n{e}"),
                    MessageDialogKind::Warning,
                );
            }
            return;
        }
    };

    platform::bring_forward(&app);
    let install = app
        .dialog()
        .message(format!(
            "La version {} est disponible (vous avez la {}).\n\nSnapScreen la télécharge, \
             l'installe et redémarre. Les autorisations d'enregistrement de l'écran et \
             d'accessibilité pourront être redemandées.",
            update.version, update.current_version
        ))
        .title("Mise à jour de SnapScreen")
        .buttons(MessageDialogButtons::OkCancelCustom(
            "Mettre à jour".into(),
            "Plus tard".into(),
        ))
        .blocking_show();
    if !install {
        return;
    }
    match update.download_and_install(|_, _| {}, || {}).await {
        Ok(()) => app.restart(),
        Err(e) => {
            eprintln!("mise à jour : {e}");
            tell(
                &app,
                &format!("La mise à jour a échoué.\n\n{e}"),
                MessageDialogKind::Error,
            );
        }
    }
}

fn tell(app: &AppHandle, text: &str, kind: MessageDialogKind) {
    platform::bring_forward(app);
    app.dialog()
        .message(text)
        .title("Mise à jour de SnapScreen")
        .kind(kind)
        .blocking_show();
}

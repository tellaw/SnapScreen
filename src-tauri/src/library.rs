//! Bibliothèque des captures passées. Le dossier des images fait foi : pas de base.

use std::{
    io::Cursor,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use percent_encoding::percent_decode_str;
use serde::Serialize;
use tauri::{
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder,
    ipc::{Request, Response},
};
use tauri_plugin_opener::OpenerExt;

use crate::{
    editor, folders,
    metadata::{self, Edits, Kind, Metadata},
    overlay, platform,
    settings::Mode,
};

const LABEL: &str = "library";
const THUMBNAIL_WIDTH: u32 = 480;
const THUMBNAIL_HEIGHT: u32 = 320;

#[derive(Debug, Serialize)]
pub struct Capture {
    name: String,
    /// Millisecondes depuis 1970.
    created_at: u64,
    width: u32,
    height: u32,
    #[serde(flatten)]
    metadata: Metadata,
}

pub fn directory(app: &AppHandle) -> Result<PathBuf, String> {
    let pictures = app.path().picture_dir().map_err(|e| e.to_string())?;
    Ok(pictures.join("SnapScreen"))
}

/// Depuis l'éditeur : ouvre la bibliothèque et ferme l'éditeur appelant. Ses
/// annotations sont déjà enregistrées : la page attend la fin des écritures.
#[tauri::command]
pub fn show_library(app: AppHandle, window: tauri::WebviewWindow) -> Result<(), String> {
    show(&app).map_err(|e| e.to_string())?;
    if window.label() != LABEL {
        window.close().map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Ouvre la bibliothèque, ou la ramène au premier plan.
pub fn show(app: &AppHandle) -> tauri::Result<()> {
    let window = match app.get_webview_window(LABEL) {
        Some(window) => window,
        None => WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("library.html".into()))
            .title("SnapScreen — bibliothèque")
            .inner_size(1100.0, 700.0)
            .min_inner_size(640.0, 360.0)
            .visible(false)
            // Les glisser-déposer sont traités par la page : fichiers et rangement.
            .disable_drag_drop_handler()
            .build()?,
    };
    platform::present(&window)?;
    notify_changed(app);
    Ok(())
}

pub fn notify_changed(app: &AppHandle) {
    if app.get_webview_window(LABEL).is_some() {
        if let Err(e) = app.emit_to(LABEL, "library-changed", ()) {
            eprintln!("bibliothèque : {e}");
        }
    }
}

/// Captures du dossier, de la plus récente à la plus ancienne.
fn scan(directory: &Path) -> std::io::Result<Vec<Capture>> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut captures: Vec<Capture> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            if !is_capture_name(&name) || !entry.file_type().ok()?.is_file() {
                return None;
            }
            // Un fichier illisible est ignoré plutôt que de masquer les autres.
            let (width, height) = image::image_dimensions(entry.path()).ok()?;
            let created_at = timestamp_in(&name).or_else(|| {
                let modified = entry.metadata().ok()?.modified().ok()?;
                Some(modified.duration_since(UNIX_EPOCH).ok()?.as_millis() as u64)
            })?;
            Some(Capture {
                name,
                created_at,
                width,
                height,
                metadata: Metadata::default(),
            })
        })
        .collect();
    captures.sort_by(|a, b| b.created_at.cmp(&a.created_at).then(b.name.cmp(&a.name)));
    Ok(captures)
}

/// Noms de toutes les captures.
pub fn names(app: &AppHandle) -> Result<Vec<String>, String> {
    let captures =
        scan(&directory(app)?).map_err(|e| format!("lecture de la bibliothèque : {e}"))?;
    Ok(captures.into_iter().map(|c| c.name).collect())
}

/// Décode une image venue d'ailleurs, redressée selon ses informations EXIF.
fn decode_foreign(bytes: &[u8]) -> Result<image::DynamicImage, String> {
    use image::ImageDecoder;
    let unreadable = |e: image::ImageError| format!("image illisible : {e}");
    let mut decoder = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .into_decoder()
        .map_err(unreadable)?;
    let orientation = decoder.orientation().map_err(unreadable)?;
    let mut image = image::DynamicImage::from_decoder(decoder).map_err(unreadable)?;
    image.apply_orientation(orientation);
    Ok(image)
}

/// Écrit l'image en PNG sous le premier nom libre à partir de `stamp`.
fn add(directory: &Path, image: &image::DynamicImage, mut stamp: u128) -> Result<String, String> {
    std::fs::create_dir_all(directory).map_err(|e| e.to_string())?;
    let mut bytes = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(image.to_rgba8())
        .write_to(&mut bytes, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    loop {
        let name = format!("Capture-{stamp}.png");
        match std::fs::File::create_new(directory.join(&name)) {
            Ok(mut file) => {
                std::io::Write::write_all(&mut file, bytes.get_ref()).map_err(|e| e.to_string())?;
                return Ok(name);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => stamp += 1,
            Err(e) => return Err(e.to_string()),
        }
    }
}

/// Copie dans la bibliothèque une image choisie ou déposée par l'utilisateur.
/// Corps : le fichier tel quel ; en-têtes : `name` et `folder`, encodés.
#[tauri::command(async)]
pub fn import_image(app: AppHandle, request: Request<'_>) -> Result<(), String> {
    let header = |key: &str| {
        let value = request.headers().get(key)?.to_str().ok()?;
        let value = percent_decode_str(value).decode_utf8().ok()?.into_owned();
        (!value.is_empty()).then_some(value)
    };
    let folder = header("folder")
        .map(|f| folders::normalize(&f))
        .transpose()?;
    let image = decode_foreign(editor::png_of(&request)?)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_millis();
    let name = add(&directory(&app)?, &image, stamp)?;
    let title = header("name").map(|n| match n.rsplit_once('.') {
        Some((stem, _)) if !stem.is_empty() => stem.to_string(),
        _ => n,
    });
    metadata::record(
        &app,
        &name,
        &Metadata {
            kind: Some(Kind::Import),
            title: title.map(|t| t.chars().take(200).collect()),
            folder,
            ..Metadata::default()
        },
    );
    notify_changed(&app);
    Ok(())
}

/// Un nom de fichier PNG seul, sans chemin.
fn is_capture_name(name: &str) -> bool {
    !name.starts_with('.') && !name.contains(['/', '\\']) && name.to_lowercase().ends_with(".png")
}

fn timestamp_in(name: &str) -> Option<u64> {
    name.strip_prefix("Capture-")?
        .strip_suffix(".png")?
        .parse()
        .ok()
}

/// Les commandes reçoivent un nom, jamais un chemin : rien hors de la bibliothèque.
fn resolve(directory: &Path, name: &str) -> Result<PathBuf, String> {
    let path = directory.join(name);
    let is_file = is_capture_name(name)
        && path
            .symlink_metadata()
            .is_ok_and(|metadata| metadata.is_file());
    if is_file {
        Ok(path)
    } else {
        Err(format!("capture introuvable : {name}"))
    }
}

pub fn path_of(app: &AppHandle, name: &str) -> Result<PathBuf, String> {
    resolve(&directory(app)?, name)
}

#[tauri::command(async)]
pub fn new_capture(app: AppHandle, mode: Option<Mode>) {
    // Demandée depuis la bibliothèque : on veut capturer ce qu'il y a derrière.
    overlay::trigger_without(&app, mode.unwrap_or_default(), LABEL);
}

/// Le dossier des captures, dans le Finder.
#[tauri::command(async)]
pub fn open_library_folder(app: AppHandle) -> Result<(), String> {
    let directory = directory(&app)?;
    std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(directory.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[derive(Serialize)]
pub struct About {
    version: String,
    /// Lancée par `npm run tauri dev` plutôt qu'installée.
    development: bool,
}

#[tauri::command]
pub fn about(app: AppHandle) -> About {
    About {
        version: app.package_info().version.to_string(),
        development: cfg!(debug_assertions),
    }
}

/// SnapScreen n'a pas de menu en haut de l'écran : on le quitte depuis la fenêtre.
#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}

#[tauri::command(async)]
pub fn list_captures(app: AppHandle) -> Result<Vec<Capture>, String> {
    let mut captures =
        scan(&directory(&app)?).map_err(|e| format!("lecture de la bibliothèque : {e}"))?;
    let details = metadata::directory(&app)?;
    for capture in &mut captures {
        capture.metadata = metadata::read(&details, &capture.name);
    }
    Ok(captures)
}

/// Nom, description, étiquettes et favori choisis par l'utilisateur.
#[tauri::command(async)]
pub fn describe_capture(app: AppHandle, name: String, edits: Edits) -> Result<(), String> {
    path_of(&app, &name)?;
    let directory = metadata::directory(&app)?;
    let mut details = metadata::read(&directory, &name);
    details.edit(edits);
    metadata::write(&directory, &name, &details)?;
    notify_changed(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn capture_thumbnail(app: AppHandle, name: String) -> Result<Response, String> {
    let image = image::open(path_of(&app, &name)?).map_err(|e| e.to_string())?;
    let image = if image.width() > THUMBNAIL_WIDTH || image.height() > THUMBNAIL_HEIGHT {
        image.thumbnail(THUMBNAIL_WIDTH, THUMBNAIL_HEIGHT)
    } else {
        image
    };
    let mut bytes = Cursor::new(Vec::new());
    image
        .write_to(&mut bytes, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(Response::new(bytes.into_inner()))
}

/// Image d'origine, pour la copie et l'export depuis la bibliothèque.
#[tauri::command(async)]
pub fn capture_image(app: AppHandle, name: String) -> Result<Response, String> {
    std::fs::read(path_of(&app, &name)?)
        .map(Response::new)
        .map_err(|e| e.to_string())
}

/// Annotations de la capture, s'il y en a.
#[tauri::command(async)]
pub fn capture_document(app: AppHandle, name: String) -> Result<Option<String>, String> {
    path_of(&app, &name)?;
    match std::fs::read_to_string(editor::document_path(&app, &name)?) {
        Ok(json) => Ok(Some(json)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command(async)]
pub fn open_capture(app: AppHandle, name: String) -> Result<(), String> {
    path_of(&app, &name)?;
    editor::open(&app, &name).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn reveal_capture(app: AppHandle, name: String) -> Result<(), String> {
    app.opener()
        .reveal_item_in_dir(path_of(&app, &name)?)
        .map_err(|e| e.to_string())
}

/// Met la capture à la corbeille du système.
#[tauri::command(async)]
pub fn trash_capture(app: AppHandle, name: String) -> Result<(), String> {
    let path = path_of(&app, &name)?;
    #[allow(unused_mut)]
    let mut context = trash::TrashContext::default();
    // La méthode par défaut pilote le Finder et exigerait une autorisation de plus.
    #[cfg(target_os = "macos")]
    {
        use trash::macos::{DeleteMethod, TrashContextExtMacos};
        context.set_delete_method(DeleteMethod::NsFileManager);
    }
    context.delete(path).map_err(|e| e.to_string())?;
    notify_changed(&app);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporary(test: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("snapscreen-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn scan_lists_newest_first_and_skips_other_files() {
        let dir = temporary("scan");
        let image = image::RgbaImage::new(4, 3);
        image.save(dir.join("Capture-1000.png")).unwrap();
        image.save(dir.join("Capture-2000.png")).unwrap();
        std::fs::write(dir.join("Capture-3000.png"), b"abime").unwrap();
        std::fs::write(dir.join("notes.txt"), b"x").unwrap();

        let captures = scan(&dir).unwrap();
        let names: Vec<&str> = captures.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Capture-2000.png", "Capture-1000.png"]);
        assert_eq!((captures[0].width, captures[0].height), (4, 3));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn scan_of_missing_directory_is_empty() {
        assert!(
            scan(Path::new("/nonexistent/snapscreen"))
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn imports_become_png_without_overwriting() {
        let dir = temporary("import");
        let mut jpeg = Cursor::new(Vec::new());
        image::RgbImage::new(5, 4)
            .write_to(&mut jpeg, image::ImageFormat::Jpeg)
            .unwrap();
        let image = decode_foreign(jpeg.get_ref()).unwrap();
        assert_eq!(add(&dir, &image, 7).unwrap(), "Capture-7.png");
        assert_eq!(add(&dir, &image, 7).unwrap(), "Capture-8.png");
        assert_eq!(
            image::image_dimensions(dir.join("Capture-8.png")).unwrap(),
            (5, 4)
        );
        assert!(decode_foreign(b"pas une image").is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn resolve_refuses_anything_outside_the_library() {
        let dir = temporary("resolve");
        let inner = dir.join("library");
        std::fs::create_dir_all(&inner).unwrap();
        std::fs::write(dir.join("secret.png"), b"x").unwrap();
        std::fs::write(inner.join("a.png"), b"x").unwrap();

        assert!(resolve(&inner, "a.png").is_ok());
        assert!(resolve(&inner, "../secret.png").is_err());
        assert!(resolve(&inner, dir.join("secret.png").to_str().unwrap()).is_err());
        assert!(resolve(&inner, "absent.png").is_err());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(dir.join("secret.png"), inner.join("link.png")).unwrap();
            assert!(resolve(&inner, "link.png").is_err());
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}

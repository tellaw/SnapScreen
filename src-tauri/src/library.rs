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
    overlay, platform, presence,
    settings::Mode,
};

pub const LABEL: &str = "library";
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
    /// Porte des annotations ou un recadrage.
    annotated: bool,
}

/// Un document d'annotations garde une trace même une fois tout retiré.
fn is_annotated(json: &str) -> bool {
    #[derive(serde::Deserialize)]
    struct Document {
        #[serde(default)]
        items: Vec<serde::de::IgnoredAny>,
        #[serde(default)]
        crop: Option<serde::de::IgnoredAny>,
    }
    serde_json::from_str::<Document>(json).is_ok_and(|d| !d.items.is_empty() || d.crop.is_some())
}

pub fn directory(app: &AppHandle) -> Result<PathBuf, String> {
    let pictures = app.path().picture_dir().map_err(|e| e.to_string())?;
    Ok(pictures.join("SnapScreen"))
}

/// Depuis l'éditeur, qui sera fermé : la page attend d'abord la fin des écritures.
#[tauri::command]
pub fn show_library(app: AppHandle) -> Result<(), String> {
    show(&app).map_err(|e| e.to_string())
}

/// Ouvre la bibliothèque, ou la ramène au premier plan, et ferme les éditeurs.
pub fn show(app: &AppHandle) -> tauri::Result<()> {
    let window = match app.get_webview_window(LABEL) {
        Some(window) => window,
        None => WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("library.html".into()))
            .title("SnapScreen — bibliothèque")
            .inner_size(1360.0, 840.0)
            .min_inner_size(900.0, 520.0)
            .visible(false)
            // Les glisser-déposer sont traités par la page : fichiers et rangement.
            .disable_drag_drop_handler()
            .build()?,
    };
    platform::present(&window)?;
    presence::close_replaced(app, LABEL);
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
                annotated: false,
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
        capture.annotated = std::fs::read_to_string(editor::document_path(&app, &capture.name)?)
            .is_ok_and(|json| is_annotated(&json));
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

/// Zone gardée par un recadrage, en pixels de l'image.
#[derive(Debug, Clone, Copy, serde::Deserialize)]
pub struct Area {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

/// Réduit l'image à `area`.
fn crop_file(
    path: &Path,
    area: Area,
    discard: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    rewrite_file(
        path,
        |image| {
            let inside = |start: u32, length: u32, limit: u32| {
                length > 0 && start.checked_add(length).is_some_and(|end| end <= limit)
            };
            if !inside(area.x, area.width, image.width())
                || !inside(area.y, area.height, image.height())
            {
                return Err("zone de recadrage hors de l'image".to_string());
            }
            Ok(image.crop_imm(area.x, area.y, area.width, area.height))
        },
        discard,
    )
}

/// Plus grand côté et plus grande surface d'une image redimensionnée.
const LONGEST: u32 = 16_000;
const SURFACE: u64 = 100_000_000;

fn resize_file(
    path: &Path,
    width: u32,
    height: u32,
    discard: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let side = 1..=LONGEST;
    if !side.contains(&width)
        || !side.contains(&height)
        || u64::from(width) * u64::from(height) > SURFACE
    {
        return Err("dimensions hors limites".to_string());
    }
    rewrite_file(
        path,
        |image| Ok(image.resize_exact(width, height, image::imageops::FilterType::Lanczos3)),
        discard,
    )
}

/// Remplace l'image par ce qu'en tire `change`. `discard` reçoit une copie de
/// l'original à mettre de côté ; s'il échoue, l'image reste intacte.
fn rewrite_file(
    path: &Path,
    change: impl FnOnce(image::DynamicImage) -> Result<image::DynamicImage, String>,
    discard: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let changed = change(image::open(path).map_err(|e| e.to_string())?)?;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("nom de capture illisible")?;
    // Un nom caché : la bibliothèque ne le montre pas pendant l'écriture.
    let temporary = path.with_file_name(format!(".{stem}.reecriture"));
    // Un original repris de la corbeille n'est pas écrasé.
    let backup = (1..1000)
        .map(|n| match n {
            1 => path.with_file_name(format!("{stem} (original).png")),
            n => path.with_file_name(format!("{stem} (original {n}).png")),
        })
        .find(|candidate| !candidate.exists())
        .ok_or("trop d'originaux du même nom")?;
    let result = changed
        .save_with_format(&temporary, image::ImageFormat::Png)
        .map_err(|e| e.to_string())
        .and_then(|()| {
            std::fs::copy(path, &backup).map_err(|e| e.to_string())?;
            discard(&backup).inspect_err(|_| {
                let _ = std::fs::remove_file(&backup);
            })?;
            std::fs::rename(&temporary, path).map_err(|e| e.to_string())
        });
    if result.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    result
}

/// Recadre une capture pour de bon ; l'original part à la corbeille du système.
pub fn crop(app: &AppHandle, name: &str, area: Area) -> Result<(), String> {
    crop_file(&path_of(app, name)?, area, trash_path)
}

/// Change la taille d'une capture pour de bon ; l'original part à la corbeille.
pub fn resize(app: &AppHandle, name: &str, width: u32, height: u32) -> Result<(), String> {
    resize_file(&path_of(app, name)?, width, height, trash_path)
}

/// Met la capture à la corbeille du système.
#[tauri::command(async)]
pub fn trash_capture(app: AppHandle, name: String) -> Result<(), String> {
    trash_path(&path_of(&app, &name)?)?;
    notify_changed(&app);
    Ok(())
}

fn trash_path(path: &Path) -> Result<(), String> {
    #[allow(unused_mut)]
    let mut context = trash::TrashContext::default();
    // La méthode par défaut pilote le Finder et exigerait une autorisation de plus.
    #[cfg(target_os = "macos")]
    {
        use trash::macos::{DeleteMethod, TrashContextExtMacos};
        context.set_delete_method(DeleteMethod::NsFileManager);
    }
    context.delete(path).map_err(|e| e.to_string())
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
    fn only_documents_with_content_count_as_annotated() {
        assert!(is_annotated(r#"{"items":[{"id":"1"}],"crop":null}"#));
        assert!(is_annotated(r#"{"items":[],"crop":{"x":0}}"#));
        assert!(!is_annotated(
            r#"{"formatVersion":2,"items":[],"crop":null}"#
        ));
        assert!(!is_annotated("abîmé"));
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
    fn cropping_keeps_the_original_aside_or_changes_nothing() {
        let dir = temporary("crop");
        let path = dir.join("Capture-1.png");
        let mut image = image::RgbaImage::new(10, 8);
        image.put_pixel(3, 2, image::Rgba([255, 0, 0, 255]));
        image.save(&path).unwrap();
        let area = Area {
            x: 3,
            y: 2,
            width: 4,
            height: 5,
        };
        let outside = Area { width: 8, ..area };
        assert!(crop_file(&path, outside, |_| Ok(())).is_err());
        // Corbeille indisponible : rien ne bouge et rien ne traîne.
        assert!(crop_file(&path, area, |_| Err("non".into())).is_err());
        assert_eq!(image::image_dimensions(&path).unwrap(), (10, 8));
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);

        let aside = dir.join("corbeille.png");
        crop_file(&path, area, |original| {
            std::fs::rename(original, &aside).map_err(|e| e.to_string())
        })
        .unwrap();
        let cropped = image::open(&path).unwrap().to_rgba8();
        assert_eq!(cropped.dimensions(), (4, 5));
        assert_eq!(cropped.get_pixel(0, 0).0, [255, 0, 0, 255]);
        assert_eq!(image::image_dimensions(&aside).unwrap(), (10, 8));
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn resizing_changes_the_file_and_refuses_absurd_sizes() {
        let dir = temporary("resize");
        let path = dir.join("Capture-1.png");
        image::RgbaImage::new(10, 8).save(&path).unwrap();
        for (width, height) in [(0, 5), (LONGEST + 1, 5), (LONGEST, LONGEST)] {
            assert!(resize_file(&path, width, height, |_| Ok(())).is_err());
        }
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);

        let aside = dir.join("corbeille.png");
        resize_file(&path, 25, 4, |original| {
            std::fs::rename(original, &aside).map_err(|e| e.to_string())
        })
        .unwrap();
        assert_eq!(image::image_dimensions(&path).unwrap(), (25, 4));
        assert_eq!(image::image_dimensions(&aside).unwrap(), (10, 8));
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

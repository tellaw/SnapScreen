//! Export en un clic vers le dossier Téléchargements. L'interface ne choisit
//! qu'un nom et un format : jamais un chemin.

use std::{
    fs::OpenOptions,
    io::{Cursor, ErrorKind, Write},
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use image::{DynamicImage, ImageFormat, RgbImage, RgbaImage, codecs::jpeg::JpegEncoder};
use percent_encoding::percent_decode_str;
use tauri::{AppHandle, Manager, WebviewWindow, ipc::Request};
use tauri_plugin_opener::OpenerExt;

use crate::{editor, platform};

const JPEG_QUALITY: u8 = 92;

#[derive(Debug, Clone, Copy)]
enum Format {
    Png,
    Jpg,
    Webp,
}

impl Format {
    fn parse(name: &str) -> Option<Self> {
        match name {
            "png" => Some(Self::Png),
            "jpg" => Some(Self::Jpg),
            "webp" => Some(Self::Webp),
            _ => None,
        }
    }

    fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpg => "jpg",
            Self::Webp => "webp",
        }
    }
}

/// Le JPEG n'a pas de transparence : les coins d'une fenêtre sont posés sur blanc.
fn on_white(image: &RgbaImage) -> RgbImage {
    RgbImage::from_fn(image.width(), image.height(), |x, y| {
        let [r, g, b, a] = image.get_pixel(x, y).0;
        let blend = |c: u8| ((u32::from(c) * u32::from(a) + 255 * u32::from(255 - a)) / 255) as u8;
        image::Rgb([blend(r), blend(g), blend(b)])
    })
}

/// `png` : image aplatie par l'interface. Le WebP produit est sans perte.
fn encode(png: &[u8], format: Format) -> Result<Vec<u8>, String> {
    let image = editor::decode(png)?;
    let mut out = Cursor::new(Vec::new());
    match format {
        Format::Png => return Ok(png.to_vec()),
        Format::Jpg => on_white(&image)
            .write_with_encoder(JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY)),
        Format::Webp => DynamicImage::ImageRgba8(image).write_to(&mut out, ImageFormat::WebP),
    }
    .map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}

/// Nom de fichier valable sur macOS comme sur Windows.
fn clean(stem: &str) -> String {
    let stem: String = stem
        .chars()
        .map(|c| {
            if c.is_control() || "/\\:*?\"<>|".contains(c) {
                '-'
            } else {
                c
            }
        })
        .take(120)
        .collect();
    let stem = stem.trim_matches([' ', '.']);
    if stem.is_empty() {
        "Capture".to_string()
    } else {
        stem.to_string()
    }
}

/// Écrit sans jamais remplacer un fichier existant. Rend le nom retenu.
fn write_new(
    directory: &Path,
    stem: &str,
    extension: &str,
    bytes: &[u8],
) -> Result<String, String> {
    for n in 1..1000 {
        let name = if n == 1 {
            format!("{stem}.{extension}")
        } else {
            format!("{stem} ({n}).{extension}")
        };
        let path = directory.join(&name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                return match file.write_all(bytes) {
                    Ok(()) => Ok(name),
                    Err(e) => {
                        let _ = std::fs::remove_file(path);
                        Err(e.to_string())
                    }
                };
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("trop de fichiers du même nom".to_string())
}

fn downloads(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().download_dir().map_err(|e| e.to_string())
}

fn header(request: &Request, key: &str) -> Result<String, String> {
    let value = request
        .headers()
        .get(key)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| format!("en-tête manquant : {key}"))?;
    Ok(percent_decode_str(value).decode_utf8_lossy().into_owned())
}

#[tauri::command(async)]
pub fn export_image(app: AppHandle, request: Request<'_>) -> Result<String, String> {
    let format = Format::parse(&header(&request, "format")?).ok_or("format inconnu")?;
    let stem = clean(&header(&request, "stem")?);
    let bytes = encode(editor::png_of(&request)?, format)?;
    let directory = downloads(&app)?;
    write_new(&directory, &stem, format.extension(), &bytes)
        .map_err(|e| format!("export impossible : {e}"))
}

/// Côté maximal de l'image qui suit le pointeur, en pixels.
const PREVIEW: u32 = 220;

/// Écrit l'image dans un dossier de passage et la fait glisser depuis la fenêtre,
/// pour la déposer dans le Finder ou une autre application.
#[tauri::command(async)]
pub fn drag_image(window: WebviewWindow, request: Request<'_>) -> Result<(), String> {
    let app = window.app_handle().clone();
    let stem = clean(&header(&request, "stem")?);
    let bytes = editor::png_of(&request)?;
    let preview = DynamicImage::ImageRgba8(editor::decode(bytes)?).thumbnail(PREVIEW, PREVIEW);
    let mut thumbnail = Cursor::new(Vec::new());
    preview
        .write_to(&mut thumbnail, ImageFormat::Png)
        .map_err(|e| e.to_string())?;

    let root = app
        .path()
        .app_cache_dir()
        .map_err(|e| e.to_string())?
        .join("drag");
    forget_old(&root);
    // Un dossier par glissement : le fichier garde son nom sans rien remplacer.
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_millis();
    let directory = root.join(stamp.to_string());
    std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    let path = directory.join(format!("{stem}.png"));
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;

    let (sender, receiver) = mpsc::channel();
    app.run_on_main_thread(move || {
        let _ = sender.send(platform::drag_file(&window, &path, thumbnail.get_ref()));
    })
    .map_err(|e| e.to_string())?;
    receiver.recv().map_err(|e| e.to_string())?
}

/// Les fichiers déposés ont pu n'être que référencés : ils restent un jour.
fn forget_old(root: &Path) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > Duration::from_secs(24 * 3600));
        if old && let Err(e) = std::fs::remove_dir_all(entry.path()) {
            eprintln!("glisser-déposer : {e}");
        }
    }
}

/// Montre dans le dossier Téléchargements un fichier qui vient d'être exporté.
#[tauri::command(async)]
pub fn reveal_export(app: AppHandle, name: String) -> Result<(), String> {
    if name.contains(['/', '\\']) || name.starts_with('.') {
        return Err("nom de fichier refusé".to_string());
    }
    app.opener()
        .reveal_item_in_dir(downloads(&app)?.join(name))
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<u8> {
        let image = RgbaImage::from_pixel(3, 2, image::Rgba([0, 0, 0, 0]));
        let mut out = Cursor::new(Vec::new());
        image.write_to(&mut out, ImageFormat::Png).unwrap();
        out.into_inner()
    }

    #[test]
    fn every_format_is_readable_and_jpeg_has_a_white_background() {
        for (format, expected) in [
            (Format::Png, ImageFormat::Png),
            (Format::Jpg, ImageFormat::Jpeg),
            (Format::Webp, ImageFormat::WebP),
        ] {
            let bytes = encode(&sample(), format).unwrap();
            assert_eq!(image::guess_format(&bytes).unwrap(), expected);
            let image = image::load_from_memory(&bytes).unwrap();
            assert_eq!((image.width(), image.height()), (3, 2));
            if matches!(format, Format::Jpg) {
                assert!(image.to_rgb8().get_pixel(0, 0).0[0] > 250);
            }
        }
    }

    #[test]
    fn exports_never_overwrite_and_names_stay_inside_the_folder() {
        assert_eq!(clean("../a/b: c?"), "-a-b- c-");
        assert_eq!(clean(" .. "), "Capture");
        let dir = std::env::temp_dir().join(format!("snapscreen-export-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(write_new(&dir, "x", "png", b"1").unwrap(), "x.png");
        assert_eq!(write_new(&dir, "x", "png", b"2").unwrap(), "x (2).png");
        assert_eq!(std::fs::read(dir.join("x.png")).unwrap(), b"1");
        std::fs::remove_dir_all(dir).unwrap();
    }
}

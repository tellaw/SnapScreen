//! Fenêtres d'édition : une par capture. Le nom de la capture est porté par le
//! label de la fenêtre, si bien qu'un éditeur ne peut agir que sur la sienne.
//! La capture d'origine n'est jamais modifiée : les annotations sont à part.

use std::{
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use tauri::{
    AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    ipc::{InvokeBody, Request, Response},
};
use tauri_plugin_clipboard_manager::ClipboardExt;

use crate::{
    library,
    metadata::{self, Kind, Metadata},
    platform, presence,
};

const PREFIX: &str = "editor-";

fn label(name: &str) -> String {
    let hex: String = name.bytes().map(|b| format!("{b:02x}")).collect();
    format!("{PREFIX}{hex}")
}

fn name_in(label: &str) -> Option<String> {
    let hex = label.strip_prefix(PREFIX)?;
    if !hex.len().is_multiple_of(2) {
        return None;
    }
    let bytes = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok())
        .collect::<Option<Vec<u8>>>()?;
    String::from_utf8(bytes).ok()
}

/// Ouvre l'éditeur d'une capture, ou le ramène au premier plan, à la place des
/// autres fenêtres de travail.
pub fn open(app: &AppHandle, name: &str) -> tauri::Result<()> {
    let label = label(name);
    let window = match app.get_webview_window(&label) {
        Some(window) => window,
        None => WebviewWindowBuilder::new(app, &label, WebviewUrl::App("editor.html".into()))
            .title("SnapScreen — éditeur")
            .theme(Some(tauri::Theme::Dark))
            .inner_size(1280.0, 820.0)
            .min_inner_size(980.0, 560.0)
            .visible(false)
            .build()?,
    };
    platform::present(&window)?;
    presence::close_replaced(app, &label);
    Ok(())
}

fn name_of(window: &WebviewWindow) -> Result<String, String> {
    name_in(window.label()).ok_or_else(|| "cette fenêtre n'est pas un éditeur".to_string())
}

pub fn document_path(app: &AppHandle, name: &str) -> Result<PathBuf, String> {
    let data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    Ok(data.join("documents").join(format!("{name}.json")))
}

#[tauri::command]
pub fn editor_capture(window: WebviewWindow) -> Result<String, String> {
    name_of(&window)
}

/// Nom donné à la capture dans la bibliothèque, s'il y en a un.
#[tauri::command(async)]
pub fn editor_title(window: WebviewWindow) -> Result<Option<String>, String> {
    let app = window.app_handle();
    Ok(metadata::read(&metadata::directory(app)?, &name_of(&window)?).title)
}

#[tauri::command(async)]
pub fn editor_image(window: WebviewWindow) -> Result<Response, String> {
    let path = library::path_of(window.app_handle(), &name_of(&window)?)?;
    std::fs::read(path)
        .map(Response::new)
        .map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn load_document(window: WebviewWindow) -> Result<Option<String>, String> {
    let path = document_path(window.app_handle(), &name_of(&window)?)?;
    match std::fs::read_to_string(path) {
        Ok(json) => Ok(Some(json)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

/// Retire pour de bon ce qui entoure `area`. `document` porte les annotations
/// replacées sur la nouvelle image.
#[tauri::command(async)]
pub fn crop_capture(
    window: WebviewWindow,
    area: library::Area,
    document: String,
) -> Result<(), String> {
    let app = window.app_handle();
    let name = name_of(&window)?;
    library::crop(app, &name, area)?;
    write_document(app, &name, &document)?;
    library::notify_changed(app);
    Ok(())
}

#[tauri::command(async)]
pub fn save_document(window: WebviewWindow, json: String) -> Result<(), String> {
    write_document(window.app_handle(), &name_of(&window)?, &json)
}

/// Écriture atomique : fichier temporaire puis renommage.
pub fn write_document(app: &AppHandle, name: &str, json: &str) -> Result<(), String> {
    let path = document_path(app, name)?;
    let parent = path.parent().ok_or("dossier des documents introuvable")?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, json).map_err(|e| e.to_string())?;
    std::fs::rename(temporary, path).map_err(|e| e.to_string())
}

pub fn png_of<'a>(request: &'a Request) -> Result<&'a [u8], String> {
    match request.body() {
        InvokeBody::Raw(bytes) => Ok(bytes),
        InvokeBody::Json(_) => Err("image attendue en binaire".to_string()),
    }
}

pub fn decode(bytes: &[u8]) -> Result<image::RgbaImage, String> {
    image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .map(|i| i.to_rgba8())
        .map_err(|e| e.to_string())
}

/// Image du presse-papiers, en PNG ; vide s'il n'en contient pas.
#[tauri::command(async)]
pub fn clipboard_image(app: AppHandle) -> Result<Response, String> {
    let Ok(copied) = app.clipboard().read_image() else {
        return Ok(Response::new(Vec::new()));
    };
    let image = image::RgbaImage::from_raw(copied.width(), copied.height(), copied.rgba().to_vec())
        .ok_or("image du presse-papiers illisible")?;
    let mut out = std::io::Cursor::new(Vec::new());
    image
        .write_to(&mut out, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(Response::new(out.into_inner()))
}

/// Copie l'image aplatie dans le presse-papiers.
#[tauri::command(async)]
pub fn copy_image(app: AppHandle, request: Request<'_>) -> Result<(), String> {
    let image = decode(png_of(&request)?)?;
    let (width, height) = image.dimensions();
    app.clipboard()
        .write_image(&tauri::image::Image::new_owned(
            image.into_raw(),
            width,
            height,
        ))
        .map_err(|e| e.to_string())
}

/// Ajoute l'image aplatie à la bibliothèque, sous un nouveau nom.
#[tauri::command(async)]
pub fn save_copy(window: WebviewWindow, request: Request<'_>) -> Result<(), String> {
    let app = window.app_handle().clone();
    let source = name_of(&window)?;
    let bytes = png_of(&request)?;
    decode(bytes)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_millis();
    let directory = library::directory(&app)?;
    std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    let name = format!("Capture-{stamp}.png");
    std::fs::write(directory.join(&name), bytes).map_err(|e| e.to_string())?;
    // La copie garde l'application et le nom de l'original, pas son favori.
    let original = metadata::read(&metadata::directory(&app)?, &source);
    metadata::record(
        &app,
        &name,
        &Metadata {
            kind: Some(Kind::Copy),
            favorite: false,
            ..original
        },
    );
    library::notify_changed(&app);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_carries_the_capture_name() {
        let name = "Capture d'écran 1.png";
        assert_eq!(name_in(&label(name)).as_deref(), Some(name));
        assert_eq!(name_in("library"), None);
        assert_eq!(name_in("editor-zz"), None);
        assert_eq!(name_in("editor-é"), None);
    }
}

//! Reconnaissance du texte d'une image, par le système et hors ligne : rien ne
//! quitte la machine. macOS seulement pour l'instant (framework Vision).

use std::io::Cursor;

use image::{GenericImageView, ImageFormat};
use tauri::{AppHandle, ipc::Request};
use tauri_plugin_clipboard_manager::ClipboardExt;

use crate::editor;

/// Morceau de texte situé dans l'image, en fractions de sa taille, depuis le haut.
#[derive(Debug)]
struct Fragment {
    text: String,
    x: f64,
    y: f64,
    height: f64,
}

/// Remet les morceaux dans l'ordre de lecture : ceux d'une même hauteur forment
/// une ligne.
fn assemble(mut fragments: Vec<Fragment>) -> String {
    let middle = |f: &Fragment| f.y + f.height / 2.0;
    fragments.sort_by(|a, b| middle(a).total_cmp(&middle(b)));
    let mut lines: Vec<Vec<Fragment>> = Vec::new();
    for fragment in fragments {
        match lines.last_mut() {
            Some(line)
                if (middle(&fragment) - middle(&line[0])).abs()
                    < fragment.height.min(line[0].height) / 2.0 =>
            {
                line.push(fragment)
            }
            _ => lines.push(vec![fragment]),
        }
    }
    lines
        .into_iter()
        .map(|mut line| {
            line.sort_by(|a, b| a.x.total_cmp(&b.x));
            let words: Vec<String> = line.into_iter().map(|f| f.text).collect();
            words.join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(target_os = "macos")]
fn read(png: &[u8]) -> Result<Vec<Fragment>, String> {
    use objc2::{AnyThread, rc::autoreleasepool};
    use objc2_foundation::{NSArray, NSData, NSDictionary, NSString};
    use objc2_vision::{
        VNImageRequestHandler, VNRecognizeTextRequest, VNRequest, VNRequestTextRecognitionLevel,
    };

    autoreleasepool(|_| {
        let request = VNRecognizeTextRequest::new();
        request.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
        request.setUsesLanguageCorrection(true);
        request.setRecognitionLanguages(&NSArray::from_retained_slice(&[
            NSString::from_str("fr-FR"),
            NSString::from_str("en-US"),
        ]));
        let handler = VNImageRequestHandler::initWithData_options(
            VNImageRequestHandler::alloc(),
            &NSData::with_bytes(png),
            &NSDictionary::new(),
        );
        let base: &VNRequest = &request;
        handler
            .performRequests_error(&NSArray::from_slice(&[base]))
            .map_err(|e| e.localizedDescription().to_string())?;
        let found = request.results().map(|r| r.to_vec()).unwrap_or_default();
        Ok(found
            .iter()
            .filter_map(|observation| {
                let best = observation.topCandidates(1).firstObject()?;
                // SAFETY : lecture d'une observation rendue par la requête.
                let area = unsafe { observation.boundingBox() };
                Some(Fragment {
                    text: best.string().to_string(),
                    x: area.origin.x,
                    // Vision compte les hauteurs depuis le bas.
                    y: 1.0 - area.origin.y - area.size.height,
                    height: area.size.height,
                })
            })
            .collect())
    })
}

#[cfg(not(target_os = "macos"))]
fn read(_: &[u8]) -> Result<Vec<Fragment>, String> {
    Err("la reconnaissance de texte n'est disponible que sur macOS".to_string())
}

/// Hauteur au-delà de laquelle l'image est lue par bandes : réduite d'un bloc, une
/// longue capture avec défilement deviendrait illisible.
const BAND: u32 = 3000;
/// Recouvrement des bandes : une ligne coupée par l'une est entière dans la voisine.
const OVERLAP: u32 = 200;

/// Bande de l'image, et les hauteurs dont elle est seule à rendre le texte.
#[derive(Debug, PartialEq)]
struct Band {
    top: u32,
    height: u32,
    from: u32,
    to: u32,
}

fn bands(height: u32) -> Vec<Band> {
    let mut bands = Vec::new();
    let mut top = 0;
    loop {
        let end = height.min(top + BAND);
        let last = end == height;
        bands.push(Band {
            top,
            height: end - top,
            from: if top == 0 { 0 } else { top + OVERLAP / 2 },
            to: if last { height } else { end - OVERLAP / 2 },
        });
        if last {
            return bands;
        }
        top = end - OVERLAP;
    }
}

/// Texte de l'image PNG reçue, ligne par ligne ; vide s'il n'y en a pas.
#[tauri::command(async)]
pub fn recognize_text(request: Request<'_>) -> Result<String, String> {
    text_of(editor::png_of(&request)?)
}

fn text_of(png: &[u8]) -> Result<String, String> {
    let image = image::load_from_memory_with_format(png, ImageFormat::Png)
        .map_err(|e| format!("image illisible : {e}"))?;
    let (width, height) = image.dimensions();
    if height <= BAND {
        return Ok(assemble(read(png)?));
    }
    let mut found = Vec::new();
    for band in bands(height) {
        let mut part = Cursor::new(Vec::new());
        image
            .crop_imm(0, band.top, width, band.height)
            .write_to(&mut part, ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        found.extend(
            read(part.get_ref())?
                .into_iter()
                .filter_map(|f| placed(f, &band, height)),
        );
    }
    Ok(assemble(found))
}

/// Resitue un morceau lu dans une bande ; `None` s'il revient à une voisine.
fn placed(fragment: Fragment, band: &Band, total: u32) -> Option<Fragment> {
    let y = f64::from(band.top) + fragment.y * f64::from(band.height);
    let height = fragment.height * f64::from(band.height);
    let middle = y + height / 2.0;
    (middle >= f64::from(band.from) && middle < f64::from(band.to)).then(|| Fragment {
        y: y / f64::from(total),
        height: height / f64::from(total),
        ..fragment
    })
}

#[tauri::command(async)]
pub fn copy_text(app: AppHandle, text: String) -> Result<(), String> {
    app.clipboard().write_text(text).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fragments_are_read_line_by_line() {
        let at = |text: &str, x, y| Fragment {
            text: text.into(),
            x,
            y,
            height: 0.05,
        };
        let found = vec![
            at("monde", 0.5, 0.101),
            at("Fin", 0.1, 0.8),
            at("Bonjour", 0.1, 0.11),
        ];
        assert_eq!(assemble(found), "Bonjour monde\nFin");
        assert_eq!(assemble(Vec::new()), "");
    }

    #[test]
    fn bands_cover_the_image_without_repeating_text() {
        let found = bands(7000);
        assert_eq!(found.len(), 3);
        assert!(found.iter().all(|b| b.height <= BAND));
        assert_eq!((found[0].from, found[2].to), (0, 7000));
        assert!(found.windows(2).all(|pair| pair[0].to == pair[1].from));
        assert_eq!(bands(BAND).len(), 1);
    }

    /// `OCR_IMAGE=<fichier.png> cargo test reads_a_file -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn reads_a_file() {
        let png = std::fs::read(std::env::var("OCR_IMAGE").unwrap()).unwrap();
        println!("{}", text_of(&png).unwrap());
    }
}

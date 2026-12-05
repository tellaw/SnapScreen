//! Filigrane de la version gratuite, en bas à droite des images qui sortent de
//! SnapScreen. La capture enregistrée dans la bibliothèque reste intacte.
//! La même image et la même règle de placement servent à l'éditeur
//! (`src/editor/model/watermark.ts`).

use image::{RgbaImage, imageops};
use tauri::AppHandle;

use crate::license;

const MARK: &[u8] = include_bytes!("../../src/assets/watermark.png");

#[derive(Debug, PartialEq, Eq)]
struct Place {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

/// `ratio` : largeur du filigrane rapportée à sa hauteur.
fn place(width: u32, height: u32, ratio: f64) -> Place {
    let mut h = (f64::from(width.min(height)) * 0.06)
        .round()
        .clamp(20.0, 72.0);
    let mut w = (h * ratio).round();
    // Sur une image étroite, il ne doit pas la couvrir.
    let most = f64::from(width) * 0.6;
    if w > most {
        w = most.round();
        h = (w / ratio).round();
    }
    let margin = (h * 0.4).round();
    let from_edge = |size: u32, taken: f64| (f64::from(size) - taken - margin).max(0.0) as u32;
    Place {
        x: from_edge(width, w),
        y: from_edge(height, h),
        width: w.max(1.0) as u32,
        height: h.max(1.0) as u32,
    }
}

fn stamp(image: &mut RgbaImage) -> Result<(), image::ImageError> {
    let mark = image::load_from_memory_with_format(MARK, image::ImageFormat::Png)?.to_rgba8();
    let at = place(
        image.width(),
        image.height(),
        f64::from(mark.width()) / f64::from(mark.height()),
    );
    let mark = imageops::resize(&mark, at.width, at.height, imageops::FilterType::Lanczos3);
    imageops::overlay(image, &mark, i64::from(at.x), i64::from(at.y));
    Ok(())
}

/// Pose le filigrane tant que la version payante n'est pas activée.
pub fn apply(app: &AppHandle, image: &mut RgbaImage) {
    if !license::unlocked(app)
        && let Err(e) = stamp(image)
    {
        eprintln!("filigrane : {e}");
    }
}

#[tauri::command]
pub fn watermark_required(app: AppHandle) -> bool {
    !license::unlocked(&app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mark_stays_in_the_bottom_right_corner() {
        let at = place(2000, 1000, 4.0);
        assert_eq!((at.width, at.height, at.x, at.y), (240, 60, 1736, 916));
        // Image étroite : réduit, sans sortir.
        let small = place(100, 400, 4.0);
        assert!(small.width <= 60 && small.x + small.width <= 100);
        let mut image = RgbaImage::from_pixel(600, 400, image::Rgba([255, 255, 255, 255]));
        stamp(&mut image).unwrap();
        assert_eq!(image.get_pixel(0, 0).0, [255, 255, 255, 255]);
        assert!(
            image
                .enumerate_pixels()
                .any(|(x, y, p)| x > 400 && y > 300 && p.0[0] < 200)
        );
    }
}

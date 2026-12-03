//! `xcap` liste aussi la barre des menus, le Dock et des calques invisibles qui
//! couvrent l'écran : on interroge le système pour ne garder que les fenêtres.
//! Nos bibliothèque et éditeurs en font partie ; la sélection et le décompte,
//! placés au-dessus du niveau ordinaire, sont écartés.

use core_foundation::{
    base::{CFType, TCFType},
    dictionary::{CFDictionary, CFDictionaryRef},
    number::CFNumber,
    string::{CFString, CFStringRef},
};
use core_graphics::{
    display::CGDisplay,
    event::{CGEvent, CGEventTapLocation, ScrollEventUnit},
    event_source::{CGEventSource, CGEventSourceStateID},
    geometry::CGPoint,
    geometry::CGRect,
    window::{
        copy_window_info, create_image, kCGNullWindowID, kCGWindowAlpha, kCGWindowBounds,
        kCGWindowImageDefault, kCGWindowLayer, kCGWindowListExcludeDesktopElements,
        kCGWindowListOptionOnScreenBelowWindow, kCGWindowListOptionOnScreenOnly, kCGWindowNumber,
        kCGWindowOwnerName,
    },
};

use crate::{CaptureError, Window};

/// En deçà, il s'agit d'accessoires et non de fenêtres.
const MINIMUM: f64 = 40.0;

type Info = CFDictionary<CFString, CFType>;

fn value(info: &Info, key: CFStringRef) -> Option<CFType> {
    // SAFETY : les clés sont des constantes du système.
    let key = unsafe { CFString::wrap_under_get_rule(key) };
    info.find(&key).map(|v| v.clone())
}

fn number(info: &Info, key: CFStringRef) -> Option<f64> {
    value(info, key)?.downcast::<CFNumber>()?.to_f64()
}

fn window(info: &Info) -> Option<Window> {
    // SAFETY : lecture de constantes du système.
    unsafe {
        if number(info, kCGWindowLayer)? != 0.0 || number(info, kCGWindowAlpha)? <= 0.0 {
            return None;
        }
        let bounds = value(info, kCGWindowBounds)?;
        // SAFETY : la valeur de `kCGWindowBounds` est un dictionnaire.
        let bounds: CFDictionary =
            CFDictionary::wrap_under_get_rule(bounds.as_CFTypeRef() as CFDictionaryRef);
        let rect = CGRect::from_dict_representation(&bounds)?;
        if rect.size.width < MINIMUM || rect.size.height < MINIMUM {
            return None;
        }
        Some(Window {
            id: number(info, kCGWindowNumber)? as u32,
            app: value(info, kCGWindowOwnerName)
                .and_then(|v| v.downcast::<CFString>())
                .map(|v| v.to_string())
                .unwrap_or_default(),
            x: rect.origin.x.round() as i32,
            y: rect.origin.y.round() as i32,
            width: rect.size.width.round() as u32,
            height: rect.size.height.round() as u32,
        })
    }
}

pub fn windows() -> Result<Vec<Window>, CaptureError> {
    let list = copy_window_info(
        kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements,
        kCGNullWindowID,
    )
    .ok_or_else(|| CaptureError("liste des fenêtres indisponible".to_string()))?;
    Ok(list
        .iter()
        .filter_map(|item| {
            // SAFETY : chaque élément de la liste est un dictionnaire.
            let info: Info = unsafe { CFDictionary::wrap_under_get_rule(*item as CFDictionaryRef) };
            window(&info)
        })
        .collect())
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGPreflightPostEventAccess() -> bool;
    fn CGRequestPostEventAccess() -> bool;
}

pub fn can_post_events(request: bool) -> bool {
    // SAFETY : fonctions sans argument, disponibles depuis macOS 10.15.
    unsafe { CGPreflightPostEventAccess() || (request && CGRequestPostEventAccess()) }
}

pub fn scroll_down(points: i32) -> Result<(), CaptureError> {
    let failed = || CaptureError("événement de défilement impossible".to_string());
    let source = CGEventSource::new(CGEventSourceStateID::HIDSystemState).map_err(|()| failed())?;
    // Valeur négative : vers la fin du document.
    let event = CGEvent::new_scroll_event(source, ScrollEventUnit::PIXEL, 1, -points, 0, 0)
        .map_err(|()| failed())?;
    event.post(CGEventTapLocation::HID);
    Ok(())
}

pub fn capture_below(area: crate::Area, above: u32) -> Result<image::RgbaImage, CaptureError> {
    let rect = CGRect::new(
        &CGPoint::new(area.x, area.y),
        &core_graphics::geometry::CGSize::new(area.width, area.height),
    );
    let image = create_image(
        rect,
        kCGWindowListOptionOnScreenBelowWindow,
        above,
        kCGWindowImageDefault,
    )
    .ok_or_else(|| CaptureError("capture de la zone impossible".to_string()))?;
    let (width, height) = (image.width(), image.height());
    let stride = image.bytes_per_row();
    let data = image.data();
    let mut pixels = Vec::with_capacity(width * height * 4);
    for row in data.bytes().chunks_exact(stride).take(height) {
        pixels.extend_from_slice(&row[..width * 4]);
    }
    // BGRA vers RGBA.
    for pixel in pixels.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    image::RgbaImage::from_raw(width as u32, height as u32, pixels)
        .ok_or_else(|| CaptureError("image de la zone incohérente".to_string()))
}

pub fn move_pointer(x: f64, y: f64) -> Result<(), CaptureError> {
    CGDisplay::warp_mouse_cursor_position(CGPoint::new(x, y))
        .map_err(|e| CaptureError(format!("déplacement du pointeur : {e}")))
}

pub fn pointer() -> Option<(i32, i32)> {
    let source = CGEventSource::new(CGEventSourceStateID::CombinedSessionState).ok()?;
    let location = CGEvent::new(source).ok()?.location();
    Some((location.x as i32, location.y as i32))
}

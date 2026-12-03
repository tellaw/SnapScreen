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
    event::CGEvent,
    event_source::{CGEventSource, CGEventSourceStateID},
    geometry::CGRect,
    window::{
        copy_window_info, kCGNullWindowID, kCGWindowAlpha, kCGWindowBounds, kCGWindowLayer,
        kCGWindowListExcludeDesktopElements, kCGWindowListOptionOnScreenOnly, kCGWindowNumber,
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

pub fn pointer() -> Option<(i32, i32)> {
    let source = CGEventSource::new(CGEventSourceStateID::CombinedSessionState).ok()?;
    let location = CGEvent::new(source).ok()?.location();
    Some((location.x as i32, location.y as i32))
}

//! Capture d'écran. Prototype P0-1 : `xcap` comme unique implémentation.

use image::RgbaImage;

#[derive(Debug, Clone)]
pub struct Monitor {
    pub id: u32,
    pub name: String,
    /// Position et taille dans le repère du bureau, telles que fournies par l'OS
    /// (points sur macOS, pixels physiques sur Windows).
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale: f32,
    pub primary: bool,
}

pub struct Frame {
    pub monitor: Monitor,
    pub image: RgbaImage,
}

#[derive(Debug)]
pub struct CaptureError(pub String);

impl std::fmt::Display for CaptureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CaptureError {}

impl From<xcap::XCapError> for CaptureError {
    fn from(e: xcap::XCapError) -> Self {
        Self(e.to_string())
    }
}

fn describe(m: &xcap::Monitor) -> Result<Monitor, CaptureError> {
    Ok(Monitor {
        id: m.id()?,
        name: m.name()?,
        x: m.x()?,
        y: m.y()?,
        width: m.width()?,
        height: m.height()?,
        scale: m.scale_factor()?,
        primary: m.is_primary()?,
    })
}

pub fn monitors() -> Result<Vec<Monitor>, CaptureError> {
    xcap::Monitor::all()?.iter().map(describe).collect()
}

pub fn capture_all() -> Result<Vec<Frame>, CaptureError> {
    xcap::Monitor::all()?
        .iter()
        .map(|m| {
            Ok(Frame {
                monitor: describe(m)?,
                image: m.capture_image()?,
            })
        })
        .collect()
}

/// Fenêtre capturable, dans le même repère que les écrans.
#[derive(Debug, Clone)]
pub struct Window {
    pub id: u32,
    pub app: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Fenêtres ordinaires visibles, de la plus proche à la plus lointaine.
#[cfg(target_os = "macos")]
pub fn windows() -> Result<Vec<Window>, CaptureError> {
    macos::windows()
}

/// Fenêtres visibles, de la plus proche à la plus lointaine.
#[cfg(not(target_os = "macos"))]
pub fn windows() -> Result<Vec<Window>, CaptureError> {
    let mut out = Vec::new();
    for w in xcap::Window::all()? {
        if w.pid()? == std::process::id() || w.is_minimized()? {
            continue;
        }
        out.push(Window {
            id: w.id()?,
            app: w.app_name()?,
            x: w.x()?,
            y: w.y()?,
            width: w.width()?,
            height: w.height()?,
        });
    }
    Ok(out)
}

/// Image d'une seule fenêtre, même partiellement recouverte.
pub fn capture_window(id: u32) -> Result<RgbaImage, CaptureError> {
    for w in xcap::Window::all()? {
        if w.id()? == id {
            return Ok(w.capture_image()?);
        }
    }
    Err(CaptureError("fenêtre disparue".to_string()))
}

/// Position du pointeur dans le repère des écrans, si l'OS la fournit ici.
pub fn pointer() -> Option<(i32, i32)> {
    #[cfg(target_os = "macos")]
    {
        macos::pointer()
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

#[cfg(target_os = "macos")]
mod macos;

/// Sur macOS, indique si l'autorisation « Enregistrement de l'écran » est accordée.
pub fn has_permission() -> bool {
    #[cfg(target_os = "macos")]
    {
        core_graphics::access::ScreenCaptureAccess.preflight()
    }
    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}

/// Déclenche la demande d'autorisation du système (macOS).
pub fn request_permission() -> bool {
    #[cfg(target_os = "macos")]
    {
        core_graphics::access::ScreenCaptureAccess.request()
    }
    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}

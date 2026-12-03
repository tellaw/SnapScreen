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

/// Une zone du bureau, en points, dans le repère des écrans.
#[derive(Debug, Clone, Copy)]
pub struct Area {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Area {
    pub fn center(&self) -> (f64, f64) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }
}

/// Image actuelle d'une zone, nos propres fenêtres comprises : celles-ci doivent
/// en avoir été retirées.
pub fn capture_area(area: Area) -> Result<RgbaImage, CaptureError> {
    let (cx, cy) = area.center();
    let monitor = xcap::Monitor::from_point(cx as i32, cy as i32)?;
    let x = (area.x - f64::from(monitor.x()?)).max(0.0);
    let y = (area.y - f64::from(monitor.y()?)).max(0.0);
    let width = area.width.min(f64::from(monitor.width()?) - x).max(1.0);
    let height = area.height.min(f64::from(monitor.height()?) - y).max(1.0);
    Ok(monitor.capture_region(x as u32, y as u32, width as u32, height as u32)?)
}

/// Comme [`capture_area`], sans la fenêtre `above` ni ce qui est au-dessus d'elle :
/// un aperçu flottant n'apparaît pas dans sa propre capture.
pub fn capture_area_below(area: Area, above: u32) -> Result<RgbaImage, CaptureError> {
    #[cfg(target_os = "macos")]
    {
        macos::capture_below(area, above)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = above;
        capture_area(area)
    }
}

/// Fait défiler ce qui se trouve sous le pointeur, de `points` vers le bas.
pub fn scroll_down(points: i32) -> Result<(), CaptureError> {
    #[cfg(target_os = "macos")]
    {
        macos::scroll_down(points)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = points;
        Err(CaptureError(
            "défilement indisponible sur ce système".into(),
        ))
    }
}

/// Place le pointeur, en points dans le repère des écrans.
pub fn move_pointer(x: f64, y: f64) -> Result<(), CaptureError> {
    #[cfg(target_os = "macos")]
    {
        macos::move_pointer(x, y)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (x, y);
        Err(CaptureError("pointeur indisponible sur ce système".into()))
    }
}

/// Sur macOS, simuler la molette exige l'autorisation « Accessibilité ».
/// `request` : à défaut, le système la propose.
pub fn can_scroll(request: bool) -> bool {
    #[cfg(target_os = "macos")]
    {
        macos::can_post_events(request)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = request;
        false
    }
}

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

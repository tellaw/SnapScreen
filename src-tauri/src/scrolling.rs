//! Capture avec défilement : la zone choisie défile d'elle-même, sous le pointeur,
//! et ses images successives sont recollées en une seule, haute.
//!
//! Le recollement compare des lignes entières de pixels : il retrouve de combien le
//! contenu a monté, et ignore ce qui reste en place, comme un en-tête fixe.

use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    thread::sleep,
    time::Duration,
};

use image::RgbaImage;
use snapscreen_capture::{
    Area, can_scroll, capture_area, capture_area_below, move_pointer, pointer, scroll_down,
};

/// Au-delà, la capture s'arrête : l'image deviendrait inutilisable.
const MAX_HEIGHT: u32 = 30_000;
const MAX_STEPS: usize = 150;
/// Part de la hauteur de la zone parcourue à chaque pas : le reste recouvre
/// l'image précédente, même si l'utilisateur fait aussi défiler la page.
const STEP: f64 = 0.45;
/// Chaque pas est découpé en petits déplacements, pour un défilement continu.
const GLIDE: i32 = 16;
const GLIDE_DELAY: Duration = Duration::from_millis(12);
/// Un déplacement du pointeur plus grand, en points, met le défilement en pause.
const STOP_DISTANCE: i32 = 6;
const PAUSE_LIMIT: Duration = Duration::from_secs(120);

/// Où et comment capturer.
pub struct Options<C, F, Q, P> {
    pub area: Area,
    /// Fenêtre d'aperçu, laissée hors des images.
    pub above: Option<u32>,
    /// `false` dès que la capture est annulée.
    pub current: C,
    /// `true` quand l'utilisateur demande de terminer.
    pub finish: F,
    /// Appelé quand l'utilisateur bouge la souris : le défilement s'arrête et la
    /// capture attend qu'il la termine.
    pub pause: Q,
    /// Appelé avec l'image en cours d'assemblage, après chaque pas.
    pub progress: P,
}

/// Fait défiler la zone et renvoie l'image recollée. Sans l'autorisation
/// d'accessibilité, la demande au système et renvoie une image simple de la zone.
pub fn capture<C, F, Q, P>(options: Options<C, F, Q, P>) -> Result<RgbaImage, String>
where
    C: Fn() -> bool,
    F: Fn() -> bool,
    Q: FnMut(),
    P: FnMut(&Stitcher),
{
    let Options {
        area,
        above,
        current,
        finish,
        mut pause,
        mut progress,
    } = options;
    let grab = |area| grab(area, above);
    let first = grab(area)?;
    if !can_scroll(true) {
        eprintln!("défilement : autorisation « Accessibilité » manquante");
        return Ok(first);
    }
    let scale = f64::from(first.height()) / area.height;
    let before = pointer();
    let (cx, cy) = area.center();
    move_pointer(cx, cy).map_err(|e| e.to_string())?;
    sleep(Duration::from_millis(60));

    let step = (area.height * STEP).max(20.0) as i32;
    let expected = (f64::from(step) * scale).round() as usize;
    let mut stitcher = Stitcher::new(first);
    progress(&stitcher);
    let mut stalls = 0;
    let mut paused = false;
    for _ in 0..MAX_STEPS {
        if !current() || finish() || stitcher.height() >= MAX_HEIGHT {
            break;
        }
        // La molette agit sous le pointeur : une fois déplacé, on ne défile plus.
        if moved(cx, cy) {
            paused = true;
            pause();
            // Sans réponse, la capture se termine d'elle-même.
            let deadline = std::time::Instant::now() + PAUSE_LIMIT;
            while current() && !finish() && std::time::Instant::now() < deadline {
                sleep(Duration::from_millis(80));
            }
            break;
        }
        if let Err(e) = glide(step) {
            eprintln!("défilement : {e}");
            break;
        }
        let frame = settled(&grab, area)?;
        let started = std::time::Instant::now();
        let mut outcome = stitcher.push(frame, expected);
        let joined = started.elapsed();
        // Image prise pendant un chargement ou une animation : un second essai.
        if outcome == Push::Lost {
            sleep(Duration::from_millis(250));
            outcome = stitcher.push(settled(&grab, area)?, expected);
        }
        if outcome == Push::Moved {
            progress(&stitcher);
        }
        eprintln!(
            "défilement : pas de {step} points → {outcome:?}, hauteur {}, raccord {} ms",
            stitcher.height(),
            joined.as_millis()
        );
        match outcome {
            Push::Moved => stalls = 0,
            // Fin du document, ou contenu encore en chargement : un second essai.
            Push::Same => {
                stalls += 1;
                if stalls == 2 {
                    break;
                }
                sleep(Duration::from_millis(300));
            }
            Push::Lost => {
                eprintln!("défilement : contenu impossible à raccorder, capture arrêtée");
                break;
            }
        }
    }
    // Le pointeur revient où il était, sauf si l'utilisateur l'a repris.
    if !paused && let Some((x, y)) = before {
        let _ = move_pointer(f64::from(x), f64::from(y));
    }
    Ok(stitcher.finish())
}

/// Fait défiler de `points` en une suite de petits déplacements.
fn glide(points: i32) -> Result<(), snapscreen_capture::CaptureError> {
    let mut done = 0;
    for i in 1..=GLIDE {
        let target = points * i / GLIDE;
        scroll_down(target - done)?;
        done = target;
        sleep(GLIDE_DELAY);
    }
    Ok(())
}

fn grab(area: Area, above: Option<u32>) -> Result<RgbaImage, String> {
    match above {
        Some(window) => capture_area_below(area, window),
        None => capture_area(area),
    }
    .map_err(|e| e.to_string())
}

fn moved(cx: f64, cy: f64) -> bool {
    pointer().is_some_and(|(x, y)| {
        (x - cx.round() as i32).abs() > STOP_DISTANCE
            || (y - cy.round() as i32).abs() > STOP_DISTANCE
    })
}

/// L'image une fois le défilement, souvent animé, terminé.
fn settled(
    grab: impl Fn(Area) -> Result<RgbaImage, String>,
    area: Area,
) -> Result<RgbaImage, String> {
    sleep(Duration::from_millis(140));
    let mut previous = grab(area)?;
    for _ in 0..10 {
        sleep(Duration::from_millis(70));
        let next = grab(area)?;
        if fingerprint(&next) == fingerprint(&previous) {
            return Ok(next);
        }
        previous = next;
    }
    Ok(previous)
}

/// Empreinte de l'image : chaque ligne est découpée en bandes verticales, sans
/// la bande de droite où passe la barre de défilement. Comparer par bandes laisse
/// de côté ce qui ne défile pas, comme le décor fixe sur les côtés d'un site.
#[derive(PartialEq, Eq)]
struct Rows {
    height: usize,
    strips: usize,
    cells: Vec<u64>,
    /// Case d'une seule couleur : elle se retrouve partout, elle ne prouve rien.
    blank: Vec<bool>,
}

impl Rows {
    fn cell(&self, y: usize, strip: usize) -> u64 {
        self.cells[y * self.strips + strip]
    }

    fn is_blank(&self, y: usize, strip: usize) -> bool {
        self.blank[y * self.strips + strip]
    }
}

fn fingerprint(image: &RgbaImage) -> Rows {
    let width = image.width() as usize;
    let margin = (width / 12).min(40);
    let used = (width - margin).max(1);
    let strips = (used / 8).clamp(1, 16);
    let height = image.height() as usize;
    let mut cells = Vec::with_capacity(height * strips);
    let mut blank = Vec::with_capacity(height * strips);
    for row in image.as_raw().chunks_exact(width * 4) {
        for strip in 0..strips {
            let part = &row[strip * used / strips * 4..(strip + 1) * used / strips * 4];
            let mut hasher = DefaultHasher::new();
            part.hash(&mut hasher);
            cells.push(hasher.finish());
            blank.push(part.chunks_exact(4).all(|pixel| pixel == &part[..4]));
        }
    }
    Rows {
        height,
        strips,
        cells,
        blank,
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Push {
    /// Le contenu a monté : la partie nouvelle est ajoutée.
    Moved,
    /// Rien n'a bougé.
    Same,
    /// Aucune correspondance fiable avec l'image précédente.
    Lost,
}

pub struct Stitcher {
    width: u32,
    /// Lignes RGBA déjà assemblées ; elles se terminent toujours par la dernière
    /// image reçue, dont `last` est l'empreinte.
    pixels: Vec<u8>,
    last: Rows,
}

impl Stitcher {
    pub fn new(first: RgbaImage) -> Self {
        let last = fingerprint(&first);
        Self {
            width: first.width(),
            pixels: first.into_raw(),
            last,
        }
    }

    pub fn height(&self) -> u32 {
        (self.pixels.len() / (self.width as usize * 4)) as u32
    }

    /// `expected` : déplacement attendu en pixels, pour départager les ex aequo.
    pub fn push(&mut self, next: RgbaImage, expected: usize) -> Push {
        if next.width() != self.width || next.height() as usize != self.last.height {
            return Push::Lost;
        }
        let rows = fingerprint(&next);
        let Some(Overlap { shift, start, end }) = overlap(&self.last, &rows, expected) else {
            return Push::Lost;
        };
        if shift == 0 {
            return Push::Same;
        }
        // Entre `start` et `end`, la nouvelle image répète l'ancienne. La couture
        // passe au milieu : loin des bords, où s'affichent pied de page, coins
        // arrondis, bulle d'adresse d'un lien survolé ou en-tête collant.
        let h = rows.height;
        let seam = (start + end) / 2;
        let row = self.width as usize * 4;
        self.pixels
            .truncate(self.pixels.len() - (h - seam - shift) * row);
        self.pixels.extend_from_slice(&next.as_raw()[seam * row..]);
        self.last = rows;
        Push::Moved
    }

    /// Réduction de l'image assemblée à `width` pixels de large, pour un aperçu.
    pub fn thumbnail(&self, width: u32) -> RgbaImage {
        let width = width.min(self.width).max(1);
        let ratio = f64::from(self.width) / f64::from(width);
        let height = ((f64::from(self.height()) / ratio) as u32).max(1);
        let row = self.width as usize * 4;
        RgbaImage::from_fn(width, height, |x, y| {
            let sx = ((f64::from(x) + 0.5) * ratio) as usize;
            let sy = ((f64::from(y) + 0.5) * ratio) as usize;
            let i = sy.min(self.height() as usize - 1) * row + sx.min(self.width as usize - 1) * 4;
            image::Rgba([
                self.pixels[i],
                self.pixels[i + 1],
                self.pixels[i + 2],
                self.pixels[i + 3],
            ])
        })
    }

    pub fn finish(self) -> RgbaImage {
        let height = self.height();
        RgbaImage::from_raw(self.width, height, self.pixels).expect("taille cohérente")
    }
}

/// Le contenu a monté de `shift` lignes ; les lignes `start..end` de la nouvelle
/// image répètent exactement l'ancienne.
#[derive(Debug, PartialEq, Eq)]
struct Overlap {
    shift: usize,
    start: usize,
    end: usize,
}

/// Cherche le décalage pour lequel le plus de cases non unies se retrouvent à
/// l'identique, parmi les bandes qui bougent. En-têtes translucides ou qui
/// changent de forme, pieds et coins arrondis ne correspondent simplement pas,
/// sans gêner la recherche ; un décor fixe sur les côtés est écarté d'emblée.
fn overlap(a: &Rows, b: &Rows, expected: usize) -> Option<Overlap> {
    let h = a.height;
    // Une bande presque identique, ligne à ligne, d'une image à l'autre ne défile pas.
    let moving: Vec<usize> = (0..a.strips)
        .filter(|&k| {
            let shown: Vec<usize> = (0..h).filter(|&y| !b.is_blank(y, k)).collect();
            let still = shown
                .iter()
                .filter(|&&y| a.cell(y, k) == b.cell(y, k))
                .count();
            !shown.is_empty() && still * 10 < shown.len() * 9
        })
        .collect();
    if moving.is_empty() {
        return Some(Overlap {
            shift: 0,
            start: 0,
            end: h,
        });
    }
    // Chaque bande vote pour le décalage qu'elle suit. Le contenu principal
    // l'emporte sur une colonne « collante » (publicité, sommaire) qui défile à
    // une autre vitesse, même si elle est plus détaillée.
    let minimum = (h / 20).max(4);
    let mut best: Option<(usize, usize, usize, Vec<usize>)> = None;
    for shift in 1..h.saturating_sub(minimum) {
        let mut agreeing = Vec::new();
        let mut hits = 0;
        for &k in &moving {
            let (mut shown, mut same) = (0, 0);
            for y in 0..h - shift {
                if !b.is_blank(y, k) {
                    shown += 1;
                    same += usize::from(a.cell(y + shift, k) == b.cell(y, k));
                }
            }
            if shown >= minimum && same * 10 >= shown * 6 {
                agreeing.push(k);
                hits += same;
            }
        }
        let better = match &best {
            None => !agreeing.is_empty(),
            Some((s, n, votes, _)) => {
                (agreeing.len(), hits) > (*votes, *n)
                    || ((agreeing.len(), hits) == (*votes, *n)
                        && shift.abs_diff(expected) < s.abs_diff(expected))
            }
        };
        if better {
            let votes = agreeing.len();
            best = Some((shift, hits, votes, agreeing));
        }
    }
    let (shift, hits, _, agreeing) = best?;
    if hits < minimum {
        return None;
    }
    // Une ligne concorde quand la plupart de ses cases, dans les bandes d'accord,
    // concordent ; la zone commune doit être cohérente, malgré une image chargée
    // entre-temps.
    let shown_in_row = |y: usize| agreeing.iter().filter(|&&k| !b.is_blank(y, k)).count();
    let matching = |y: usize| {
        let shown = shown_in_row(y);
        let same = agreeing
            .iter()
            .filter(|&&k| !b.is_blank(y, k) && a.cell(y + shift, k) == b.cell(y, k))
            .count();
        shown > 0 && same * 2 >= shown
    };
    let first = (0..h - shift).find(|&y| matching(y))?;
    let last = (0..h - shift).rev().find(|&y| matching(y))?;
    let shown = (first..=last).filter(|&y| shown_in_row(y) > 0).count();
    let matched = (first..=last).filter(|&y| matching(y)).count();
    if matched * 10 < shown * 7 {
        return None;
    }
    Some(Overlap {
        shift,
        start: first,
        end: last + 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un document dont chaque ligne est unique, vu par une fenêtre de `height`
    /// lignes à partir de `offset`, avec en option un en-tête et un pied fixes.
    fn view(offset: u32, height: u32, header: u32, footer: u32) -> RgbaImage {
        RgbaImage::from_fn(20, height, |x, y| {
            if y < header {
                image::Rgba([255, 0, 0, 255])
            } else if y >= height - footer {
                image::Rgba([0, 0, 255, 255])
            } else {
                let line = offset + y;
                image::Rgba([(line % 251) as u8, (line / 251) as u8, x as u8, 255])
            }
        })
    }

    #[test]
    fn successive_views_rebuild_the_document() {
        let mut stitcher = Stitcher::new(view(0, 100, 0, 0));
        assert_eq!(stitcher.push(view(60, 100, 0, 0), 60), Push::Moved);
        assert_eq!(stitcher.push(view(120, 100, 0, 0), 60), Push::Moved);
        // Dernier pas raccourci : la fin du document est atteinte.
        assert_eq!(stitcher.push(view(150, 100, 0, 0), 60), Push::Moved);
        assert_eq!(stitcher.push(view(150, 100, 0, 0), 60), Push::Same);
        assert_eq!(stitcher.finish(), view(0, 250, 0, 0));
    }

    #[test]
    fn fixed_header_and_footer_appear_once() {
        let mut stitcher = Stitcher::new(view(0, 100, 10, 8));
        assert_eq!(stitcher.push(view(50, 100, 10, 8), 50), Push::Moved);
        assert_eq!(stitcher.push(view(100, 100, 10, 8), 50), Push::Moved);
        let image = stitcher.finish();
        // En-tête, contenu des lignes 10 à 191 du document, pied.
        assert_eq!(image.height(), 10 + 182 + 8);
        assert_eq!(image.get_pixel(0, 0), &image::Rgba([255, 0, 0, 255]));
        for y in 10..192 {
            assert_eq!(image.get_pixel(0, y), &image::Rgba([y as u8, 0, 0, 255]));
        }
        assert_eq!(image.get_pixel(0, 192), &image::Rgba([0, 0, 255, 255]));
    }

    /// Comme une fenêtre récente de macOS : l'en-tête laisse transparaître le
    /// contenu qui défile dessous, et les coins arrondis du bas en masquent une partie.
    fn window(offset: u32) -> RgbaImage {
        RgbaImage::from_fn(30, 120, |x, y| {
            let line = offset + y;
            if y < 15 {
                image::Rgba([200, (line % 7) as u8 * 30, x as u8, 255])
            } else if y >= 112 && x < 3 {
                image::Rgba([0, 0, 0, 0])
            } else {
                image::Rgba([(line % 251) as u8, (line / 251) as u8, x as u8, 255])
            }
        })
    }

    #[test]
    fn translucent_header_and_rounded_corners() {
        let mut stitcher = Stitcher::new(window(0));
        assert_eq!(stitcher.push(window(70), 70), Push::Moved);
        assert_eq!(stitcher.push(window(140), 70), Push::Moved);
        assert_eq!(stitcher.push(window(140), 70), Push::Same);
        let image = stitcher.finish();
        // En-tête de la première image, puis chaque ligne du document une fois,
        // jusqu'à la dernière ligne vue (259), coins compris.
        assert_eq!(image.height(), 260);
        assert_eq!(image.get_pixel(5, 3), window(0).get_pixel(5, 3));
        for y in 15..260 {
            assert_eq!(image.get_pixel(10, y)[0], (y % 251) as u8, "ligne {y}");
        }
    }

    /// Comme un site d'actualité : décor fixe sur les côtés, colonne de droite
    /// « collante » qui ne défile qu'à moitié, articles au centre.
    fn site(offset: u32) -> RgbaImage {
        RgbaImage::from_fn(160, 120, |x, y| {
            let line = offset + y;
            if x < 16 || x >= 144 {
                image::Rgba([(y % 5) as u8 * 40, 90, x as u8, 255])
            } else if x >= 112 {
                let sticky = offset / 2 + y;
                image::Rgba([
                    (sticky % 13) as u8 * 19,
                    (sticky % 7) as u8 * 30,
                    x as u8,
                    255,
                ])
            } else {
                image::Rgba([(line % 251) as u8, (line / 251) as u8, x as u8, 255])
            }
        })
    }

    #[test]
    fn content_wins_over_fixed_decor_and_sticky_column() {
        let mut stitcher = Stitcher::new(site(0));
        assert_eq!(stitcher.push(site(70), 70), Push::Moved);
        assert_eq!(stitcher.push(site(140), 70), Push::Moved);
        let image = stitcher.finish();
        assert_eq!(image.height(), 260);
        for y in 0..260 {
            assert_eq!(image.get_pixel(50, y)[0], (y % 251) as u8, "ligne {y}");
        }
    }

    #[test]
    fn unrelated_content_is_rejected() {
        let mut stitcher = Stitcher::new(view(0, 100, 0, 0));
        let other = RgbaImage::from_fn(20, 100, |x, y| image::Rgba([x as u8, 200, y as u8, 255]));
        assert_eq!(stitcher.push(other, 60), Push::Lost);
        assert_eq!(stitcher.height(), 100);
    }
}

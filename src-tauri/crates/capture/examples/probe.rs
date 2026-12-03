//! `cargo run --release -p snapscreen-capture --example probe -- <dossier>`
//! Capture chaque écran en PNG et affiche les durées (prototype P0-1).

use std::{path::PathBuf, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    std::fs::create_dir_all(&out)?;
    println!("autorisation : {}", snapscreen_capture::has_permission());

    for m in snapscreen_capture::monitors()? {
        println!("écran {m:?}");
    }

    let mut timings = Vec::new();
    for i in 0..20 {
        let t = Instant::now();
        let frames = snapscreen_capture::capture_all()?;
        timings.push(t.elapsed().as_secs_f64() * 1000.0);
        if i == 0 {
            for (n, f) in frames.iter().enumerate() {
                let path = out.join(format!("ecran-{n}.png"));
                f.image.save(&path)?;
                println!(
                    "{} : {}×{} px",
                    path.display(),
                    f.image.width(),
                    f.image.height()
                );
            }
        }
    }
    timings.sort_by(f64::total_cmp);
    println!(
        "capture (20 essais) : min {:.1} ms, médiane {:.1} ms, max {:.1} ms",
        timings[0], timings[10], timings[19]
    );

    let windows = snapscreen_capture::windows()?;
    println!("fenêtres listées : {}", windows.len());
    for w in windows {
        println!("  {} {},{} {}×{}", w.app, w.x, w.y, w.width, w.height);
    }
    println!("pointeur : {:?}", snapscreen_capture::pointer());
    Ok(())
}

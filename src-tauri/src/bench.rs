//! Banc de mesure du prototype P0-2, activé par `SNAPSCREEN_BENCH=<essais>`.
//! `bench/measure.py` lit les lignes `BENCH …` et mesure la mémoire.

use std::{sync::mpsc, thread::sleep, time::Duration};

use tauri::{AppHandle, Manager};

use crate::{overlay, settings::Mode};

pub fn start_if_requested(app: &AppHandle) {
    // Essai de la capture avec défilement sur une zone : « x,y,largeur,hauteur ».
    if let Ok(spec) = std::env::var("SNAPSCREEN_SCROLLTEST") {
        let app = app.clone();
        std::thread::spawn(move || scroll_test(&app, &spec));
        return;
    }
    let Some(runs) = std::env::var("SNAPSCREEN_BENCH")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
    else {
        return;
    };
    let app = app.clone();
    std::thread::spawn(move || {
        let (sender, receiver) = mpsc::channel();
        *app.state::<overlay::State>().painted.lock().unwrap() = Some(sender);

        eprintln!("BENCH permission {}", snapscreen_capture::has_permission());
        phase("idle_before", 10);
        for run in 0..runs {
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || overlay::trigger(&handle, Mode::Region));
            match receiver.recv_timeout(Duration::from_secs(10)) {
                Ok(t) => eprintln!(
                    "BENCH run {}",
                    serde_json::to_string(&t).expect("sérialisation")
                ),
                Err(_) => eprintln!("BENCH timeout {run}"),
            }
            if run == 0 {
                phase("active", 3);
            } else {
                sleep(Duration::from_millis(300));
            }
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || overlay::close(&handle));
            sleep(Duration::from_millis(1200));
        }
        phase("idle_after", 20);
        eprintln!("BENCH done");
        app.exit(0);
    });
}

/// Laisse le système se stabiliser, signale le moment de mesurer, puis attend la mesure.
fn phase(name: &str, settle_seconds: u64) {
    sleep(Duration::from_secs(settle_seconds));
    eprintln!("BENCH phase {name}");
    sleep(Duration::from_secs(3));
}

fn scroll_test(app: &AppHandle, spec: &str) {
    let v: Vec<f64> = spec.split(',').filter_map(|n| n.parse().ok()).collect();
    let [x, y, width, height] = v[..] else {
        eprintln!("SNAPSCREEN_SCROLLTEST : « x,y,largeur,hauteur » attendu");
        app.exit(1);
        return;
    };
    let area = snapscreen_capture::Area {
        x,
        y,
        width,
        height,
    };
    sleep(Duration::from_secs(2));
    let above = crate::preview::show(app, area);
    sleep(Duration::from_millis(400));
    let mut steps = 0;
    let image = crate::scrolling::capture(crate::scrolling::Options {
        area,
        above,
        current: || true,
        finish: || crate::preview::finish_requested(app),
        pause: || crate::preview::pause(app),
        progress: |s: &crate::scrolling::Stitcher| {
            crate::preview::update(app, s, steps);
            steps += 1;
        },
    });
    match image {
        Ok(image) => {
            eprintln!("BENCH défilement {}x{}", image.width(), image.height());
            if let Ok(path) = std::env::var("SNAPSCREEN_SCROLLOUT")
                && let Err(e) = image.save(path)
            {
                eprintln!("BENCH enregistrement : {e}");
            }
        }
        Err(e) => eprintln!("BENCH défilement impossible : {e}"),
    }
    app.exit(0);
}

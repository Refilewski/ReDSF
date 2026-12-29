//! A first script in Rust: pushes the nearest car away when the key P goes down, and counts the hits
mod redsf;
use redsf::{event, keep, kept, log, number, set, text};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

static HITS: AtomicU32 = AtomicU32::new(0);

fn show() { set("text", &[&"hits", &40, &120, &18, &format!("Hits so far: {}", HITS.load(Relaxed))]); }

#[no_mangle]
pub extern "C" fn redsf_start() {
    HITS.store(kept("hits").and_then(|h| h.parse().ok()).unwrap_or(0), Relaxed);
    show();
    log("the first script in Rust runs");
}

#[no_mangle]
pub extern "C" fn redsf_event(which: i32) {
    match which {
        event::HIT => { let n = HITS.fetch_add(1, Relaxed) + 1; keep("hits", &n); show(); }
        event::KEY if text("event.name").as_deref() == Some("P") && number("cars") >= 1. => {
            let away = |axis: &str| (number(&format!("cars.1.{axis}")) - number(&format!("car.{axis}"))) / number("cars.1.far").max(1.) * 12.;
            set("traffic.push", &[&number("cars.1.id"), &away("x"), &4, &away("z")]);
        }
        _ => {}
    }
}

/// Once a picture; dt: seconds since the last one
#[no_mangle]
pub extern "C" fn redsf_step(_dt: f64) {}

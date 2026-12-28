//! Checks that app icons can be drawn off the main thread:
//! `cargo run -p super-notch-macos --example icon_thread`

use std::{path::Path, sync::mpsc, thread, time::{Duration, Instant}};

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let t = Instant::now();
        let mut ok = 0;
        for app in ["/System/Applications/Calendar.app", "/System/Applications/Notes.app", "/Applications/Safari.app"] {
            ok += super_notch_macos::files::icon_png(Path::new(app), 48.0).is_some() as u32;
        }
        let _ = tx.send((ok, t.elapsed()));
    });
    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok((ok, took)) => println!("{ok}/3 icons from a background thread in {took:?}"),
        Err(_) => println!("background thread hung"),
    }
}

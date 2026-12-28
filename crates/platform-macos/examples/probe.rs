//! Prints what the platform layer reads on this Mac:
//! `cargo run -p super-notch-macos --example probe`

fn main() {
    use super_notch_macos::*;
    let mtm = objc2::MainThreadMarker::new().expect("main thread");
    for s in screens::screens(mtm) {
        println!("screen {s:?}");
    }
    println!("cursor {:?} button {}", input::cursor(), input::left_button_down());
    println!("drag count {}", input::drag_change_count());
    println!("battery {:?}", battery::read());
    println!("volume {:?} muted {}", volume::get_volume(), volume::is_muted());
    println!("brightness {:?}", brightness::get());
    println!("calendar {:?}", calendar::access());
    let mut sampler = stats::Sampler::default();
    std::thread::sleep(std::time::Duration::from_millis(500));
    println!("stats {:?}", sampler.read());
    let icon = files::icon_png(std::path::Path::new("/Applications"), 32.0);
    println!("icon png bytes {:?}", icon.map(|v| v.len()));
    println!("pasteboard count {} has text {}", super_notch_macos::pasteboard::change_count(), super_notch_macos::pasteboard::text().is_some());
}

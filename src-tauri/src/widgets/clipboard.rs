//! The Clipboard widget's history: text copied lately, newest first. Only
//! kept while a page has the widget, only in memory (gone when the app
//! quits), and never copies that password managers mark as private.

use std::{sync::Mutex, thread, time::Duration};

use serde::Serialize;
use super_notch_core::Widget;
use super_notch_macos::pasteboard;
use tauri::{AppHandle, Emitter};

use crate::{config_store, notch::NOTCH_WINDOW};

const EVERY: Duration = Duration::from_millis(500);
const MAX_ITEMS: usize = 20;
/// Longer copies are kept, but only this much is sent to the page.
const PREVIEW_CHARS: usize = 300;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Item {
    /// Shown in the widget; the whole text stays here.
    preview: String,
    #[serde(skip)]
    text: String,
}

static HISTORY: Mutex<Vec<Item>> = Mutex::new(Vec::new());

pub fn list() -> Vec<Item> {
    HISTORY.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Copies item `index` again; it moves to the top.
pub fn copy(app: &AppHandle, index: usize) -> bool {
    let Some(text) = list().get(index).map(|i| i.text.clone()) else { return false };
    let ok = pasteboard::set_text(&text);
    if ok {
        add(text);
        emit(app);
    }
    ok
}

pub fn clear(app: &AppHandle) {
    HISTORY.lock().unwrap_or_else(|e| e.into_inner()).clear();
    emit(app);
}

fn emit(app: &AppHandle) {
    let _ = app.emit_to(NOTCH_WINDOW, "clipboard", list());
}

/// Puts `text` at the top, removing an earlier copy of it.
fn add(text: String) {
    let mut history = HISTORY.lock().unwrap_or_else(|e| e.into_inner());
    history.retain(|i| i.text != text);
    let preview = text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(PREVIEW_CHARS).collect();
    history.insert(0, Item { preview, text });
    history.truncate(MAX_ITEMS);
}

pub fn start(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        let mut seen: Option<isize> = None;
        loop {
            thread::sleep(EVERY);
            if !config_store::current().has_widget(Widget::Clipboard) {
                // Forget everything when the widget goes away.
                if seen.take().is_some() {
                    clear(&app);
                }
                continue;
            }
            let count = pasteboard::change_count();
            // What was on the pasteboard before the widget was added is not
            // history yet.
            if seen.is_some_and(|c| c != count) {
                if let Some(text) = pasteboard::text().filter(|t| !t.trim().is_empty()) {
                    add(text);
                    emit(&app);
                }
            }
            seen = Some(count);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_first_without_repeats() {
        add("one".into());
        add("two\n  lines".into());
        add("one".into());
        let items = list();
        assert_eq!(items[0].text, "one");
        assert_eq!(items[1].preview, "two lines");
        assert_eq!(items.len(), 2);
    }
}

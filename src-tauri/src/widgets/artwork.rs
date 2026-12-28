//! Finds artwork for songs whose player sends none (Firefox, for one, only
//! sends the title and artist) by searching Apple's iTunes Search API, the
//! same catalogue as Apple Music. Results are kept for the session, and a
//! result is only used when its title matches the song, so a search that
//! finds something else does not show the wrong cover.

use std::{
    collections::HashMap,
    process::Command,
    sync::{LazyLock, Mutex},
    thread,
};

const ARTWORK_SIZE: &str = "300x300bb";

#[derive(Clone)]
enum Lookup {
    Pending,
    Found { id: String, url: String },
    NotFound,
}

static CACHE: LazyLock<Mutex<HashMap<String, Lookup>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn key(title: &str, artist: &str) -> String {
    format!("{title}\u{1f}{artist}")
}

/// Artwork already found for this song: its id and `data:` URL.
pub fn cached(title: &str, artist: &str) -> Option<(String, String)> {
    match CACHE.lock().unwrap_or_else(|e| e.into_inner()).get(&key(title, artist)) {
        Some(Lookup::Found { id, url }) => Some((id.clone(), url.clone())),
        _ => None,
    }
}

/// Starts a search for this song unless one ran already; `done` runs (on
/// another thread) when artwork was found.
pub fn find(title: &str, artist: &str, done: impl FnOnce() + Send + 'static) {
    let k = key(title, artist);
    {
        let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if cache.contains_key(&k) {
            return;
        }
        cache.insert(k.clone(), Lookup::Pending);
    }
    let (title, artist) = (title.to_string(), artist.to_string());
    thread::spawn(move || {
        let result = search(&title, &artist)
            .map(|(id, url)| Lookup::Found { id, url })
            .unwrap_or(Lookup::NotFound);
        let found = matches!(result, Lookup::Found { .. });
        CACHE.lock().unwrap_or_else(|e| e.into_inner()).insert(k, result);
        if found {
            done();
        }
    });
}

/// Drops bracketed extras such as "[Piano Version]" or "(Official Video)".
fn clean(title: &str) -> String {
    let mut out = String::new();
    let mut depth = 0;
    for c in title.chars() {
        match c {
            '(' | '[' | '【' => depth += 1,
            ')' | ']' | '】' => depth = (depth - 1).max(0),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn words(s: &str) -> Vec<String> {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// Whether a search result is the song: most of the result's title words
/// appear in what the player sent.
fn matches(result_title: &str, title: &str, artist: &str) -> bool {
    let wanted = words(&format!("{title} {artist}"));
    let got = words(&clean(result_title));
    !got.is_empty() && got.iter().filter(|w| wanted.contains(w)).count() * 2 >= got.len()
}

fn percent_encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            b' ' => "+".into(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// The Mac's region (e.g. "TH" from the locale "en_TH"), so local songs are found.
fn country() -> String {
    static COUNTRY: LazyLock<String> = LazyLock::new(|| {
        Command::new("/usr/bin/defaults")
            .args(["read", "-g", "AppleLocale"])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|l| l.trim().split(['_', '@']).nth(1).map(str::to_string))
            .filter(|c| c.len() == 2)
            .unwrap_or_else(|| "US".into())
    });
    COUNTRY.clone()
}

fn curl(url: &str) -> Option<Vec<u8>> {
    let out = Command::new("/usr/bin/curl").args(["-sfL", "--max-time", "6", url]).output().ok()?;
    (out.status.success() && !out.stdout.is_empty()).then_some(out.stdout)
}

fn search(title: &str, artist: &str) -> Option<(String, String)> {
    let cleaned = clean(title);
    // YouTube titles are often "Artist - Song" already.
    let term = if artist.is_empty() || cleaned.to_lowercase().contains(&artist.to_lowercase()) {
        cleaned.clone()
    } else {
        format!("{artist} {cleaned}")
    };
    let url = format!(
        "https://itunes.apple.com/search?media=music&entity=song&limit=5&country={}&term={}",
        country(),
        percent_encode(&term)
    );
    let json: serde_json::Value = serde_json::from_slice(&curl(&url)?).ok()?;
    // Of the results that are the song, the one whose full title (version
    // in brackets included) shares the most words with what is playing.
    let playing = words(title);
    let hit = json["results"]
        .as_array()?
        .iter()
        .filter(|r| r["trackName"].as_str().is_some_and(|name| matches(name, &cleaned, artist)))
        .max_by_key(|r| words(r["trackName"].as_str().unwrap_or_default()).iter().filter(|w| playing.contains(w)).count())?;
    let art = hit["artworkUrl100"].as_str()?.replace("100x100bb", ARTWORK_SIZE);
    let bytes = curl(&art)?;
    let id = format!("lookup-{}", hit["trackId"].as_u64().unwrap_or(0));
    Some((id, format!("data:image/jpeg;base64,{}", crate::shelf::base64(&bytes))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_titles() {
        assert_eq!(clean("QLER - มนุษย์ต่างดาว  [Piano Version]"), "QLER - มนุษย์ต่างดาว");
        assert_eq!(clean("Song (Official Video) [4K]"), "Song");
    }

    #[test]
    fn matches_only_the_same_song() {
        assert!(matches("มนุษย์ต่างดาว", "QLER - มนุษย์ต่างดาว", "QLER"));
        assert!(matches("Blinding Lights", "Blinding Lights", "The Weeknd"));
        assert!(!matches("Save Your Tears", "Blinding Lights", "The Weeknd"));
    }

    #[test]
    fn encodes_queries() {
        assert_eq!(percent_encode("a b&c"), "a+b%26c");
        assert_eq!(percent_encode("ก"), "%E0%B8%81");
    }
}

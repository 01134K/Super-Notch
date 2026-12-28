//! Web links in the Apps widget: checked when added (the page must load),
//! named after the page's title, with the site's icon kept on disk so the
//! site is only contacted when the link is added.

use std::{
    collections::HashMap,
    fs,
    path::PathBuf,
    process::Command,
    sync::Mutex,
};

use serde::Serialize;
use super_notch_core::is_web_link;

use crate::shelf;

const MAX_PAGE: &str = "1500000";
const MAX_ICON: &str = "300000";

#[derive(Debug, Clone, Serialize)]
pub struct LinkInfo {
    url: String,
    name: String,
    icon: Option<String>,
}

/// Icons (`data:` URLs) by site, as loaded this session.
static ICONS: Mutex<Option<HashMap<String, Option<String>>>> = Mutex::new(None);

/// `example.com` → `https://example.com`; anything else that is not a web
/// address is refused.
pub fn normalize(url: &str) -> Option<String> {
    let url = url.trim();
    let url = if url.contains("://") { url.to_string() } else { format!("https://{url}") };
    is_web_link(&url).then_some(url)
}

/// "https://www.example.com:8080/a/b?c" → ("https://www.example.com:8080", "www.example.com").
fn origin(url: &str) -> (String, String) {
    let (scheme, rest) = url.split_once("://").unwrap_or(("https", url));
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = authority.rsplit('@').next().unwrap_or_default().split(':').next().unwrap_or_default();
    (format!("{scheme}://{authority}"), host.to_lowercase())
}

/// Resolves `href` from a page at `base`.
fn resolve(base: &str, href: &str) -> String {
    let href = href.trim();
    if href.starts_with("http://") || href.starts_with("https://") {
        return href.to_string();
    }
    let (origin, _) = origin(base);
    if let Some(rest) = href.strip_prefix("//") {
        let scheme = base.split("://").next().unwrap_or("https");
        return format!("{scheme}://{rest}");
    }
    if href.starts_with('/') {
        return format!("{origin}{href}");
    }
    let path = base.split(['?', '#']).next().unwrap_or(base);
    let dir = match path.rfind('/') {
        Some(i) if i > origin.len() => &path[..=i],
        _ => return format!("{origin}/{href}"),
    };
    format!("{dir}{href}")
}

/// Downloads `url`, following redirects; returns the body and the address it ended at.
fn download(url: &str, max: &str) -> Option<(Vec<u8>, String)> {
    let out = Command::new("/usr/bin/curl")
        .args(["-sfL", "--max-time", "8", "--max-filesize", max, "-A", "Mozilla/5.0 (Macintosh) Super-Notch", "-w", "\n%{url_effective}", url])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let mut body = out.stdout;
    let split = body.iter().rposition(|&b| b == b'\n')?;
    let effective = String::from_utf8_lossy(&body[split + 1..]).into_owned();
    body.truncate(split);
    Some((body, effective))
}

/// Text of the first `<tag …>…</tag>`, case-insensitively.
fn element_text(html: &str, tag: &str) -> Option<String> {
    let lower = html.to_lowercase();
    let start = lower.find(&format!("<{tag}"))?;
    let open_end = start + lower[start..].find('>')? + 1;
    let close = open_end + lower[open_end..].find(&format!("</{tag}"))?;
    Some(decode(html[open_end..close].trim()))
}

fn decode(text: &str) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    text.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&#x27;", "'")
}

/// Value of attribute `name` in a tag's text.
fn attribute(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_lowercase();
    let at = lower.find(&format!("{name}="))? + name.len() + 1;
    let rest = &tag[at..];
    let value = match rest.chars().next()? {
        q @ ('"' | '\'') => rest[1..].split(q).next()?,
        // Unquoted: up to a space or the end of the tag (`/>` included).
        _ => rest.split([' ', '>']).next()?.trim_end_matches('/'),
    };
    Some(decode(value))
}

/// The `content` of the first `<meta>` whose `property` or `name` is one of `keys`.
fn meta(html: &str, keys: &[&str]) -> Option<String> {
    let lower = html.to_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find("<meta") {
        let start = from + i;
        let end = start + lower[start..].find('>').unwrap_or(0);
        let tag = &html[start..=end];
        from = end + 1;
        let key = attribute(tag, "property").or_else(|| attribute(tag, "name")).unwrap_or_default().to_lowercase();
        if keys.contains(&key.as_str()) {
            return attribute(tag, "content").filter(|c| !c.trim().is_empty());
        }
    }
    None
}

/// A short name for the site: its own (`og:site_name`, `application-name`),
/// else the first part of the title ("GitHub · Change is constant" →
/// "GitHub"), else the host.
fn site_name(html: &str, host: &str) -> String {
    let title = element_text(html, "title").map(|t| {
        let cut = [" · ", " | ", " – ", " — ", " - ", ": "].iter().filter_map(|sep| t.find(sep)).min();
        cut.filter(|&i| i >= 2).map_or(t.clone(), |i| t[..i].to_string())
    });
    meta(html, &["og:site_name", "application-name"])
        .or(title)
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| host.trim_start_matches("www.").to_string())
        .trim()
        .chars()
        .take(40)
        .collect()
}

/// The best icon the page names: an Apple touch icon (large), else any
/// `rel="icon"`, else `/favicon.ico`.
fn icon_href(html: &str, base: &str) -> String {
    let lower = html.to_lowercase();
    let mut best: Option<(u8, String)> = None;
    let mut from = 0;
    while let Some(i) = lower[from..].find("<link") {
        let start = from + i;
        let end = start + lower[start..].find('>').unwrap_or(0);
        let tag = &html[start..=end];
        from = end + 1;
        let rel = attribute(tag, "rel").unwrap_or_default().to_lowercase();
        let rank = if rel.contains("apple-touch-icon") { 2 } else if rel.split_whitespace().any(|r| r == "icon") { 1 } else { continue };
        if let Some(href) = attribute(tag, "href") {
            if best.as_ref().is_none_or(|(r, _)| rank > *r) {
                best = Some((rank, href));
            }
        }
    }
    best.map_or_else(|| resolve(base, "/favicon.ico"), |(_, href)| resolve(base, &href))
}

/// A `data:` URL for an image, if the bytes are one browsers show.
fn image_url(bytes: &[u8]) -> Option<String> {
    let mime = match bytes {
        [0x89, b'P', b'N', b'G', ..] => "image/png",
        [0xff, 0xd8, ..] => "image/jpeg",
        [b'G', b'I', b'F', ..] => "image/gif",
        [0, 0, 1, 0, ..] => "image/x-icon",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "image/webp",
        _ if String::from_utf8_lossy(&bytes[..bytes.len().min(300)]).contains("<svg") => "image/svg+xml",
        _ => return None,
    };
    Some(format!("data:{mime};base64,{}", shelf::base64(bytes)))
}

fn cache_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var("HOME").ok()?).join("Library/Caches/com.supernotch.desktop/link-icons");
    fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

fn cache_file(host: &str) -> Option<PathBuf> {
    let safe: String = host.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-').collect();
    (!safe.is_empty()).then(|| cache_dir().map(|d| d.join(safe))).flatten()
}

/// Checks a link when it is added: the page has to load. Gives the address
/// it ends at, the page's title and the site's icon.
pub fn info(url: &str) -> Result<LinkInfo, String> {
    let url = normalize(url).ok_or("not_web")?;
    let (page, effective) = download(&url, MAX_PAGE).ok_or("unreachable")?;
    let html = String::from_utf8_lossy(&page);
    let (_, host) = origin(&effective);
    let name = site_name(&html, &host);
    let icon = download(&icon_href(&html, &effective), MAX_ICON).and_then(|(bytes, _)| image_url(&bytes));
    if let (Some(icon), Some(file)) = (&icon, cache_file(&host)) {
        let _ = fs::write(file, icon);
    }
    ICONS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(host, icon.clone());
    Ok(LinkInfo { url, name, icon })
}

/// The icon kept for `url`'s site, without going online.
pub fn icon(url: &str) -> Option<String> {
    let (_, host) = origin(url);
    let mut icons = ICONS.lock().unwrap_or_else(|e| e.into_inner());
    icons
        .get_or_insert_with(HashMap::new)
        .entry(host.clone())
        .or_insert_with(|| cache_file(&host).and_then(|f| fs::read_to_string(f).ok()))
        .clone()
}

/// Opens a web link in the default browser; anything else is refused.
pub fn open(url: &str) -> bool {
    is_web_link(url) && Command::new("/usr/bin/open").arg(url).status().is_ok_and(|s| s.success())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_refuses() {
        assert_eq!(normalize(" github.com ").as_deref(), Some("https://github.com"));
        assert_eq!(normalize("http://x.dev/a").as_deref(), Some("http://x.dev/a"));
        assert_eq!(normalize("file:///etc/hosts"), None);
        assert_eq!(normalize("shortcuts://run"), None);
    }

    #[test]
    fn resolves_icon_addresses() {
        let html = r#"<head><title> GitHub &amp; Co </title><link rel="icon" href="/fav.png"><link rel='apple-touch-icon' href="https://cdn.x/a.png"></head>"#;
        assert_eq!(icon_href(html, "https://github.com/x"), "https://cdn.x/a.png");
        assert_eq!(icon_href("<link href=img/i.svg rel=icon>", "https://a.com/b/c"), "https://a.com/b/img/i.svg");
        assert_eq!(icon_href("<p>", "https://a.com/b"), "https://a.com/favicon.ico");
        assert_eq!(element_text(html, "title").as_deref(), Some("GitHub & Co"));
        assert_eq!(site_name("<title>GitHub · Change is constant</title>", "github.com"), "GitHub");
        assert_eq!(site_name(r#"<meta property="og:site_name" content="Notion"><title>A shared brain</title>"#, "notion.so"), "Notion");
        assert_eq!(site_name("<p>", "www.example.com"), "example.com");
        assert_eq!(resolve("https://a.com", "//cdn.b/x"), "https://cdn.b/x");
        assert_eq!(origin("https://u@www.a.com:81/p?q").1, "www.a.com");
    }
}

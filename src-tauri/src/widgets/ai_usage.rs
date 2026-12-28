//! The Claude Code and Codex widgets: how much of their limits each has
//! used, and when those reset, read from the logs both keep on this Mac.
//! Only token counts and times are read (never what was said), nothing is
//! sent anywhere, and each tool's logs are read only while a page has its
//! widget.
//!
//! - Codex writes its own rate limits into each session log (`rate_limits`:
//!   percent used, window, reset time), so the latest one is shown as is.
//! - Claude Code keeps the limits `/usage` shows (the current session, the
//!   current week, per model where the plan has one) in `~/.claude.json`,
//!   refreshed while it runs; they are shown as is, with when they were
//!   fetched. It also logs the tokens of every reply, which give today's
//!   and the week's totals (and, like `ccusage`, a 5-hour block estimate if
//!   a Claude Code version keeps no limits).

use std::{
    collections::{HashMap, HashSet},
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::Mutex,
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde::Serialize;
use serde_json::Value;
use super_notch_core::Widget;
use tauri::{AppHandle, Emitter};

use crate::{config_store, notch::NOTCH_WINDOW};

const EVERY: Duration = Duration::from_secs(30);
/// Claude Code logs older than this are not read (a week of totals, plus a day).
const LOOK_BACK: u64 = 8 * 24 * 3600;
const BLOCK: i64 = 5 * 3600;
/// How far back from the end of a Codex log to look for its rate limits.
const CODEX_TAIL: u64 = 512 * 1024;

#[derive(Debug, Clone, Serialize, PartialEq, Default)]
pub struct Usage {
    /// `None`: Claude Code is not on this Mac (or its widget is not placed).
    claude: Option<Claude>,
    /// `None`: Codex is not on this Mac (or its widget is not placed).
    codex: Option<Codex>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Default)]
struct Claude {
    /// The limits as `/usage` shows them; empty if Claude Code keeps none.
    limits: Vec<ClaudeLimit>,
    /// When Claude Code fetched them (unix seconds).
    limits_as_of: Option<i64>,
    /// The 5-hour block going on now, if any (estimated from the logs).
    block: Option<Block>,
    today: u64,
    week: u64,
    /// Tokens in each hour of today (local time), 0–23.
    hours: Vec<u64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
struct ClaudeLimit {
    /// "session", "weekly_all", "weekly_opus"…
    kind: String,
    percent: f64,
    resets_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
struct Block {
    tokens: u64,
    /// Unix seconds.
    started: i64,
    resets: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Default)]
struct Codex {
    /// The latest limits Codex wrote; `None` until it has been used.
    primary: Option<Limit>,
    secondary: Option<Limit>,
    plan: Option<String>,
    /// When Codex wrote them (unix seconds).
    as_of: Option<i64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
struct Limit {
    used_percent: f64,
    window_minutes: i64,
    resets_at: i64,
}

static STATE: Mutex<Option<Usage>> = Mutex::new(None);

pub fn state() -> Usage {
    STATE.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default()
}

pub fn start(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        let mut claude = ClaudeLogs::default();
        loop {
            let config = config_store::current();
            let (want_claude, want_codex) = (config.has_widget(Widget::ClaudeUsage), config.has_widget(Widget::CodexUsage));
            if !want_claude {
                // Forget it all when the widget goes away.
                claude = ClaudeLogs::default();
            }
            if want_claude || want_codex {
                let usage = Usage {
                    claude: want_claude.then(|| claude.read()).flatten(),
                    codex: want_codex.then(codex).flatten(),
                };
                let changed = {
                    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
                    let changed = state.as_ref() != Some(&usage);
                    *state = Some(usage.clone());
                    changed
                };
                if changed {
                    let _ = app.emit_to(NOTCH_WINDOW, "ai-usage", usage);
                }
            }
            thread::sleep(EVERY);
        }
    });
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default())
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// Every `.jsonl` file under `dir`, with its size and modification time.
fn logs(dir: &Path, out: &mut Vec<(PathBuf, u64, SystemTime)>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_dir() {
            logs(&path, out);
        } else if path.extension().is_some_and(|e| e == "jsonl") {
            out.push((path, meta.len(), meta.modified().unwrap_or(UNIX_EPOCH)));
        }
    }
}

/// Unix seconds of an ISO 8601 time: "2026-12-28T09:41:07.123Z", or with
/// an offset ("2026-12-28T11:20:00+07:00").
fn parse_time(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    let num = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
    if b.len() < 19 || b[4] != b'-' || b[10] != b'T' {
        return None;
    }
    let (y, m, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (hh, mm, ss) = (num(11..13)?, num(14..16)?, num(17..19)?);
    // Days from 1970-01-01 (Howard Hinnant's days_from_civil).
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    // An offset after the seconds (and their fraction), if any.
    let rest = s[19..].trim_start_matches(|c: char| c == '.' || c.is_ascii_digit());
    let offset = match rest.as_bytes().first() {
        Some(&sign @ (b'+' | b'-')) => {
            let h = rest.get(1..3)?.parse::<i64>().ok()?;
            let m = rest.get(4..6).and_then(|m| m.parse::<i64>().ok()).unwrap_or(0);
            (h * 3600 + m * 60) * if sign == b'-' { -1 } else { 1 }
        }
        _ => 0,
    };
    Some(days * 86400 + hh * 3600 + mm * 60 + ss - offset)
}

// ---- Claude Code ---------------------------------------------------------------

/// A reply's tokens and when it came.
#[derive(Debug, Clone, Copy)]
struct Reply {
    at: i64,
    tokens: u64,
}

/// Claude Code's logs as read so far: how far into each file, and the
/// replies found. Each check reads only what was added since.
#[derive(Default)]
struct ClaudeLogs {
    read_to: HashMap<PathBuf, u64>,
    replies: Vec<Reply>,
    /// Replies already counted (a reply can be logged more than once).
    seen: HashSet<String>,
}

impl ClaudeLogs {
    fn read(&mut self) -> Option<Claude> {
        let dir = home().join(".claude/projects");
        if !dir.is_dir() {
            return None;
        }
        let mut files = Vec::new();
        logs(&dir, &mut files);
        let cutoff = SystemTime::now() - Duration::from_secs(LOOK_BACK);
        for (path, len, modified) in files {
            if modified < cutoff {
                continue;
            }
            let from = self.read_to.get(&path).copied().unwrap_or(0);
            // A file that got shorter was rewritten: read it again.
            let from = if len < from { 0 } else { from };
            if len > from {
                self.read_file(&path, from, len);
            }
            self.read_to.insert(path, len);
        }
        let oldest = now() - LOOK_BACK as i64;
        self.replies.retain(|r| r.at >= oldest);
        let mut claude = summarize(&self.replies, now(), local_offset());
        if let Some((limits, as_of)) = fs::read(home().join(".claude.json")).ok().and_then(|b| claude_limits(&b)) {
            claude.limits = limits;
            claude.limits_as_of = as_of;
        }
        Some(claude)
    }

    fn read_file(&mut self, path: &Path, from: u64, to: u64) {
        let Ok(mut file) = File::open(path) else { return };
        if file.seek(SeekFrom::Start(from)).is_err() {
            return;
        }
        let mut bytes = Vec::new();
        if file.take(to - from).read_to_end(&mut bytes).is_err() {
            return;
        }
        for line in bytes.split(|&b| b == b'\n') {
            // Only replies carry usage; skip everything else unparsed.
            if !contains(line, b"\"output_tokens\"") {
                continue;
            }
            if let Some((key, reply)) = parse_reply(line) {
                if self.seen.insert(key) {
                    self.replies.push(reply);
                }
            }
        }
    }
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

/// A reply's tokens (all four kinds, as `ccusage` counts them), keyed by its
/// message and request ids.
fn parse_reply(line: &[u8]) -> Option<(String, Reply)> {
    let v: Value = serde_json::from_slice(line).ok()?;
    let message = v.get("message")?;
    let usage = message.get("usage")?;
    let n = |k: &str| usage.get(k).and_then(Value::as_u64).unwrap_or(0);
    let tokens = n("input_tokens") + n("output_tokens") + n("cache_creation_input_tokens") + n("cache_read_input_tokens");
    let at = parse_time(v.get("timestamp")?.as_str()?)?;
    let key = format!(
        "{}:{}",
        message.get("id").and_then(Value::as_str).unwrap_or_default(),
        v.get("requestId").and_then(Value::as_str).unwrap_or_default()
    );
    Some((key, Reply { at, tokens }))
}

/// The Mac's offset from UTC, in seconds.
fn local_offset() -> i64 {
    // SAFETY: localtime_r only writes into `tm`.
    unsafe {
        let t = libc_time();
        let mut tm: Tm = std::mem::zeroed();
        localtime_r(&t, &mut tm);
        tm.tm_gmtoff
    }
}

#[repr(C)]
struct Tm {
    tm_sec: i32,
    tm_min: i32,
    tm_hour: i32,
    tm_mday: i32,
    tm_mon: i32,
    tm_year: i32,
    tm_wday: i32,
    tm_yday: i32,
    tm_isdst: i32,
    tm_gmtoff: i64,
    tm_zone: *const i8,
}

extern "C" {
    fn localtime_r(time: *const i64, result: *mut Tm) -> *mut Tm;
    #[link_name = "time"]
    fn c_time(t: *mut i64) -> i64;
}

fn libc_time() -> i64 {
    unsafe { c_time(std::ptr::null_mut()) }
}

/// Totals for now, today, the last 7 days and each hour of today, and the
/// 5-hour block going on: a block starts at the hour of its first reply
/// and lasts 5 hours; a reply after that (or after 5 quiet hours) starts
/// the next one.
fn summarize(replies: &[Reply], now: i64, offset: i64) -> Claude {
    let mut sorted: Vec<Reply> = replies.to_vec();
    sorted.sort_by_key(|r| r.at);
    let mut block: Option<Block> = None;
    let mut last = i64::MIN;
    for r in &sorted {
        let starts_new = match &block {
            None => true,
            Some(b) => r.at >= b.resets || r.at - last >= BLOCK,
        };
        if starts_new {
            let started = r.at - r.at.rem_euclid(3600);
            block = Some(Block { tokens: 0, started, resets: started + BLOCK });
        }
        if let Some(b) = block.as_mut() {
            b.tokens += r.tokens;
        }
        last = r.at;
    }
    let block = block.filter(|b| now < b.resets);
    let day_start = now - (now + offset).rem_euclid(86400);
    let mut hours = vec![0u64; 24];
    let (mut today, mut week) = (0, 0);
    for r in &sorted {
        if r.at >= now - 7 * 86400 {
            week += r.tokens;
        }
        if r.at >= day_start && r.at <= now {
            today += r.tokens;
            hours[((r.at - day_start) / 3600).clamp(0, 23) as usize] += r.tokens;
        }
    }
    Claude { block, today, week, hours, ..Claude::default() }
}

/// The limits Claude Code keeps in `~/.claude.json` (`cachedUsageUtilization`),
/// as `/usage` shows them. Nothing else in the file is used.
fn claude_limits(json: &[u8]) -> Option<(Vec<ClaudeLimit>, Option<i64>)> {
    let v: Value = serde_json::from_slice(json).ok()?;
    let cached = v.get("cachedUsageUtilization")?;
    let as_of = cached.get("fetchedAtMs").and_then(Value::as_f64).map(|ms| (ms / 1000.0) as i64);
    let u = cached.get("utilization")?;
    let time = |l: &Value| l.get("resets_at").and_then(Value::as_str).and_then(parse_time);
    let percent = |l: &Value| l.get("percent_precise").or_else(|| l.get("percent")).or_else(|| l.get("utilization_precise")).or_else(|| l.get("utilization")).and_then(Value::as_f64);
    let mut limits: Vec<ClaudeLimit> = u
        .get("limits")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|l| Some(ClaudeLimit { kind: l.get("kind")?.as_str()?.to_string(), percent: percent(l)?, resets_at: time(l) }))
                .collect()
        })
        .unwrap_or_default();
    // Older caches: the named windows only.
    if limits.is_empty() {
        for (key, kind) in [("five_hour", "session"), ("seven_day", "weekly_all"), ("seven_day_opus", "weekly_opus"), ("seven_day_sonnet", "weekly_sonnet")] {
            if let Some(l) = u.get(key).filter(|l| !l.is_null()) {
                if let Some(p) = percent(l) {
                    limits.push(ClaudeLimit { kind: kind.to_string(), percent: p, resets_at: time(l) });
                }
            }
        }
    }
    (!limits.is_empty()).then_some((limits, as_of))
}

// ---- Codex -------------------------------------------------------------------

/// The rate limits in the newest Codex log that has them.
fn codex() -> Option<Codex> {
    let dir = home().join(".codex/sessions");
    if !dir.is_dir() {
        return None;
    }
    let mut files = Vec::new();
    logs(&dir, &mut files);
    files.sort_by_key(|f| std::cmp::Reverse(f.2));
    for (path, len, _) in files.into_iter().take(5) {
        if let Some(found) = codex_limits(&path, len) {
            return Some(found);
        }
    }
    Some(Codex::default())
}

fn codex_limits(path: &Path, len: u64) -> Option<Codex> {
    let mut file = File::open(path).ok()?;
    let from = len.saturating_sub(CODEX_TAIL);
    file.seek(SeekFrom::Start(from)).ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    bytes
        .split(|&b| b == b'\n')
        .rev()
        .filter(|line| contains(line, b"\"rate_limits\""))
        .find_map(parse_codex)
}

fn parse_codex(line: &[u8]) -> Option<Codex> {
    let v: Value = serde_json::from_slice(line).ok()?;
    let limits = v.get("payload")?.get("rate_limits")?;
    let limit = |k: &str| {
        let l = limits.get(k)?;
        Some(Limit {
            used_percent: l.get("used_percent")?.as_f64()?,
            window_minutes: l.get("window_minutes").and_then(Value::as_i64).unwrap_or(0),
            resets_at: l.get("resets_at").and_then(Value::as_i64)?,
        })
    };
    let primary = limit("primary");
    primary.as_ref()?;
    Some(Codex {
        primary,
        secondary: limit("secondary"),
        plan: limits.get("plan_type").and_then(Value::as_str).map(str::to_string),
        as_of: v.get("timestamp").and_then(Value::as_str).and_then(parse_time),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_times() {
        assert_eq!(parse_time("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_time("2026-12-28T09:41:07.123Z"), Some(1798450867));
        assert_eq!(parse_time("2024-02-29T12:00:00Z"), Some(1709208000));
        assert_eq!(parse_time("nope"), None);
        assert_eq!(parse_time("2026-12-28T11:20:00+00:00"), parse_time("2026-12-28T11:20:00Z"));
        assert_eq!(parse_time("2026-12-28T18:20:00+07:00"), parse_time("2026-12-28T11:20:00Z"));
        assert_eq!(parse_time("2026-12-28T09:57:27.696696+00:00"), parse_time("2026-12-28T09:57:27Z"));
    }

    #[test]
    fn reads_a_claude_reply() {
        let line = br#"{"type":"assistant","timestamp":"2026-12-28T09:00:00Z","requestId":"r1","message":{"id":"m1","usage":{"input_tokens":10,"output_tokens":20,"cache_creation_input_tokens":30,"cache_read_input_tokens":40}}}"#;
        let (key, reply) = parse_reply(line).unwrap();
        assert_eq!(key, "m1:r1");
        assert_eq!(reply.tokens, 100);
    }

    #[test]
    fn groups_replies_into_five_hour_blocks() {
        let h = 3600;
        let base = 1_800_000_000 - 1_800_000_000 % 86400; // midnight UTC
        let r = |at, tokens| Reply { at, tokens };
        // 09:20 and 11:00 are one block (09:00–14:00); 15:30 starts another.
        let replies = [r(base + 9 * h + 1200, 100), r(base + 11 * h, 50), r(base + 15 * h + 1800, 7)];
        let c = summarize(&replies, base + 16 * h, 0);
        let b = c.block.unwrap();
        assert_eq!((b.tokens, b.started, b.resets), (7, base + 15 * h, base + 20 * h));
        assert_eq!(c.today, 157);
        assert_eq!(c.hours[9], 100);
        // Past the end of the last block: none going on.
        assert!(summarize(&replies, base + 21 * h, 0).block.is_none());
        // 09:00–14:00 is still going at 12:00.
        assert_eq!(summarize(&replies[..2], base + 12 * h, 0).block.unwrap().tokens, 150);
    }

    #[test]
    fn reads_claude_codes_limits() {
        let json = br#"{"oauthAccount":{"x":1},"cachedUsageUtilization":{"fetchedAtMs":1798451847913,"utilization":{
            "five_hour":{"utilization":47},
            "limits":[{"kind":"session","percent":47,"percent_precise":46.7,"resets_at":"2026-12-28T11:20:00+00:00"},
                      {"kind":"weekly_all","percent":30,"resets_at":"2026-12-29T06:00:00+00:00"}]}}}"#;
        let (limits, as_of) = claude_limits(json).unwrap();
        assert_eq!(as_of, Some(1798451847));
        assert_eq!(limits[0].kind, "session");
        assert_eq!(limits[0].percent, 46.7);
        assert_eq!(limits[1].resets_at, parse_time("2026-12-29T06:00:00Z"));
        // An older cache without `limits`.
        let old = br#"{"cachedUsageUtilization":{"utilization":{"five_hour":{"utilization":12,"resets_at":"2026-12-28T11:20:00+00:00"},"seven_day":null}}}"#;
        assert_eq!(claude_limits(old).unwrap().0.len(), 1);
        assert!(claude_limits(br#"{"other":1}"#).is_none());
    }

    #[test]
    fn reads_codex_limits() {
        let line = br#"{"timestamp":"2026-12-28T09:00:00Z","type":"event_msg","payload":{"type":"token_count","rate_limits":{"primary":{"used_percent":37.5,"window_minutes":300,"resets_at":1798470000},"secondary":null,"plan_type":"plus"}}}"#;
        let c = parse_codex(line).unwrap();
        assert_eq!(c.primary.unwrap().used_percent, 37.5);
        assert_eq!(c.plan.as_deref(), Some("plus"));
        assert!(c.secondary.is_none());
    }
}

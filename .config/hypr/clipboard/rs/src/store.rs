//! The history itself is clipvault's (scripts/clipboard-watch.sh fills it). This reads its list, fetches an entry and
//! deletes one, through its command line, so the database format is never our concern.

use hyprdots_common::paste::command;
use regex::Regex;
use std::sync::LazyLock;

/// How much of each entry the list shows and searches
const PREVIEW_WIDTH: &str = "400";

static BINARY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[\[ binary data (\S+) ([\w.+-]+/[\w.+-]+)(?: (\d+)x(\d+))? \]\]$").unwrap());

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// clipvault's id, for `get` and `delete`
    pub id: u64,
    /// The text on one line, or for anything else a description such as "PNG image, 2.1 MB"
    pub preview: String,
    /// The MIME type of a picture or other binary entry; None for text
    pub mime: Option<String>,
    /// When it was last copied, as clipvault gives it (2026-12-15T08:45:00Z)
    pub when: String,
}

impl Entry {
    pub fn is_image(&self) -> bool {
        self.mime.as_deref().is_some_and(|m| m.starts_with("image/"))
    }
}

/// The rows of `clipvault list -f id,preview,size,last-updated`, newest first. Rows that do not parse are left out.
pub fn parse(listing: &str) -> Vec<Entry> {
    listing
        .lines()
        .filter_map(|line| {
            let mut f = line.split('\t');
            let id = f.next()?.trim().parse().ok()?;
            let preview = f.next()?.to_string();
            let _size = f.next();
            let when = f.next().unwrap_or("").to_string();
            Some(match BINARY.captures(&preview) {
                Some(c) => {
                    let size = c.get(3).zip(c.get(4)).map(|(w, h)| format!("{}×{}", w.as_str(), h.as_str()));
                    let preview = describe(&c[2], &c[1], size.as_deref());
                    Entry { id, preview, mime: Some(c[2].to_string()), when }
                }
                None => Entry { id, preview, mime: None, when },
            })
        })
        .collect()
}

/// "image/png", "2134B" and "320×200" as "PNG image, 320×200, 2.1 KB"
fn describe(mime: &str, size: &str, dimensions: Option<&str>) -> String {
    let (kind, sub) = mime.split_once('/').unwrap_or((mime, ""));
    let sub = sub.trim_start_matches("x-").to_uppercase();
    let what = match kind {
        "image" => format!("{sub} image"),
        "video" => format!("{sub} video"),
        "audio" => format!("{sub} audio"),
        _ => format!("{sub} file"),
    };
    let mut parts = vec![what];
    parts.extend(dimensions.map(str::to_string));
    parts.push(human_size(size));
    parts.join(", ")
}

/// clipvault gives "2134B" for small entries and "1kB" or "3MB" for larger ones
fn human_size(size: &str) -> String {
    let Ok(bytes) = size.trim_end_matches('B').parse::<f64>() else {
        let unit = size.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
        return format!("{} {unit}", &size[..size.len() - unit.len()]);
    };
    if bytes >= 1_000_000.0 {
        format!("{:.1} MB", bytes / 1_000_000.0)
    } else if bytes >= 1_000.0 {
        format!("{:.1} KB", bytes / 1_000.0)
    } else {
        format!("{bytes} bytes")
    }
}

/// Everything in the history, newest first. Empty when clipvault is missing or has nothing.
pub fn list() -> Vec<Entry> {
    let out = command("clipvault").args(["list", "-f", "id,preview,size,last-updated", "-m", PREVIEW_WIDTH]).output();
    match out {
        Ok(o) if o.status.success() => parse(&String::from_utf8_lossy(&o.stdout)),
        _ => Vec::new(),
    }
}

/// The entry exactly as it was copied.
pub fn get(id: u64) -> Option<Vec<u8>> {
    let out = command("clipvault").args(["get", &id.to_string()]).output().ok()?;
    out.status.success().then_some(out.stdout)
}

pub fn delete(id: u64) -> bool {
    command("clipvault").args(["delete", &id.to_string()]).status().is_ok_and(|s| s.success())
}

/// Whether every word of the search is in the preview, ignoring case.
pub fn matches(preview: &str, query: &str) -> bool {
    let preview = preview.to_lowercase();
    query.to_lowercase().split_whitespace().all(|w| preview.contains(w))
}

/// "2026-12-15T08:45:00Z" as "5 min ago", "3 h ago", "2 days ago", against `now` (seconds since 1970).
pub fn ago(when: &str, now: i64) -> String {
    let Some(then) = parse_time(when) else { return String::new() };
    let s = (now - then).max(0);
    match s {
        0..60 => "just now".into(),
        60..3600 => format!("{} min ago", s / 60),
        3600..86400 => format!("{} h ago", s / 3600),
        86400..172800 => "yesterday".into(),
        _ => format!("{} days ago", s / 86400),
    }
}

/// Seconds since 1970 for "YYYY-MM-DDTHH:MM:SSZ" (UTC)
fn parse_time(t: &str) -> Option<i64> {
    let n = |a: usize, b: usize| t.get(a..b)?.parse::<i64>().ok();
    let (y, m, d, hh, mm, ss) = (n(0, 4)?, n(5, 7)?, n(8, 10)?, n(11, 13)?, n(14, 16)?, n(17, 19)?);
    // days from civil (Howard Hinnant)
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    Some(days * 86400 + hh * 3600 + mm * 60 + ss)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_text_and_pictures() {
        let listing = "3\t[[ binary data 2134B image/png ]]\t2134B\t2026-12-15T08:57:17Z\n\
                       1\tline one line two\t26B\t2026-12-15T08:00:00Z\n\
                       nonsense\n";
        let e = parse(listing);
        assert_eq!(e.len(), 2);
        assert_eq!(e[0].id, 3);
        assert_eq!(e[0].preview, "PNG image, 2.1 KB");
        assert_eq!(e[0].mime.as_deref(), Some("image/png"));
        assert!(e[0].is_image());
        assert_eq!(e[1].preview, "line one line two");
        assert_eq!(e[1].mime, None);
        assert_eq!(e[1].when, "2026-12-15T08:00:00Z");
        // clipvault 1.3 adds a picture's size, and gives larger sizes in kB
        let e = parse("5\t[[ binary data 1kB image/png 320x200 ]]\t1kB\t2026-12-15T08:57:17Z\n");
        assert_eq!(e[0].preview, "PNG image, 320×200, 1 kB");
        assert!(e[0].is_image());
    }

    #[test]
    fn text_that_looks_a_bit_like_binary_is_text() {
        let e = parse("5\t[[ binary data is what I said ]]\t30B\t2026-12-15T08:00:00Z\n");
        assert_eq!(e[0].mime, None);
    }

    #[test]
    fn search() {
        assert!(matches("The Quick brown fox", "quick FOX"));
        assert!(matches("anything", "  "));
        assert!(!matches("The quick brown fox", "quick cat"));
        assert!(matches("PNG image, 2.1 KB", "png"));
    }

    #[test]
    fn other_files() {
        assert_eq!(describe("application/pdf", "12B", None), "PDF file, 12 bytes");
        assert_eq!(describe("video/mp4", "3500000B", None), "MP4 video, 3.5 MB");
        assert_eq!(describe("video/mp4", "3MB", None), "MP4 video, 3 MB");
    }

    #[test]
    fn times() {
        let now = parse_time("2026-12-15T09:00:00Z").unwrap();
        assert_eq!(ago("2026-12-15T08:59:30Z", now), "just now");
        assert_eq!(ago("2026-12-15T08:45:00Z", now), "15 min ago");
        assert_eq!(ago("2026-12-15T06:00:00Z", now), "3 h ago");
        assert_eq!(ago("2026-12-14T08:00:00Z", now), "yesterday");
        assert_eq!(ago("2026-12-10T09:00:00Z", now), "5 days ago");
        assert_eq!(ago("garbage", now), "");
        assert_eq!(parse_time("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_time("2000-03-01T00:00:00Z"), Some(951868800));
    }
}

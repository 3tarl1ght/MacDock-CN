//! Album art for players that do not publish a thumbnail through the Windows media session.
//!
//! NetEase Cloud Music is the main case: its window title carries song and artist, but its SMTC
//! thumbnail is empty. The public music.163.com search API gives a song id, the song detail gives the
//! album cover URL, and the image is cached per song so opening the widget or Control Center again
//! does not hit the network.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde_json::Value;
use tiny_skia::Pixmap;

use crate::claude_oauth;

const API_HOST: &str = "music.163.com";
const API_HEADERS: &str = "User-Agent: Mozilla/5.0\r\nReferer: https://music.163.com/\r\nAccept: application/json\r\n";
const IMAGE_HEADERS: &str = "User-Agent: Mozilla/5.0\r\nReferer: https://music.163.com/\r\n";
const OK_TTL: Duration = Duration::from_secs(6 * 60 * 60);
const MISS_TTL: Duration = Duration::from_secs(90);
const CACHE_MAX: usize = 128;

struct Entry {
    art: Option<Arc<Pixmap>>,
    at: Instant,
}

static CACHE: OnceLock<Mutex<HashMap<String, Entry>>> = OnceLock::new();
static INFLIGHT: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

fn cache() -> &'static Mutex<HashMap<String, Entry>> {
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn inflight() -> &'static Mutex<HashSet<String>> {
    INFLIGHT.get_or_init(|| Mutex::new(HashSet::new()))
}

/// Clears the in-flight mark even if the request returns early or panics.
struct Fetching(String);

impl Drop for Fetching {
    fn drop(&mut self) {
        if let Ok(mut s) = inflight().lock() {
            s.remove(&self.0);
        }
    }
}

/// The cover for `title` / `artist`, or None while offline, unmatched, or already being fetched.
/// At most one request per song is in flight; repeated tickers get None and keep their placeholder.
pub(crate) fn netease_cover(title: &str, artist: &str) -> Option<Arc<Pixmap>> {
    let title = title.trim();
    let artist = artist.trim();
    if title.is_empty() {
        return None;
    }
    let key = format!("{}\u{1f}{}", title.to_lowercase(), artist.to_lowercase());
    let now = Instant::now();
    if let Ok(c) = cache().lock() {
        if let Some(e) = c.get(&key) {
            let ttl = if e.art.is_some() { OK_TTL } else { MISS_TTL };
            if now.duration_since(e.at) < ttl {
                return e.art.clone();
            }
        }
    }
    {
        let Ok(mut f) = inflight().lock() else { return None };
        if !f.insert(key.clone()) {
            return None;
        }
    }
    let _fetching = Fetching(key.clone());
    let art = fetch(title, artist);
    if let Ok(mut c) = cache().lock() {
        if c.len() >= CACHE_MAX {
            c.clear();
        }
        c.insert(key, Entry { art: art.clone(), at: Instant::now() });
    }
    art
}

fn fetch(title: &str, artist: &str) -> Option<Arc<Pixmap>> {
    let query = if artist.is_empty() { title.to_string() } else { format!("{title} {artist}") };
    let search = get_json(&format!(
        "/api/search/get/web?csrf_token=&s={}&type=1&offset=0&total=true&limit=5",
        enc(&query)
    ))?;
    let songs = search["result"]["songs"].as_array()?;
    let id = pick(songs, title, artist)?["id"].as_u64()?;

    let detail = get_json(&format!("/api/song/detail/?id={id}&ids=%5B{id}%5D"))?;
    let pic = detail["songs"].as_array()?.first()?["album"]["picUrl"].as_str()?.trim();
    let (host, path) = url_parts(pic)?;
    let (status, bytes) = claude_oauth::get_bytes(&host, &path, IMAGE_HEADERS, 8 << 20).ok()?;
    if status != 200 || bytes.is_empty() {
        return None;
    }
    crate::gfx::image_bytes(&bytes, 256).map(Arc::new)
}

fn get_json(path: &str) -> Option<Value> {
    let (status, body) = claude_oauth::get(API_HOST, path, API_HEADERS).ok()?;
    if status != 200 {
        return None;
    }
    serde_json::from_str(&body).ok()
}

/// Pick an exact title and artist match. A same-title song by another artist is not used: a wrong
/// cover is worse than the placeholder.
fn pick<'a>(songs: &'a [Value], title: &str, artist: &str) -> Option<&'a Value> {
    let norm = |s: &str| s.to_lowercase().chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let (t, a) = (norm(title), norm(artist));
    let mut title_only = None;
    for s in songs {
        let Some(name) = s["name"].as_str() else { continue };
        if norm(name) != t {
            continue;
        }
        let names = s["artists"]
            .as_array()
            .map(|v| v.iter().filter_map(|x| x["name"].as_str()).collect::<Vec<_>>().join("/"))
            .unwrap_or_default();
        let an = norm(&names);
        if a.is_empty() || (!an.is_empty() && (an.contains(&a) || a.contains(&an))) {
            return Some(s);
        }
        if title_only.is_none() {
            title_only = Some(s);
        }
    }
    if a.is_empty() { title_only } else { None }
}

fn enc(s: &str) -> String {
    s.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

fn url_parts(url: &str) -> Option<(String, String)> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .or_else(|| url.strip_prefix("//"))?;
    let (host, tail) = rest.split_once('/')?;
    if host.is_empty() || tail.is_empty() {
        return None;
    }
    Some((host.to_string(), format!("/{tail}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_title_and_artist_win() {
        let songs = serde_json::json!([
            {"id": 1, "name": "心安之地", "artists": [{"name": "林可期"}]},
            {"id": 2, "name": "心安之地", "artists": [{"name": "许嵩"}]}
        ]);
        let songs = songs.as_array().unwrap();
        assert_eq!(pick(songs, "心安之地", "许嵩").unwrap()["id"], 2);
        assert!(pick(songs, "心安之地", "别人").is_none(), "a cover by the wrong artist is worse than none");
    }

    #[test]
    fn urls_and_queries_are_encoded() {
        assert_eq!(url_parts("https://p1.music.126.net/a.jpg?param=1"), Some(("p1.music.126.net".into(), "/a.jpg?param=1".into())));
        assert_eq!(url_parts("http://p1.music.126.net/a.jpg"), Some(("p1.music.126.net".into(), "/a.jpg".into())));
        assert_eq!(enc("心安之地 许嵩"), "%E5%BF%83%E5%AE%89%E4%B9%8B%E5%9C%B0%20%E8%AE%B8%E5%B5%A9");
    }

    /// Live check: cargo test netease_live -- --ignored --nocapture
    #[test]
    #[ignore]
    fn netease_live() {
        let art = netease_cover("心安之地", "许嵩").expect("cover from music.163.com");
        let path = format!(r"{}\target\netease-cover.png", env!("CARGO_MANIFEST_DIR"));
        assert!(crate::gfx::save_png(&path, art.width(), art.height(), art.data()));
        println!("{path}: {}x{}", art.width(), art.height());
    }
}
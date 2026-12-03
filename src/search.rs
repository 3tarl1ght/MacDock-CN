//! App-name search: literal substring as before, plus pinyin for Chinese names.
//!
//! A query may be any part of a syllable (`pu`, `gong`), the initials (`pgy`), the full pinyin, or a
//! fuzzy spelling (`ying`/`yin`, `zh`/`z`, `n`/`l`, `ang`/`an`). Rank 0 is the best match; the caller
//! sorts by it. The index is cached because the catalog changes only when apps are installed or removed.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use pinyin::ToPinyin;

/// Enough for a few hundred installed apps; cleared when it grows past this.
const CACHE_MAX: usize = 512;
/// Cap on the concatenated variants kept per name.
const VARIANTS: usize = 32;

static CACHE: OnceLock<Mutex<HashMap<String, Arc<NameIndex>>>> = OnceLock::new();

pub(crate) fn rank(name: &str, query: &str) -> Option<u8> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return None;
    }
    let key = name.to_lowercase();
    let idx = {
        let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        let mut map = cache.lock().unwrap_or_else(|e| e.into_inner());
        match map.get(&key) {
            Some(i) => i.clone(),
            None => {
                let i = Arc::new(NameIndex::new(&key));
                if map.len() >= CACHE_MAX {
                    map.clear();
                }
                map.insert(key.clone(), i.clone());
                i
            }
        }
    };
    idx.rank(&q)
}

struct NameIndex {
    lower: String,
    /// literal words, for "Studio" matching "Visual Studio Code"
    words: Vec<String>,
    /// pinyin (or Latin) alternatives for each character / run
    syllables: Vec<Vec<String>>,
    /// all concatenations of the syllables, capped
    full: Vec<String>,
    /// first letters of each syllable, z/c/s style
    initials: Vec<String>,
    /// syllable-wise fuzzy forms (zh→z, n→l at the start, ng→n)
    fuzzy_syllables: Vec<Vec<String>>,
    fuzzy_initials: Vec<String>,
}

impl NameIndex {
    fn new(lower: &str) -> NameIndex {
        let mut syllables: Vec<Vec<String>> = Vec::new();
        let mut latin = String::new();
        let mut chars = lower.char_indices().peekable();
        while let Some((i, c)) = chars.next() {
            if c.is_ascii_alphanumeric() {
                latin.push(c);
                continue;
            }
            if !latin.is_empty() {
                syllables.push(vec![std::mem::take(&mut latin)]);
            }
            if let Some((word, py)) = PHRASES.iter().find(|(w, _)| lower[i..].starts_with(w)) {
                for s in *py {
                    syllables.push(vec![(*s).to_string()]);
                }
                for _ in 1..word.chars().count() {
                    chars.next();
                }
                continue;
            }
            if let Some(p) = c.to_pinyin() {
                syllables.push(vec![p.plain().to_string()]);
            }
        }
        if !latin.is_empty() {
            syllables.push(vec![latin]);
        }

        let full = combine(&syllables);
        let initial_parts: Vec<Vec<String>> = syllables
            .iter()
            .map(|alts| alts.iter().map(|s| initial(s)).filter(|s| !s.is_empty()).collect())
            .collect();
        let initials = combine(&initial_parts);
        let fuzzy_syllables: Vec<Vec<String>> = syllables
            .iter()
            .map(|alts| alts.iter().map(|s| fuzzy(s)).filter(|s| !s.is_empty()).collect())
            .collect();
        let fuzzy_initials = combine(
            &initial_parts.iter().map(|alts| alts.iter().map(|s| fuzzy(s)).collect()).collect::<Vec<_>>(),
        );
        let words = lower
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_string)
            .collect();
        NameIndex { lower: lower.to_string(), words, syllables, full, initials, fuzzy_syllables, fuzzy_initials }
    }

    fn rank(&self, q: &str) -> Option<u8> {
        if self.lower == q {
            return Some(0);
        }
        if self.lower.starts_with(q) {
            return Some(1);
        }
        if self.words.iter().any(|w| w.starts_with(q)) {
            return Some(2);
        }
        if self.lower.contains(q) {
            return Some(3);
        }
        if self.full.iter().any(|f| f == q) {
            return Some(4);
        }
        if self.full.iter().any(|f| f.starts_with(q)) {
            return Some(5);
        }
        if self.syllables.iter().flatten().any(|s| s.starts_with(q)) {
            return Some(6);
        }
        if seq_match(&self.syllables, q) {
            return Some(7);
        }
        if self.initials.iter().any(|i| i == q || i.starts_with(q) || i.contains(q)) {
            return Some(8);
        }
        if self.syllables.iter().flatten().any(|s| s.contains(q)) {
            return Some(9);
        }

        let fq = fuzzy_query(q);
        if fq.is_empty() {
            return None;
        }
        if self.fuzzy_syllables.iter().flatten().any(|s| s.starts_with(&fq)) {
            return Some(10);
        }
        if seq_match(&self.fuzzy_syllables, &fq) {
            return Some(11);
        }
        if self.fuzzy_initials.iter().any(|i| i.starts_with(&fq)) {
            return Some(12);
        }
        None
    }
}

fn combine(parts: &[Vec<String>]) -> Vec<String> {
    let mut out = vec![String::new()];
    for alts in parts {
        let mut next = Vec::new();
        'outer: for p in &out {
            for a in alts.iter().take(4) {
                let mut s = p.clone();
                s.push_str(a);
                next.push(s);
                if next.len() >= VARIANTS {
                    break 'outer;
                }
            }
        }
        out = next;
        if out.is_empty() {
            break;
        }
    }
    out.sort();
    out.dedup();
    out
}

fn initial(s: &str) -> String {
    if s.starts_with("zh") || s.starts_with("ch") || s.starts_with("sh") {
        s[..2].to_string()
    } else {
        s.chars().next().map(|c| c.to_string()).unwrap_or_default()
    }
}

/// Fuzzy pinyin: zh/ch/sh → z/c/s, an initial n → l, a final ng → n, ü/v → u.
fn fuzzy(s: &str) -> String {
    let mut s = s.replace('v', "u");
    if s.starts_with("zh") {
        s.replace_range(..2, "z");
    } else if s.starts_with("ch") {
        s.replace_range(..2, "c");
    } else if s.starts_with("sh") {
        s.replace_range(..2, "s");
    }
    if s.starts_with('n') {
        s.replace_range(..1, "l");
    } else if s.starts_with('f') {
        s.replace_range(..1, "h");
    } else if s.starts_with('r') {
        s.replace_range(..1, "l");
    }
    if s.ends_with("ng") {
        s.pop();
    }
    s
}

/// The same normalisation for a whole query; sh/ch/zh are changed everywhere because the query may
/// span several syllables ("zhangshang" → "zangsang" → "zansan").
fn fuzzy_query(q: &str) -> String {
    let mut s = q.replace('v', "u");
    s = s.replace("zh", "z").replace("ch", "c").replace("sh", "s");
    s = s.replace("ng", "n");
    if s.starts_with('n') {
        s.replace_range(..1, "l");
    } else if s.starts_with('f') {
        s.replace_range(..1, "h");
    } else if s.starts_with('r') {
        s.replace_range(..1, "l");
    }
    s
}

/// Does `q` start at a syllable boundary and cover whole syllables, with the last one allowed to be a
/// prefix of at least two letters? "gongying" matches gong + ying.
fn seq_match(parts: &[Vec<String>], q: &str) -> bool {
    (0..parts.len()).any(|start| seq_from(parts, q, start, 0))
}

fn seq_from(parts: &[Vec<String>], q: &str, si: usize, qi: usize) -> bool {
    if qi == q.len() {
        return true;
    }
    let Some(alts) = parts.get(si) else { return false };
    let rest = &q[qi..];
    for alt in alts {
        if rest.starts_with(alt.as_str()) {
            if seq_from(parts, q, si + 1, qi + alt.len()) {
                return true;
            }
        } else if alt.starts_with(rest) {
            // A one-letter remainder ("g" after yin in "ying") would otherwise jump across the
            // syllable boundary into the next syllable ("guan" in 打印管理). Single-syllable
            // queries are already handled by the syllable-prefix rank above.
            return rest.chars().count() >= 2;
        }
    }
    false
}

/// Common heteronyms in app and place names; the default pinyin would get these wrong.
const PHRASES: &[(&str, &[&str])] = &[
    ("重庆", &["chong", "qing"]),
    ("银行", &["yin", "hang"]),
    ("音乐", &["yin", "yue"]),
    ("长大", &["zhang", "da"]),
    ("重要", &["zhong", "yao"]),
    ("快乐", &["kuai", "le"]),
    ("厦门", &["xia", "men"]),
    ("西藏", &["xi", "zang"]),
    ("会计", &["kuai", "ji"]),
    ("便宜", &["pian", "yi"]),
    ("人参", &["ren", "shen"]),
    ("睡觉", &["shui", "jiao"]),
    ("大夫", &["dai", "fu"]),
    ("说服", &["shuo", "fu"]),
    ("理发", &["li", "fa"]),
    ("朝阳", &["chao", "yang"]),
    ("六安", &["lu", "an"]),
    ("蚌埠", &["beng", "bu"]),
    ("亳州", &["bo", "zhou"]),
    ("台州", &["tai", "zhou"]),
    ("丽水", &["li", "shui"]),
    ("单县", &["shan", "xian"]),
    ("解州", &["xie", "zhou"]),
    ("秘鲁", &["bi", "lu"]),
    ("番禺", &["pan", "yu"]),
    ("仿佛", &["fang", "fu"]),
    ("大厦", &["da", "sha"]),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn r(name: &str, q: &str) -> Option<u8> {
        rank(name, q)
    }

    #[test]
    fn pinyin_parts_and_initials() {
        assert_eq!(r("蒲公英", "pu"), Some(5));
        assert_eq!(r("蒲公英", "gong"), Some(6));
        assert_eq!(r("蒲公英", "yin"), Some(6));
        assert_eq!(r("蒲公英", "ying"), Some(6));
        assert_eq!(r("蒲公英", "pgy"), Some(8));
        assert_eq!(r("蒲公英", "pugongying"), Some(4));
        assert_eq!(r("蒲公英", "gongying"), Some(7));
        assert_eq!(r("蒲公英", "ong"), Some(9));
        assert_eq!(r("蒲公英", "xyz"), None);
    }

    #[test]
    fn fuzzy_sounds() {
        assert!(r("张", "zang").is_some());
        assert!(r("张", "zhang").is_some());
        assert!(r("兰", "nan").is_some());
        assert!(r("南", "lan").is_some());
        assert!(r("音", "ying").is_some());
        assert!(r("英", "yin").is_some());
        assert!(r("重庆", "chongqing").is_some());
        assert!(r("重庆", "zhongqing").is_none());
        assert!(r("银行", "yinhang").is_some());
        assert!(r("音乐", "yinyue").is_some());
        assert!(r("贝锐蒲公英", "pu").is_some());
        assert!(r("贝锐蒲公英", "gong").is_some());
        assert!(r("贝锐蒲公英", "yin").is_some());
        assert!(r("贝锐蒲公英", "ying").is_some());
        assert!(r("贝锐蒲公英", "pgy").is_some());
        assert!(r("贝锐蒲公英", "pugongying").is_some());
        assert!(r("福建", "hujian").is_some());
        assert!(r("人", "len").is_some());
        assert!(r("陈", "cen").is_some());
        assert!(r("上", "san").is_some());
        assert!(r("风", "fen").is_some());
        assert!(r("万", "wang").is_some());
    }

    #[test]
    fn literal_still_wins() {
        assert!(r("Code Writer", "code") < r("Visual Studio Code", "code"));
        assert!(r("Chrome", "chro") < r("Google Chrome", "chro"));
        assert_eq!(r("微信", "微信"), Some(0));
        assert_eq!(r("微信", "微"), Some(1));
    }

    #[test]
    fn syllables_rank_above_fuzzy() {
        assert!(r("张", "zhang").unwrap() < r("张", "zang").unwrap());
        assert!(r("兰", "lan").unwrap() < r("兰", "nan").unwrap());
        assert!(r("蒲公英", "pu").unwrap() < r("蒲公英", "pgy").unwrap());
        assert!(r("蒲公英", "pgy").unwrap() < r("蒲公英", "xyz").unwrap_or(255));
    }

    /// The real app list: target/search-real.txt. Run with `--ignored`.
    #[test]
    #[ignore]
    fn real_catalog_probe() {
        use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        crate::launchpad::load_now();
        let apps = crate::launchpad::CATALOG.lock().unwrap().clone();
        let mut out = String::new();
        for q in ["pu", "gong", "yin", "ying", "pgy", "beirui", "pugongying", "weixin", "yinyue", "zhihu", "bilibili", "wangyi", "zhongqing"] {
            let mut hits: Vec<(u8, usize, String)> = apps
                .iter()
                .filter_map(|a| rank(&a.name, q).map(|r| (r, a.name.chars().count(), a.name.clone())))
                .collect();
            hits.sort();
            out.push_str(&format!("\n== {q} ==\n"));
            for (r, n, name) in hits.iter().take(24) {
                out.push_str(&format!("{r:2}  {n:2}  {name}\n"));
            }
        }
        out.push_str("\n== names ==\n");
        for a in &apps {
            out.push_str(&format!("{}  [{}]\n", a.name, a.spec));
        }
        let path = format!(r"{}\target\search-real.txt", env!("CARGO_MANIFEST_DIR"));
        std::fs::write(&path, out).unwrap();
        println!("wrote {path}");
    }
}
//! Personal bests and history, kept in a small plain-text data directory.

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn data_dir() -> Option<PathBuf> {
    if let Ok(d) = std::env::var("TTST_HOME") {
        return Some(PathBuf::from(d));
    }
    if cfg!(windows) {
        std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("ttst"))
    } else if let Some(x) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        Some(PathBuf::from(x).join("ttst"))
    } else {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share").join("ttst"))
    }
}

fn history_path() -> Option<PathBuf> {
    data_dir().map(|d| d.join("history.csv"))
}

#[allow(dead_code)]
pub struct Entry {
    pub timestamp: u64,
    pub key: String,
    pub wpm: f64,
    pub raw: f64,
    pub accuracy: f64,
}

pub fn load() -> Vec<Entry> {
    let Some(path) = history_path() else { return Vec::new() };
    let Ok(text) = fs::read_to_string(path) else { return Vec::new() };
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split(',').collect();
            if f.len() < 5 {
                return None;
            }
            Some(Entry {
                timestamp: f[0].parse().ok()?,
                key: f[1].to_string(),
                wpm: f[2].parse().ok()?,
                raw: f[3].parse().ok()?,
                accuracy: f[4].parse().ok()?,
            })
        })
        .collect()
}

pub fn best_for(key: &str) -> Option<f64> {
    load().iter().filter(|e| e.key == key).map(|e| e.wpm).fold(None, |a, w| Some(a.map_or(w, |a: f64| a.max(w))))
}

pub fn save(key: &str, wpm: f64, raw: f64, accuracy: f64) {
    let Some(path) = history_path() else { return };
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{ts},{key},{wpm:.2},{raw:.2},{accuracy:.2}");
    }
}

pub fn print_stats() {
    let entries = load();
    if entries.is_empty() {
        println!("No tests recorded yet. Run `ttst` to take one.");
        return;
    }
    let mut by_key: BTreeMap<&str, Vec<&Entry>> = BTreeMap::new();
    for e in &entries {
        by_key.entry(&e.key).or_default().push(e);
    }
    println!("{:<18} {:>6} {:>8} {:>8} {:>8}", "mode", "tests", "best", "avg", "last10");
    for (key, es) in by_key {
        let best = es.iter().map(|e| e.wpm).fold(0.0, f64::max);
        let avg = es.iter().map(|e| e.wpm).sum::<f64>() / es.len() as f64;
        let recent: Vec<f64> = es.iter().rev().take(10).map(|e| e.wpm).collect();
        let last10 = recent.iter().sum::<f64>() / recent.len() as f64;
        println!("{:<18} {:>6} {:>8.0} {:>8.0} {:>8.0}", key, es.len(), best, avg, last10);
    }
    let total = entries.len();
    let acc = entries.iter().map(|e| e.accuracy).sum::<f64>() / total as f64;
    let raw = entries.iter().map(|e| e.raw).sum::<f64>() / total as f64;
    println!("\n{total} tests · avg accuracy {acc:.0}% · avg raw {raw:.0} wpm");
    if let Some(d) = data_dir() {
        println!("data: {}", d.display());
    }
}

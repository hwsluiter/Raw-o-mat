//! Import book: a permanent list of every known image (imported or found by the
//! inventory scan). Stored as an append-only JSON-lines file per profile; the
//! last line for a path wins.

use super::config::{Profile, workflow_dir};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use tauri::AppHandle;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum EntryState {
    #[default]
    Active,
    Trashed,
    Gone,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Entry {
    pub path: String,
    pub hash: String,
    pub size: u64,
    pub captured: String,
    pub camera: String,
    pub serial: String,
    pub orig_name: String,
    pub imported_at: i64,
    pub mtime: i64,
    pub state: EntryState,
}

impl Entry {
    pub fn quick_key(&self) -> String {
        quick_key(&self.orig_name, self.size, &self.captured)
    }
}

pub fn quick_key(orig_name: &str, size: u64, captured: &str) -> String {
    format!("{}|{}|{}", orig_name.to_lowercase(), size, captured)
}

pub struct Book {
    file: PathBuf,
    pub entries: HashMap<String, Entry>,
    lines: usize,
}

impl Book {
    pub fn open(app: &AppHandle, profile: &Profile) -> Result<Book, String> {
        let file = workflow_dir(app)?.join(format!("importbuch_{}.jsonl", profile.slug()));
        Ok(Book::open_file(file))
    }

    /// Opens the book stored in `file` (missing file = empty book).
    pub fn open_file(file: PathBuf) -> Book {
        let mut entries = HashMap::new();
        let mut lines = 0;
        if let Ok(content) = fs::read_to_string(&file) {
            for line in content.lines() {
                if line.trim().is_empty() {
                    continue;
                }
                lines += 1;
                if let Ok(e) = serde_json::from_str::<Entry>(line) {
                    entries.insert(e.path.to_lowercase(), e);
                }
            }
        }
        let mut book = Book {
            file,
            entries,
            lines,
        };
        if book.lines > 1000 && book.lines > book.entries.len() * 2 {
            let _ = book.compact();
        }
        book
    }

    pub fn put(&mut self, entries: &[Entry]) -> Result<(), String> {
        if entries.is_empty() {
            return Ok(());
        }
        let mut f = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file)
            .map_err(|e| e.to_string())?;
        let mut buf = String::new();
        for e in entries {
            buf.push_str(&serde_json::to_string(e).map_err(|e| e.to_string())?);
            buf.push('\n');
            self.entries.insert(e.path.to_lowercase(), e.clone());
            self.lines += 1;
        }
        f.write_all(buf.as_bytes()).map_err(|e| e.to_string())?;
        f.sync_data().map_err(|e| e.to_string())
    }

    pub fn compact(&mut self) -> Result<(), String> {
        let mut buf = String::new();
        for e in self.entries.values() {
            buf.push_str(&serde_json::to_string(e).map_err(|e| e.to_string())?);
            buf.push('\n');
        }
        crate::library::file_ops::write_file_atomic(&self.file, buf.as_bytes())
            .map_err(|e| e.to_string())?;
        self.lines = self.entries.len();
        Ok(())
    }

    pub fn get(&self, path: &str) -> Option<&Entry> {
        self.entries.get(&path.to_lowercase())
    }

    /// Index quick key -> best entry (active before trashed before gone).
    pub fn quick_index(&self) -> HashMap<String, &Entry> {
        let mut map: HashMap<String, &Entry> = HashMap::new();
        for e in self.entries.values() {
            if e.orig_name.is_empty() {
                continue;
            }
            let k = e.quick_key();
            match map.get(&k) {
                Some(old) if rank(&old.state) <= rank(&e.state) => {}
                _ => {
                    map.insert(k, e);
                }
            }
        }
        map
    }

    pub fn hash_index(&self) -> HashMap<&str, Vec<&Entry>> {
        let mut map: HashMap<&str, Vec<&Entry>> = HashMap::new();
        for e in self.entries.values() {
            if !e.hash.is_empty() {
                map.entry(e.hash.as_str()).or_default().push(e);
            }
        }
        map
    }

    /// Records that a file moved (keeps all other facts).
    pub fn moved(&mut self, from: &str, to: &str, state: EntryState) -> Result<(), String> {
        if let Some(mut e) = self.get(from).cloned() {
            let mut gone = e.clone();
            gone.state = EntryState::Gone;
            e.path = to.to_string();
            e.state = state;
            if from.to_lowercase() == to.to_lowercase() {
                self.put(&[e])
            } else {
                self.put(&[gone, e])
            }
        } else {
            Ok(())
        }
    }
}

fn rank(s: &EntryState) -> u8 {
    match s {
        EntryState::Active => 0,
        EntryState::Trashed => 1,
        EntryState::Gone => 2,
    }
}

/// Reads capture time, camera model and serial of an image.
pub fn read_facts(path: &std::path::Path) -> (String, String, String) {
    let p = path.to_string_lossy();
    let map = match crate::library::file_ops::read_file_mapped(path) {
        Ok(m) => crate::metadata::exif_processing::read_exif_data_from_bytes(&p, &m),
        Err(_) => crate::metadata::exif_processing::read_exif_data_from_bytes(
            &p,
            &fs::read(path).unwrap_or_default(),
        ),
    };
    let camera = map
        .get("Model")
        .cloned()
        .unwrap_or_default()
        .trim()
        .trim_matches('"')
        .to_string();
    let serial = map
        .get("SerialNumber")
        .or(map.get("BodySerialNumber"))
        .cloned()
        .unwrap_or_default();
    let captured = crate::metadata::exif_processing::try_get_exif_creation_date(path)
        .map(|d| {
            d.with_timezone(&chrono::Local)
                .format("%Y-%m-%d %H:%M:%S")
                .to_string()
        })
        .unwrap_or_default();
    (captured, camera, serial)
}

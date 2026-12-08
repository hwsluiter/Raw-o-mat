//! Import from card or camera (modelled on FastStone "Import photos"):
//! first a preview list, then copy with renaming, check byte for byte and
//! record everything in the import book.

use super::book::{Book, Entry, EntryState, quick_key, read_facts};
use super::config::{Profile, load_config};
use super::{copy_verified, files_equal, free_name, hash_file, image_kind, now_ts};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ImportItem {
    pub src: String,
    pub old_name: String,
    pub new_name: String,
    pub dest_dir: String,
    pub camera_exif: String,
    pub camera_short: String,
    pub serial: String,
    pub captured: String,
    pub size: u64,
    /// "new", "imported" or "trashed"
    pub status: String,
    pub imported_at: i64,
    pub selected: bool,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreview {
    pub items: Vec<ImportItem>,
    pub unknown_cameras: Vec<String>,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ImportFailure {
    pub src: String,
    pub error: String,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    pub total: usize,
    pub copied: usize,
    pub verified: bool,
    pub duplicates: usize,
    pub failed: Vec<ImportFailure>,
    pub folders: Vec<String>,
}

fn wildcard_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.to_lowercase().chars().collect();
    let t: Vec<char> = text.to_lowercase().chars().collect();
    if !pattern.contains('*') && !pattern.contains('?') {
        return text.to_lowercase().contains(&pattern.to_lowercase());
    }
    let (mut pi, mut ti, mut star, mut mark) = (0usize, 0usize, None, 0usize);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ti;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

/// Does a book entry in this state stop the same content from being imported again?
fn blocks_reimport(state: &EntryState, skip_trashed: bool) -> bool {
    match state {
        EntryState::Active => true,
        EntryState::Trashed => skip_trashed,
        EntryState::Gone => false,
    }
}

pub fn short_for(profile: &Profile, exif_model: &str) -> String {
    let m = exif_model.trim();
    if m.is_empty() {
        return String::new();
    }
    profile
        .import
        .cameras
        .iter()
        .find(|c| !c.exif_name.is_empty() && c.exif_name.eq_ignore_ascii_case(m))
        .map(|c| c.short.clone())
        .unwrap_or_default()
}

/// Builds the new file name from the template. `captured` is "YYYY-MM-DD HH:MM:SS".
pub fn build_name(template: &str, captured: &str, camera: &str, original: &Path) -> String {
    let stem = original
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("bild");
    let ext = original.extension().and_then(|s| s.to_str()).unwrap_or("");
    let part = |a: usize, b: usize| captured.get(a..b).unwrap_or("00").to_string();
    let mut r = template.to_string();
    if camera.is_empty() {
        // no empty camera part like "..._ _P104.." when the camera is unknown
        r = r.replace("_{camera}", "").replace("{camera}_", "");
    }
    r = r.replace("{YYYY}", captured.get(0..4).unwrap_or("0000"));
    r = r.replace("{MM}", &part(5, 7));
    r = r.replace("{DD}", &part(8, 10));
    r = r.replace("{hh}", &part(11, 13));
    r = r.replace("{mm}", &part(14, 16));
    r = r.replace("{ss}", &part(17, 19));
    r = r.replace("{camera}", camera);
    r = r.replace("{original_filename}", stem);
    if ext.is_empty() {
        r
    } else {
        format!("{r}.{ext}")
    }
}

fn captured_or_mtime(path: &Path, captured: String) -> String {
    if !captured.is_empty() {
        return captured;
    }
    fs::metadata(path)
        .and_then(|m| m.modified())
        .map(|t| {
            chrono::DateTime::<chrono::Local>::from(t)
                .format("%Y-%m-%d %H:%M:%S")
                .to_string()
        })
        .unwrap_or_else(|_| "0000-00-00 00:00:00".into())
}

pub fn dest_dir_for(profile: &Profile, captured: &str) -> PathBuf {
    let year = captured.get(0..4).unwrap_or("0000");
    let month = captured.get(5..7).unwrap_or("00");
    PathBuf::from(&profile.inbox).join(profile.month_folder(year, month))
}

#[tauri::command]
pub async fn workflow_import_preview(
    source: Option<String>,
    app_handle: AppHandle,
) -> Result<ImportPreview, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let profile = load_config(&app_handle).active();
        let source = source.unwrap_or_else(|| profile.import.source.clone());
        let root = PathBuf::from(&source);
        if !root.exists() {
            return Err(format!("Quelle nicht gefunden: {source}"));
        }
        let files: Vec<PathBuf> = walkdir::WalkDir::new(&root)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .map(|e| e.into_path())
            .filter(|p| image_kind(p).is_some())
            .filter(|p| {
                !profile.import.filter_enabled
                    || profile.import.filter.trim().is_empty()
                    || wildcard_match(
                        profile.import.filter.trim(),
                        &p.file_name().unwrap_or_default().to_string_lossy(),
                    )
            })
            .collect();
        let total = files.len();
        let _ = app_handle.emit(
            "workflow-progress",
            serde_json::json!({"phase":"preview","current":0,"total":total}),
        );
        let counter = std::sync::atomic::AtomicUsize::new(0);
        let mut items: Vec<ImportItem> = files
            .par_iter()
            .map(|p| {
                let (captured, camera, serial) = read_facts(p);
                let captured = captured_or_mtime(p, captured);
                let n = counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if n.is_multiple_of(25) {
                    let _ = app_handle.emit(
                        "workflow-progress",
                        serde_json::json!({"phase":"preview","current":n,"total":total}),
                    );
                }
                ImportItem {
                    src: p.to_string_lossy().to_string(),
                    old_name: p
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string(),
                    size: fs::metadata(p).map(|m| m.len()).unwrap_or(0),
                    camera_exif: camera,
                    serial,
                    captured,
                    selected: true,
                    status: "new".into(),
                    ..Default::default()
                }
            })
            .collect();

        if profile.import.date_range_enabled {
            let from = profile.import.date_from.trim().to_string();
            let to = profile.import.date_to.trim().to_string();
            items.retain(|i| {
                let d = i.captured.get(0..10).unwrap_or("");
                (from.is_empty() || d >= from.as_str()) && (to.is_empty() || d <= to.as_str())
            });
        }

        let book = Book::open(&app_handle, &profile)?;
        let quick = book.quick_index();
        let mut unknown = std::collections::BTreeSet::new();
        for item in items.iter_mut() {
            item.camera_short = short_for(&profile, &item.camera_exif);
            if item.camera_short.is_empty() && !item.camera_exif.is_empty() {
                unknown.insert(item.camera_exif.clone());
            }
            item.new_name = build_name(
                &profile.import.template,
                &item.captured,
                &item.camera_short,
                Path::new(&item.src),
            );
            item.dest_dir = dest_dir_for(&profile, &item.captured)
                .to_string_lossy()
                .to_string();
            if let Some(e) = quick.get(&quick_key(&item.old_name, item.size, &item.captured)) {
                let trashed = e.state != EntryState::Active;
                item.imported_at = e.imported_at;
                if trashed {
                    item.status = "trashed".into();
                    item.selected = !profile.import.skip_trashed;
                } else {
                    item.status = "imported".into();
                    item.selected = false;
                }
            }
        }
        items.sort_by(|a, b| {
            a.captured
                .cmp(&b.captured)
                .then(a.old_name.cmp(&b.old_name))
        });
        Ok(ImportPreview {
            items,
            unknown_cameras: unknown.into_iter().collect(),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn workflow_import_run(
    items: Vec<ImportItem>,
    app_handle: AppHandle,
) -> Result<ImportReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let profile = load_config(&app_handle).active();
        let mut book = Book::open(&app_handle, &profile)?;
        // Contents the book knows and that still count: active files that exist, and
        // trashed ones while "skip trashed" is on. Deleted ("gone") images may come back.
        let mut known_hashes: std::collections::HashSet<String> = book
            .entries
            .values()
            .filter(|e| !e.hash.is_empty())
            .filter(|e| blocks_reimport(&e.state, profile.import.skip_trashed) && Path::new(&e.path).exists())
            .map(|e| e.hash.clone())
            .collect();
        let total = items.len();
        let mut report = ImportReport {
            total,
            verified: profile.import.verify,
            ..Default::default()
        };
        let mut folders = std::collections::BTreeSet::new();
        let mut pending: Vec<Entry> = Vec::new();
        for (i, item) in items.iter().enumerate() {
            let _ = app_handle.emit(
                "workflow-progress",
                serde_json::json!({"phase":"import","current":i,"total":total,"name":item.old_name}),
            );
            let src = PathBuf::from(&item.src);
            let dir = PathBuf::from(&item.dest_dir);
            // (file in the inbox, true = this run created it)
            let result: Result<Option<(PathBuf, bool)>, String> = (|| {
                let wanted = dir.join(&item.new_name);
                if wanted.exists() && files_equal(&src, &wanted).unwrap_or(false) {
                    return Ok(Some((wanted, false)));
                }
                let dest = free_name(&dir, &item.new_name);
                if profile.import.verify {
                    copy_verified(&src, &dest)?;
                } else {
                    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                    fs::copy(&src, &dest).map_err(|e| e.to_string())?;
                }
                Ok(Some((dest, true)))
            })();
            match result {
                Ok(Some((dest, created))) => {
                    let hash = hash_file(&dest).unwrap_or_default();
                    // Same content already in the book: nothing is imported twice. Only for
                    // items the list showed as new (ticking a known image is a decision),
                    // and only a copy made right now is removed, never an older file.
                    if created && item.status == "new" && !hash.is_empty() && known_hashes.contains(&hash) {
                        let _ = fs::remove_file(&dest);
                        report.duplicates += 1;
                        continue;
                    }
                    if !hash.is_empty() {
                        known_hashes.insert(hash.clone());
                    }
                    folders.insert(dir.to_string_lossy().to_string());
                    report.copied += 1;
                    pending.push(Entry {
                        path: dest.to_string_lossy().to_string(),
                        hash,
                        size: item.size,
                        captured: item.captured.clone(),
                        camera: item.camera_exif.clone(),
                        serial: item.serial.clone(),
                        orig_name: item.old_name.clone(),
                        imported_at: now_ts(),
                        mtime: 0,
                        state: EntryState::Active,
                    });
                    if pending.len() >= 50 {
                        book.put(&pending)?;
                        pending.clear();
                    }
                }
                Ok(None) => {}
                Err(error) => report.failed.push(ImportFailure {
                    src: item.src.clone(),
                    error,
                }),
            }
        }
        book.put(&pending)?;
        report.folders = folders.into_iter().collect();
        let _ = app_handle.emit("workflow-progress", serde_json::json!({"phase":"import","current":total,"total":total}));
        Ok(report)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_from_template() {
        let n = build_name(
            "{YYYY}-{MM}-{DD}_{hh}-{mm}-{ss}_{camera}_{original_filename}",
            "2026-12-07 14:03:59",
            "S5D",
            Path::new("P1040001.RW2"),
        );
        assert_eq!(n, "2026-12-07_14-03-59_S5D_P1040001.RW2");
        let n = build_name(
            "{YYYY}-{MM}-{DD}_{hh}-{mm}-{ss}_{camera}_{original_filename}",
            "2026-12-07 14:03:59",
            "",
            Path::new("P1040001.JPG"),
        );
        assert_eq!(n, "2026-12-07_14-03-59_P1040001.JPG");
    }

    #[test]
    fn reimport_rules() {
        assert!(blocks_reimport(&EntryState::Active, false));
        assert!(blocks_reimport(&EntryState::Trashed, true));
        assert!(!blocks_reimport(&EntryState::Trashed, false));
        assert!(!blocks_reimport(&EntryState::Gone, true));
    }

    #[test]
    fn wildcards() {
        assert!(wildcard_match("P104*", "P1040001.RW2"));
        assert!(!wildcard_match("IMG*", "P1040001.RW2"));
        assert!(wildcard_match("0001", "P1040001.RW2"));
    }
}

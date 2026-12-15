//! "Bestände initialisieren": reads the existing archive into the import book
//! (packages of 500, saved after each package, resumable) and finds duplicates.

use super::book::{Book, Entry, EntryState, read_facts};
use super::config::{Profile, load_config};
use super::trash::to_trash_in;
use super::{hash_file, image_kind};
use crate::metadata::sidecar::update_primary_metadata;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter};

static CANCEL: AtomicBool = AtomicBool::new(false);
static RUNNING: AtomicBool = AtomicBool::new(false);
const PACKAGE: usize = 500;

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ScanReport {
    pub found: usize,
    pub added: usize,
    pub unchanged: usize,
    pub vanished: usize,
    pub cancelled: bool,
}

fn file_mtime(m: &fs::Metadata) -> i64 {
    m.modified()
        .map(|t| chrono::DateTime::<chrono::Utc>::from(t).timestamp())
        .unwrap_or(0)
}

/// True when `path` lies inside the folder `root` (not for `M:\\Projekte alt`
/// when the root is `M:\\Projekte`).
pub(super) fn under(path: &str, root: &str) -> bool {
    let r = root.trim().trim_end_matches(['\\', '/']).to_lowercase();
    if r.is_empty() {
        return false;
    }
    let p = path.to_lowercase();
    match p.strip_prefix(&r) {
        Some(rest) => rest.is_empty() || rest.starts_with(['\\', '/']),
        None => false,
    }
}

#[tauri::command]
pub fn workflow_inventory_cancel() {
    CANCEL.store(true, Ordering::SeqCst);
}

#[tauri::command]
pub async fn workflow_inventory_scan(app_handle: AppHandle) -> Result<ScanReport, String> {
    if RUNNING.swap(true, Ordering::SeqCst) {
        return Err("Scan läuft bereits".into());
    }
    CANCEL.store(false, Ordering::SeqCst);
    let result = tauri::async_runtime::spawn_blocking(move || scan(&app_handle))
        .await
        .map_err(|e| e.to_string());
    RUNNING.store(false, Ordering::SeqCst);
    result?
}

fn scan(app: &AppHandle) -> Result<ScanReport, String> {
    let profile = load_config(app).active();
    let mut book = Book::open(app, &profile)?;
    let mut report = ScanReport::default();
    let mut todo: Vec<(PathBuf, u64, i64)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    // A missing drive must not look like "all images are gone".
    for root in &profile.scan_folders {
        if !Path::new(root).is_dir() {
            return Err(format!("Ordner nicht erreichbar: {root}"));
        }
    }
    for root in &profile.scan_folders {
        let _ = app.emit(
            "workflow-progress",
            serde_json::json!({"phase":"scanList","current":0,"total":0,"name":root}),
        );
        for e in walkdir::WalkDir::new(root)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if CANCEL.load(Ordering::SeqCst) {
                report.cancelled = true;
                return Ok(report);
            }
            if !e.file_type().is_file() || image_kind(e.path()).is_none() {
                continue;
            }
            let p = e.path().to_string_lossy().to_string();
            if under(&p, &profile.trash_root) {
                continue;
            }
            report.found += 1;
            seen.insert(p.to_lowercase());
            let Ok(meta) = fs::metadata(e.path()) else { continue };
            let (size, mt) = (meta.len(), file_mtime(&meta));
            match book.get(&p) {
                Some(old)
                    if old.size == size && old.mtime == mt && old.state == EntryState::Active =>
                {
                    report.unchanged += 1
                }
                _ => todo.push((e.into_path(), size, mt)),
            }
        }
    }
    let total = todo.len();
    for (n, chunk) in todo.chunks(PACKAGE).enumerate() {
        if CANCEL.load(Ordering::SeqCst) {
            report.cancelled = true;
            break;
        }
        let _ = app.emit(
            "workflow-progress",
            serde_json::json!({"phase":"scan","current":n * PACKAGE,"total":total}),
        );
        let entries: Vec<Entry> = chunk
            .par_iter()
            .filter_map(|(path, size, mt)| {
                let hash = hash_file(path).ok()?;
                let (captured, camera, serial) = read_facts(path);
                let p = path.to_string_lossy().to_string();
                let previous = book.get(&p);
                let orig = previous
                    .map(|e| e.orig_name.clone())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| original_name(path));
                Some(Entry {
                    path: p,
                    hash,
                    size: *size,
                    captured,
                    camera,
                    serial,
                    orig_name: orig,
                    imported_at: previous.map(|e| e.imported_at).unwrap_or(0),
                    mtime: *mt,
                    state: EntryState::Active,
                })
            })
            .collect();
        report.added += entries.len();
        book.put(&entries)?; // saved after every package: a restart continues here
    }
    if !report.cancelled {
        let vanished: Vec<Entry> = book
            .entries
            .values()
            .filter(|e| {
                e.state == EntryState::Active
                    && profile.scan_folders.iter().any(|r| under(&e.path, r))
                    && !seen.contains(&e.path.to_lowercase())
            })
            .map(|e| Entry {
                state: EntryState::Gone,
                ..e.clone()
            })
            .collect();
        report.vanished = vanished.len();
        book.put(&vanished)?;
        book.compact()?;
    }
    let _ = app.emit(
        "workflow-progress",
        serde_json::json!({"phase":"scan","current":total,"total":total}),
    );
    Ok(report)
}

/// Original camera file name from a renamed file `YYYY-MM-DD_HH-MM-SS_<cam>_<orig>`.
fn original_name(path: &Path) -> String {
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    if super::date_from_name(&name).is_some() {
        let parts: Vec<&str> = name.splitn(4, '_').collect();
        if parts.len() == 4 {
            return parts[3].to_string();
        }
        if parts.len() == 3 {
            return parts[2].to_string();
        }
    }
    name
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct DupFile {
    pub path: String,
    pub rating: i8,
    pub class: String,
    pub keep: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct DupGroup {
    pub key: String,
    /// true = identical bytes, false = suspicion (same time, camera, name)
    pub sure: bool,
    pub area: String,
    pub files: Vec<DupFile>,
}

fn class_of(profile: &Profile, path: &Path) -> String {
    let p = path.to_string_lossy();
    if under(&p, &profile.inbox) {
        return "inbox".into();
    }
    let parent = path
        .parent()
        .and_then(|d| d.file_name())
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    if parent.ends_with(&format!(" {}", profile.final_raw_name))
        || parent.ends_with(&format!(" {}", profile.final_name))
    {
        "final".into()
    } else if parent.ends_with(&format!(" {}", profile.backlog_name)) {
        "backlog".into()
    } else {
        "main".into()
    }
}

pub(super) fn area_of(profile: &Profile, path: &str) -> String {
    if under(path, &profile.projects_root) {
        let root_len = profile
            .projects_root
            .trim()
            .trim_end_matches(['\\', '/'])
            .len();
        let rest = path.get(root_len..).unwrap_or("");
        let name = rest
            .trim_start_matches(['\\', '/'])
            .split(['\\', '/'])
            .next()
            .unwrap_or("");
        return format!("Projekt {name}");
    }
    "Zeitablage".into()
}

fn rating_of(path: &Path) -> i8 {
    crate::metadata::sidecar::load_primary_metadata(path).meta.rating as i8
}

#[tauri::command]
pub async fn workflow_duplicates(app_handle: AppHandle) -> Result<Vec<DupGroup>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let profile = load_config(&app_handle).active();
        let book = Book::open(&app_handle, &profile)?;
        let exports_suffix = format!(" {}", profile.final_name).to_lowercase();
        let live: Vec<&Entry> = book
            .entries
            .values()
            .filter(|e| e.state == EntryState::Active && Path::new(&e.path).exists())
            .filter(|e| {
                // exports in "... Final" are never duplicates
                let parent = Path::new(&e.path)
                    .parent()
                    .and_then(|d| d.file_name())
                    .map(|s| s.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                !(parent.ends_with(&exports_suffix)
                    && image_kind(Path::new(&e.path)) == Some(super::Kind::Jpg))
            })
            .collect();
        let rank = |c: &str| profile.keep_rank.iter().position(|r| r == c).unwrap_or(99);
        let mut out = Vec::new();
        let mut by_hash: HashMap<(String, String), Vec<&Entry>> = HashMap::new();
        for e in &live {
            by_hash
                .entry((area_of(&profile, &e.path), e.hash.clone()))
                .or_default()
                .push(e);
        }
        let mut sure_paths = std::collections::HashSet::new();
        for ((area, hash), list) in by_hash {
            if list.len() < 2 {
                continue;
            }
            for e in &list {
                sure_paths.insert(e.path.to_lowercase());
            }
            out.push(make_group(&profile, hash, true, area, &list, &rank));
        }
        let mut by_facts: HashMap<(String, String), Vec<&Entry>> = HashMap::new();
        for e in &live {
            if e.captured.is_empty()
                || e.orig_name.is_empty()
                || sure_paths.contains(&e.path.to_lowercase())
            {
                continue;
            }
            let key = format!("{}|{}|{}", e.captured, e.camera, e.orig_name.to_lowercase());
            by_facts
                .entry((area_of(&profile, &e.path), key))
                .or_default()
                .push(e);
        }
        for ((area, key), list) in by_facts {
            let distinct: std::collections::HashSet<&str> =
                list.iter().map(|e| e.hash.as_str()).collect();
            if list.len() < 2 || distinct.len() < 2 {
                continue;
            }
            out.push(make_group(&profile, key, false, area, &list, &rank));
        }
        out.sort_by(|a, b| {
            b.sure
                .cmp(&a.sure)
                .then(a.files[0].path.cmp(&b.files[0].path))
        });
        Ok(out)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn make_group(
    profile: &Profile,
    key: String,
    sure: bool,
    area: String,
    list: &[&Entry],
    rank: &dyn Fn(&str) -> usize,
) -> DupGroup {
    let mut files: Vec<DupFile> = list
        .iter()
        .map(|e| {
            let p = Path::new(&e.path);
            DupFile {
                path: e.path.clone(),
                rating: rating_of(p),
                class: class_of(profile, p),
                keep: false,
            }
        })
        .collect();
    files.sort_by(|a, b| {
        rank(&a.class)
            .cmp(&rank(&b.class))
            .then(a.path.cmp(&b.path))
    });
    if sure && let Some(f) = files.first_mut() {
        f.keep = true;
    }
    DupGroup {
        key,
        sure,
        area,
        files,
    }
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DupApplyResult {
    pub trashed: usize,
    pub errors: Vec<String>,
}

/// Keeps the file marked `keep` in every group, gives it the highest rating of
/// the group and moves the others (with sidecars) into the trash.
#[tauri::command]
pub async fn workflow_duplicates_apply(
    groups: Vec<DupGroup>,
    app_handle: AppHandle,
) -> Result<DupApplyResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let profile = load_config(&app_handle).active();
        let mut book = Book::open(&app_handle, &profile)?;
        let mut res = DupApplyResult::default();
        for g in groups {
            let Some(keeper) = g.files.iter().find(|f| f.keep) else {
                continue;
            };
            let best = g.files.iter().map(|f| f.rating).max().unwrap_or(0).max(0) as u8;
            let kp = PathBuf::from(&keeper.path);
            if best > 0 {
                let _ = update_primary_metadata(&kp, true, |m| {
                    if m.meta.rating < best {
                        m.meta.rating = best
                    }
                });
            }
            for f in g.files.iter().filter(|f| !f.keep) {
                let p = PathBuf::from(&f.path);
                // "sure" means identical bytes: check again right before the file goes
                if g.sure && !super::files_equal(&kp, &p).unwrap_or(false) {
                    res.errors
                        .push(format!("Nicht mehr identisch, behalten: {}", p.display()));
                    continue;
                }
                let trash_dir = super::trash::trash_dir_for(&profile, &p);
                let name = p
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                let side: Vec<PathBuf> = [".xmp", ".XMP", ".rrdata", ".rrexif"]
                    .iter()
                    .map(|s| p.with_file_name(format!("{name}{s}")))
                    .filter(|s| s.exists())
                    .collect();
                match to_trash_in(&profile, &p, &trash_dir) {
                    Ok(dest) => {
                        res.trashed += 1;
                        let _ = book.moved(&f.path, &dest.to_string_lossy(), EntryState::Trashed);
                        for s in side {
                            let _ = to_trash_in(&profile, &s, &trash_dir);
                        }
                    }
                    Err(e) => res.errors.push(e),
                }
            }
        }
        Ok(res)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn under_needs_a_folder_boundary() {
        assert!(under("M:\\Projekte\\Portale\\a.RW2", "M:\\Projekte"));
        assert!(under("m:\\projekte\\Portale\\a.RW2", "M:\\Projekte\\"));
        assert!(!under("M:\\Projekte alt\\a.RW2", "M:\\Projekte"));
        assert!(under("M:\\2026\\a.RW2", "M:\\"));
        assert!(!under("M:\\2026\\a.RW2", ""));
    }

    #[test]
    fn areas() {
        let p = Profile::default();
        assert_eq!(
            area_of(&p, "M:\\Projekte\\Portale\\Portale Backlog\\a.RW2"),
            "Projekt Portale"
        );
        assert_eq!(area_of(&p, "M:\\2026\\2026-12\\a.RW2"), "Zeitablage");
    }

    #[test]
    fn original_from_renamed() {
        assert_eq!(
            original_name(Path::new("2026-12-07_14-03-59_S5D_P1040001.RW2")),
            "P1040001.RW2"
        );
        assert_eq!(original_name(Path::new("P1040001.RW2")), "P1040001.RW2");
    }
}

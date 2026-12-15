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

/// Builds the preview list: every image of the source with its new name and
/// whether the import book already knows it.
pub fn preview_list(
    profile: &Profile,
    book: &Book,
    source: &str,
    progress: &(dyn Fn(usize, usize) + Sync),
) -> Result<ImportPreview, String> {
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
    progress(0, total);
    let counter = std::sync::atomic::AtomicUsize::new(0);
    let mut items: Vec<ImportItem> = files
        .par_iter()
        .map(|p| {
            let (captured, camera, serial) = read_facts(p);
            let captured = captured_or_mtime(p, captured);
            let n = counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if n.is_multiple_of(25) {
                progress(n, total);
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

    let quick = book.quick_index();
    let mut unknown = std::collections::BTreeSet::new();
    for item in items.iter_mut() {
        item.camera_short = short_for(profile, &item.camera_exif);
        if item.camera_short.is_empty() && !item.camera_exif.is_empty() {
            unknown.insert(item.camera_exif.clone());
        }
        item.new_name = build_name(
            &profile.import.template,
            &item.captured,
            &item.camera_short,
            Path::new(&item.src),
        );
        item.dest_dir = dest_dir_for(profile, &item.captured)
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
}

#[tauri::command]
pub async fn workflow_import_preview(
    source: Option<String>,
    app_handle: AppHandle,
) -> Result<ImportPreview, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let profile = load_config(&app_handle).active();
        let source = source.unwrap_or_else(|| profile.import.source.clone());
        let book = Book::open(&app_handle, &profile)?;
        preview_list(&profile, &book, &source, &|current, total| {
            let _ = app_handle.emit(
                "workflow-progress",
                serde_json::json!({"phase":"preview","current":current,"total":total}),
            );
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Copies the ticked items into the inbox and records them in the import book.
/// Content the book already knows is never stored a second time.
pub fn run_import(
    profile: &Profile,
    book: &mut Book,
    items: &[ImportItem],
    progress: &dyn Fn(usize, usize, &str),
) -> Result<ImportReport, String> {
    // Contents the book knows and that still count: active files that exist, and
    // trashed ones while "skip trashed" is on. Deleted ("gone") images may come back.
    let mut known_hashes: std::collections::HashSet<String> = book
        .entries
        .values()
        .filter(|e| !e.hash.is_empty())
        .filter(|e| {
            blocks_reimport(&e.state, profile.import.skip_trashed) && Path::new(&e.path).exists()
        })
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
        progress(i, total, &item.old_name);
        let src = PathBuf::from(&item.src);
        let dir = PathBuf::from(&item.dest_dir);
        // Same content already in the book: nothing is imported twice, and nothing is
        // copied for it either. Only for items the list showed as new (ticking a known
        // image is a decision). Two items of one run with the same content count too.
        let src_hash = hash_file(&src).unwrap_or_default();
        if item.status == "new" && !src_hash.is_empty() && known_hashes.contains(&src_hash) {
            report.duplicates += 1;
            continue;
        }
        // (file in the inbox, true = compared byte for byte with the source)
        let result: Result<(PathBuf, bool), String> = (|| {
            let wanted = dir.join(&item.new_name);
            if wanted.exists() && files_equal(&src, &wanted).unwrap_or(false) {
                return Ok((wanted, true));
            }
            let dest = free_name(&dir, &item.new_name);
            if profile.import.verify {
                copy_verified(&src, &dest)?;
            } else {
                fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                fs::copy(&src, &dest).map_err(|e| e.to_string())?;
            }
            Ok((dest, profile.import.verify))
        })();
        match result {
            Ok((dest, same_as_source)) => {
                let hash = if same_as_source && !src_hash.is_empty() {
                    src_hash
                } else {
                    hash_file(&dest).unwrap_or_default()
                };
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
            Err(error) => report.failed.push(ImportFailure {
                src: item.src.clone(),
                error,
            }),
        }
    }
    book.put(&pending)?;
    report.folders = folders.into_iter().collect();
    progress(total, total, "");
    Ok(report)
}

#[tauri::command]
pub async fn workflow_import_run(
    items: Vec<ImportItem>,
    app_handle: AppHandle,
) -> Result<ImportReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let profile = load_config(&app_handle).active();
        let mut book = Book::open(&app_handle, &profile)?;
        run_import(&profile, &mut book, &items, &|current, total, name| {
            let _ = app_handle.emit(
                "workflow-progress",
                serde_json::json!({"phase":"import","current":current,"total":total,"name":name}),
            );
        })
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

    /// A card folder, an inbox and an import book in a temporary folder.
    struct Bench {
        _tmp: tempfile::TempDir,
        card: PathBuf,
        profile: Profile,
        book_file: PathBuf,
    }

    impl Bench {
        fn new() -> Bench {
            let tmp = tempfile::tempdir().unwrap();
            let card = tmp.path().join("karte").join("DCIM");
            fs::create_dir_all(&card).unwrap();
            let profile = Profile {
                inbox: tmp.path().join("eingang").to_string_lossy().to_string(),
                ..Default::default()
            };
            let book_file = tmp.path().join("importbuch.jsonl");
            Bench {
                _tmp: tmp,
                card,
                profile,
                book_file,
            }
        }

        fn shoot(&self, name: &str, content: &str) {
            fs::write(self.card.join(name), content).unwrap();
        }

        /// A fresh book from disk, like after a restart of the program.
        fn book(&self) -> Book {
            Book::open_file(self.book_file.clone())
        }

        fn preview(&self) -> Vec<ImportItem> {
            preview_list(
                &self.profile,
                &self.book(),
                &self.card.to_string_lossy(),
                &|_, _| {},
            )
            .unwrap()
            .items
        }

        /// Imports what the list has ticked, like the second click does.
        fn import_ticked(&self) -> ImportReport {
            let ticked: Vec<ImportItem> =
                self.preview().into_iter().filter(|i| i.selected).collect();
            run_import(&self.profile, &mut self.book(), &ticked, &|_, _, _| {}).unwrap()
        }

        fn inbox_files(&self) -> Vec<String> {
            let mut names: Vec<String> = walkdir::WalkDir::new(&self.profile.inbox)
                .into_iter()
                .filter_map(|e| e.ok())
                .filter(|e| e.file_type().is_file())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect();
            names.sort();
            names
        }
    }

    #[test]
    fn second_import_of_the_same_card_copies_nothing() {
        let b = Bench::new();
        b.shoot("P1040001.JPG", "bild eins");
        b.shoot("P1040001.RW2", "roh eins");
        b.shoot("P1040002.JPG", "bild zwei");
        let first = b.import_ticked();
        assert_eq!(
            (first.copied, first.duplicates, first.failed.len()),
            (3, 0, 0)
        );
        assert_eq!(b.inbox_files().len(), 3);

        let again = b.preview();
        assert_eq!(again.len(), 3);
        assert!(again.iter().all(|i| i.status == "imported" && !i.selected));
        let second = b.import_ticked();
        assert_eq!((second.total, second.copied), (0, 0));
        assert_eq!(b.inbox_files().len(), 3);
    }

    #[test]
    fn only_new_shots_come_in_on_the_next_import() {
        let b = Bench::new();
        b.shoot("P1040001.JPG", "bild eins");
        b.import_ticked();
        b.shoot("P1040002.JPG", "bild zwei");
        let list = b.preview();
        let ticked: Vec<&str> = list
            .iter()
            .filter(|i| i.selected)
            .map(|i| i.old_name.as_str())
            .collect();
        assert_eq!(ticked, ["P1040002.JPG"]);
        assert_eq!(b.import_ticked().copied, 1);
        assert_eq!(b.inbox_files().len(), 2);
    }

    #[test]
    fn renamed_file_with_known_content_is_not_stored_again() {
        let b = Bench::new();
        b.shoot("P1040001.JPG", "bild eins");
        b.import_ticked();
        fs::rename(b.card.join("P1040001.JPG"), b.card.join("KOPIE.JPG")).unwrap();
        // the list cannot know it by name, the content check stops it
        assert_eq!(b.preview()[0].status, "new");
        let r = b.import_ticked();
        assert_eq!((r.copied, r.duplicates), (0, 1));
        assert_eq!(b.inbox_files().len(), 1);
    }

    #[test]
    fn two_files_with_the_same_content_in_one_run_give_one_image() {
        let b = Bench::new();
        b.shoot("A.JPG", "gleich");
        b.shoot("B.JPG", "gleich");
        let r = b.import_ticked();
        assert_eq!((r.copied, r.duplicates), (1, 1));
        assert_eq!(b.inbox_files().len(), 1);
    }

    #[test]
    fn image_moved_into_the_archive_still_counts_as_imported() {
        let b = Bench::new();
        b.shoot("P1040001.JPG", "bild eins");
        b.import_ticked();
        let book = b.book();
        let entry = book.entries.values().next().unwrap().clone();
        let archive = Path::new(&b.profile.inbox).with_file_name("archiv");
        fs::create_dir_all(&archive).unwrap();
        let moved = archive.join("umbenannt.JPG");
        fs::rename(&entry.path, &moved).unwrap();
        b.book()
            .moved(&entry.path, &moved.to_string_lossy(), EntryState::Active)
            .unwrap();
        assert!(b.inbox_files().is_empty());

        let list = b.preview();
        assert_eq!(list[0].status, "imported");
        assert!(!list[0].selected);
        assert_eq!(b.import_ticked().copied, 0);
        assert!(b.inbox_files().is_empty());
    }

    #[test]
    fn trashed_image_stays_out_unless_the_setting_allows_it() {
        let mut b = Bench::new();
        b.shoot("P1040001.JPG", "bild eins");
        b.import_ticked();
        let path = b.book().entries.values().next().unwrap().path.clone();
        b.book().moved(&path, &path, EntryState::Trashed).unwrap();

        let list = b.preview();
        assert_eq!(list[0].status, "trashed");
        assert!(!list[0].selected);

        b.profile.import.skip_trashed = false;
        assert!(b.preview()[0].selected);
    }

    #[test]
    fn interrupted_import_leaves_no_second_copy() {
        let b = Bench::new();
        b.shoot("P1040001.JPG", "bild eins");
        b.import_ticked();
        // the copy is in the inbox, but the book never got its line
        fs::remove_file(&b.book_file).unwrap();
        let r = b.import_ticked();
        assert_eq!((r.copied, r.failed.len()), (1, 0));
        assert_eq!(b.inbox_files().len(), 1);
        assert_eq!(b.book().entries.len(), 1);
        assert!(b.preview().iter().all(|i| i.status == "imported"));
    }

    #[test]
    fn ticking_a_known_image_by_hand_copies_it_again() {
        let b = Bench::new();
        b.shoot("P1040001.JPG", "bild eins");
        b.import_ticked();
        let path = b.book().entries.values().next().unwrap().path.clone();
        let elsewhere = Path::new(&path).with_file_name("woanders.JPG");
        fs::rename(&path, &elsewhere).unwrap();
        b.book()
            .moved(&path, &elsewhere.to_string_lossy(), EntryState::Active)
            .unwrap();
        let mut list = b.preview();
        list[0].selected = true;
        let r = run_import(&b.profile, &mut b.book(), &list, &|_, _, _| {}).unwrap();
        assert_eq!((r.copied, r.duplicates), (1, 0));
    }

    #[test]
    fn wildcards() {
        assert!(wildcard_match("P104*", "P1040001.RW2"));
        assert!(!wildcard_match("IMG*", "P1040001.RW2"));
        assert!(wildcard_match("0001", "P1040001.RW2"));
    }
}

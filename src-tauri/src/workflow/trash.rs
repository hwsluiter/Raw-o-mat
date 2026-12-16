//! Raw-o-mat trash: `<trash>\<YYYY>\<YYYY-MM>`. Files are moved, never deleted,
//! until "empty trash" removes what is older than the grace period. The moment
//! a file entered the trash is kept in a log inside the trash folder.

use super::config::{Profile, load_config};
use super::{date_from_name, free_name, move_file, now_ts, year_month};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use tauri::AppHandle;

const LOG_NAME: &str = "_rawomat_papierkorb.jsonl";

#[derive(Serialize, Deserialize)]
struct LogLine {
    path: String,
    at: i64,
}

pub fn trash_dir_for(profile: &Profile, file: &Path) -> PathBuf {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let (y, m) = date_from_name(&name).unwrap_or_else(|| year_month(file));
    let root = PathBuf::from(&profile.trash_root);
    if y.is_empty() {
        root.join("_ohne_Datum")
    } else {
        root.join(&y).join(profile.month_folder(&y, &m))
    }
}

/// `name` with the number free_name would add: `P1.RW2` -> `P1_2.RW2` (1 = unchanged).
fn numbered(name: &str, n: usize) -> String {
    if n < 2 {
        return name.to_string();
    }
    match name.find('.') {
        Some(i) => format!("{}_{n}{}", &name[..i], &name[i..]),
        None => format!("{name}_{n}"),
    }
}

/// Moves files that belong together (image, partner, sidecars) into the trash folder
/// under one common number, so `P1_2.RW2` keeps its `P1_2.RW2.rrdata` and can be
/// fetched back by hand. Returns the outcome per file in the order given. Work out the
/// folder once with `trash_dir_for` while the image still exists and its date can be read.
pub fn group_to_trash(
    profile: &Profile,
    files: &[PathBuf],
    dir: &Path,
) -> Vec<Result<PathBuf, String>> {
    let names: Vec<String> = files
        .iter()
        .map(|f| {
            f.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string()
        })
        .collect();
    let mut n = 1;
    while names
        .iter()
        .any(|name| dir.join(numbered(name, n)).exists())
    {
        n += 1;
    }
    files
        .iter()
        .zip(&names)
        .map(|(file, name)| {
            // two files of the group with the same name: fall back to a free name
            let dest = free_name(dir, &numbered(name, n));
            move_file(file, &dest)?;
            log(profile, &dest);
            Ok(dest)
        })
        .collect()
}

fn log(profile: &Profile, path: &Path) {
    log_many(profile, std::slice::from_ref(&path.to_path_buf()));
}

fn log_many(profile: &Profile, paths: &[PathBuf]) {
    if paths.is_empty() {
        return;
    }
    let log_path = PathBuf::from(&profile.trash_root).join(LOG_NAME);
    if let Ok(mut f) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)
    {
        let at = now_ts();
        let mut buf = String::new();
        for path in paths {
            buf.push_str(
                &serde_json::to_string(&LogLine {
                    path: path.to_string_lossy().to_string(),
                    at,
                })
                .unwrap_or_default(),
            );
            buf.push('\n');
        }
        let _ = f.write_all(buf.as_bytes());
    }
}

/// A file is expired when the trash log says it entered the trash before `limit`.
/// Files the log does not know (put there by hand or by an older script) are
/// never expired: their grace period starts when Raw-o-mat first sees them.
/// The file date is no help here, a moved photo keeps its old date.
fn is_expired(logged_at: Option<i64>, limit: i64) -> bool {
    logged_at.is_some_and(|at| at < limit)
}

fn trashed_times(profile: &Profile) -> HashMap<String, i64> {
    let log_path = PathBuf::from(&profile.trash_root).join(LOG_NAME);
    let mut map = HashMap::new();
    if let Ok(c) = fs::read_to_string(log_path) {
        for l in c.lines() {
            if let Ok(e) = serde_json::from_str::<LogLine>(l) {
                map.insert(e.path.to_lowercase(), e.at);
            }
        }
    }
    map
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TrashInfo {
    pub root: String,
    pub days: u32,
    pub total_files: usize,
    pub total_bytes: u64,
    pub expired_files: usize,
    pub expired_bytes: u64,
}

fn expired_files(profile: &Profile) -> (TrashInfo, Vec<PathBuf>) {
    let root = PathBuf::from(&profile.trash_root);
    let times = trashed_times(profile);
    let limit = now_ts() - profile.trash_days as i64 * 86_400;
    let mut info = TrashInfo {
        root: profile.trash_root.clone(),
        days: profile.trash_days,
        ..Default::default()
    };
    let mut expired = Vec::new();
    let mut unknown = Vec::new();
    if !root.exists() {
        return (info, expired);
    }
    for e in walkdir::WalkDir::new(&root)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if !e.file_type().is_file() || e.file_name().to_string_lossy() == LOG_NAME {
            continue;
        }
        let size = e.metadata().map(|m| m.len()).unwrap_or(0);
        info.total_files += 1;
        info.total_bytes += size;
        let logged_at = times
            .get(&e.path().to_string_lossy().to_lowercase())
            .copied();
        if logged_at.is_none() {
            unknown.push(e.path().to_path_buf());
        }
        if is_expired(logged_at, limit) {
            info.expired_files += 1;
            info.expired_bytes += size;
            expired.push(e.into_path());
        }
    }
    log_many(profile, &unknown);
    (info, expired)
}

#[tauri::command]
pub async fn workflow_trash_info(app_handle: AppHandle) -> Result<TrashInfo, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let profile = load_config(&app_handle).active();
        Ok(expired_files(&profile).0)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Deletes for good what is older than the grace period. Returns the info of what was removed.
#[tauri::command]
pub async fn workflow_trash_empty(app_handle: AppHandle) -> Result<TrashInfo, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let profile = load_config(&app_handle).active();
        let (info, files) = expired_files(&profile);
        let mut book = super::book::Book::open(&app_handle, &profile)?;
        let mut gone = Vec::new();
        for f in &files {
            if fs::remove_file(f).is_ok()
                && let Some(mut e) = book.get(&f.to_string_lossy()).cloned()
            {
                e.state = super::book::EntryState::Gone;
                gone.push(e);
            }
        }
        book.put(&gone)?;
        // remove empty month folders
        let root = PathBuf::from(&profile.trash_root);
        let mut dirs: Vec<PathBuf> = walkdir::WalkDir::new(&root)
            .min_depth(1)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_dir())
            .map(|e| e.into_path())
            .collect();
        dirs.sort_by_key(|d| std::cmp::Reverse(d.components().count()));
        for d in dirs {
            let _ = fs::remove_dir(d);
        }
        Ok(info)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_group_keeps_one_number_in_the_trash() {
        let tmp = tempfile::tempdir().unwrap();
        let profile = Profile {
            trash_root: tmp.path().join("papierkorb").to_string_lossy().to_string(),
            ..Default::default()
        };
        let dir = tmp.path().join("papierkorb").join("2026").join("2026-12");
        fs::create_dir_all(&dir).unwrap();
        // an older image of the same name is in the trash already, its edit file is not
        fs::write(dir.join("P1.DNG"), "alt").unwrap();
        fs::write(dir.join("P1_2.DNG.rrdata"), "fremd").unwrap();
        let inbox = tmp.path().join("eingang");
        fs::create_dir_all(&inbox).unwrap();
        let files = [inbox.join("P1.DNG"), inbox.join("P1.DNG.rrdata")];
        for f in &files {
            fs::write(f, "neu").unwrap();
        }
        let moved: Vec<PathBuf> = group_to_trash(&profile, &files, &dir)
            .into_iter()
            .map(|r| r.unwrap())
            .collect();
        assert_eq!(moved, [dir.join("P1_3.DNG"), dir.join("P1_3.DNG.rrdata")]);
        assert_eq!(fs::read_to_string(dir.join("P1.DNG")).unwrap(), "alt");
    }

    #[test]
    fn only_logged_files_expire() {
        assert!(is_expired(Some(100), 200));
        assert!(!is_expired(Some(300), 200));
        // unknown to the log: never deleted, whatever the file date says
        assert!(!is_expired(None, 200));
    }
}

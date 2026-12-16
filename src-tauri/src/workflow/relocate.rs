//! Move ("Umzug"): copies rated groups from the open folder to their targets
//! following the rule table, then puts the originals into the trash.

use super::book::{Book, Entry, EntryState, read_facts};
use super::config::{Dest, Profile, load_config};
use super::filing::filing_of;
use super::inventory::{area_of, under};
use super::trash::{group_to_trash, trash_dir_for};
use super::{
    Group, Kind, copy_verified, files_equal, free_name, hash_file, now_ts, scan_folder, year_month,
};
use crate::library::sidecars::parse_virtual_path;
use crate::metadata::sidecar::{ImageFlag, load_primary_metadata, update_primary_metadata};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct MoveRequest {
    pub folder: String,
    /// Selected image paths; empty = whole folder.
    pub paths: Vec<String>,
    /// Event name -> existing folder chosen by the user.
    pub event_targets: HashMap<String, String>,
    /// Both the source copy and the archive copy of an image are edited:
    /// "take" = the edit of the source wins, "keep" = the archive edit stays,
    /// anything else = ask (the group stays where it is and is reported).
    pub edit_choice: String,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlanLine {
    pub target: String,
    pub label: String,
    pub groups: usize,
    pub files: usize,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct EventConflict {
    pub name: String,
    pub planned: String,
    pub existing: Vec<String>,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct MovePlan {
    pub lines: Vec<PlanLine>,
    pub trash_groups: usize,
    pub trash_files: usize,
    pub unrated: usize,
    pub foreign: Vec<String>,
    pub event_conflicts: Vec<EventConflict>,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct MoveResult {
    pub groups_done: usize,
    pub files_copied: usize,
    pub collisions: Vec<String>,
    pub renamed: Vec<String>,
    pub final_replaced: Vec<String>,
    pub promoted: Vec<String>,
    pub already_archived: usize,
    /// Archive copies that took over the edit of their source copy.
    pub edits_taken: Vec<String>,
    /// Images edited in the source and in the archive: waiting for a decision.
    pub edit_conflicts: Vec<String>,
    pub errors: Vec<String>,
    pub trashed_files: usize,
    pub unrated: usize,
    pub foreign: Vec<String>,
}

#[derive(Clone, Debug)]
struct FileAction {
    src: PathBuf,
    /// None = trash only
    dir: Option<PathBuf>,
    dest_kind: Dest,
    sidecars: Vec<PathBuf>,
}

#[derive(Clone, Debug)]
struct GroupPlan {
    rating: i8,
    actions: Vec<FileAction>,
    /// all original files of the group (go to trash when everything is copied)
    originals: Vec<PathBuf>,
}

/// Reads `xmp:Rating` (attribute or element form) from XMP text. Kept here
/// so the workflow does not depend on upstream's XMP internals.
fn extract_xmp_rating(content: &str) -> Option<i8> {
    for (open, close) in [("xmp:Rating=\"", '"'), ("<xmp:Rating>", '<')] {
        if let Some(idx) = content.find(open) {
            let start = idx + open.len();
            let end = content[start..].find(close).map(|i| start + i)?;
            return content[start..end].trim().parse().ok();
        }
    }
    None
}

fn xmp_rating(path: &Path) -> Option<i8> {
    crate::metadata::xmp::associated_xmp_paths(path)
        .into_iter()
        .find_map(|xmp| extract_xmp_rating(&fs::read_to_string(xmp).ok()?))
}

/// Highest rating of the group; -1 = rejected (only if no file has stars).
pub fn group_rating(g: &Group) -> i8 {
    let mut best: i8 = 0;
    let mut rejected = false;
    for m in &g.members {
        let meta = load_primary_metadata(&m.path);
        best = best.max(meta.meta.rating as i8);
        if meta.meta.flag == Some(ImageFlag::Reject) {
            rejected = true;
        }
        match xmp_rating(&m.path) {
            Some(-1) => rejected = true,
            Some(r) if r > 0 => best = best.max(r.min(5)),
            _ => {}
        }
    }
    if best > 0 {
        best
    } else if rejected {
        -1
    } else {
        0
    }
}

fn rating_of_file(path: &Path) -> i8 {
    let meta = load_primary_metadata(path);
    let mut r = meta.meta.rating as i8;
    if let Some(x) = xmp_rating(path)
        && x > r
    {
        r = x.min(5);
    }
    r
}

struct Bases {
    base: PathBuf,
    folder_name: String,
}

fn sub_dir(p: &Profile, b: &Bases, d: Dest) -> Option<PathBuf> {
    let on = &b.folder_name;
    match d {
        Dest::Main => Some(b.base.clone()),
        Dest::Backlog => Some(b.base.join(format!("{on} {}", p.backlog_name))),
        Dest::Final => Some(b.base.join(format!("{on} {}", p.final_name))),
        Dest::FinalRaw => Some(b.base.join(format!("{on} {}", p.final_raw_name))),
        Dest::Trash | Dest::Stay => None,
    }
}

fn find_event_folders(p: &Profile, name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let suffix = format!("-{}", name).to_lowercase();
    if let Ok(years) = fs::read_dir(&p.archive_root) {
        for y in years.filter_map(|e| e.ok()).filter(|e| e.path().is_dir()) {
            if let Ok(months) = fs::read_dir(y.path()) {
                for m in months.filter_map(|e| e.ok()).filter(|e| e.path().is_dir()) {
                    if m.file_name()
                        .to_string_lossy()
                        .to_lowercase()
                        .ends_with(&suffix)
                    {
                        out.push(m.path().to_string_lossy().to_string());
                    }
                }
            }
        }
    }
    out
}

struct Planned {
    plan: MovePlan,
    groups: Vec<GroupPlan>,
}

fn build(profile: &Profile, req: &MoveRequest) -> Result<Planned, String> {
    let folder = PathBuf::from(&req.folder);
    let scan = scan_folder(&folder).map_err(|e| e.to_string())?;
    let wanted: HashSet<String> = req
        .paths
        .iter()
        .map(|p| {
            let (src, _) = parse_virtual_path(p);
            let name = src
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            super::stem_of(&name).to_lowercase()
        })
        .collect();
    let groups: Vec<Group> = scan
        .groups
        .into_iter()
        .filter(|g| wanted.is_empty() || wanted.contains(&g.stem.to_lowercase()))
        .collect();

    // filing + rating per group, event month = month of the first image
    struct Info {
        rating: i8,
        kind: String,
        name: String,
        ym: (String, String),
    }
    let infos: Vec<Info> = groups
        .iter()
        .map(|g| {
            let rating = group_rating(g);
            let mut kind = "S".to_string();
            let mut name = String::new();
            for m in &g.members {
                let f = filing_of(&m.path);
                if f.kind != "S" {
                    kind = f.kind;
                    name = f.name;
                    break;
                }
            }
            let ym = g
                .members
                .first()
                .map(|m| year_month(&m.path))
                .unwrap_or_default();
            Info {
                rating,
                kind,
                name,
                ym,
            }
        })
        .collect();
    let mut event_month: HashMap<String, (String, String)> = HashMap::new();
    for i in &infos {
        if i.kind == "E" && i.rating != 0 && !i.ym.0.is_empty() {
            let e = event_month.entry(i.name.clone()).or_insert(i.ym.clone());
            if i.ym < *e {
                *e = i.ym.clone();
            }
        }
    }

    let mut plan = MovePlan {
        foreign: scan
            .foreign
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect(),
        ..Default::default()
    };
    let mut conflicts: BTreeMap<String, EventConflict> = BTreeMap::new();
    let mut lines: BTreeMap<String, PlanLine> = BTreeMap::new();
    let mut out = Vec::new();

    for (g, info) in groups.iter().zip(infos.iter()) {
        if info.rating == 0 {
            plan.unrated += 1;
            continue;
        }
        let Some(rule) = profile.rule_for(info.rating) else {
            plan.unrated += 1;
            continue;
        };
        let bases = match info.kind.as_str() {
            "P" => {
                let base = profile.project_folder(&info.name);
                let folder_name = base
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                Bases { base, folder_name }
            }
            "E" => {
                let (y, m) = event_month
                    .get(&info.name)
                    .cloned()
                    .unwrap_or(info.ym.clone());
                // no date at all: keep such events together instead of building "--Name"
                let (folder_name, planned) = if y.is_empty() {
                    let n = format!("_ohne_Datum-{}", info.name);
                    (n.clone(), PathBuf::from(&profile.archive_root).join(&n))
                } else {
                    let n = format!("{}-{}", profile.month_folder(&y, &m), info.name);
                    (
                        n.clone(),
                        PathBuf::from(&profile.archive_root).join(&y).join(&n),
                    )
                };
                if let Some(chosen) = req.event_targets.get(&info.name).filter(|s| !s.is_empty()) {
                    let base = PathBuf::from(chosen);
                    let folder_name = base
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();
                    Bases { base, folder_name }
                } else {
                    if !planned.exists() && !conflicts.contains_key(&info.name) {
                        let existing = find_event_folders(profile, &info.name);
                        if !existing.is_empty() {
                            conflicts.insert(
                                info.name.clone(),
                                EventConflict {
                                    name: info.name.clone(),
                                    planned: planned.to_string_lossy().to_string(),
                                    existing,
                                },
                            );
                        }
                    }
                    Bases {
                        base: planned,
                        folder_name,
                    }
                }
            }
            _ => {
                let (y, m) = &info.ym;
                if y.is_empty() {
                    Bases {
                        base: PathBuf::from(&profile.archive_root).join("_ohne_Datum"),
                        folder_name: "_ohne_Datum".into(),
                    }
                } else {
                    let folder_name = profile.month_folder(y, m);
                    Bases {
                        base: PathBuf::from(&profile.archive_root)
                            .join(y)
                            .join(&folder_name),
                        folder_name,
                    }
                }
            }
        };

        let has_raw = g.has(Kind::Raw);
        let has_jpg = g.has(Kind::Jpg);
        let mut actions = Vec::new();
        let mut originals = Vec::new();
        let raw_index = g.members.iter().position(|m| m.kind == Kind::Raw);
        for (idx, m) in g.members.iter().enumerate() {
            let mut d = if m.kind == Kind::Raw {
                rule.raw
            } else {
                rule.jpg
            };
            if profile.missing_partner_to_main && d == Dest::Trash && info.rating > 0 {
                let partner_missing = if m.kind == Kind::Raw {
                    !has_jpg
                } else {
                    !has_raw
                };
                if partner_missing {
                    d = Dest::Main;
                }
            }
            let mut sidecars = m.sidecars.clone();
            if Some(idx) == raw_index.or(Some(0)) {
                sidecars.extend(g.loose.iter().cloned());
            }
            originals.push(m.path.clone());
            originals.extend(sidecars.iter().cloned());
            if d == Dest::Stay {
                continue;
            }
            let dir = sub_dir(profile, &bases, d);
            let files = 1 + sidecars.len();
            match &dir {
                Some(dir) => {
                    let key = dir.to_string_lossy().to_string();
                    let line = lines.entry(key.clone()).or_insert_with(|| PlanLine {
                        target: key,
                        label: format!("{:?}", d),
                        ..Default::default()
                    });
                    line.files += files;
                }
                None => plan.trash_files += files,
            }
            actions.push(FileAction {
                src: m.path.clone(),
                dir,
                dest_kind: d,
                sidecars,
            });
        }
        if !actions.is_empty() && actions.iter().all(|a| a.dir.is_none()) {
            plan.trash_groups += 1;
        }
        let mut counted = HashSet::new();
        for a in &actions {
            if let Some(dir) = &a.dir
                && counted.insert(dir.clone())
                && let Some(l) = lines.get_mut(&dir.to_string_lossy().to_string())
            {
                l.groups += 1;
            }
        }
        // keep files that stay (rule Stay) out of the trash list
        let staying: HashSet<PathBuf> = g
            .members
            .iter()
            .filter(|m| !actions.iter().any(|a| a.src == m.path))
            .flat_map(|m| std::iter::once(m.path.clone()).chain(m.sidecars.iter().cloned()))
            .collect();
        originals.retain(|p| !staying.contains(p));
        out.push(GroupPlan {
            rating: info.rating,
            actions,
            originals,
        });
    }
    plan.lines = lines.into_values().collect();
    plan.event_conflicts = conflicts.into_values().collect();
    Ok(Planned { plan, groups: out })
}

#[tauri::command]
pub async fn workflow_move_plan(
    request: MoveRequest,
    app_handle: AppHandle,
) -> Result<MovePlan, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let profile = load_config(&app_handle).active();
        build(&profile, &request).map(|p| p.plan)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn renamed_sidecar(sidecar: &Path, old_image: &Path, new_image: &Path, dir: &Path) -> PathBuf {
    let sc = sidecar
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let old = old_image
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let new = new_image
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let old_stem = super::stem_of(&old).to_string();
    let new_stem = super::stem_of(&new).to_string();
    // `get` instead of slicing: never panic on names with umlauts
    let rest_after = |prefix: &str| {
        sc.get(..prefix.len())
            .filter(|head| head.eq_ignore_ascii_case(prefix))
            .and_then(|_| sc.get(prefix.len()..))
            .map(str::to_string)
    };
    let name = if let Some(rest) = rest_after(&old) {
        format!("{new}{rest}")
    } else if let Some(rest) = rest_after(&old_stem) {
        format!("{new_stem}{rest}")
    } else {
        sc.clone()
    };
    dir.join(name)
}

fn sidecars_of(image: &Path) -> Vec<PathBuf> {
    let name = image
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    [".xmp", ".XMP", ".rrdata", ".rrexif"]
        .iter()
        .map(|s| image.with_file_name(format!("{name}{s}")))
        .filter(|p| p.exists())
        .collect()
}

/// All `.rrdata` files of an image: its own and those of its virtual copies
/// (`P1.RW2.rrdata`, `P1.RW2.a1b2c3.rrdata`).
fn edit_files_of(image: &Path) -> Vec<PathBuf> {
    let name = image
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    let Some(dir) = image.parent() else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            let n = p
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_lowercase();
            n.strip_prefix(name.as_str())
                .is_some_and(|rest| rest.starts_with('.') && rest.ends_with(".rrdata"))
        })
        .collect();
    files.sort();
    files
}

/// True when the file holds develop settings, not only a rating or a flag.
fn holds_edit(rrdata: &Path) -> bool {
    fs::read_to_string(rrdata)
        .ok()
        .and_then(|c| serde_json::from_str::<serde_json::Value>(&c).ok())
        .and_then(|v| v.get("adjustments").map(|a| !a.is_null()))
        .unwrap_or(false)
}

#[derive(Debug, PartialEq, Eq)]
enum EditOutcome {
    /// the source copy is not edited
    Nothing,
    /// the archive copy now carries the edit of the source copy
    Taken,
    /// both are edited and the archive edit stays
    Kept,
    /// both are edited and nobody decided yet
    Ask,
}

/// The image `src` is already in the archive as `archived` (same content). An edit made
/// on `src` must not get lost with it: it goes over to the archive copy. An edit the
/// archive copy already has is only replaced on request and then lands in the trash.
fn carry_edit(
    profile: &Profile,
    src: &Path,
    archived: &Path,
    choice: &str,
) -> Result<EditOutcome, String> {
    let src_files = edit_files_of(src);
    if !src_files.iter().any(|f| holds_edit(f)) {
        return Ok(EditOutcome::Nothing);
    }
    let old_files = edit_files_of(archived);
    if old_files.iter().any(|f| holds_edit(f)) {
        match choice {
            "take" => {}
            "keep" => return Ok(EditOutcome::Kept),
            _ => return Ok(EditOutcome::Ask),
        }
    }
    let Some(dir) = archived.parent() else {
        return Ok(EditOutcome::Nothing);
    };
    // the archive copy keeps the better rating and never gets a reject flag
    let rating = rating_of_file(archived).max(rating_of_file(src)).max(0) as u8;
    let trash_dir = trash_dir_for(profile, archived);
    for r in group_to_trash(profile, &old_files, &trash_dir) {
        r?;
    }
    for f in &src_files {
        copy_verified(f, &renamed_sidecar(f, src, archived, dir))?;
    }
    update_primary_metadata(archived, true, |m| {
        m.meta.rating = rating;
        if m.meta.flag == Some(ImageFlag::Reject) {
            m.meta.flag = None;
        }
    })
    .map_err(|e| e.to_string())?;
    Ok(EditOutcome::Taken)
}

fn mtime(p: &Path) -> i64 {
    fs::metadata(p)
        .and_then(|m| m.modified())
        .map(|t| chrono::DateTime::<chrono::Utc>::from(t).timestamp())
        .unwrap_or(0)
}

#[tauri::command]
pub async fn workflow_move_run(
    request: MoveRequest,
    app_handle: AppHandle,
) -> Result<MoveResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let profile = load_config(&app_handle).active();
        let planned = build(&profile, &request)?;
        let mut book = Book::open(&app_handle, &profile)?;
        let hash_paths: HashMap<String, Vec<String>> = book
            .hash_index()
            .into_iter()
            .map(|(h, v)| {
                (
                    h.to_string(),
                    v.iter()
                        .filter(|e| e.state == EntryState::Active)
                        .map(|e| e.path.clone())
                        .collect(),
                )
            })
            .collect();
        let mut res = MoveResult {
            unrated: planned.plan.unrated,
            foreign: planned.plan.foreign.clone(),
            ..Default::default()
        };
        let total = planned.groups.len();
        let source_folder = PathBuf::from(&request.folder);

        for (gi, g) in planned.groups.iter().enumerate() {
            let _ = app_handle.emit(
                "workflow-progress",
                serde_json::json!({"phase":"move","current":gi,"total":total}),
            );
            let mut ok = true;
            // an open question about two edits: the group waits where it is
            let mut hold = false;
            let mut new_entries: Vec<Entry> = Vec::new();
            for a in &g.actions {
                let Some(dir) = &a.dir else { continue };
                let name = a
                    .src
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                let src_str = a.src.to_string_lossy().to_string();
                let src_hash = hash_file(&a.src).unwrap_or_default();

                // already in the archive somewhere else? (promotion / no demotion)
                if let Some(paths) = hash_paths.get(&src_hash) {
                    // Time archive and every project are separate areas: the same image
                    // may live in a project and in the time archive (and in several projects).
                    let target_area = area_of(&profile, &dir.to_string_lossy());
                    let archived: Vec<&String> = paths
                        .iter()
                        .filter(|p| {
                            let pp = Path::new(p);
                            pp.exists()
                                && pp.parent() != Some(source_folder.as_path())
                                && !under(p, &profile.trash_root)
                                && !under(p, &profile.inbox)
                                && area_of(&profile, p) == target_area
                                // the book may be out of date: trust only what is really identical
                                && files_equal(&a.src, pp).unwrap_or(false)
                        })
                        .collect();
                    if let Some(existing) = archived.first() {
                        let existing = PathBuf::from(existing);
                        if existing.parent() != Some(dir.as_path()) {
                            match carry_edit(&profile, &a.src, &existing, &request.edit_choice) {
                                Ok(EditOutcome::Taken) => {
                                    res.edits_taken.push(existing.to_string_lossy().to_string())
                                }
                                Ok(EditOutcome::Ask) => {
                                    res.edit_conflicts.push(name.clone());
                                    hold = true;
                                    continue;
                                }
                                Ok(_) => {}
                                Err(e) => {
                                    res.errors.push(e);
                                    ok = false;
                                    continue;
                                }
                            }
                        }
                        if existing.parent() == Some(dir.as_path()) {
                            // same place: handled as collision below
                        } else if g.rating > rating_of_file(&existing) {
                            let dest =
                                free_name(dir, &existing.file_name().unwrap().to_string_lossy());
                            let mut side = sidecars_of(&existing);
                            // edits of virtual copies move along with their image
                            for f in edit_files_of(&existing) {
                                if !side.contains(&f) {
                                    side.push(f);
                                }
                            }
                            match super::move_file(&existing, &dest) {
                                Ok(()) => {
                                    for s in side {
                                        let sd = renamed_sidecar(&s, &existing, &dest, dir);
                                        let _ = super::move_file(&s, &sd);
                                    }
                                    let r = g.rating.max(0) as u8;
                                    let _ = update_primary_metadata(&dest, true, |m| m.meta.rating = r);
                                    let _ = book.moved(
                                        &existing.to_string_lossy(),
                                        &dest.to_string_lossy(),
                                        EntryState::Active,
                                    );
                                    res.promoted.push(format!(
                                        "{} -> {}",
                                        existing.display(),
                                        dest.display()
                                    ));
                                }
                                Err(e) => {
                                    res.errors.push(e);
                                    ok = false;
                                }
                            }
                            continue;
                        } else {
                            res.already_archived += 1;
                            continue;
                        }
                    }
                }

                let mut target = dir.join(&name);
                if target.exists() {
                    let same = files_equal(&a.src, &target).unwrap_or(false);
                    let is_final = matches!(a.dest_kind, Dest::Final | Dest::FinalRaw);
                    if same {
                        match carry_edit(&profile, &a.src, &target, &request.edit_choice) {
                            Ok(EditOutcome::Taken) => {
                                res.edits_taken.push(target.to_string_lossy().to_string())
                            }
                            Ok(EditOutcome::Ask) => {
                                res.edit_conflicts.push(name.clone());
                                hold = true;
                                continue;
                            }
                            Ok(_) => {}
                            Err(e) => {
                                res.errors.push(e);
                                ok = false;
                                continue;
                            }
                        }
                        res.collisions.push(target.to_string_lossy().to_string());
                        continue;
                    } else if is_final {
                        if mtime(&a.src) > mtime(&target) {
                            let mut moved_ok = true;
                            let trash_dir = trash_dir_for(&profile, &target);
                            let loser: Vec<PathBuf> = std::iter::once(target.clone())
                                .chain(sidecars_of(&target))
                                .collect();
                            for r in group_to_trash(&profile, &loser, &trash_dir) {
                                if let Err(e) = r {
                                    res.errors.push(e);
                                    moved_ok = false;
                                }
                            }
                            if !moved_ok {
                                ok = false;
                                continue;
                            }
                            res.final_replaced
                                .push(target.to_string_lossy().to_string());
                        } else {
                            res.final_replaced.push(format!(
                                "{} (vorhandene Datei ist neuer, behalten)",
                                target.display()
                            ));
                            continue;
                        }
                    } else {
                        target = free_name(dir, &name);
                        res.renamed.push(target.to_string_lossy().to_string());
                    }
                }
                match copy_verified(&a.src, &target) {
                    Ok(()) => {
                        res.files_copied += 1;
                        let mut entry = book.get(&src_str).cloned().unwrap_or_else(|| {
                            let (captured, camera, serial) = read_facts(&a.src);
                            Entry {
                                captured,
                                camera,
                                serial,
                                orig_name: name.clone(),
                                size: fs::metadata(&a.src).map(|m| m.len()).unwrap_or(0),
                                imported_at: now_ts(),
                                ..Default::default()
                            }
                        });
                        entry.path = target.to_string_lossy().to_string();
                        entry.hash = src_hash.clone();
                        entry.state = EntryState::Active;
                        new_entries.push(entry);
                    }
                    Err(e) => {
                        res.errors.push(e);
                        ok = false;
                        continue;
                    }
                }
                for s in &a.sidecars {
                    let sd = renamed_sidecar(s, &a.src, &target, dir);
                    if sd.exists() {
                        let _ = fs::remove_file(&sd);
                    }
                    if let Err(e) = copy_verified(s, &sd) {
                        res.errors.push(e);
                        ok = false;
                    }
                }
                // the archived copy carries the group's rating, never a reject flag
                if g.rating > 0 {
                    let r = g.rating as u8;
                    let _ = update_primary_metadata(&target, true, |m| {
                        m.meta.rating = r;
                        if m.meta.flag == Some(ImageFlag::Reject) {
                            m.meta.flag = None;
                        }
                    });
                }
            }
            book.put(&new_entries)?;
            if !ok || hold {
                // copy errors or an open question: originals stay in the inbox
                continue;
            }
            res.groups_done += 1;
            // one trash folder for the whole group, worked out while the image still exists
            let Some(trash_dir) = g.originals.first().map(|f| trash_dir_for(&profile, f)) else {
                continue;
            };
            let leaving: Vec<PathBuf> =
                g.originals.iter().filter(|f| f.exists()).cloned().collect();
            let outcomes = group_to_trash(&profile, &leaving, &trash_dir);
            for (f, outcome) in leaving.iter().zip(outcomes) {
                match outcome {
                    Ok(dest) => {
                        res.trashed_files += 1;
                        let _ = book.moved(
                            &f.to_string_lossy(),
                            &dest.to_string_lossy(),
                            EntryState::Trashed,
                        );
                    }
                    Err(e) => res.errors.push(e),
                }
            }
        }
        let _ = app_handle.emit(
            "workflow-progress",
            serde_json::json!({"phase":"move","current":total,"total":total}),
        );
        Ok(res)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    const EDIT_A: &str = r#"{"version":1,"rating":3,"adjustments":{"exposure":0.5}}"#;
    const EDIT_B: &str = r#"{"version":1,"rating":4,"adjustments":{"exposure":-1.0}}"#;
    const ONLY_RATING: &str = r#"{"version":1,"rating":2,"adjustments":null}"#;

    /// One image in the inbox and the same image in the archive under another name.
    struct Twins {
        _tmp: tempfile::TempDir,
        profile: Profile,
        inbox: PathBuf,
        archived: PathBuf,
    }

    fn twins() -> Twins {
        let tmp = tempfile::tempdir().unwrap();
        let profile = Profile {
            inbox: tmp.path().join("eingang").to_string_lossy().to_string(),
            archive_root: tmp.path().join("archiv").to_string_lossy().to_string(),
            trash_root: tmp.path().join("papierkorb").to_string_lossy().to_string(),
            ..Default::default()
        };
        let inbox = tmp.path().join("eingang").join("2026-12-07_P1.RW2");
        let archived = tmp.path().join("archiv").join("2026-12-07_P1_2.RW2");
        for f in [&inbox, &archived] {
            fs::create_dir_all(f.parent().unwrap()).unwrap();
            fs::write(f, "rohdaten").unwrap();
        }
        Twins {
            _tmp: tmp,
            profile,
            inbox,
            archived,
        }
    }

    fn beside(image: &Path, suffix: &str) -> PathBuf {
        let name = image.file_name().unwrap().to_string_lossy().to_string();
        image.with_file_name(format!("{name}{suffix}"))
    }

    fn adjustments(rrdata: &Path) -> serde_json::Value {
        let v: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(rrdata).unwrap()).unwrap();
        v["adjustments"].clone()
    }

    #[test]
    fn edit_of_the_inbox_copy_goes_to_the_archive_copy() {
        let t = twins();
        fs::write(beside(&t.inbox, ".rrdata"), EDIT_A).unwrap();
        fs::write(beside(&t.inbox, ".a1b2c3.rrdata"), EDIT_B).unwrap();
        fs::write(beside(&t.archived, ".rrdata"), ONLY_RATING).unwrap();

        let r = carry_edit(&t.profile, &t.inbox, &t.archived, "").unwrap();
        assert_eq!(r, EditOutcome::Taken);
        let main = beside(&t.archived, ".rrdata");
        assert_eq!(adjustments(&main)["exposure"], 0.5);
        // the virtual copy came along under the name of the archive copy
        assert_eq!(
            adjustments(&beside(&t.archived, ".a1b2c3.rrdata"))["exposure"],
            -1.0
        );
        // the better rating stays
        assert_eq!(rating_of_file(&t.archived), 3);
        // the inbox copy is untouched, it goes to the trash with its group afterwards
        assert!(beside(&t.inbox, ".rrdata").exists());
    }

    #[test]
    fn two_edits_wait_for_a_decision() {
        let t = twins();
        fs::write(beside(&t.inbox, ".rrdata"), EDIT_A).unwrap();
        fs::write(beside(&t.archived, ".rrdata"), EDIT_B).unwrap();

        let r = carry_edit(&t.profile, &t.inbox, &t.archived, "").unwrap();
        assert_eq!(r, EditOutcome::Ask);
        assert_eq!(
            adjustments(&beside(&t.archived, ".rrdata"))["exposure"],
            -1.0
        );

        let r = carry_edit(&t.profile, &t.inbox, &t.archived, "keep").unwrap();
        assert_eq!(r, EditOutcome::Kept);
        assert_eq!(
            adjustments(&beside(&t.archived, ".rrdata"))["exposure"],
            -1.0
        );

        let r = carry_edit(&t.profile, &t.inbox, &t.archived, "take").unwrap();
        assert_eq!(r, EditOutcome::Taken);
        assert_eq!(
            adjustments(&beside(&t.archived, ".rrdata"))["exposure"],
            0.5
        );
        assert_eq!(rating_of_file(&t.archived), 4);
        // the replaced archive edit is in the trash, not gone
        let in_trash: Vec<PathBuf> = walkdir::WalkDir::new(&t.profile.trash_root)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .map(|e| e.into_path())
            // besides the edit the trash keeps its own log
            .filter(|p| p.extension().is_some_and(|x| x == "rrdata"))
            .collect();
        assert_eq!(in_trash.len(), 1);
        assert_eq!(adjustments(&in_trash[0])["exposure"], -1.0);
    }

    #[test]
    fn a_rating_alone_is_no_edit() {
        let t = twins();
        fs::write(beside(&t.inbox, ".rrdata"), ONLY_RATING).unwrap();
        fs::write(beside(&t.archived, ".rrdata"), EDIT_B).unwrap();
        let r = carry_edit(&t.profile, &t.inbox, &t.archived, "take").unwrap();
        assert_eq!(r, EditOutcome::Nothing);
        assert_eq!(
            adjustments(&beside(&t.archived, ".rrdata"))["exposure"],
            -1.0
        );
    }

    #[test]
    fn sidecar_rename() {
        // file names only, so the test also runs where `\\` is no path separator
        let d = Path::new("ziel");
        let r = renamed_sidecar(
            Path::new("P1.RW2.xmp"),
            Path::new("P1.RW2"),
            Path::new("P1_2.RW2"),
            d,
        );
        assert_eq!(r, d.join("P1_2.RW2.xmp"));
        let r = renamed_sidecar(
            Path::new("P1.xmp"),
            Path::new("P1.RW2"),
            Path::new("P1_2.RW2"),
            d,
        );
        assert_eq!(r, d.join("P1_2.xmp"));
        let r = renamed_sidecar(
            Path::new("P1.RW2.a1b2c3.rrdata"),
            Path::new("P1.RW2"),
            Path::new("P1_2.RW2"),
            d,
        );
        assert_eq!(r, d.join("P1_2.RW2.a1b2c3.rrdata"));
        // umlauts and a sidecar that does not share the name must not panic
        let r = renamed_sidecar(
            Path::new("Zürich.RW2.xmp"),
            Path::new("Zürich.RW2"),
            Path::new("Zürich_2.RW2"),
            d,
        );
        assert_eq!(r, d.join("Zürich_2.RW2.xmp"));
        let r = renamed_sidecar(
            Path::new("ä.xmp"),
            Path::new("Zürich.RW2"),
            Path::new("Zürich.RW2"),
            d,
        );
        assert_eq!(r, d.join("ä.xmp"));
    }
}

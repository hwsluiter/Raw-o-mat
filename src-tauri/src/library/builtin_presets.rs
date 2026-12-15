//! Raw-o-mat: looks that ship with the app. Kept in its own file so that the
//! upstream preset code only needs a single call in `load_presets`.

use std::fs;
use std::path::Path;

use serde_json::Value;
use tauri::{AppHandle, Manager};

use super::presets::{Preset, PresetFile, PresetFolder, PresetItem};
use crate::library::file_ops::write_file_atomic;

/// Called from `load_presets`: writes the effect LUTs and adds new built-in looks.
pub fn seed(app_handle: &AppHandle, presets_path: &Path, presets: &mut Vec<PresetItem>) {
    let luts_dir = effect_luts_dir(app_handle);
    if let Some(dir) = &luts_dir
        && let Err(e) = crate::library::effect_luts::ensure_effect_luts(dir)
    {
        log::warn!("Failed to write effect LUTs: {}", e);
    }
    seed_builtin_presets(presets_path, presets, luts_dir.as_deref());
}

/// The user's LUT folder, where the generated effect LUTs live.
fn effect_luts_dir(app_handle: &AppHandle) -> Option<std::path::PathBuf> {
    let data_dir = app_handle.path().app_data_dir().ok()?;
    let dir = crate::adjustments::lut_processing::get_luts_dir(&data_dir).ok()?;
    let text = dir.to_string_lossy();
    Some(std::path::PathBuf::from(
        text.strip_prefix(r"\\?\").unwrap_or(&text).to_string(),
    ))
}

/// Built-in presets name an effect LUT as `effect-lut:<file>`; the real path
/// depends on the computer. Presets whose LUT cannot be placed are left out,
/// so they are offered again once the folder is available.
fn resolve_effect_luts(builtin: &mut [PresetItem], luts_dir: Option<&Path>) {
    use crate::library::effect_luts::EFFECT_LUT_PREFIX;
    for item in builtin.iter_mut() {
        let PresetItem::Folder(folder) = item else {
            continue;
        };
        folder.children.retain_mut(|child| {
            let Some(file) = child
                .adjustments
                .get("lutPath")
                .and_then(|v| v.as_str())
                .and_then(|p| p.strip_prefix(EFFECT_LUT_PREFIX))
                .map(str::to_string)
            else {
                return true;
            };
            let Some(dir) = luts_dir else {
                return false;
            };
            child.adjustments["lutPath"] =
                Value::String(dir.join(&file).to_string_lossy().into_owned());
            true
        });
    }
}

// Raw-o-mat: looks that ship with the app (same format as an exported
// .rrpreset, so the file can also be imported by hand).
const BUILTIN_PRESETS_JSON: &str = include_str!("builtin_presets.rrpreset");
const BUILTIN_SEEDED_FILE: &str = "builtin_seeded.json";
/// Raise when the values of shipped looks change. On the next start every built-in
/// look the user still has is updated once; looks the user deleted stay deleted.
const BUILTIN_REVISION: &str = "@revision:2";

fn find_preset_mut<'a>(items: &'a mut [PresetItem], id: &str) -> Option<&'a mut Preset> {
    items.iter_mut().find_map(|item| match item {
        PresetItem::Preset(p) if p.id == id => Some(p),
        PresetItem::Folder(f) => f.children.iter_mut().find(|p| p.id == id),
        _ => None,
    })
}

/// Adds every built-in preset that was never offered before and returns true
/// when `presets` changed. Ids already listed in `seeded` are skipped, so a
/// look the user deleted or edited is never brought back or overwritten.
fn merge_builtin_presets(
    presets: &mut Vec<PresetItem>,
    seeded: &mut Vec<String>,
    builtin: Vec<PresetItem>,
) -> bool {
    let mut changed = false;
    if !seeded.iter().any(|s| s == BUILTIN_REVISION) {
        for item in &builtin {
            let PresetItem::Folder(folder) = item else {
                continue;
            };
            for child in folder.children.iter().filter(|c| seeded.contains(&c.id)) {
                if let Some(existing) = find_preset_mut(presets, &child.id) {
                    existing.adjustments = child.adjustments.clone();
                }
            }
        }
        seeded.push(BUILTIN_REVISION.to_string());
        changed = true;
    }
    for item in builtin {
        let PresetItem::Folder(builtin_folder) = item else {
            continue;
        };
        let new_children: Vec<Preset> = builtin_folder
            .children
            .into_iter()
            .filter(|child| !seeded.contains(&child.id))
            .collect();
        if new_children.is_empty() {
            continue;
        }
        seeded.extend(new_children.iter().map(|child| child.id.clone()));
        let existing = presets.iter_mut().find_map(|item| match item {
            PresetItem::Folder(f) if f.id == builtin_folder.id => Some(f),
            _ => None,
        });
        match existing {
            Some(folder) => folder.children.extend(new_children),
            None => presets.push(PresetItem::Folder(PresetFolder {
                id: builtin_folder.id,
                name: builtin_folder.name,
                children: new_children,
            })),
        }
        changed = true;
    }
    changed
}

fn seed_builtin_presets(
    presets_path: &Path,
    presets: &mut Vec<PresetItem>,
    luts_dir: Option<&Path>,
) {
    let Some(dir) = presets_path.parent() else {
        return;
    };
    let seeded_path = dir.join(BUILTIN_SEEDED_FILE);
    let mut seeded: Vec<String> = fs::read_to_string(&seeded_path)
        .ok()
        .and_then(|content| serde_json::from_str(&content).ok())
        .unwrap_or_default();
    let mut builtin = match serde_json::from_str::<PresetFile>(BUILTIN_PRESETS_JSON) {
        Ok(file) => file.presets,
        Err(e) => {
            log::warn!("Failed to parse built-in presets: {}", e);
            return;
        }
    };

    resolve_effect_luts(&mut builtin, luts_dir);

    let mut next = presets.clone();
    if !merge_builtin_presets(&mut next, &mut seeded, builtin) {
        return;
    }
    // Only show the new looks once both files are on disk; otherwise the next
    // start would add them a second time.
    let written = serde_json::to_string_pretty(&next)
        .map_err(|e| e.to_string())
        .and_then(|json| {
            write_file_atomic(presets_path, json.as_bytes()).map_err(|e| e.to_string())
        })
        .and_then(|_| serde_json::to_string(&seeded).map_err(|e| e.to_string()))
        .and_then(|json| {
            write_file_atomic(&seeded_path, json.as_bytes()).map_err(|e| e.to_string())
        });
    match written {
        Ok(()) => *presets = next,
        Err(e) => log::warn!("Failed to store built-in presets: {}", e),
    }
}

#[cfg(test)]
mod builtin_preset_tests {
    use super::*;

    fn builtin() -> Vec<PresetItem> {
        serde_json::from_str::<PresetFile>(BUILTIN_PRESETS_JSON)
            .expect("built-in presets parse")
            .presets
    }

    #[test]
    fn seeds_once_and_respects_deletion() {
        let mut presets = Vec::new();
        let mut seeded = Vec::new();
        assert!(merge_builtin_presets(&mut presets, &mut seeded, builtin()));
        assert!(seeded.contains(&"raw-o-mat-s5d-pentax-vivid".to_string()));
        let PresetItem::Folder(folder) = &presets[0] else {
            panic!("expected folder");
        };
        assert_eq!(folder.name, "Lumix S5D");
        assert_eq!(folder.children.len(), 7);
        assert_eq!(presets.len(), 5);

        // A look added by an update joins its folder; nothing else comes back.
        seeded.retain(|id| id != "raw-o-mat-1100d-velvia-50");
        presets.remove(3);
        assert!(merge_builtin_presets(&mut presets, &mut seeded, builtin()));
        let PresetItem::Folder(canon) = presets.last().unwrap() else {
            panic!("expected folder");
        };
        assert_eq!(canon.children.len(), 1);
        assert_eq!(canon.children[0].name, "Velvia 50");

        presets.clear();
        assert!(!merge_builtin_presets(&mut presets, &mut seeded, builtin()));
        assert!(presets.is_empty());
    }

    #[test]
    fn a_new_revision_updates_kept_looks_once() {
        let mut presets = Vec::new();
        let mut seeded = Vec::new();
        merge_builtin_presets(&mut presets, &mut seeded, builtin());
        // An installation from before the revision: old values, no marker.
        seeded.retain(|s| s != BUILTIN_REVISION);
        let vivid = find_preset_mut(&mut presets, "raw-o-mat-s5d-pentax-vivid").unwrap();
        vivid.adjustments = serde_json::json!({ "contrast": 1 });
        let PresetItem::Folder(s5d) = &mut presets[0] else {
            panic!("expected folder");
        };
        s5d.children.retain(|p| p.id != "raw-o-mat-s5d-leica-mono");

        assert!(merge_builtin_presets(&mut presets, &mut seeded, builtin()));
        let vivid = find_preset_mut(&mut presets, "raw-o-mat-s5d-pentax-vivid").unwrap();
        assert!(vivid.adjustments.get("retroPalette").is_some());
        assert!(find_preset_mut(&mut presets, "raw-o-mat-s5d-leica-mono").is_none());
        assert!(!merge_builtin_presets(&mut presets, &mut seeded, builtin()));
    }

    #[test]
    fn styles_and_effects_clear_each_other() {
        for item in builtin() {
            let PresetItem::Folder(folder) = item else {
                continue;
            };
            for child in folder.children {
                let a = &child.adjustments;
                assert!(
                    a.get("lutPath").is_some() && a.get("retroPalette").is_some(),
                    "{}",
                    child.name
                );
                if folder.id == "raw-o-mat-builtin-effekte" {
                    for key in ["vignetteAmount", "grainAmount", "monochromeEnabled"] {
                        assert!(a.get(key).is_some(), "{} {key}", child.name);
                    }
                }
            }
        }
    }

    #[test]
    fn effect_presets_point_at_generated_luts() {
        use crate::library::effect_luts::{EFFECT_LUT_PREFIX, EFFECT_LUTS};

        // Every effect LUT has a preset and every preset names a real file.
        let mut named = Vec::new();
        for item in builtin() {
            let PresetItem::Folder(folder) = item else {
                continue;
            };
            for child in folder.children {
                if let Some(path) = child.adjustments.get("lutPath").and_then(|v| v.as_str()) {
                    let file = path
                        .strip_prefix(EFFECT_LUT_PREFIX)
                        .expect("effect-lut prefix");
                    assert!(EFFECT_LUTS.iter().any(|l| l.file == file), "{file}");
                    assert_eq!(child.adjustments["lutIsSceneReferred"], false);
                    named.push(file.to_string());
                }
            }
        }
        for lut in EFFECT_LUTS {
            assert!(
                named.iter().any(|n| n == lut.file),
                "{} has no preset",
                lut.file
            );
        }

        let mut resolved = builtin();
        resolve_effect_luts(&mut resolved, Some(Path::new("luts")));
        let PresetItem::Folder(folder) = resolved.last().unwrap() else {
            panic!("expected folder");
        };
        assert_eq!(folder.name, "Effekte");
        let path = folder.children[0].adjustments["lutPath"].as_str().unwrap();
        assert!(path.starts_with("luts") && path.ends_with(".cube"));

        // Without a LUT folder the LUT presets wait; the retro palettes (no LUT)
        // and the camera looks stay.
        let mut waiting = builtin();
        resolve_effect_luts(&mut waiting, None);
        let PresetItem::Folder(folder) = waiting.last().unwrap() else {
            panic!("expected folder");
        };
        assert_eq!(folder.children.len(), 20);
        let mut palettes: Vec<i64> = folder
            .children
            .iter()
            .map(|child| child.adjustments["retroPalette"].as_i64().unwrap())
            .collect();
        palettes.sort();
        assert_eq!(palettes, (1..=20).collect::<Vec<i64>>());
        let PresetItem::Folder(first) = &waiting[0] else {
            panic!("expected folder");
        };
        assert_eq!(first.children.len(), 7);
    }
}

//! Raw-o-mat: looks that ship with the app. Kept in its own file so that the
//! upstream preset code only needs a single call in `load_presets`.

use std::fs;
use std::path::Path;

use super::presets::{Preset, PresetFile, PresetFolder, PresetItem};
use crate::library::file_ops::write_file_atomic;

// Raw-o-mat: looks that ship with the app (same format as an exported
// .rrpreset, so the file can also be imported by hand).
const BUILTIN_PRESETS_JSON: &str = include_str!("builtin_presets.rrpreset");
const BUILTIN_SEEDED_FILE: &str = "builtin_seeded.json";

/// Adds every built-in preset that was never offered before and returns true
/// when `presets` changed. Ids already listed in `seeded` are skipped, so a
/// look the user deleted or edited is never brought back or overwritten.
fn merge_builtin_presets(
    presets: &mut Vec<PresetItem>,
    seeded: &mut Vec<String>,
    builtin: Vec<PresetItem>,
) -> bool {
    let mut changed = false;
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

pub fn seed(presets_path: &Path, presets: &mut Vec<PresetItem>) {
    let Some(dir) = presets_path.parent() else {
        return;
    };
    let seeded_path = dir.join(BUILTIN_SEEDED_FILE);
    let mut seeded: Vec<String> = fs::read_to_string(&seeded_path)
        .ok()
        .and_then(|content| serde_json::from_str(&content).ok())
        .unwrap_or_default();
    let builtin = match serde_json::from_str::<PresetFile>(BUILTIN_PRESETS_JSON) {
        Ok(file) => file.presets,
        Err(e) => {
            log::warn!("Failed to parse built-in presets: {}", e);
            return;
        }
    };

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
        assert_eq!(presets.len(), 4);

        // A look added by an update joins its folder; nothing else comes back.
        seeded.retain(|id| id != "raw-o-mat-1100d-velvia-50");
        presets.remove(3);
        assert!(merge_builtin_presets(&mut presets, &mut seeded, builtin()));
        let PresetItem::Folder(canon) = &presets[3] else {
            panic!("expected folder");
        };
        assert_eq!(canon.children.len(), 1);
        assert_eq!(canon.children[0].name, "Velvia 50");

        presets.clear();
        assert!(!merge_builtin_presets(&mut presets, &mut seeded, builtin()));
        assert!(presets.is_empty());
    }
}

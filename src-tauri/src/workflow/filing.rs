//! Filing types: Standard (no tag), Event (`ablage:E:<name>`), Project
//! (`ablage:P:<name>`). Stored in the `.rrdata` sidecar, never in the image.

use super::FILING_TAG_PREFIX;
use super::config::{EventName, update_active_profile};
use crate::library::sidecars::parse_virtual_path;
use crate::metadata::sidecar::{ImageMetadata, load_primary_metadata, update_primary_metadata};
use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;
use tauri::AppHandle;

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Filing {
    /// "S", "E" or "P"
    pub kind: String,
    pub name: String,
}

/// Key in the sidecar's free-form part (`ImageMetadata::extra`). Upstream
/// keeps unknown keys untouched, so the filing never shows up as a keyword
/// and is never written to XMP.
const FILING_KEY: &str = "rawOMatFiling";

fn standard() -> Filing {
    Filing {
        kind: "S".into(),
        name: String::new(),
    }
}

fn parse_filing(kind: &str, name: &str) -> Option<Filing> {
    ((kind == "E" || kind == "P") && !name.is_empty()).then(|| Filing {
        kind: kind.to_string(),
        name: name.to_string(),
    })
}

/// Older sidecars stored the filing as a tag (`ablage:E:<name>`), which
/// upstream now reads as a keyword.
fn legacy_filing(keyword: &[String]) -> Option<Filing> {
    let text = crate::metadata::sidecar::keyword_text(keyword);
    let rest = text.strip_prefix(FILING_TAG_PREFIX)?;
    let (kind, name) = rest.split_once(':')?;
    parse_filing(kind, name)
}

fn is_legacy_filing(keyword: &[String]) -> bool {
    crate::metadata::sidecar::keyword_text(keyword).starts_with(FILING_TAG_PREFIX)
}

pub fn filing_from_metadata(meta: &ImageMetadata) -> Filing {
    if let Some(value) = meta.extra.get(FILING_KEY) {
        let field = |key: &str| value.get(key).and_then(|v| v.as_str()).unwrap_or("");
        return parse_filing(field("kind"), field("name")).unwrap_or_else(standard);
    }
    meta.meta
        .keywords
        .iter()
        .find_map(|keyword| legacy_filing(keyword))
        .unwrap_or_else(standard)
}

fn set_filing(meta: &mut ImageMetadata, kind: &str, name: &str) {
    meta.meta.keywords.retain(|k| !is_legacy_filing(k));
    meta.meta.from_ai.retain(|k| !is_legacy_filing(k));
    match parse_filing(kind, name) {
        Some(filing) => {
            meta.extra.insert(
                FILING_KEY.into(),
                serde_json::json!({ "kind": filing.kind, "name": filing.name }),
            );
        }
        None => {
            meta.extra.remove(FILING_KEY);
        }
    }
}

pub fn filing_of(path: &Path) -> Filing {
    filing_from_metadata(&load_primary_metadata(path))
}

#[tauri::command]
pub fn workflow_set_filing(
    paths: Vec<String>,
    kind: String,
    name: Option<String>,
    app_handle: AppHandle,
) -> Result<(), String> {
    let name = name.unwrap_or_default().trim().to_string();
    if (kind == "E" || kind == "P") && name.is_empty() {
        return Err("Name fehlt".into());
    }
    for p in &paths {
        let (source, _) = parse_virtual_path(p);
        update_primary_metadata(&source, true, |m| set_filing(m, &kind, &name))
        .map_err(|e| e.to_string())?;
    }
    if kind == "E" {
        remember_event(&app_handle, &name)?;
    }
    Ok(())
}

/// Keeps at most nine event names, least recently used drops out.
pub fn remember_event(app: &AppHandle, name: &str) -> Result<(), String> {
    update_active_profile(app, |p| {
        p.events.retain(|e| e.name != name);
        p.events.push(EventName {
            name: name.to_string(),
            last_used: super::now_ts(),
        });
        p.events.sort_by_key(|e| std::cmp::Reverse(e.last_used));
        p.events.truncate(9);
    })
    .map(|_| ())
}

#[tauri::command]
pub fn workflow_get_filing(paths: Vec<String>) -> HashMap<String, Filing> {
    paths
        .into_iter()
        .map(|p| {
            let (source, _) = parse_virtual_path(&p);
            let f = filing_of(&source);
            (p, f)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filing_roundtrip_and_legacy_tags() {
        let mut meta = ImageMetadata::default();
        assert_eq!(filing_from_metadata(&meta).kind, "S");

        // sidecar written by an older Raw-o-mat: filing arrives as a keyword
        meta.meta.keywords.push(vec!["ablage:P:Portale: Teil 2".into()]);
        let f = filing_from_metadata(&meta);
        assert_eq!((f.kind.as_str(), f.name.as_str()), ("P", "Portale: Teil 2"));

        set_filing(&mut meta, "E", "Hochzeit Anna");
        assert!(meta.meta.keywords.is_empty());
        let f = filing_from_metadata(&meta);
        assert_eq!((f.kind.as_str(), f.name.as_str()), ("E", "Hochzeit Anna"));

        // survives a save and load of the sidecar, without becoming a keyword
        let json = serde_json::to_string(&meta).unwrap();
        let back: ImageMetadata = serde_json::from_str(&json).unwrap();
        assert!(back.meta.keywords.is_empty());
        assert_eq!(filing_from_metadata(&back).name, "Hochzeit Anna");

        set_filing(&mut meta, "S", "");
        assert_eq!(filing_from_metadata(&meta).kind, "S");
        assert!(!meta.extra.contains_key(FILING_KEY));
    }
}

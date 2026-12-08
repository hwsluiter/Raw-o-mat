//! Filing types: Standard (no tag), Event (`ablage:E:<name>`), Project
//! (`ablage:P:<name>`). Stored in the `.rrdata` sidecar, never in the image.

use super::FILING_TAG_PREFIX;
use super::config::{EventName, update_active_profile};
use crate::library::sidecars::parse_virtual_path;
use crate::metadata::sidecar::{load_primary_metadata, update_primary_metadata};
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

pub fn filing_from_tags(tags: &[String]) -> Filing {
    for t in tags {
        if let Some(rest) = t.strip_prefix(FILING_TAG_PREFIX) {
            let mut parts = rest.splitn(2, ':');
            let kind = parts.next().unwrap_or("S").to_string();
            let name = parts.next().unwrap_or("").to_string();
            if (kind == "E" || kind == "P") && !name.is_empty() {
                return Filing { kind, name };
            }
        }
    }
    Filing {
        kind: "S".into(),
        name: String::new(),
    }
}

pub fn filing_of(path: &Path) -> Filing {
    let meta = load_primary_metadata(path);
    filing_from_tags(meta.tags.as_deref().unwrap_or(&[]))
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
        update_primary_metadata(&source, true, |m| {
            let mut tags = m.tags.take().unwrap_or_default();
            tags.retain(|t| !t.starts_with(FILING_TAG_PREFIX));
            if kind == "E" || kind == "P" {
                tags.push(format!("{FILING_TAG_PREFIX}{kind}:{name}"));
            }
            m.tags = if tags.is_empty() { None } else { Some(tags) };
        })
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
    fn parse_tags() {
        let f = filing_from_tags(&["color:red".into(), "ablage:E:Hochzeit Anna".into()]);
        assert_eq!(f.kind, "E");
        assert_eq!(f.name, "Hochzeit Anna");
        let f = filing_from_tags(&["ablage:P:Portale: Teil 2".into()]);
        assert_eq!(f.name, "Portale: Teil 2");
        assert_eq!(filing_from_tags(&[]).kind, "S");
    }
}

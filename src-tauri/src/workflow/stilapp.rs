//! Stil-App: the reduced phone app that only applies looks to one picture.
//! It lists every look (preset folders and the Rezeptbuch recipes) in one
//! catalogue, fetches the picked file, and renders the big preview.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use serde_json::Value;
use tauri::Manager;
use tauri::ipc::Response;

use super::Kind;
use super::rezeptbuch;
use crate::app::state::AppState;
use crate::export::export_images_and_wait;
use crate::export::settings::{ConflictAction, ExportAdjustmentsMode, ExportSettings};
use crate::library::presets::{PresetItem, load_presets, render_style_preview};

/// The recipes name their film LUT by file name. On a phone the bundled
/// resources are not plain files, so the three LUTs in use travel inside the
/// program and are written out on first use.
const FILM_LUTS: [(&str, &[u8]); 3] = [
    (
        "F-Pro 400H.cube",
        include_bytes!("../../resources/film_luts/F-Pro 400H.cube"),
    ),
    (
        "K-Gold 200.cube",
        include_bytes!("../../resources/film_luts/K-Gold 200.cube"),
    ),
    (
        "K-Portra 400.cube",
        include_bytes!("../../resources/film_luts/K-Portra 400.cube"),
    ),
];

const PREVIEW_MIN_DIM: u32 = 200;
const PREVIEW_MAX_DIM: u32 = 2400;

/// Where the last export went: "sd", "internal" or "" (not on a phone).
static SAVE_LOCATION: Mutex<String> = Mutex::new(String::new());

pub fn set_save_location(location: &str) {
    if let Ok(mut guard) = SAVE_LOCATION.lock() {
        *guard = location.to_string();
    }
}

#[derive(Serialize)]
pub struct Style {
    pub id: String,
    pub name: String,
    pub description: String,
    pub adjustments: Value,
}

#[derive(Serialize)]
pub struct Group {
    pub id: String,
    pub name: String,
    pub styles: Vec<Style>,
}

#[derive(Serialize)]
pub struct Opened {
    pub path: String,
    pub name: String,
}

fn film_lut_dir(app_handle: &tauri::AppHandle) -> Result<PathBuf, String> {
    let dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("stilapp_luts");
    fs::create_dir_all(&dir).map_err(|e| format!("Stil-App: LUT folder: {e}"))?;
    for (name, bytes) in FILM_LUTS {
        let path = dir.join(name);
        let complete = fs::metadata(&path).is_ok_and(|m| m.len() == bytes.len() as u64);
        if !complete {
            fs::write(&path, bytes).map_err(|e| format!("Stil-App: LUT {name}: {e}"))?;
        }
    }
    Ok(dir)
}

fn recipe_group(app_handle: &tauri::AppHandle) -> Result<Group, String> {
    let bundle = rezeptbuch::bundle()?;
    let lut_dir = film_lut_dir(app_handle)?;
    let mut styles = Vec::new();
    for film in &bundle.films {
        let decades = std::iter::once(None).chain(bundle.decades.iter().map(Some));
        for decade in decades {
            let key =
                rezeptbuch::recipe_name(&bundle.camera, &film.id, decade.map(|d| d.id.as_str()));
            let Some(recipe) = bundle.recipes.get(&key) else {
                continue;
            };
            let adjustments =
                match rezeptbuch::adjustments_for(recipe, Kind::Raw, Some(&lut_dir), 0.0) {
                    Ok(adjustments) => adjustments,
                    Err(e) => {
                        log::warn!("Stil-App: recipe {key} left out: {e}");
                        continue;
                    }
                };
            let (name, description) = match decade {
                Some(d) => (format!("{} · {}", film.name, d.name), d.description.clone()),
                None => (film.name.clone(), film.description.clone()),
            };
            styles.push(Style {
                id: format!("rezept:{key}"),
                name,
                description,
                adjustments,
            });
        }
    }
    Ok(Group {
        id: "rezeptbuch".into(),
        name: "Rezeptbuch".into(),
        styles,
    })
}

/// Every look the app offers, grouped the way the picker shows them.
#[tauri::command]
pub fn stil_catalog(app_handle: tauri::AppHandle) -> Result<Vec<Group>, String> {
    let mut groups = Vec::new();
    let mut loose = Vec::new();
    for item in load_presets(app_handle.clone())? {
        match item {
            PresetItem::Folder(folder) => {
                let styles: Vec<Style> = folder
                    .children
                    .into_iter()
                    .map(|p| Style {
                        id: p.id,
                        name: p.name,
                        description: String::new(),
                        adjustments: p.adjustments,
                    })
                    .collect();
                if !styles.is_empty() {
                    groups.push(Group {
                        id: folder.id,
                        name: folder.name,
                        styles,
                    });
                }
            }
            PresetItem::Preset(p) => loose.push(Style {
                id: p.id,
                name: p.name,
                description: String::new(),
                adjustments: p.adjustments,
            }),
        }
    }
    if !loose.is_empty() {
        groups.push(Group {
            id: "weitere".into(),
            name: "Weitere".into(),
            styles: loose,
        });
    }
    match recipe_group(&app_handle) {
        Ok(group) if !group.styles.is_empty() => groups.push(group),
        Ok(_) => {}
        Err(e) => log::warn!("Stil-App: Rezeptbuch left out: {e}"),
    }
    Ok(groups)
}

fn safe_file_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0' => '_',
            c => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_start_matches('.');
    if trimmed.is_empty() {
        "bild".to_string()
    } else {
        trimmed.to_string()
    }
}

fn display_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path)
        .to_string()
}

#[cfg(target_os = "android")]
fn fetch_source(source: &str, app_handle: &tauri::AppHandle) -> Result<Opened, String> {
    use crate::platform::android::{
        is_android_content_uri, read_android_content_uri, resolve_android_content_uri_name,
    };
    if !is_android_content_uri(source) {
        return Ok(Opened {
            path: source.to_string(),
            name: display_name(source),
        });
    }
    let name = safe_file_name(&resolve_android_content_uri_name(source)?);
    let bytes = read_android_content_uri(source)?;
    let dir = app_handle
        .path()
        .app_cache_dir()
        .map_err(|e| e.to_string())?
        .join("stilapp");
    // Only the picture in work is kept, so the copies never pile up.
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).map_err(|e| format!("Stil-App: work folder: {e}"))?;
    let path = dir.join(&name);
    fs::write(&path, bytes).map_err(|e| format!("Stil-App: copy of the picture: {e}"))?;
    Ok(Opened {
        path: path.to_string_lossy().into_owned(),
        name,
    })
}

#[cfg(not(target_os = "android"))]
fn fetch_source(source: &str, _app_handle: &tauri::AppHandle) -> Result<Opened, String> {
    Ok(Opened {
        path: source.to_string(),
        name: safe_file_name(&display_name(source)),
    })
}

/// Makes the picked file readable as a plain path. On a phone the picker hands
/// out a content address, so the file is copied into the app's work folder.
#[tauri::command]
pub async fn stil_open(source: String, app_handle: tauri::AppHandle) -> Result<Opened, String> {
    tauri::async_runtime::spawn_blocking(move || fetch_source(&source, &app_handle))
        .await
        .map_err(|e| e.to_string())?
}

/// The big preview of the loaded picture with the given look.
#[tauri::command]
pub async fn stil_preview(
    js_adjustments: Value,
    max_dim: u32,
    app_handle: tauri::AppHandle,
) -> Result<Response, String> {
    let dim = max_dim.clamp(PREVIEW_MIN_DIM, PREVIEW_MAX_DIM);
    render_style_preview(js_adjustments, app_handle, dim, 88).await
}

#[derive(Serialize)]
pub struct Saved {
    /// "sd", "internal", or the folder on a computer.
    pub location: String,
    pub name: String,
}

fn save_settings() -> Result<ExportSettings, String> {
    // Built from JSON so that fields added upstream keep their defaults.
    serde_json::from_value(serde_json::json!({
        "jpegQuality": 92,
        "resize": null,
        "keepMetadata": true,
        "preserveTimestamps": false,
        "stripGps": false,
        "filenameTemplate": null,
        "watermark": null,
        "preserveFolders": false,
        "onConflict": ConflictAction::CreateUnique,
    }))
    .map_err(|e| format!("Stil-App: export settings: {e}"))
}

/// Writes the picture with the given look as a JPEG. On a phone it lands in
/// the camera folder (SD card first); on a computer next to the original.
#[tauri::command]
pub async fn stil_save(
    path: String,
    js_adjustments: Value,
    file_name: String,
    state: tauri::State<'_, AppState>,
    app_handle: tauri::AppHandle,
) -> Result<Saved, String> {
    let name = safe_file_name(&file_name);
    let (output, location) = if cfg!(target_os = "android") {
        (name.clone(), String::new())
    } else {
        let folder = Path::new(&path)
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        (
            folder.join(&name).to_string_lossy().into_owned(),
            folder.to_string_lossy().into_owned(),
        )
    };
    set_save_location("");
    export_images_and_wait(
        vec![path],
        output,
        true,
        Vec::new(),
        save_settings()?,
        "jpg".to_string(),
        ExportAdjustmentsMode::GlobalOverride(js_adjustments),
        state,
        app_handle,
    )
    .await?;
    let phone_location = SAVE_LOCATION
        .lock()
        .map(|guard| guard.clone())
        .unwrap_or_default();
    Ok(Saved {
        location: if phone_location.is_empty() {
            location
        } else {
            phone_location
        },
        name,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_lose_path_characters() {
        assert_eq!(safe_file_name("a/b:c.dng"), "a_b_c.dng");
        assert_eq!(safe_file_name("  ..hidden.pef "), "hidden.pef");
        assert_eq!(safe_file_name("///"), "___");
        assert_eq!(safe_file_name(""), "bild");
    }

    #[test]
    fn every_recipe_names_a_bundled_lut_or_none() {
        let bundle = rezeptbuch::bundle().unwrap();
        for (key, recipe) in &bundle.recipes {
            if let Some(file) = recipe
                .get("lutPath")
                .and_then(|v| v.as_str())
                .and_then(|p| p.strip_prefix("@@FILM_LUT@@"))
            {
                assert!(
                    FILM_LUTS.iter().any(|(name, _)| *name == file),
                    "recipe {key} needs LUT {file}, which the Stil-App does not carry"
                );
            }
        }
    }
}

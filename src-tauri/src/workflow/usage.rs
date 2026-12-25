//! Raw-o-mat usage counter: how often which slider, button, section, preset,
//! key and X-Touch control is used. The counts live in `nutzung.json` in the
//! workflow folder of the app data and never leave this computer.

use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use tauri::AppHandle;

use super::config::workflow_dir;

fn usage_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(workflow_dir(app)?.join("nutzung.json"))
}

#[tauri::command]
pub fn workflow_usage_path(app_handle: AppHandle) -> Result<String, String> {
    Ok(usage_path(&app_handle)?.to_string_lossy().to_string())
}

#[tauri::command]
pub fn workflow_usage_load(app_handle: AppHandle) -> Result<Option<Value>, String> {
    let path = usage_path(&app_handle)?;
    let Ok(text) = fs::read_to_string(&path) else {
        return Ok(None);
    };
    match serde_json::from_str(&text) {
        Ok(data) => Ok(Some(data)),
        Err(_) => {
            // unreadable counts: keep a copy before new counts get saved over them
            let backup = path.with_extension("json.defekt");
            if !backup.exists() {
                let _ = fs::copy(&path, &backup);
            }
            Ok(None)
        }
    }
}

#[tauri::command]
pub fn workflow_usage_save(data: Value, app_handle: AppHandle) -> Result<(), String> {
    let path = usage_path(&app_handle)?;
    let json = serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?;
    crate::library::file_ops::write_file_atomic(&path, json.as_bytes()).map_err(|e| e.to_string())
}

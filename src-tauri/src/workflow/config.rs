//! Raw-o-mat workflow settings: profiles with folders, import options, rules,
//! filing types (S/E/P) and inventory options. Stored in `workflow.json` next to
//! the regular settings so upstream settings stay untouched.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Dest {
    Final,
    FinalRaw,
    Main,
    Backlog,
    Trash,
    Stay,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Rule {
    /// 1..=5 stars, -1 = rejected. 0 always stays in the inbox.
    pub rating: i8,
    pub raw: Dest,
    pub jpg: Dest,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Camera {
    pub short: String,
    pub exif_name: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Project {
    pub name: String,
    /// Full folder path. Empty = `<projectsRoot>\<name>`.
    pub folder: String,
    /// 1 or 2 (menu page).
    pub page: u8,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct EventName {
    pub name: String,
    pub last_used: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct ImportOptions {
    pub source: String,
    pub template: String,
    pub verify: bool,
    pub skip_trashed: bool,
    pub filter_enabled: bool,
    pub filter: String,
    pub date_range_enabled: bool,
    pub date_from: String,
    pub date_to: String,
    pub cameras: Vec<Camera>,
}

impl Default for ImportOptions {
    fn default() -> Self {
        // EXIF names are learned in the import preview (no guessing here).
        let cams = [
            "S5D",
            "EPM1",
            "E-PL8",
            "1000D",
            "K200D",
            "K20D",
            "istDL",
            "A100",
            "MinoltaBridgeCam",
            "FE-100",
            "1100D",
            "Jen5",
        ];
        ImportOptions {
            source: "D:\\DCIM".into(),
            template: "{YYYY}-{MM}-{DD}_{hh}-{mm}-{ss}_{camera}_{original_filename}".into(),
            verify: true,
            skip_trashed: true,
            filter_enabled: false,
            filter: String::new(),
            date_range_enabled: false,
            date_from: String::new(),
            date_to: String::new(),
            cameras: cams
                .iter()
                .map(|s| Camera {
                    short: (*s).into(),
                    exif_name: String::new(),
                })
                .collect(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Profile {
    pub name: String,
    pub inbox: String,
    pub archive_root: String,
    pub projects_root: String,
    pub trash_root: String,
    pub backlog_name: String,
    pub final_name: String,
    pub final_raw_name: String,
    /// Month folder format, tokens YYYY, MM.
    pub month_format: String,
    pub import: ImportOptions,
    pub rules: Vec<Rule>,
    pub missing_partner_to_main: bool,
    pub projects: Vec<Project>,
    pub events: Vec<EventName>,
    pub scan_folders: Vec<String>,
    /// Keep order for duplicates, values: final, main, backlog, inbox.
    pub keep_rank: Vec<String>,
    pub trash_days: u32,
}

pub fn default_rules() -> Vec<Rule> {
    use Dest::*;
    vec![
        Rule {
            rating: 5,
            raw: FinalRaw,
            jpg: Final,
        },
        Rule {
            rating: 4,
            raw: Main,
            jpg: Main,
        },
        Rule {
            rating: 3,
            raw: Main,
            jpg: Trash,
        },
        Rule {
            rating: 2,
            raw: Trash,
            jpg: Main,
        },
        Rule {
            rating: 1,
            raw: Backlog,
            jpg: Backlog,
        },
        Rule {
            rating: -1,
            raw: Trash,
            jpg: Trash,
        },
    ]
}

impl Default for Profile {
    fn default() -> Self {
        Profile {
            name: "Standard".into(),
            inbox: "M:\\1000 Eingang".into(),
            archive_root: "M:\\".into(),
            projects_root: "M:\\Projekte".into(),
            trash_root: "M:\\Papierkorb".into(),
            backlog_name: "Backlog".into(),
            final_name: "Final".into(),
            final_raw_name: "Final RAW".into(),
            month_format: "YYYY-MM".into(),
            import: ImportOptions::default(),
            rules: default_rules(),
            missing_partner_to_main: true,
            projects: Vec::new(),
            events: Vec::new(),
            scan_folders: vec!["M:\\".into()],
            keep_rank: vec![
                "final".into(),
                "main".into(),
                "backlog".into(),
                "inbox".into(),
            ],
            trash_days: 30,
        }
    }
}

impl Profile {
    pub fn test_profile() -> Self {
        let base = "C:\\Fototest";
        let mut p = Profile {
            name: "Test".into(),
            inbox: format!("{base}\\1000 Eingang"),
            archive_root: format!("{base}\\Archiv"),
            projects_root: format!("{base}\\Archiv\\Projekte"),
            trash_root: format!("{base}\\Papierkorb"),
            scan_folders: vec![format!("{base}\\Archiv")],
            ..Default::default()
        };
        p.import.source = format!("{base}\\Karte\\DCIM");
        p
    }

    pub fn rule_for(&self, rating: i8) -> Option<&Rule> {
        self.rules.iter().find(|r| r.rating == rating)
    }

    pub fn project_folder(&self, name: &str) -> PathBuf {
        if let Some(p) = self.projects.iter().find(|p| p.name == name)
            && !p.folder.trim().is_empty()
        {
            return PathBuf::from(p.folder.trim());
        }
        PathBuf::from(&self.projects_root).join(name)
    }

    pub fn month_folder(&self, year: &str, month: &str) -> String {
        self.month_format.replace("YYYY", year).replace("MM", month)
    }

    pub fn slug(&self) -> String {
        let s: String = self
            .name
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '_' })
            .collect();
        if s.is_empty() { "profil".into() } else { s }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct WorkflowConfig {
    pub active_profile: String,
    pub profiles: Vec<Profile>,
}

impl Default for WorkflowConfig {
    fn default() -> Self {
        WorkflowConfig {
            active_profile: "Test".into(),
            profiles: vec![Profile::default(), Profile::test_profile()],
        }
    }
}

impl WorkflowConfig {
    pub fn active(&self) -> Profile {
        self.profiles
            .iter()
            .find(|p| p.name == self.active_profile)
            .or(self.profiles.first())
            .cloned()
            .unwrap_or_default()
    }
}

pub fn workflow_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("workflow");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(workflow_dir(app)?.join("workflow.json"))
}

pub fn load_config(app: &AppHandle) -> WorkflowConfig {
    let Ok(path) = config_path(app) else {
        return WorkflowConfig::default();
    };
    let Ok(text) = fs::read_to_string(&path) else {
        return WorkflowConfig::default();
    };
    match serde_json::from_str(&text) {
        Ok(cfg) => cfg,
        Err(_) => {
            // unreadable settings: keep a copy before the defaults get saved over them
            let backup = path.with_extension("json.defekt");
            if !backup.exists() {
                let _ = fs::copy(&path, &backup);
            }
            WorkflowConfig::default()
        }
    }
}

pub fn store_config(app: &AppHandle, cfg: &WorkflowConfig) -> Result<(), String> {
    let path = config_path(app)?;
    let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    crate::library::file_ops::write_file_atomic(&path, json.as_bytes()).map_err(|e| e.to_string())
}

pub fn update_active_profile(
    app: &AppHandle,
    f: impl FnOnce(&mut Profile),
) -> Result<Profile, String> {
    let mut cfg = load_config(app);
    let name = cfg.active().name;
    if cfg.profiles.is_empty() {
        cfg.profiles.push(Profile::default());
    }
    let idx = cfg
        .profiles
        .iter()
        .position(|p| p.name == name)
        .unwrap_or(0);
    f(&mut cfg.profiles[idx]);
    let out = cfg.profiles[idx].clone();
    store_config(app, &cfg)?;
    Ok(out)
}

#[tauri::command]
pub fn workflow_get_config(app_handle: AppHandle) -> WorkflowConfig {
    load_config(&app_handle)
}

#[tauri::command]
pub fn workflow_save_config(config: WorkflowConfig, app_handle: AppHandle) -> Result<(), String> {
    store_config(&app_handle, &config)
}

#[tauri::command]
pub fn workflow_default_profile(test: bool) -> Profile {
    if test {
        Profile::test_profile()
    } else {
        Profile::default()
    }
}

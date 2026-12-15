// Raw-o-mat: date stamp like the data backs of compact cameras. The adjustments only say
// whether to stamp ("dateStamp"); the date itself is the capture date of each picture and
// is looked up here, so that a preset stamps every picture with its own date.
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use chrono::{DateTime, Datelike, Local, Utc};

use crate::library::sidecars::parse_virtual_path;
use crate::metadata::exif_processing::try_get_exif_creation_date;
use crate::render::adjustment_utils::is_tool_active;
use crate::render::uniforms::AllAdjustments;

const CACHE_ENTRIES: usize = 512;

pub fn wanted(js_adjustments: &serde_json::Value) -> bool {
    is_tool_active(js_adjustments, "pixelate")
        && js_adjustments["dateStamp"].as_bool().unwrap_or(false)
}

/// The date as the shader takes it: YYMMDD as a number, never 0.
pub fn encode(year: i32, month: u32, day: u32) -> f32 {
    (year.rem_euclid(100) as u32 * 10_000 + month.clamp(1, 12) * 100 + day.clamp(1, 31)) as f32
}

fn encode_local(date: DateTime<Utc>) -> f32 {
    let local = date.with_timezone(&Local);
    encode(local.year(), local.month(), local.day())
}

/// Capture date of the picture, from its metadata; the file date if it carries none.
fn lookup(path: &str) -> f32 {
    static CACHE: OnceLock<Mutex<HashMap<String, f32>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(value) = cache.lock().unwrap_or_else(|e| e.into_inner()).get(path) {
        return *value;
    }
    let (source, _) = parse_virtual_path(path);
    let source: &Path = source.as_ref();
    let date = try_get_exif_creation_date(source)
        .or_else(|| {
            let modified = std::fs::metadata(source).ok()?.modified().ok()?;
            Some(DateTime::<Utc>::from(modified))
        })
        .unwrap_or_else(Utc::now);
    let value = encode_local(date);
    let mut cache = cache.lock().unwrap_or_else(|e| e.into_inner());
    if cache.len() >= CACHE_ENTRIES {
        cache.clear();
    }
    cache.insert(path.to_string(), value);
    value
}

/// Fills in the date for the picture at `path` if its adjustments ask for a stamp.
pub fn apply(adjustments: &mut AllAdjustments, js_adjustments: &serde_json::Value, path: &str) {
    adjustments.global.date_stamp = if wanted(js_adjustments) {
        lookup(path)
    } else {
        0.0
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_is_packed_as_two_digit_year_month_day() {
        assert_eq!(encode(1998, 12, 25), 981_225.0);
        assert_eq!(encode(2026, 6, 3), 260_603.0);
        // 1 January 2000 must not read as "off".
        assert_eq!(encode(2000, 1, 1), 101.0);
    }

    #[test]
    fn stamp_follows_the_switch_and_the_section() {
        assert!(!wanted(&serde_json::json!({})));
        assert!(wanted(&serde_json::json!({ "dateStamp": true })));
        assert!(!wanted(&serde_json::json!({
            "dateStamp": true,
            "activeTools": { "pixelate": false }
        })));
    }

    #[test]
    fn a_picture_without_metadata_takes_its_file_date() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("plain.png");
        std::fs::write(&file, b"not a picture").unwrap();
        let mut adjustments = AllAdjustments::default();
        let path = file.to_string_lossy().to_string();
        apply(
            &mut adjustments,
            &serde_json::json!({ "dateStamp": true }),
            &path,
        );
        let today = Local::now();
        assert_eq!(
            adjustments.global.date_stamp,
            encode(today.year(), today.month(), today.day())
        );
        apply(&mut adjustments, &serde_json::json!({}), &path);
        assert_eq!(adjustments.global.date_stamp, 0.0);
    }
}

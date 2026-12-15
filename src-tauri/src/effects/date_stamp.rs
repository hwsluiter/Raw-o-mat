//! Raw-o-mat: the orange date stamp of old compact cameras. The digits are drawn by the
//! develop shader; this module only finds the capture date of a file.
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use chrono::{Datelike, Local};

use crate::render::uniforms::AllAdjustments;

const CACHE_ENTRIES: usize = 4096;

/// Year (two digits) * 10000 + month * 100 + day, the form the shader reads.
pub fn pack(year: i32, month: u32, day: u32) -> u32 {
    year.rem_euclid(100) as u32 * 10000 + month * 100 + day
}

fn capture_date(path: &str) -> Option<u32> {
    static CACHE: OnceLock<Mutex<HashMap<String, Option<u32>>>> = OnceLock::new();
    let source = path.rsplit_once("?vc=").map_or(path, |(base, _)| base);
    let cache = CACHE.get_or_init(Default::default);
    if let Some(known) = cache.lock().unwrap_or_else(|e| e.into_inner()).get(source) {
        return *known;
    }
    let date = crate::metadata::exif_processing::try_get_exif_creation_date(Path::new(source))
        .map(|utc| utc.with_timezone(&Local).date_naive())
        .map(|date| pack(date.year(), date.month(), date.day()));
    let mut cache = cache.lock().unwrap_or_else(|e| e.into_inner());
    if cache.len() >= CACHE_ENTRIES {
        cache.clear();
    }
    cache.insert(source.to_string(), date);
    date
}

/// Swaps the "stamp wanted" mark for the capture date of `path`. A picture without a
/// capture date gets no stamp.
pub fn resolve(adjustments: &mut AllAdjustments, path: &str) {
    if adjustments.global.date_stamp > 0.5 {
        adjustments.global.date_stamp = capture_date(path).map_or(0.0, |date| date as f32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_date_survives_the_trip_through_f32() {
        for (year, month, day) in [(1999, 12, 31), (2000, 1, 1), (2026, 12, 15)] {
            let packed = pack(year, month, day);
            assert_eq!(packed as f32 as u32, packed);
            assert!(packed >= 101);
        }
        assert_eq!(pack(2026, 12, 15), 261215);
    }

    #[test]
    fn a_file_without_a_date_gets_no_stamp() {
        let mut all = AllAdjustments::default();
        all.global.date_stamp = 1.0;
        resolve(&mut all, "/nowhere/missing.jpg?vc=abc");
        assert_eq!(all.global.date_stamp, 0.0);
        resolve(&mut all, "/nowhere/missing.jpg");
        assert_eq!(all.global.date_stamp, 0.0);
    }
}

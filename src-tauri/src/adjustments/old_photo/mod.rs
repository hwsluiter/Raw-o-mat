// Raw-o-mat: tools for scans of old prints ("Alte Fotos"): exposure and contrast,
// sharpness, toning, dust, cracks, paper texture, uneven fading, border and skew.
//
// All of them need the neighbouring pixels, so they do not fit the shader. They
// run on the base image when it is prepared, ahead of every slider, on display
// values (see `core.rs` for the picture maths). The slow repair part is kept for
// the picture being edited, so the look sliders stay quick.
pub mod core;

use self::core::{Finish, Repair, Toning};
use crate::ai::base_cache::base_fingerprints;
use crate::app::state::AppState;
use crate::render::adjustment_utils::{apply_orientation_and_flip, is_tool_active};
use crate::render::color_space::{srgb_decode, srgb_encode, srgb_to_working, working_to_srgb};
use crate::render::image_processing::downscale_f32_image;
use glam::Vec3;
use image::{DynamicImage, GenericImageView, Rgb32FImage};
use rayon::prelude::*;
use serde_json::{Value, json};
use std::borrow::Cow;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex};

const REPAIR_TOOL: &str = "oldPhotoRepair";
const LOOK_TOOL: &str = "oldPhotoLook";
const GAMMA: f32 = 2.2;
/// Smaller pictures (thumbnails) are repaired anew each time; that is quick.
const KEEP_FROM_PIXELS: usize = 1_500_000;
const FRAME_ANALYSIS_DIM: u32 = 1600;

fn percent(adjustments: &Value, key: &str, default: f64) -> f32 {
    (adjustments[key].as_f64().unwrap_or(default) as f32 / 100.0).clamp(0.0, 1.0)
}

pub fn repair_params(adjustments: &Value) -> Repair {
    if !is_tool_active(adjustments, REPAIR_TOOL) {
        return Repair::default();
    }
    Repair {
        even: percent(adjustments, "oldPhotoEven", 0.0),
        dust: percent(adjustments, "oldPhotoDust", 0.0),
        cracks: percent(adjustments, "oldPhotoCracks", 0.0),
        smooth: percent(adjustments, "oldPhotoSmooth", 0.0),
    }
}

pub fn finish_params(adjustments: &Value) -> Finish {
    if !is_tool_active(adjustments, LOOK_TOOL) {
        return Finish::default();
    }
    Finish {
        toning: match adjustments["oldPhotoToning"].as_u64().unwrap_or(0) {
            1 => Toning::Neutral,
            2 => Toning::Sepia,
            _ => Toning::Keep,
        },
        toning_amount: percent(adjustments, "oldPhotoToningAmount", 100.0),
        tone: percent(adjustments, "oldPhotoTone", 0.0),
        sharpen: percent(adjustments, "oldPhotoSharpen", 0.0),
    }
}

pub fn is_enabled(adjustments: &Value) -> bool {
    !repair_params(adjustments).is_noop() || !finish_params(adjustments).is_noop()
}

/// For the cache key of the prepared base image.
pub fn hash_params(adjustments: &Value, hasher: &mut impl Hasher) {
    let enabled = is_enabled(adjustments);
    enabled.hash(hasher);
    if enabled {
        format!(
            "{:?}{:?}",
            repair_params(adjustments),
            finish_params(adjustments)
        )
        .hash(hasher);
    }
}

fn encode(linear: f32) -> f32 {
    if linear.is_finite() {
        linear.clamp(0.0, 1.0).powf(1.0 / GAMMA)
    } else {
        0.0
    }
}

/// The base image as display values: sRGB primaries, gamma encoded, 0..1.
pub(crate) fn to_display(image: &Rgb32FImage, is_raw: bool) -> Vec<f32> {
    let matrix = working_to_srgb();
    let mut out = vec![0.0f32; image.as_raw().len()];
    out.par_chunks_exact_mut(3)
        .zip(image.as_raw().par_chunks_exact(3))
        .for_each(|(o, p)| {
            let linear = if is_raw {
                [p[0], p[1], p[2]]
            } else {
                [p[0], p[1], p[2]].map(srgb_decode)
            };
            o.copy_from_slice(&(matrix * Vec3::from_array(linear)).to_array().map(encode));
        });
    out
}

pub(crate) fn from_display(display: &[f32], width: u32, height: u32, is_raw: bool) -> Rgb32FImage {
    let matrix = srgb_to_working();
    let mut out = vec![0.0f32; display.len()];
    out.par_chunks_exact_mut(3)
        .zip(display.par_chunks_exact(3))
        .for_each(|(o, p)| {
            let linear = [p[0], p[1], p[2]].map(|v| v.clamp(0.0, 1.0).powf(GAMMA));
            let working = (matrix * Vec3::from_array(linear)).to_array();
            o.copy_from_slice(&if is_raw {
                working
            } else {
                working.map(|c| srgb_encode(c.max(0.0)))
            });
        });
    Rgb32FImage::from_raw(width, height, out).expect("Old photo result matches its dimensions")
}

type Kept = Option<(u64, Arc<Vec<f32>>)>;
static REPAIRED: Mutex<Kept> = Mutex::new(None);

fn repaired(
    image: &DynamicImage,
    path: &str,
    is_raw: bool,
    params: &Repair,
    display: impl FnOnce() -> Vec<f32>,
) -> Arc<Vec<f32>> {
    let (w, h) = (image.width() as usize, image.height() as usize);
    let keep = w * h >= KEEP_FROM_PIXELS;
    let key = {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        (
            path,
            is_raw,
            base_fingerprints(image),
            format!("{params:?}"),
        )
            .hash(&mut hasher);
        hasher.finish()
    };
    if keep
        && let Some((kept_key, kept)) = REPAIRED.lock().unwrap_or_else(|e| e.into_inner()).as_ref()
        && *kept_key == key
    {
        return kept.clone();
    }
    let mut rgb = display();
    core::repair(&mut rgb, w, h, params);
    let rgb = Arc::new(rgb);
    if keep {
        *REPAIRED.lock().unwrap_or_else(|e| e.into_inner()) = Some((key, rgb.clone()));
    }
    rgb
}

pub fn apply<'a>(
    image: Cow<'a, DynamicImage>,
    path: &str,
    is_raw: bool,
    adjustments: &Value,
) -> Cow<'a, DynamicImage> {
    let repair = repair_params(adjustments);
    let finish = finish_params(adjustments);
    if repair.is_noop() && finish.is_noop() {
        return image;
    }
    let (width, height) = image.dimensions();
    let (w, h) = (width as usize, height as usize);
    let display = || match image.as_rgb32f() {
        Some(rgb) => to_display(rgb, is_raw),
        None => to_display(&image.to_rgb32f(), is_raw),
    };
    let mut rgb = if repair.is_noop() {
        display()
    } else {
        repaired(&image, path, is_raw, &repair, display)
            .as_ref()
            .clone()
    };
    core::finish(&mut rgb, w, h, &finish);
    Cow::Owned(DynamicImage::ImageRgb32F(from_display(
        &rgb, width, height, is_raw,
    )))
}

/// Finds the photo on the scan and answers the rotation and crop that cut it
/// out, as adjustment keys. `None` if no border could be made out.
pub fn frame_adjustments(image: &DynamicImage, is_raw: bool, adjustments: &Value) -> Option<Value> {
    let small = downscale_f32_image(image, FRAME_ANALYSIS_DIM, FRAME_ANALYSIS_DIM);
    let steps = adjustments["orientationSteps"].as_u64().unwrap_or(0) % 4;
    let turned = apply_orientation_and_flip(small, adjustments);
    let rgb = turned.to_rgb32f();
    let (w, h) = (rgb.width() as usize, rgb.height() as usize);
    let luma = core::luma_plane(&to_display(&rgb, is_raw));
    let frame = core::find_frame(&luma, w, h)?;
    let (full_w, full_h) = match steps {
        1 | 3 => (image.height(), image.width()),
        _ => (image.width(), image.height()),
    };
    let scale = f64::from(full_w) / w as f64;
    let x = (f64::from(frame.x) * scale).ceil();
    let y = (f64::from(frame.y) * scale).ceil();
    Some(json!({
        "rotation": (f64::from(frame.rotation) * 100.0).round() / 100.0 + 0.0,
        "aspectRatio": Value::Null,
        "crop": {
            "unit": "px",
            "x": x,
            "y": y,
            "width": (f64::from(frame.width) * scale).floor().min(f64::from(full_w) - x),
            "height": (f64::from(frame.height) * scale).floor().min(f64::from(full_h) - y),
        },
    }))
}

#[tauri::command]
pub fn calculate_old_photo_frame(
    js_adjustments: Value,
    state: tauri::State<AppState>,
) -> Result<Option<Value>, String> {
    let loaded_image = state
        .original_image
        .lock()
        .unwrap()
        .clone()
        .ok_or("No image loaded to look for the photo border")?;
    Ok(frame_adjustments(
        &loaded_image.image,
        loaded_image.is_raw,
        &js_adjustments,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    fn scan() -> DynamicImage {
        // a flat grey photo with a ramp on a white lid, as the loader keeps a JPEG
        DynamicImage::ImageRgb32F(Rgb32FImage::from_fn(400, 300, |x, y| {
            if (40..360).contains(&x) && (30..250).contains(&y) {
                Rgb([0.35 + 0.3 * (x - 40) as f32 / 320.0; 3])
            } else {
                Rgb([1.0; 3])
            }
        }))
    }

    #[test]
    fn off_by_default_and_by_the_eye() {
        assert!(!is_enabled(&json!({})));
        assert!(is_enabled(&json!({ "oldPhotoTone": 100 })));
        assert!(!is_enabled(
            &json!({ "oldPhotoTone": 100, "activeTools": { "oldPhotoLook": false } })
        ));
        assert!(is_enabled(&json!({ "oldPhotoDust": 40 })));
        assert!(!is_enabled(
            &json!({ "oldPhotoDust": 40, "activeTools": { "oldPhotoRepair": false } })
        ));
        // toning needs a kind, the amount alone does nothing
        assert!(!is_enabled(&json!({ "oldPhotoToningAmount": 100 })));
        assert!(is_enabled(&json!({ "oldPhotoToning": 1 })));
    }

    #[test]
    fn untouched_picture_is_handed_back() {
        let image = scan();
        assert!(matches!(
            apply(Cow::Borrowed(&image), "a.jpg", false, &json!({})),
            Cow::Borrowed(_)
        ));
    }

    #[test]
    fn display_values_round_trip() {
        let image = scan().to_rgb32f();
        for is_raw in [false, true] {
            let back = from_display(&to_display(&image, is_raw), 400, 300, is_raw);
            for (a, b) in image.as_raw().iter().zip(back.as_raw()) {
                assert!((a - b).abs() < 2e-3, "{a} {b} raw {is_raw}");
            }
        }
    }

    #[test]
    fn tone_button_stretches_the_scan() {
        let image = scan();
        let out = apply(
            Cow::Borrowed(&image),
            "a.jpg",
            false,
            &json!({ "oldPhotoTone": 100 }),
        );
        let out = out.to_rgb32f();
        assert!(out.get_pixel(50, 140).0[1] < 0.2);
        assert!(out.get_pixel(350, 140).0[1] > 0.9);
        assert!(out.get_pixel(5, 5).0[1] > 0.99);
    }

    /// A scan file as the loader keeps it: working primaries, sRGB encoded.
    fn stored(scan: &image::RgbImage) -> DynamicImage {
        let matrix = srgb_to_working();
        DynamicImage::ImageRgb32F(Rgb32FImage::from_fn(scan.width(), scan.height(), |x, y| {
            let srgb = scan
                .get_pixel(x, y)
                .0
                .map(|v| srgb_decode(v as f32 / 255.0));
            Rgb((matrix * Vec3::from_array(srgb))
                .to_array()
                .map(|c| srgb_encode(c.max(0.0))))
        }))
    }

    fn to_file(image: &DynamicImage) -> image::RgbImage {
        let rgb = image.to_rgb32f();
        let display = to_display(&rgb, false);
        image::RgbImage::from_raw(
            rgb.width(),
            rgb.height(),
            display
                .iter()
                .map(|v| v.powf(GAMMA).max(0.0))
                .map(|v| (srgb_encode(v).clamp(0.0, 1.0) * 255.0 + 0.5) as u8)
                .collect(),
        )
        .unwrap()
    }

    // To look at a scan without the app: OLD_PHOTO_DEMO (picture file), OLD_PHOTO_DUMP
    // (folder) and OLD_PHOTO_ADJUSTMENTS (JSON with the oldPhoto keys). Writes
    // <name>-alte-fotos.png and, where a border is found, <name>-rand.png with the
    // rotation and crop of the border button applied by the app's own geometry.
    #[test]
    fn old_photo_demo() {
        let (Ok(photo), Ok(dump)) = (
            std::env::var("OLD_PHOTO_DEMO"),
            std::env::var("OLD_PHOTO_DUMP"),
        ) else {
            return;
        };
        let adjustments: Value = std::env::var("OLD_PHOTO_ADJUSTMENTS")
            .ok()
            .map(|text| serde_json::from_str(&text).expect("OLD_PHOTO_ADJUSTMENTS is JSON"))
            .unwrap_or_else(|| json!({ "oldPhotoTone": 100, "oldPhotoSharpen": 100 }));
        let image = stored(&image::open(&photo).expect("demo picture").to_rgb8());
        let name = std::path::Path::new(&photo)
            .file_stem()
            .unwrap()
            .to_string_lossy()
            .to_string();
        let started = std::time::Instant::now();
        let out = apply(Cow::Borrowed(&image), &photo, false, &adjustments);
        println!(
            "{name}: {:?} for {}x{}",
            started.elapsed(),
            image.width(),
            image.height()
        );
        to_file(&out)
            .save(format!("{dump}/{name}-alte-fotos.png"))
            .unwrap();
        let Some(frame) = frame_adjustments(&image, false, &adjustments) else {
            println!("{name}: no border found");
            return;
        };
        println!("{name}: {frame}");
        let turned = crate::render::geometry::apply_rotation(
            out.as_ref(),
            frame["rotation"].as_f64().unwrap() as f32,
        );
        let crop = &frame["crop"];
        let get = |key: &str| crop[key].as_f64().unwrap() as u32;
        let cut = turned.crop_imm(get("x"), get("y"), get("width"), get("height"));
        to_file(&cut)
            .save(format!("{dump}/{name}-rand.png"))
            .unwrap();
    }

    #[test]
    fn frame_cuts_the_lid_away() {
        let frame = frame_adjustments(&scan(), false, &json!({})).expect("frame");
        let crop = &frame["crop"];
        let get = |key: &str| crop[key].as_f64().unwrap();
        assert!(
            (get("x") - 40.0).abs() < 8.0 && (get("y") - 30.0).abs() < 8.0,
            "{frame}"
        );
        assert!(
            (get("width") - 320.0).abs() < 14.0 && (get("height") - 220.0).abs() < 14.0,
            "{frame}"
        );
        assert_eq!(frame["rotation"].as_f64(), Some(0.0));
    }
}

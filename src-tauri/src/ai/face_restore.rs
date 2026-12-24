//! Raw-o-mat: AI face restoration for scans of old prints ("Gesichter (KI)").
//!
//! A face detector (RetinaFace, MobileNet 0.25) finds the faces, GFPGAN 1.4
//! redraws each one at 512 px, and the result is laid back over the photo.
//! Only large faces are touched: the network invents what it cannot see, and a
//! small face in a group picture comes back as a different person.
//!
//! Only the brightness of the redrawn face is used, so the toning of the print
//! stays. The picture with all faces at full strength is kept in a
//! [`BaseCache`]; the strength slider is mixed in when the base image is prepared.

use crate::adjustments::old_photo::{from_display, to_display};
use crate::ai::base_cache::{BaseCache, entry_key, source_string};
use crate::app::state::{AppState, LoadedImage};
use crate::decode::formats::is_raw_file;
use crate::render::adjustment_utils::is_tool_active;
use image::imageops::FilterType;
use image::{DynamicImage, Rgb32FImage};
use ndarray::Array4;
use ort::value::Tensor;
use rayon::prelude::*;
use std::borrow::Cow;
use std::path::Path;
use std::sync::{Arc, Mutex};
use tauri::Manager;

const MODEL_TAG: &str = "face-restore-v1";
const TOOL: &str = "oldPhotoFaces";
const STRENGTH_KEY: &str = "oldPhotoFaces";
const LUMA: [f32; 3] = [0.299, 0.587, 0.114];
const DETECTOR_SIZE: u32 = 640;
const FACE_SIZE: usize = 512;
const MIN_SCORE: f32 = 0.8;
const NMS_OVERLAP: f32 = 0.4;
/// Faces narrower than this (in pixels of the photo) are left alone.
pub const MIN_FACE_WIDTH: f32 = 150.0;
/// Faces turned further than this (degrees) are left alone.
const MAX_TURN: f32 = 35.0;
/// Where eyes, nose and mouth corners sit in the 512 px picture GFPGAN was trained on.
const TEMPLATE: [[f32; 2]; 5] = [
    [192.98138, 239.94708],
    [318.90277, 240.1936],
    [256.63416, 314.01935],
    [201.26117, 371.41043],
    [313.08905, 371.15118],
];

static CACHE: BaseCache = BaseCache::new(
    "face_restore",
    "rrfr",
    b"RRFR0001",
    b"RRFR0000",
    "face-restore",
    "Face restoration",
);

type Session = Arc<Mutex<ort::session::Session>>;
pub type Sessions = (Session, Session);

pub fn initialize_cache_dir(cache_dir: &Path) {
    CACHE.initialize_dir(cache_dir);
    CACHE.set_disk_limit_gb(1);
}

pub fn cache_epoch() -> u64 {
    CACHE.epoch()
}

fn strength(adjustments: &serde_json::Value) -> f32 {
    (adjustments[STRENGTH_KEY].as_f64().unwrap_or(0.0) as f32 / 100.0).clamp(0.0, 1.0)
}

pub fn is_enabled(adjustments: &serde_json::Value) -> bool {
    strength(adjustments) > 0.0 && is_tool_active(adjustments, TOOL)
}

/// Faces are looked for in the picture as it is turned on screen.
fn orientation(adjustments: &serde_json::Value) -> u8 {
    (adjustments["orientationSteps"].as_u64().unwrap_or(0) % 4) as u8
}

/// For the cache key of the prepared base image.
pub fn hash_params(adjustments: &serde_json::Value, hasher: &mut impl std::hash::Hasher) {
    use std::hash::Hash;
    let enabled = is_enabled(adjustments);
    enabled.hash(hasher);
    if enabled {
        strength(adjustments).to_bits().hash(hasher);
        orientation(adjustments).hash(hasher);
        cache_epoch().hash(hasher);
    }
}

fn key(path: &str, adjustments: &serde_json::Value) -> String {
    entry_key(
        &source_string(path),
        &format!("{MODEL_TAG}|{}", orientation(adjustments)),
    )
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    /// x0, y0, x1, y1 in pixels.
    pub bounds: [f32; 4],
    pub score: f32,
    /// Eyes, nose, mouth corners.
    pub points: [[f32; 2]; 5],
}

fn overlap(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    let w = (a[2].min(b[2]) - a[0].max(b[0])).max(0.0);
    let h = (a[3].min(b[3]) - a[1].max(b[1])).max(0.0);
    let area = |r: &[f32; 4]| (r[2] - r[0]).max(0.0) * (r[3] - r[1]).max(0.0);
    w * h / (area(a) + area(b) - w * h).max(1e-6)
}

/// Keeps the best of overlapping finds and drops faces that are too small.
pub fn select_faces(mut found: Vec<Face>, min_width: f32) -> Vec<Face> {
    found.retain(|face| face.score >= MIN_SCORE);
    found.sort_by(|a, b| b.score.total_cmp(&a.score));
    let mut kept: Vec<Face> = Vec::new();
    for face in found {
        if kept
            .iter()
            .all(|other| overlap(&face.bounds, &other.bounds) < NMS_OVERLAP)
        {
            kept.push(face);
        }
    }
    kept.retain(|face| face.bounds[2] - face.bounds[0] >= min_width);
    kept
}

/// Turn and scale (no shear, no mirror) that takes the face points to the template:
/// `x' = a x - b y + tx`, `y' = b x + a y + ty`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Similarity {
    a: f32,
    b: f32,
    tx: f32,
    ty: f32,
}

impl Similarity {
    pub fn fit(from: &[[f32; 2]; 5], to: &[[f32; 2]; 5]) -> Option<Self> {
        let mean = |pts: &[[f32; 2]; 5]| {
            [0, 1].map(|c| pts.iter().map(|p| p[c]).sum::<f32>() / pts.len() as f32)
        };
        let (mf, mt) = (mean(from), mean(to));
        let (mut dot, mut cross, mut norm) = (0.0, 0.0, 0.0);
        for (f, t) in from.iter().zip(to) {
            let (fx, fy) = (f[0] - mf[0], f[1] - mf[1]);
            let (tx, ty) = (t[0] - mt[0], t[1] - mt[1]);
            dot += fx * tx + fy * ty;
            cross += fx * ty - fy * tx;
            norm += fx * fx + fy * fy;
        }
        if norm < 1e-3 {
            return None;
        }
        let (a, b) = (dot / norm, cross / norm);
        if a * a + b * b < 1e-8 {
            return None;
        }
        Some(Self {
            a,
            b,
            tx: mt[0] - (a * mf[0] - b * mf[1]),
            ty: mt[1] - (b * mf[0] + a * mf[1]),
        })
    }

    /// How far the face is turned away from upright, in degrees.
    pub fn turn(&self) -> f32 {
        self.b.atan2(self.a).to_degrees().abs()
    }

    pub fn apply(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        [
            self.a * x - self.b * y + self.tx,
            self.b * x + self.a * y + self.ty,
        ]
    }

    pub fn inverse(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        let scale = self.a * self.a + self.b * self.b;
        let (x, y) = (x - self.tx, y - self.ty);
        [
            (self.a * x + self.b * y) / scale,
            (-self.b * x + self.a * y) / scale,
        ]
    }
}

fn sample(rgb: &[f32], w: usize, h: usize, [x, y]: [f32; 2]) -> [f32; 3] {
    let x = x.clamp(0.0, (w - 1) as f32);
    let y = y.clamp(0.0, (h - 1) as f32);
    let (x0, y0) = (x.floor() as usize, y.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    [0, 1, 2].map(|c| {
        let at = |px: usize, py: usize| rgb[(py * w + px) * 3 + c];
        let top = at(x0, y0) + (at(x1, y0) - at(x0, y0)) * fx;
        let bottom = at(x0, y1) + (at(x1, y1) - at(x0, y1)) * fx;
        top + (bottom - top) * fy
    })
}

fn luma(p: [f32; 3]) -> f32 {
    LUMA[0] * p[0] + LUMA[1] * p[1] + LUMA[2] * p[2]
}

/// The face cut out upright at 512 px, as display values.
pub fn cut_face(rgb: &[f32], w: usize, h: usize, to_template: &Similarity) -> Vec<f32> {
    let mut crop = vec![0.0f32; FACE_SIZE * FACE_SIZE * 3];
    crop.par_chunks_exact_mut(FACE_SIZE * 3)
        .enumerate()
        .for_each(|(y, row)| {
            for (x, px) in row.as_chunks_mut::<3>().0.iter_mut().enumerate() {
                *px = sample(
                    rgb,
                    w,
                    h,
                    to_template.inverse([x as f32 + 0.5, y as f32 + 0.5]),
                );
            }
        });
    crop
}

/// How much of the redrawn face is used at a place of the 512 px picture:
/// all of it over the face, fading out towards hair, neck and the frame.
fn paste_weight(x: f32, y: f32) -> f32 {
    let size = FACE_SIZE as f32;
    let (dx, dy) = (
        (x - size * 0.5) / (size * 0.40),
        (y - size * 0.54) / (size * 0.47),
    );
    let oval = ((1.0 - (dx * dx + dy * dy).sqrt()) / 0.25).clamp(0.0, 1.0);
    let edge = (x.min(y).min(size - x).min(size - y) / 24.0).clamp(0.0, 1.0);
    let w = oval.min(edge);
    w * w * (3.0 - 2.0 * w)
}

/// Lays the brightness of the redrawn face back over the photo.
pub fn paste_face(
    rgb: &mut [f32],
    w: usize,
    h: usize,
    to_template: &Similarity,
    original: &[f32],
    restored: &[f32],
) {
    let size = FACE_SIZE as f32;
    let corners =
        [[0.0, 0.0], [size, 0.0], [0.0, size], [size, size]].map(|c| to_template.inverse(c));
    let bound = |c: usize, max: usize| {
        let lo = corners.iter().map(|p| p[c]).fold(f32::MAX, f32::min);
        let hi = corners.iter().map(|p| p[c]).fold(f32::MIN, f32::max);
        (
            (lo.floor().max(0.0) as usize).min(max),
            (hi.ceil().max(0.0) as usize + 1).min(max),
        )
    };
    let ((x0, x1), (y0, y1)) = (bound(0, w), bound(1, h));
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    rgb[y0 * w * 3..y1 * w * 3]
        .par_chunks_exact_mut(w * 3)
        .enumerate()
        .for_each(|(row, line)| {
            let y = (y0 + row) as f32 + 0.5;
            for x in x0..x1 {
                let [fx, fy] = to_template.apply([x as f32 + 0.5, y]);
                if fx < 0.0 || fy < 0.0 || fx >= size || fy >= size {
                    continue;
                }
                let weight = paste_weight(fx, fy);
                if weight <= 0.0 {
                    continue;
                }
                let at = [fx - 0.5, fy - 0.5];
                let delta = luma(sample(restored, FACE_SIZE, FACE_SIZE, at))
                    - luma(sample(original, FACE_SIZE, FACE_SIZE, at));
                for c in &mut line[x * 3..x * 3 + 3] {
                    *c = (*c + delta * weight).clamp(0.0, 1.0);
                }
            }
        });
}

fn planar(rgb: &[f32], width: usize, height: usize, map: impl Fn(f32) -> f32) -> Vec<f32> {
    let plane = width * height;
    let mut out = vec![0.0f32; plane * 3];
    for (i, px) in rgb.as_chunks::<3>().0.iter().enumerate() {
        for c in 0..3 {
            out[c * plane + i] = map(px[c]);
        }
    }
    out
}

fn detect(session: &mut ort::session::Session, upright: &Rgb32FImage) -> Result<Vec<Face>, String> {
    let (w, h) = upright.dimensions();
    let side = DETECTOR_SIZE as f32;
    let scale = side / w.max(h) as f32;
    let (sw, sh) = (
        ((w as f32 * scale).round() as u32).clamp(1, DETECTOR_SIZE),
        ((h as f32 * scale).round() as u32).clamp(1, DETECTOR_SIZE),
    );
    let small = image::imageops::resize(upright, sw, sh, FilterType::Triangle);
    let size = DETECTOR_SIZE as usize;
    let mut input = vec![0.0f32; 3 * size * size];
    for (x, y, px) in small.enumerate_pixels() {
        for c in 0..3 {
            input[c * size * size + y as usize * size + x as usize] = px.0[c].clamp(0.0, 1.0);
        }
    }
    let input = Array4::from_shape_vec((1, 3, size, size), input).map_err(|e| e.to_string())?;
    let input = Tensor::from_array(input).map_err(|e| e.to_string())?;
    let outputs = session
        .run(ort::inputs!["input" => input])
        .map_err(|e| format!("Face detection failed: {e}"))?;
    let found = outputs[0]
        .try_extract_array::<f32>()
        .map_err(|e| e.to_string())?;
    if found.ndim() != 2 || found.shape()[1] != 15 {
        return Err(format!(
            "Face detection returned an unexpected shape {:?}",
            found.shape()
        ));
    }
    // the detector answers in shares of its 640 px square
    let to_photo = side / scale;
    Ok(found
        .rows()
        .into_iter()
        .filter(|row| row[4] >= MIN_SCORE)
        .map(|row| Face {
            bounds: [0, 1, 2, 3].map(|i| row[i] * to_photo),
            score: row[4],
            points: [0, 1, 2, 3, 4].map(|i| [row[5 + 2 * i] * to_photo, row[6 + 2 * i] * to_photo]),
        })
        .collect())
}

fn redraw(session: &mut ort::session::Session, crop: &[f32]) -> Result<Vec<f32>, String> {
    let input = planar(crop, FACE_SIZE, FACE_SIZE, |v| {
        v.clamp(0.0, 1.0) * 2.0 - 1.0
    });
    let input =
        Array4::from_shape_vec((1, 3, FACE_SIZE, FACE_SIZE), input).map_err(|e| e.to_string())?;
    let input = Tensor::from_array(input).map_err(|e| e.to_string())?;
    let outputs = session
        .run(ort::inputs!["input" => input])
        .map_err(|e| format!("Face restoration failed: {e}"))?;
    let drawn = outputs[0]
        .try_extract_array::<f32>()
        .map_err(|e| e.to_string())?;
    if drawn.shape() != [1, 3, FACE_SIZE, FACE_SIZE] {
        return Err(format!(
            "Face restoration returned an unexpected shape {:?}",
            drawn.shape()
        ));
    }
    let plane = FACE_SIZE * FACE_SIZE;
    let flat: Vec<f32> = drawn.iter().copied().collect();
    let mut out = vec![0.0f32; plane * 3];
    for (i, px) in out.as_chunks_mut::<3>().0.iter_mut().enumerate() {
        for c in 0..3 {
            px[c] = ((flat[c * plane + i] + 1.0) * 0.5).clamp(0.0, 1.0);
        }
    }
    Ok(out)
}

/// Redraws every large face of `base` at full strength. The result has the size
/// and the encoding of `base`.
pub fn restore(
    sessions: &Sessions,
    base: &DynamicImage,
    is_raw: bool,
    steps: u8,
    progress: &(dyn Fn(f32) -> bool + Sync),
) -> Result<Rgb32FImage, String> {
    let stored = base.to_rgb32f();
    let (width, height) = stored.dimensions();
    let display = Rgb32FImage::from_raw(width, height, to_display(&stored, is_raw))
        .ok_or("Face restoration: picture does not match its dimensions")?;
    let upright = match steps {
        1 => image::imageops::rotate90(&display),
        2 => image::imageops::rotate180(&display),
        3 => image::imageops::rotate270(&display),
        _ => display,
    };
    let (w, h) = (upright.width() as usize, upright.height() as usize);
    let faces = {
        let mut detector = sessions.0.lock().unwrap_or_else(|e| e.into_inner());
        select_faces(detect(&mut detector, &upright)?, MIN_FACE_WIDTH)
    };
    log::info!("Face restoration: {} large face(s)", faces.len());
    let mut rgb = upright.into_raw();
    let source = rgb.clone();
    for (i, face) in faces.iter().enumerate() {
        // upstream's progress callback answers false once the run was cancelled
        if !progress(0.1 + 0.85 * i as f32 / faces.len() as f32) {
            return Err("Generation was cancelled".to_string());
        }
        let Some(to_template) = Similarity::fit(&face.points, &TEMPLATE) else {
            continue;
        };
        // A face that lies on its side or stands on its head comes from a picture
        // that is not turned upright yet; the network would draw nonsense there.
        if to_template.turn() > MAX_TURN {
            log::info!("Face restoration: skipped a face that is not upright");
            continue;
        }
        let crop = cut_face(&source, w, h, &to_template);
        let drawn = {
            let mut network = sessions.1.lock().unwrap_or_else(|e| e.into_inner());
            redraw(&mut network, &crop)?
        };
        paste_face(&mut rgb, w, h, &to_template, &crop, &drawn);
    }
    let upright = Rgb32FImage::from_raw(w as u32, h as u32, rgb)
        .ok_or("Face restoration: result does not match its dimensions")?;
    let display = match steps {
        1 => image::imageops::rotate270(&upright),
        2 => image::imageops::rotate180(&upright),
        3 => image::imageops::rotate90(&upright),
        _ => upright,
    };
    let _ = progress(0.98);
    Ok(from_display(display.as_raw(), width, height, is_raw))
}

pub fn apply<'a>(
    image: Cow<'a, DynamicImage>,
    path: &str,
    adjustments: &serde_json::Value,
) -> Cow<'a, DynamicImage> {
    if !is_enabled(adjustments) {
        return image;
    }
    let Some(entry) = CACHE.load(&key(path, adjustments), &source_string(path)) else {
        return image;
    };
    let restored = entry.to_rgb32f();
    if restored.dimensions() != (image.width(), image.height()) {
        return image;
    }
    let amount = strength(adjustments);
    let mut photo = match image {
        Cow::Borrowed(image) => image.to_rgb32f(),
        Cow::Owned(image) => image.into_rgb32f(),
    };
    photo
        .par_iter_mut()
        .zip(restored.as_raw().par_iter())
        .for_each(|(p, r)| *p += (r - *p) * amount);
    Cow::Owned(DynamicImage::ImageRgb32F(photo))
}

async fn load_sessions(app_handle: tauri::AppHandle) -> Result<Sessions, String> {
    let state = app_handle.state::<AppState>();
    crate::ai::models::get_or_init_face_restore_models(
        &app_handle,
        &state.ai_state,
        &state.ai_init_lock,
    )
    .await
    .map_err(|e| e.to_string())
}

pub fn ensure_generated(
    app_handle: &tauri::AppHandle,
    loaded_image: &LoadedImage,
    adjustments: &serde_json::Value,
) {
    // Without the model files the picture stays as it is; the panel says why.
    if !is_enabled(adjustments) || !crate::ai::models::face_restore_models_present(app_handle) {
        return;
    }
    let path = loaded_image.path.clone();
    let source = source_string(&path);
    let key = key(&path, adjustments);
    if CACHE.is_pending(&key) || CACHE.has_entry(&key, &source) {
        return;
    }
    let Some(job) = CACHE.job(key, &loaded_image.image, source) else {
        return;
    };
    let (is_raw, steps) = (loaded_image.is_raw, orientation(adjustments));
    CACHE.spawn(
        app_handle,
        loaded_image,
        job,
        false,
        load_sessions(app_handle.clone()),
        move |sessions, base, progress| restore(&sessions, base, is_raw, steps, progress),
    );
}

pub fn generate_for_base(
    app_handle: &tauri::AppHandle,
    path: &str,
    base: &DynamicImage,
    adjustments: &serde_json::Value,
) -> Result<bool, String> {
    let key = key(path, adjustments);
    if CACHE.has_entry(&key, &source_string(path))
        || !crate::ai::models::face_restore_models_present(app_handle)
    {
        return Ok(true);
    }
    let (is_raw, steps) = (is_raw_file(path), orientation(adjustments));
    CACHE.generate_blocking(
        app_handle,
        path,
        base,
        key,
        load_sessions(app_handle.clone()),
        |sessions, base, progress| restore(&sessions, base, is_raw, steps, progress),
    )
}

pub fn has_cached_entry(path: &str, adjustments: &serde_json::Value) -> bool {
    CACHE.has_entry(&key(path, adjustments), &source_string(path))
}

/// Whether both model files lie in the models folder. They are not downloaded.
#[tauri::command]
pub fn face_restore_models_ready(app_handle: tauri::AppHandle) -> bool {
    crate::ai::models::face_restore_models_present(&app_handle)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn face(x: f32, width: f32, score: f32) -> Face {
        Face {
            bounds: [x, 0.0, x + width, width * 1.3],
            score,
            points: [[0.0; 2]; 5],
        }
    }

    #[test]
    fn needs_strength_and_the_eye() {
        assert!(!is_enabled(&json!({})));
        assert!(is_enabled(&json!({ "oldPhotoFaces": 70 })));
        assert!(!is_enabled(
            &json!({ "oldPhotoFaces": 70, "activeTools": { "oldPhotoFaces": false } })
        ));
    }

    #[test]
    fn only_large_faces_once_each() {
        let kept = select_faces(
            vec![
                face(0.0, 300.0, 0.95),
                face(10.0, 300.0, 0.99),
                face(1000.0, 80.0, 0.99),
                face(2000.0, 200.0, 0.5),
                face(3000.0, 160.0, 0.9),
            ],
            MIN_FACE_WIDTH,
        );
        assert_eq!(kept.len(), 2);
        assert_eq!(kept[0].bounds[0], 10.0);
        assert_eq!(kept[1].bounds[0], 3000.0);
    }

    #[test]
    fn similarity_brings_a_turned_face_onto_the_template() {
        // the template turned by 25 degrees, half the size, moved
        let (sin, cos) = 25.0f32.to_radians().sin_cos();
        let points = TEMPLATE.map(|[x, y]| {
            [
                0.5 * (x * cos - y * sin) + 700.0,
                0.5 * (x * sin + y * cos) + 300.0,
            ]
        });
        let fit = Similarity::fit(&points, &TEMPLATE).unwrap();
        assert!((fit.turn() - 25.0).abs() < 0.01);
        for (p, t) in points.iter().zip(&TEMPLATE) {
            let [x, y] = fit.apply(*p);
            assert!((x - t[0]).abs() < 0.01 && (y - t[1]).abs() < 0.01);
            let [bx, by] = fit.inverse(*t);
            assert!((bx - p[0]).abs() < 0.01 && (by - p[1]).abs() < 0.01);
        }
    }

    #[test]
    fn pasting_changes_the_face_and_nothing_else() {
        let (w, h) = (1200usize, 900usize);
        let mut rgb = vec![0.4f32; w * h * 3];
        let before = rgb.clone();
        let points = TEMPLATE.map(|[x, y]| [x * 0.6 + 400.0, y * 0.6 + 200.0]);
        let fit = Similarity::fit(&points, &TEMPLATE).unwrap();
        let crop = cut_face(&rgb, w, h, &fit);
        let brighter: Vec<f32> = crop.iter().map(|v| v + 0.2).collect();
        paste_face(&mut rgb, w, h, &fit, &crop, &brighter);
        let at = |x: usize, y: usize| rgb[(y * w + x) * 3];
        // centre of the face: all of the change; far away: none
        let [cx, cy] = fit.inverse([256.0, 276.0]);
        assert!((at(cx as usize, cy as usize) - 0.6).abs() < 0.01);
        assert_eq!(at(50, 50), 0.4);
        assert_eq!(at(1100, 800), 0.4);
        // the corner of the 512 px picture is hair or background and stays
        let [kx, ky] = fit.inverse([10.0, 10.0]);
        assert_eq!(at(kx as usize, ky as usize), 0.4);
        assert!(rgb.iter().zip(&before).all(|(a, b)| a >= b));
    }

    /// Runs the real networks if they and the ONNX Runtime library are there
    /// (`ORT_DYLIB_PATH`): FACE_RESTORE_MODELS (folder with both .onnx files),
    /// FACE_RESTORE_PHOTO, FACE_RESTORE_STEPS (quarter turns that set the photo
    /// upright, default: all four are tried) and FACE_RESTORE_DUMP (folder for the result).
    #[test]
    fn face_restore_demo() {
        let (Ok(models), Ok(photo), Ok(dump)) = (
            std::env::var("FACE_RESTORE_MODELS"),
            std::env::var("FACE_RESTORE_PHOTO"),
            std::env::var("FACE_RESTORE_DUMP"),
        ) else {
            return;
        };
        let steps: Vec<u8> = match std::env::var("FACE_RESTORE_STEPS") {
            Ok(steps) => vec![steps.parse().unwrap()],
            Err(_) => vec![0, 1, 2, 3],
        };
        let session = |name: &str| {
            Arc::new(Mutex::new(
                crate::ai::models::session_builder()
                    .unwrap()
                    .commit_from_file(Path::new(&models).join(name))
                    .unwrap(),
            ))
        };
        let sessions = (
            session(crate::ai::models::FACE_DETECTOR_FILENAME),
            session(crate::ai::models::FACE_RESTORE_FILENAME),
        );
        let scan = image::open(&photo).expect("demo picture").to_rgb8();
        let display: Vec<f32> = scan.as_raw().iter().map(|&v| v as f32 / 255.0).collect();
        let base =
            DynamicImage::ImageRgb32F(from_display(&display, scan.width(), scan.height(), false));
        let name = Path::new(&photo).file_stem().unwrap().to_string_lossy();
        for steps in steps {
            let started = std::time::Instant::now();
            let restored = restore(&sessions, &base, false, steps, &|_| true).unwrap();
            let out = to_display(&restored, false);
            let changed = out
                .iter()
                .zip(&display)
                .filter(|(a, b)| (*a - *b).abs() > 0.004)
                .count();
            println!(
                "{name} steps {steps}: {:?}, {:.2} % changed",
                started.elapsed(),
                changed as f32 * 100.0 / out.len() as f32
            );
            if changed == 0 {
                continue;
            }
            image::RgbImage::from_raw(
                scan.width(),
                scan.height(),
                out.iter().map(|v| (v * 255.0 + 0.5) as u8).collect(),
            )
            .unwrap()
            .save(format!("{dump}/{name}-gesichter-{steps}.png"))
            .unwrap();
        }
    }
}

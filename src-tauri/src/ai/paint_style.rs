//! Painter style from a template picture ("Malstil nach Vorlage").
//!
//! A style transfer network (Magenta arbitrary image stylization) repaints the
//! photo with the brush strokes of a template picture. Only a square crop of the
//! template is shown to the network, so it picks up strokes instead of motifs,
//! and the crop's colours can be moved towards the photo's colours beforehand.
//!
//! The network result is small (512 to 1536 px on the long edge) and is kept in
//! a [`BaseCache`]. Strength, strict photo colours and detail are mixed in when
//! the base image is prepared, so these sliders need no new network run.

use crate::ai::base_cache::{BaseCache, entry_key, source_string};
use crate::app::state::{AppState, LoadedImage};
use crate::render::adjustment_utils::is_effect_enabled;
use image::imageops::FilterType;
use image::{DynamicImage, Rgb32FImage};
use ndarray::Array4;
use ort::value::Tensor;
use rayon::prelude::*;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, LazyLock, Mutex};
use tauri::Manager;

const MODEL_TAG: &str = "paint-style-v1";
const GAMMA: f32 = 2.2;
const STYLE_SIZE: u32 = 256;
const FINE_EDGE: f32 = 1536.0;
const COARSE_EDGE: f32 = 512.0;
const LUMA: [f32; 3] = [0.299, 0.587, 0.114];

pub const PARAM_KEYS: &[&str] = &[
    "paintStylePath",
    "paintStyleStrength",
    "paintStyleColor",
    "paintStyleStroke",
    "paintStyleCropSize",
    "paintStyleCropX",
    "paintStyleCropY",
    "paintStyleDetail",
];

static CACHE: BaseCache = BaseCache::new(
    "paint_style",
    "rrps",
    b"RRPS0001",
    b"RRPS0000",
    "paint-style",
    "Paint style",
);

static RUNNING: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Default::default);

/// The result shown last for a picture. It stays on screen while a run with
/// new slider values is on its way, so the picture does not flip back to the photo.
static LAST_SHOWN: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Default::default);

type Session = Arc<Mutex<ort::session::Session>>;

struct RunningGuard(String);

impl RunningGuard {
    fn claim(path: &str) -> Option<Self> {
        RUNNING
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(path.to_string())
            .then(|| Self(path.to_string()))
    }
}

impl Drop for RunningGuard {
    fn drop(&mut self) {
        RUNNING
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&self.0);
    }
}

pub fn initialize_cache_dir(cache_dir: &Path) {
    CACHE.initialize_dir(cache_dir);
    CACHE.set_disk_limit_gb(1);
}

pub fn cache_epoch() -> u64 {
    CACHE.epoch()
}

/// Everything that needs a new network run.
#[derive(Clone, Debug, PartialEq)]
pub struct Params {
    pub template: String,
    /// 0 = colours of the painting, 1 = colour statistics of the photo.
    pub colour_match: f32,
    /// Long edge of the picture the network paints.
    pub edge: u32,
    /// Crop of the template: side as a share of its short edge, centre 0..1.
    pub crop_size: f32,
    pub crop_x: f32,
    pub crop_y: f32,
}

/// Mixed in afterwards, without a new network run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mix {
    pub strength: f32,
    /// 0 = colours as painted, 1 = colours strictly from the photo.
    pub strict_colour: f32,
    /// Fine structure of the photo laid back over the strokes.
    pub detail: f32,
}

fn percent(adjustments: &serde_json::Value, key: &str, default: f64) -> f32 {
    (adjustments[key].as_f64().unwrap_or(default) as f32 / 100.0).clamp(0.0, 1.0)
}

fn template_path(adjustments: &serde_json::Value) -> Option<&str> {
    adjustments["paintStylePath"]
        .as_str()
        .filter(|path| !path.is_empty())
}

pub fn is_enabled(adjustments: &serde_json::Value) -> bool {
    is_effect_enabled(adjustments, "paintStyle", "paintStyleEnabled")
        && template_path(adjustments).is_some()
}

impl Params {
    pub fn from_adjustments(adjustments: &serde_json::Value) -> Option<Self> {
        let colour = percent(adjustments, "paintStyleColor", 50.0);
        let stroke = percent(adjustments, "paintStyleStroke", 50.0);
        let edge = FINE_EDGE + (COARSE_EDGE - FINE_EDGE) * stroke;
        Some(Self {
            template: template_path(adjustments)?.to_string(),
            colour_match: (colour * 2.0).min(1.0),
            edge: (edge / 64.0).round() as u32 * 64,
            crop_size: percent(adjustments, "paintStyleCropSize", 40.0).max(0.1),
            crop_x: percent(adjustments, "paintStyleCropX", 50.0),
            crop_y: percent(adjustments, "paintStyleCropY", 50.0),
        })
    }

    fn tag(&self) -> String {
        let template = std::fs::metadata(&self.template)
            .map(|meta| {
                let modified = meta
                    .modified()
                    .ok()
                    .and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok())
                    .unwrap_or_default();
                format!("{}:{}", meta.len(), modified.as_nanos())
            })
            .unwrap_or_default();
        format!(
            "{MODEL_TAG}|{}|{template}|{:.3}|{}|{:.3}|{:.3}|{:.3}",
            self.template, self.colour_match, self.edge, self.crop_size, self.crop_x, self.crop_y
        )
    }
}

impl Mix {
    pub fn from_adjustments(adjustments: &serde_json::Value) -> Self {
        let colour = percent(adjustments, "paintStyleColor", 50.0);
        Self {
            strength: percent(adjustments, "paintStyleStrength", 100.0),
            strict_colour: ((colour - 0.5) * 2.0).max(0.0),
            detail: percent(adjustments, "paintStyleDetail", 0.0),
        }
    }
}

fn key(path: &str, params: &Params) -> String {
    entry_key(&source_string(path), &params.tag())
}

fn encode(v: f32) -> f32 {
    v.clamp(0.0, 1.0).powf(1.0 / GAMMA)
}

fn decode(v: f32) -> f32 {
    v.clamp(0.0, 1.0).powf(GAMMA)
}

/// Size of the picture the network paints: long edge `edge`, both sides a multiple of 8.
pub fn model_size(width: u32, height: u32, edge: u32) -> (u32, u32) {
    let scale = edge as f32 / width.max(height).max(1) as f32;
    let fit = |side: u32| (((side as f32 * scale) / 8.0).round() as u32 * 8).max(64);
    (fit(width), fit(height))
}

/// The square crop of the template the network takes its strokes from.
pub fn crop_rect(width: u32, height: u32, size: f32, x: f32, y: f32) -> (u32, u32, u32) {
    let side = ((width.min(height) as f32 * size).round() as u32).clamp(1, width.min(height));
    let origin = |full: u32, centre: f32| {
        ((centre * full as f32 - side as f32 / 2.0).round() as i64).clamp(0, (full - side) as i64)
            as u32
    };
    (origin(width, x), origin(height, y), side)
}

fn load_style(params: &Params) -> Result<Vec<f32>, String> {
    let template = image::open(&params.template)
        .map_err(|e| format!("Cannot read the template picture {}: {e}", params.template))?;
    let (x, y, side) = crop_rect(
        template.width(),
        template.height(),
        params.crop_size,
        params.crop_x,
        params.crop_y,
    );
    let crop = template
        .crop_imm(x, y, side, side)
        .resize_exact(STYLE_SIZE, STYLE_SIZE, FilterType::Lanczos3)
        .to_rgb8();
    Ok(crop.as_raw().iter().map(|&v| v as f32 / 255.0).collect())
}

type Mat3 = [[f64; 3]; 3];

fn mean_and_covariance(pixels: &[f32]) -> ([f64; 3], Mat3) {
    let n = (pixels.len() / 3).max(1) as f64;
    let mut mean = [0.0f64; 3];
    for px in pixels.as_chunks::<3>().0.iter() {
        for c in 0..3 {
            mean[c] += px[c] as f64;
        }
    }
    mean.iter_mut().for_each(|m| *m /= n);
    let mut cov = [[0.0f64; 3]; 3];
    for px in pixels.as_chunks::<3>().0.iter() {
        let d = [0, 1, 2].map(|c| px[c] as f64 - mean[c]);
        for i in 0..3 {
            for j in 0..3 {
                cov[i][j] += d[i] * d[j];
            }
        }
    }
    for (i, row) in cov.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v = *v / n + if i == j { 1e-5 } else { 0.0 };
        }
    }
    (mean, cov)
}

fn mat_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

/// `a` to the power `exponent` for a symmetric positive matrix (Jacobi eigenvalues).
fn sym_pow(a: &Mat3, exponent: f64) -> Mat3 {
    let mut d = *a;
    let mut v: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..32 {
        let off = d[0][1].abs() + d[0][2].abs() + d[1][2].abs();
        if off < 1e-14 {
            break;
        }
        for (p, q) in [(0, 1), (0, 2), (1, 2)] {
            if d[p][q].abs() < 1e-18 {
                continue;
            }
            let theta = (d[q][q] - d[p][p]) / (2.0 * d[p][q]);
            let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
            let c = 1.0 / (t * t + 1.0).sqrt();
            let s = t * c;
            let mut rot: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
            rot[p][p] = c;
            rot[q][q] = c;
            rot[p][q] = s;
            rot[q][p] = -s;
            let mut rot_t = rot;
            rot_t[p][q] = -s;
            rot_t[q][p] = s;
            d = mat_mul(&mat_mul(&rot_t, &d), &rot);
            v = mat_mul(&v, &rot);
        }
    }
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = (0..3)
                .map(|k| v[i][k] * d[k][k].max(1e-8).powf(exponent) * v[j][k])
                .sum();
        }
    }
    out
}

/// Moves the colour statistics (mean and covariance) of `style` onto those of
/// `content`, mixed in by `amount`.
pub fn match_colour(style: &mut [f32], content: &[f32], amount: f32) {
    if amount <= 0.0 {
        return;
    }
    let (style_mean, style_cov) = mean_and_covariance(style);
    let (content_mean, content_cov) = mean_and_covariance(content);
    let transform = mat_mul(&sym_pow(&content_cov, 0.5), &sym_pow(&style_cov, -0.5));
    for px in style.as_chunks_mut::<3>().0.iter_mut() {
        let d = [0, 1, 2].map(|c| px[c] as f64 - style_mean[c]);
        for c in 0..3 {
            let matched = (0..3).map(|k| transform[c][k] * d[k]).sum::<f64>() + content_mean[c];
            let matched = matched.clamp(0.0, 1.0) as f32;
            px[c] += (matched - px[c]) * amount;
        }
    }
}

/// Shrinks a picture by averaging the source pixels under each new pixel.
fn shrink(image: &Rgb32FImage, width: u32, height: u32) -> Rgb32FImage {
    let (sw, sh) = (image.width() as usize, image.height() as usize);
    let (w, h) = (width as usize, height as usize);
    let raw = image.as_raw();
    let span = |i: usize, n: usize, full: usize| {
        let start = i * full / n;
        (start, ((i + 1) * full / n).max(start + 1).min(full))
    };
    let mut out = vec![0.0f32; w * h * 3];
    out.par_chunks_exact_mut(w * 3)
        .enumerate()
        .for_each(|(y, row)| {
            let (y0, y1) = span(y, h, sh);
            for (x, px) in row.as_chunks_mut::<3>().0.iter_mut().enumerate() {
                let (x0, x1) = span(x, w, sw);
                let mut sum = [0.0f32; 3];
                for sy in y0..y1 {
                    for p in raw[(sy * sw + x0) * 3..(sy * sw + x1) * 3]
                        .as_chunks::<3>()
                        .0
                        .iter()
                    {
                        for c in 0..3 {
                            sum[c] += p[c];
                        }
                    }
                }
                let n = ((y1 - y0) * (x1 - x0)) as f32;
                for c in 0..3 {
                    px[c] = sum[c] / n;
                }
            }
        });
    Rgb32FImage::from_raw(width, height, out).expect("Shrunk picture matches its dimensions")
}

fn fit(image: &Rgb32FImage, width: u32, height: u32) -> Rgb32FImage {
    if image.dimensions() == (width, height) {
        image.clone()
    } else if image.width() >= width && image.height() >= height {
        shrink(image, width, height)
    } else {
        image::imageops::resize(image, width, height, FilterType::CatmullRom)
    }
}

fn model_input(base: &DynamicImage, edge: u32) -> Rgb32FImage {
    let (w, h) = model_size(base.width(), base.height(), edge);
    let mut small = match base.as_rgb32f() {
        Some(base) => fit(base, w, h),
        None => fit(&base.to_rgb32f(), w, h),
    };
    small.par_iter_mut().for_each(|v| *v = encode(*v));
    small
}

/// Runs the network. `content` is gamma encoded; the result is linear again.
pub fn stylise(
    session: &mut ort::session::Session,
    content: Rgb32FImage,
    params: &Params,
    progress: &(dyn Fn(f32) -> bool + Sync),
) -> Result<Rgb32FImage, String> {
    let (w, h) = content.dimensions();
    let mut style = load_style(params)?;
    match_colour(&mut style, content.as_raw(), params.colour_match);
    // upstream's progress callback answers false once the run was cancelled
    if !progress(0.1) {
        return Err("Generation was cancelled".to_string());
    }

    let content = Array4::from_shape_vec((1, h as usize, w as usize, 3), content.into_raw())
        .map_err(|e| e.to_string())?;
    let side = STYLE_SIZE as usize;
    let style = Array4::from_shape_vec((1, side, side, 3), style).map_err(|e| e.to_string())?;
    let content = Tensor::from_array(content).map_err(|e| e.to_string())?;
    let style = Tensor::from_array(style).map_err(|e| e.to_string())?;

    let outputs = session
        .run(ort::inputs!["placeholder" => content, "placeholder_1" => style])
        .map_err(|e| format!("Style transfer failed: {e}"))?;
    let painted = outputs[0]
        .try_extract_array::<f32>()
        .map_err(|e| e.to_string())?;
    let shape = painted.shape().to_vec();
    if shape.len() != 4 || shape[3] != 3 {
        return Err(format!(
            "Style transfer returned an unexpected shape {shape:?}"
        ));
    }
    let data: Vec<f32> = painted.iter().map(|&v| decode(v)).collect();
    let _ = progress(0.95);
    Rgb32FImage::from_raw(shape[2] as u32, shape[1] as u32, data)
        .ok_or_else(|| "Style transfer result does not match its dimensions".to_string())
}

fn sample_row(image: &Rgb32FImage, y: f32, out: &mut [f32]) {
    let (w, h) = (image.width() as usize, image.height() as usize);
    let y = y.clamp(0.0, (h - 1) as f32);
    let (y0, fy) = (y.floor() as usize, y.fract());
    let y1 = (y0 + 1).min(h - 1);
    let raw = image.as_raw();
    let (top, bottom) = (&raw[y0 * w * 3..][..w * 3], &raw[y1 * w * 3..][..w * 3]);
    for ((o, t), b) in out.iter_mut().zip(top).zip(bottom) {
        *o = t + (b - t) * fy;
    }
}

fn sample(row: &[f32], x: f32) -> [f32; 3] {
    let w = row.len() / 3;
    let x = x.clamp(0.0, (w - 1) as f32);
    let (x0, fx) = (x.floor() as usize, x.fract());
    let x1 = (x0 + 1).min(w - 1);
    [0, 1, 2].map(|c| row[x0 * 3 + c] + (row[x1 * 3 + c] - row[x0 * 3 + c]) * fx)
}

/// Lays the small painted picture over the full-size photo.
pub fn mix(photo: &mut Rgb32FImage, painted: &Rgb32FImage, mix: Mix) {
    let (w, h) = (photo.width() as usize, photo.height() as usize);
    let (pw, ph) = (painted.width() as usize, painted.height() as usize);
    if w == 0 || h == 0 || pw == 0 || ph == 0 || mix.strength <= 0.0 {
        return;
    }
    let soft = (mix.detail > 0.0).then(|| fit(photo, pw as u32, ph as u32));
    let (scale_x, scale_y) = (pw as f32 / w as f32, ph as f32 / h as f32);

    photo.par_chunks_exact_mut(w * 3).enumerate().for_each_init(
        || (vec![0.0f32; pw * 3], vec![0.0f32; pw * 3]),
        |(painted_row, soft_row), (y, row)| {
            let sy = (y as f32 + 0.5) * scale_y - 0.5;
            sample_row(painted, sy, painted_row);
            if let Some(soft) = &soft {
                sample_row(soft, sy, soft_row);
            }
            for (x, px) in row.as_chunks_mut::<3>().0.iter_mut().enumerate() {
                let sx = (x as f32 + 0.5) * scale_x - 0.5;
                let mut out = sample(painted_row, sx);
                if mix.strict_colour > 0.0 || soft.is_some() {
                    let photo_enc = [0, 1, 2].map(|c| encode(px[c]));
                    let mut enc = out.map(encode);
                    if mix.strict_colour > 0.0 {
                        let luma = |p: &[f32; 3]| LUMA[0] * p[0] + LUMA[1] * p[1] + LUMA[2] * p[2];
                        let shift = luma(&enc) - luma(&photo_enc);
                        for c in 0..3 {
                            enc[c] += (photo_enc[c] + shift - enc[c]) * mix.strict_colour;
                        }
                    }
                    if soft.is_some() {
                        let low = sample(soft_row, sx).map(encode);
                        for c in 0..3 {
                            enc[c] += (photo_enc[c] - low[c]) * mix.detail;
                        }
                    }
                    out = enc.map(decode);
                }
                for c in 0..3 {
                    px[c] += (out[c] - px[c]) * mix.strength;
                }
            }
        },
    );
}

pub fn apply<'a>(
    image: Cow<'a, DynamicImage>,
    path: &str,
    adjustments: &serde_json::Value,
) -> Cow<'a, DynamicImage> {
    if !is_enabled(adjustments) {
        return image;
    }
    let Some(params) = Params::from_adjustments(adjustments) else {
        return image;
    };
    let source = source_string(path);
    let key = key(path, &params);
    let entry = match CACHE.load(&key, &source) {
        Some(entry) => {
            LAST_SHOWN
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(source, key);
            entry
        }
        None => {
            let last = LAST_SHOWN
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(&source)
                .cloned();
            match last.and_then(|last| CACHE.load(&last, &source)) {
                Some(entry) => entry,
                None => return image,
            }
        }
    };
    let mut photo = match image {
        Cow::Borrowed(image) => image.to_rgb32f(),
        Cow::Owned(image) => image.into_rgb32f(),
    };
    mix(
        &mut photo,
        &entry.to_rgb32f(),
        Mix::from_adjustments(adjustments),
    );
    Cow::Owned(DynamicImage::ImageRgb32F(photo))
}

async fn load_session(app_handle: tauri::AppHandle) -> Result<Session, String> {
    let state = app_handle.state::<AppState>();
    crate::ai::models::get_or_init_paint_style_model(
        &app_handle,
        &state.ai_state,
        &state.ai_init_lock,
    )
    .await
    .map_err(|e| e.to_string())
}

fn run(
    session: &Session,
    base: &DynamicImage,
    params: &Params,
    progress: &(dyn Fn(f32) -> bool + Sync),
) -> Result<Rgb32FImage, String> {
    let content = model_input(base, params.edge);
    let mut session = session.lock().unwrap_or_else(|e| e.into_inner());
    stylise(&mut session, content, params, progress)
}

pub fn ensure_generated(
    app_handle: &tauri::AppHandle,
    loaded_image: &LoadedImage,
    adjustments: &serde_json::Value,
) {
    if !is_enabled(adjustments) {
        return;
    }
    let Some(params) = Params::from_adjustments(adjustments) else {
        return;
    };
    let path = loaded_image.path.clone();
    let source = source_string(&path);
    let key = key(&path, &params);
    if CACHE.is_pending(&key) || CACHE.has_entry(&key, &source) {
        return;
    }
    // One run per picture at a time: while a slider is dragged, the next run
    // starts with the then current values once this one has finished.
    let Some(guard) = RunningGuard::claim(&path) else {
        return;
    };
    let Some(job) = CACHE.job(key, &loaded_image.image, source) else {
        return;
    };
    let session = load_session(app_handle.clone());
    CACHE.spawn(
        app_handle,
        loaded_image,
        job,
        false,
        async move { Ok((session.await?, guard)) },
        move |(session, guard), base, progress| {
            let result = run(&session, base, &params, progress);
            drop(guard);
            result
        },
    );
}

pub fn generate_for_base(
    app_handle: &tauri::AppHandle,
    path: &str,
    base: &DynamicImage,
    adjustments: &serde_json::Value,
) -> Result<bool, String> {
    let Some(params) = Params::from_adjustments(adjustments) else {
        return Ok(true);
    };
    let key = key(path, &params);
    if CACHE.has_entry(&key, &source_string(path)) {
        return Ok(true);
    }
    CACHE.generate_blocking(
        app_handle,
        path,
        base,
        key,
        load_session(app_handle.clone()),
        |session, base, progress| run(&session, base, &params, progress),
    )
}

pub fn has_cached_entry(path: &str, adjustments: &serde_json::Value) -> bool {
    Params::from_adjustments(adjustments)
        .is_none_or(|params| CACHE.has_entry(&key(path, &params), &source_string(path)))
}

#[tauri::command]
pub fn clear_paint_style_cache() -> Result<(), String> {
    LAST_SHOWN.lock().unwrap_or_else(|e| e.into_inner()).clear();
    CACHE.clear()
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplatePreview {
    data_url: String,
    width: u32,
    height: u32,
}

/// A small copy of the template picture for the panel, with its real size.
#[tauri::command]
pub async fn paint_style_template_preview(path: String) -> Result<TemplatePreview, String> {
    tauri::async_runtime::spawn_blocking(move || {
        use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
        let template =
            image::open(&path).map_err(|e| format!("Cannot read the template picture: {e}"))?;
        let small = template.thumbnail(360, 360).to_rgb8();
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 85)
            .encode_image(&small)
            .map_err(|e| e.to_string())?;
        Ok(TemplatePreview {
            data_url: format!("data:image/jpeg;base64,{}", BASE64.encode(jpeg)),
            width: template.width(),
            height: template.height(),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn image(w: u32, h: u32, f: impl Fn(u32, u32) -> [f32; 3]) -> Rgb32FImage {
        Rgb32FImage::from_fn(w, h, |x, y| image::Rgb(f(x, y)))
    }

    #[test]
    fn needs_switch_and_template() {
        assert!(!is_enabled(&json!({})));
        assert!(!is_enabled(&json!({ "paintStyleEnabled": true })));
        assert!(!is_enabled(
            &json!({ "paintStyleEnabled": true, "paintStylePath": "" })
        ));
        assert!(is_enabled(
            &json!({ "paintStyleEnabled": true, "paintStylePath": "a.jpg" })
        ));
        assert!(!is_enabled(&json!({
            "paintStyleEnabled": true,
            "paintStylePath": "a.jpg",
            "activeTools": { "paintStyle": false }
        })));
    }

    #[test]
    fn sliders_map_to_run_and_mix() {
        let adjustments = |colour: u32, stroke: u32| json!({ "paintStylePath": "a.jpg", "paintStyleColor": colour, "paintStyleStroke": stroke });
        let p = Params::from_adjustments(&adjustments(0, 0)).unwrap();
        assert_eq!((p.colour_match, p.edge), (0.0, 1536));
        let p = Params::from_adjustments(&adjustments(50, 50)).unwrap();
        assert_eq!((p.colour_match, p.edge), (1.0, 1024));
        let p = Params::from_adjustments(&adjustments(100, 100)).unwrap();
        assert_eq!((p.colour_match, p.edge), (1.0, 512));

        assert_eq!(
            Mix::from_adjustments(&adjustments(40, 0)).strict_colour,
            0.0
        );
        assert_eq!(
            Mix::from_adjustments(&adjustments(100, 0)).strict_colour,
            1.0
        );
        // Sliders that are only mixed in must not ask for a new run.
        let a =
            json!({ "paintStylePath": "a.jpg", "paintStyleColor": 60, "paintStyleStrength": 30 });
        let b = json!({ "paintStylePath": "a.jpg", "paintStyleColor": 90, "paintStyleDetail": 70 });
        assert_eq!(
            Params::from_adjustments(&a).unwrap().tag(),
            Params::from_adjustments(&b).unwrap().tag()
        );
    }

    #[test]
    fn sizes_and_crop_stay_inside() {
        assert_eq!(model_size(6000, 4000, 1024), (1024, 680));
        assert_eq!(model_size(4000, 6000, 512), (344, 512));
        assert_eq!(crop_rect(1000, 600, 0.4, 0.5, 0.5), (380, 180, 240));
        assert_eq!(crop_rect(1000, 600, 0.4, 0.0, 1.0), (0, 360, 240));
        assert_eq!(crop_rect(1000, 600, 1.0, 1.0, 0.5), (400, 0, 600));
    }

    #[test]
    fn colour_match_moves_statistics_onto_the_photo() {
        let style_img = image(32, 32, |x, y| {
            [
                0.6 + 0.3 * (x as f32 / 31.0),
                0.2 + 0.1 * (y as f32 / 31.0),
                0.1 + 0.05 * ((x * 7 + y * 3) % 11) as f32 / 10.0,
            ]
        });
        let content_img = image(40, 20, |x, y| {
            [
                0.1 + 0.2 * (y as f32 / 19.0),
                0.3 + 0.4 * (x as f32 / 39.0),
                0.5 + 0.3 * ((x * 5 + y * 9) % 13) as f32 / 12.0,
            ]
        });
        let mut style = style_img.as_raw().clone();
        match_colour(&mut style, content_img.as_raw(), 1.0);
        let (mean, cov) = mean_and_covariance(&style);
        let (want_mean, want_cov) = mean_and_covariance(content_img.as_raw());
        for c in 0..3 {
            assert!(
                (mean[c] - want_mean[c]).abs() < 0.01,
                "{mean:?} {want_mean:?}"
            );
            assert!(
                (cov[c][c] - want_cov[c][c]).abs() < 0.2 * want_cov[c][c] + 1e-4,
                "{cov:?} {want_cov:?}"
            );
        }

        let mut untouched = style_img.as_raw().clone();
        match_colour(&mut untouched, content_img.as_raw(), 0.0);
        assert_eq!(&untouched, style_img.as_raw());
    }

    #[test]
    fn matrix_power_is_a_square_root() {
        let a: Mat3 = [[0.9, 0.2, 0.1], [0.2, 0.5, 0.05], [0.1, 0.05, 0.3]];
        let root = sym_pow(&a, 0.5);
        let back = mat_mul(&root, &root);
        for i in 0..3 {
            for j in 0..3 {
                assert!((back[i][j] - a[i][j]).abs() < 1e-9);
            }
        }
        let identity = mat_mul(&sym_pow(&a, -0.5), &root);
        for (i, row) in identity.iter().enumerate() {
            for (j, v) in row.iter().enumerate() {
                assert!((v - if i == j { 1.0 } else { 0.0 }).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn shrink_averages() {
        let source = image(8, 4, |x, _| [x as f32, 1.0, 0.0]);
        let small = shrink(&source, 2, 1);
        assert_eq!(small.get_pixel(0, 0).0, [1.5, 1.0, 0.0]);
        assert_eq!(small.get_pixel(1, 0).0, [5.5, 1.0, 0.0]);
        let odd = shrink(&image(5, 3, |_, _| [0.25, 0.5, 0.75]), 2, 2);
        assert!(odd.pixels().all(|p| p.0 == [0.25, 0.5, 0.75]));
    }

    #[test]
    fn mix_blends_by_strength() {
        let photo = image(16, 8, |_, _| [0.2, 0.4, 0.6]);
        let painted = image(4, 2, |_, _| [0.8, 0.1, 0.3]);
        let run = |strength: f32, strict_colour: f32, detail: f32| {
            let mut out = photo.clone();
            mix(
                &mut out,
                &painted,
                Mix {
                    strength,
                    strict_colour,
                    detail,
                },
            );
            *out.get_pixel(7, 3)
        };
        assert_eq!(run(0.0, 0.0, 0.0).0, [0.2, 0.4, 0.6]);
        let full = run(1.0, 0.0, 0.0).0;
        assert!((full[0] - 0.8).abs() < 1e-5 && (full[1] - 0.1).abs() < 1e-5);
        let half = run(0.5, 0.0, 0.0).0;
        assert!((half[0] - 0.5).abs() < 1e-5);

        // Strict photo colours: channel differences of the photo survive.
        let strict = run(1.0, 1.0, 0.0).0.map(encode);
        let photo_enc = [0.2f32, 0.4, 0.6].map(encode);
        assert!(((strict[1] - strict[0]) - (photo_enc[1] - photo_enc[0])).abs() < 1e-3);
        // A flat photo has no fine structure to bring back.
        let detail = run(1.0, 0.0, 1.0).0;
        assert!((detail[0] - 0.8).abs() < 1e-3);
    }

    /// Runs the real network when `PAINT_STYLE_MODEL` (the ONNX file),
    /// `PAINT_STYLE_PHOTO` and `PAINT_STYLE_TEMPLATE` are set and an ONNX
    /// Runtime library is available (`ORT_DYLIB_PATH`). `PAINT_STYLE_DUMP`
    /// names a folder for the resulting pictures.
    #[test]
    fn real_model_paints_a_photo() {
        let (Ok(model), Ok(photo), Ok(template)) = (
            std::env::var("PAINT_STYLE_MODEL"),
            std::env::var("PAINT_STYLE_PHOTO"),
            std::env::var("PAINT_STYLE_TEMPLATE"),
        ) else {
            return;
        };
        let mut session = crate::ai::models::session_builder()
            .unwrap()
            .commit_from_file(model)
            .unwrap();
        // The app works on linear pictures.
        let mut base = image::open(photo).unwrap().into_rgb32f();
        base.par_iter_mut().for_each(|v| *v = v.powf(GAMMA));
        let base = DynamicImage::ImageRgb32F(base);
        for (name, colour, stroke, detail) in [
            ("gemaelde", 0, 50, 0),
            ("halb", 25, 50, 0),
            ("foto", 50, 50, 0),
            ("foto-streng", 100, 50, 0),
            ("grob", 25, 100, 0),
            ("fein-motivtreu", 25, 0, 50),
        ] {
            let crop: Vec<f64> = std::env::var("PAINT_STYLE_CROP")
                .unwrap_or_else(|_| "50,50,40".to_string())
                .split(',')
                .filter_map(|v| v.parse().ok())
                .collect();
            let adjustments = json!({
                "paintStyleCropX": crop[0],
                "paintStyleCropY": crop[1],
                "paintStyleCropSize": crop[2],
                "paintStylePath": template,
                "paintStyleColor": colour,
                "paintStyleStroke": stroke,
                "paintStyleDetail": detail,
            });
            let params = Params::from_adjustments(&adjustments).unwrap();
            let started = std::time::Instant::now();
            let painted = stylise(
                &mut session,
                model_input(&base, params.edge),
                &params,
                &|_| true,
            )
            .unwrap();
            println!(
                "{name}: {}x{} in {:.1} s",
                painted.width(),
                painted.height(),
                started.elapsed().as_secs_f32()
            );
            assert_eq!(painted.width().max(painted.height()), params.edge);
            let mut out = base.to_rgb32f();
            mix(&mut out, &painted, Mix::from_adjustments(&adjustments));
            let differs = out
                .as_raw()
                .iter()
                .zip(base.to_rgb32f().as_raw())
                .filter(|(a, b)| (**a - **b).abs() > 0.02)
                .count();
            assert!(
                differs > out.as_raw().len() / 10,
                "{name}: picture unchanged"
            );
            if let Ok(dir) = std::env::var("PAINT_STYLE_DUMP") {
                out.par_iter_mut().for_each(|v| *v = encode(*v));
                DynamicImage::ImageRgb32F(out)
                    .to_rgb8()
                    .save(Path::new(&dir).join(format!("{name}.jpg")))
                    .unwrap();
            }
        }
    }
}

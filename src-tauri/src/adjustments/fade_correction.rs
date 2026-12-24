// Raw-o-mat: removes the colour cast of faded prints and slides (the red or magenta
// cast of photos from the 1970s and 1980s, where the cyan dye has gone first).
//
// The picture is measured once: per channel a black point, a white point and a
// mid-tone gamma. These nine numbers are stored with the adjustments and applied
// by `apply_fade_correction` in shaders/raw_o_mat.wgsl ahead of white balance, on
// the same values that are measured here, so sliders, thumbnails and export agree.
use crate::app::state::AppState;
use crate::render::adjustment_utils::is_tool_active;
use crate::render::color_space::{srgb_decode, working_to_srgb};
use crate::render::image_processing::downscale_f32_image;
use glam::Vec3;
use image::DynamicImage;
use serde_json::{Value, json};

const ANALYSIS_MAX_DIM: u32 = 1024;
/// Outer part of the picture that is not measured: scanner lid, print border, slide mount.
const BORDER_SHARE: f32 = 0.05;
const LOW_PERCENTILE: f64 = 0.005;
const HIGH_PERCENTILE: f64 = 0.995;
/// A black point above this or a white point below it is not believed.
const MAX_BLACK: f32 = 0.45;
const MIN_WHITE: f32 = 0.55;
const MIN_RANGE: f32 = 0.15;
const MIN_GAMMA: f32 = 0.67;
const MAX_GAMMA: f32 = 1.5;
/// Display gamma the levels are worked out in. Must match FADE_GAMMA in raw_o_mat.wgsl.
pub const FADE_GAMMA: f32 = 2.2;
/// Share of the mid-tone balance used unless the slider says otherwise. Full balance
/// turns real prints cool (pale skin), measured on scans of 1970s prints.
const DEFAULT_MIDTONES: f32 = 70.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FadeCorrection {
    pub black: [f32; 3],
    pub white: [f32; 3],
    pub gamma: [f32; 3],
}

impl Default for FadeCorrection {
    fn default() -> Self {
        Self {
            black: [0.0; 3],
            white: [1.0; 3],
            gamma: [1.0; 3],
        }
    }
}

fn encode(linear: f32) -> f32 {
    if linear.is_finite() {
        linear.max(0.0).powf(1.0 / FADE_GAMMA)
    } else {
        0.0
    }
}

fn percentile(sorted: &[f32], share: f64) -> f32 {
    let at = ((sorted.len() - 1) as f64 * share).round() as usize;
    sorted[at]
}

/// One stored pixel as the shader stage sees it: linear, sRGB primaries, display gamma.
fn measured(pixel: [f32; 3], is_raw: bool) -> [f32; 3] {
    let linear = if is_raw {
        pixel
    } else {
        pixel.map(srgb_decode)
    };
    (working_to_srgb() * Vec3::from_array(linear))
        .to_array()
        .map(encode)
}

/// Measures `image` on the values `apply_fade_correction` works on.
pub fn analyse(image: &DynamicImage, is_raw: bool) -> FadeCorrection {
    let small = downscale_f32_image(image, ANALYSIS_MAX_DIM, ANALYSIS_MAX_DIM).to_rgb32f();
    let (width, height) = small.dimensions();
    if width == 0 || height == 0 {
        return FadeCorrection::default();
    }
    let margin_x = (width as f32 * BORDER_SHARE) as u32;
    let margin_y = (height as f32 * BORDER_SHARE) as u32;

    let mut pixels: Vec<[f32; 3]> = Vec::with_capacity((width * height) as usize);
    for y in margin_y..height - margin_y {
        for x in margin_x..width - margin_x {
            pixels.push(measured(small.get_pixel(x, y).0, is_raw));
        }
    }
    if pixels.len() < 16 {
        return FadeCorrection::default();
    }

    let mut result = FadeCorrection::default();
    for c in 0..3 {
        let mut values: Vec<f32> = pixels.iter().map(|p| p[c]).collect();
        values.sort_unstable_by(f32::total_cmp);
        let mut black = percentile(&values, LOW_PERCENTILE).clamp(0.0, MAX_BLACK);
        let mut white = percentile(&values, HIGH_PERCENTILE).max(MIN_WHITE);
        if white - black < MIN_RANGE {
            let centre = (white + black) * 0.5;
            black = (centre - MIN_RANGE * 0.5).max(0.0);
            white = black + MIN_RANGE;
        }
        result.black[c] = black;
        result.white[c] = white;
    }

    // Mid-tones: after the stretch the three channels should average the same over
    // the pixels of medium brightness. That takes the cast out of the middle, where
    // black and white point alone leave it.
    let mut sums = [0.0f64; 3];
    let mut count = 0u32;
    for p in &pixels {
        let s: [f32; 3] = std::array::from_fn(|c| {
            ((p[c] - result.black[c]) / (result.white[c] - result.black[c])).clamp(0.0, 1.0)
        });
        let brightness = (s[0] + s[1] + s[2]) / 3.0;
        if (0.2..=0.8).contains(&brightness) {
            for c in 0..3 {
                sums[c] += s[c] as f64;
            }
            count += 1;
        }
    }
    if count as usize >= pixels.len() / 50 {
        let means = sums.map(|s| (s / count as f64) as f32);
        let target = (means[0] + means[1] + means[2]) / 3.0;
        if target > 0.05 && target < 0.95 {
            for c in 0..3 {
                let mean = means[c].clamp(0.02, 0.98);
                result.gamma[c] = (target.ln() / mean.ln()).clamp(MIN_GAMMA, MAX_GAMMA);
            }
        }
    }
    result
}

const BLACK_KEYS: [&str; 3] = ["fadeBlackR", "fadeBlackG", "fadeBlackB"];
const WHITE_KEYS: [&str; 3] = ["fadeWhiteR", "fadeWhiteG", "fadeWhiteB"];
const GAMMA_KEYS: [&str; 3] = ["fadeGammaR", "fadeGammaG", "fadeGammaB"];

fn round4(v: f32) -> f64 {
    (v as f64 * 10000.0).round() / 10000.0
}

/// The measurement as adjustment keys. Strength goes to 100 so the result shows at
/// once, mid-tones back to their default.
pub fn to_json(correction: &FadeCorrection) -> Value {
    let mut map = serde_json::Map::new();
    for c in 0..3 {
        map.insert(BLACK_KEYS[c].into(), json!(round4(correction.black[c])));
        map.insert(WHITE_KEYS[c].into(), json!(round4(correction.white[c])));
        map.insert(GAMMA_KEYS[c].into(), json!(round4(correction.gamma[c])));
    }
    map.insert("fadeAmount".into(), json!(100));
    map.insert("fadeMidtones".into(), json!(DEFAULT_MIDTONES));
    Value::Object(map)
}

/// The three vectors for the shader: black (w = strength 0..1), white, gamma.
pub fn uniforms(adjustments: &Value) -> [[f32; 4]; 3] {
    let number = |key: &str, default: f32| {
        adjustments
            .get(key)
            .and_then(Value::as_f64)
            .map(|v| v as f32)
            .filter(|v| v.is_finite())
            .unwrap_or(default)
    };
    let amount = if is_tool_active(adjustments, "fadeCorrection") {
        (number("fadeAmount", 0.0) / 100.0).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let midtones = (number("fadeMidtones", DEFAULT_MIDTONES) / 100.0).clamp(0.0, 1.0);
    let mut black = [0.0, 0.0, 0.0, amount];
    let mut white = [1.0, 1.0, 1.0, 0.0];
    let mut gamma = [1.0, 1.0, 1.0, 0.0];
    for c in 0..3 {
        black[c] = number(BLACK_KEYS[c], 0.0).clamp(0.0, 0.9);
        white[c] = number(WHITE_KEYS[c], 1.0).max(black[c] + 0.05);
        let g = number(GAMMA_KEYS[c], 1.0).clamp(0.25, 4.0);
        gamma[c] = 1.0 + (g - 1.0) * midtones;
    }
    [black, white, gamma]
}

#[tauri::command]
pub fn calculate_fade_correction(state: tauri::State<AppState>) -> Result<Value, String> {
    let loaded_image = state
        .original_image
        .lock()
        .unwrap()
        .clone()
        .ok_or("No image loaded for the fade correction")?;
    Ok(to_json(&analyse(&loaded_image.image, loaded_image.is_raw)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::color_space::{srgb_encode, srgb_to_working};
    use image::{Rgb, Rgb32FImage};

    // A scan value as the loader keeps it: working primaries, sRGB encoded.
    fn stored(srgb: [f32; 3]) -> [f32; 3] {
        (srgb_to_working() * Vec3::from_array(srgb.map(srgb_decode)))
            .to_array()
            .map(|c| srgb_encode(c.max(0.0)))
    }

    // What the shader does, on one sRGB-encoded value triple at full strength.
    fn apply(correction: &FadeCorrection, srgb: [f32; 3]) -> [f32; 3] {
        let e = measured(stored(srgb), false);
        std::array::from_fn(|c| {
            ((e[c] - correction.black[c]) / (correction.white[c] - correction.black[c]))
                .max(0.0)
                .powf(correction.gamma[c])
        })
    }

    fn picture(fade: impl Fn([f32; 3]) -> [f32; 3]) -> DynamicImage {
        let mut img = Rgb32FImage::new(256, 160);
        for (x, y, p) in img.enumerate_pixels_mut() {
            // four grey ramps side by side, with a colour wobble that averages out
            let level = ((x * 4) % 256) as f32 / 255.0;
            let wobble = 0.08 * ((y as f32) * 0.4).sin();
            *p = Rgb(stored(fade([
                (level + wobble).clamp(0.0, 1.0),
                level,
                (level - wobble).clamp(0.0, 1.0),
            ])));
        }
        DynamicImage::ImageRgb32F(img)
    }

    #[test]
    fn neutral_picture_stays_as_it_is() {
        let c = analyse(&picture(|p| p), false);
        for ch in 0..3 {
            assert!(c.black[ch] < 0.03, "{c:?}");
            assert!(c.white[ch] > 0.97, "{c:?}");
            assert!((c.gamma[ch] - 1.0).abs() < 0.05, "{c:?}");
        }
    }

    #[test]
    fn red_cast_is_taken_out() {
        // red lifted in the shadows and flattened, blue dulled: a faded print
        let faded = |p: [f32; 3]| {
            [
                0.30 + 0.65 * p[0].powf(0.8),
                0.10 + 0.70 * p[1],
                0.08 + 0.62 * p[2].powf(1.15),
            ]
        };
        let image = picture(faded);
        let c = analyse(&image, false);
        assert!(c.black[0] > c.black[1] + 0.1, "{c:?}");
        for grey in [0.15f32, 0.3, 0.5, 0.7, 0.85] {
            let before = faded([grey; 3]);
            let after = apply(&c, before);
            let cast_before = before[0] - before[2];
            let cast_after = (after[0] - after[2]).abs();
            assert!(cast_before > 0.15);
            assert!(
                cast_after < 0.05,
                "grey {grey}: {before:?} -> {after:?} with {c:?}"
            );
        }
    }

    #[test]
    fn uniforms_default_to_no_change() {
        let u = uniforms(&json!({}));
        assert_eq!(u[0], [0.0, 0.0, 0.0, 0.0]);
        assert_eq!(u[1], [1.0, 1.0, 1.0, 0.0]);
        assert_eq!(u[2], [1.0, 1.0, 1.0, 0.0]);
        let mut adjustments = to_json(&FadeCorrection {
            black: [0.3, 0.1, 0.1],
            white: [0.9, 0.8, 0.7],
            gamma: [1.2, 1.0, 0.8],
        });
        adjustments["fadeMidtones"] = json!(50);
        let u = uniforms(&adjustments);
        assert_eq!(u[0], [0.3, 0.1, 0.1, 1.0]);
        adjustments["activeTools"] = json!({ "fadeCorrection": false });
        assert_eq!(uniforms(&adjustments)[0][3], 0.0);
        assert!((u[2][0] - 1.1).abs() < 1e-5 && (u[2][2] - 0.9).abs() < 1e-5);
    }
}

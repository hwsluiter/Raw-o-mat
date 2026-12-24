// Raw-o-mat: picture maths of the old photo tools ("Alte Fotos").
//
// Everything here works on display values (0..1, gamma encoded, sRGB primaries),
// interleaved RGB, and knows nothing about the app. `mod.rs` converts the base
// image to and from these values and reads the sliders.
//
// The tools come in two groups. `repair` changes the picture content (uneven
// fading, dust, cracks, paper texture) and is slow; `finish` is the look
// (toning, exposure and contrast, sharpness) and is fast.
use rayon::prelude::*;

const LUMA: [f32; 3] = [0.299, 0.587, 0.114];
/// Display value from which on a pixel counts as scanner lid or paper border.
const PAPER_LEVEL: f32 = 0.84;
/// Share of a row or column that has to be darker than paper to belong to the photo.
const PHOTO_SHARE: f32 = 0.25;
/// The measured area is pulled in by this share, away from deckle edges.
const AREA_INSET: f32 = 0.03;
/// Target black and white of the tone button: not quite 0 and 1.
const TARGET_BLACK: f32 = 6.0 / 255.0;
const TARGET_WHITE: f32 = 250.0 / 255.0;
/// Scans this size (long edge) are what the pixel radii were tuned on (600 dpi prints).
const REFERENCE_EDGE: f32 = 2500.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Repair {
    pub even: f32,
    pub dust: f32,
    pub cracks: f32,
    pub smooth: f32,
}

impl Repair {
    pub fn is_noop(&self) -> bool {
        self.even <= 0.0 && self.dust <= 0.0 && self.cracks <= 0.0 && self.smooth <= 0.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Toning {
    #[default]
    Keep,
    Neutral,
    Sepia,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Finish {
    pub toning: Toning,
    pub toning_amount: f32,
    pub tone: f32,
    pub sharpen: f32,
}

impl Finish {
    pub fn is_noop(&self) -> bool {
        (self.toning == Toning::Keep || self.toning_amount <= 0.0)
            && self.tone <= 0.0
            && self.sharpen <= 0.0
    }
}

pub fn luma_plane(rgb: &[f32]) -> Vec<f32> {
    rgb.par_chunks_exact(3)
        .map(|p| LUMA[0] * p[0] + LUMA[1] * p[1] + LUMA[2] * p[2])
        .collect()
}

fn add_luma_delta(rgb: &mut [f32], delta: &[f32]) {
    rgb.par_chunks_exact_mut(3)
        .zip(delta.par_iter())
        .for_each(|(p, d)| {
            for c in p {
                *c = (*c + d).clamp(0.0, 1.0);
            }
        });
}

fn pixel_scale(w: usize, h: usize) -> f32 {
    (w.max(h) as f32 / REFERENCE_EDGE).clamp(0.25, 3.0)
}

// ---------------------------------------------------------------- filters

fn convolve_rows(src: &[f32], w: usize, kernel: &[f32]) -> Vec<f32> {
    let r = kernel.len() / 2;
    let mut out = vec![0.0f32; src.len()];
    out.par_chunks_exact_mut(w)
        .zip(src.par_chunks_exact(w))
        .for_each(|(o, s)| {
            for (x, v) in o.iter_mut().enumerate() {
                let mut sum = 0.0;
                for (k, weight) in kernel.iter().enumerate() {
                    let sx = (x + k).saturating_sub(r).min(w - 1);
                    sum += s[sx] * weight;
                }
                *v = sum;
            }
        });
    out
}

fn transpose(src: &[f32], w: usize, h: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; src.len()];
    out.par_chunks_exact_mut(h)
        .enumerate()
        .for_each(|(x, col)| {
            for (y, v) in col.iter_mut().enumerate() {
                *v = src[y * w + x];
            }
        });
    out
}

/// Gaussian blur with a real kernel; meant for small sigmas.
pub fn gauss(src: &[f32], w: usize, h: usize, sigma: f32) -> Vec<f32> {
    if sigma <= 0.05 || w == 0 || h == 0 {
        return src.to_vec();
    }
    let r = (sigma * 3.0).ceil().max(1.0) as usize;
    let mut kernel: Vec<f32> = (0..=2 * r)
        .map(|i| {
            let d = i as f32 - r as f32;
            (-d * d / (2.0 * sigma * sigma)).exp()
        })
        .collect();
    let sum: f32 = kernel.iter().sum();
    kernel.iter_mut().for_each(|k| *k /= sum);
    let rows = convolve_rows(src, w, &kernel);
    let cols = convolve_rows(&transpose(&rows, w, h), h, &kernel);
    transpose(&cols, h, w)
}

fn shrink_plane(src: &[f32], w: usize, h: usize, f: usize) -> (Vec<f32>, usize, usize) {
    if f <= 1 {
        return (src.to_vec(), w, h);
    }
    let (sw, sh) = (w.div_ceil(f), h.div_ceil(f));
    let mut out = vec![0.0f32; sw * sh];
    out.par_chunks_exact_mut(sw)
        .enumerate()
        .for_each(|(y, row)| {
            let (y0, y1) = (y * f, ((y + 1) * f).min(h));
            for (x, v) in row.iter_mut().enumerate() {
                let (x0, x1) = (x * f, ((x + 1) * f).min(w));
                let mut sum = 0.0;
                for sy in y0..y1 {
                    sum += src[sy * w + x0..sy * w + x1].iter().sum::<f32>();
                }
                *v = sum / ((y1 - y0) * (x1 - x0)) as f32;
            }
        });
    (out, sw, sh)
}

fn sample_bilinear(src: &[f32], w: usize, h: usize, x: f32, y: f32) -> f32 {
    let x = x.clamp(0.0, (w - 1) as f32);
    let y = y.clamp(0.0, (h - 1) as f32);
    let (x0, y0) = (x.floor() as usize, y.floor() as usize);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let top = src[y0 * w + x0] + (src[y0 * w + x1] - src[y0 * w + x0]) * fx;
    let bottom = src[y1 * w + x0] + (src[y1 * w + x1] - src[y1 * w + x0]) * fx;
    top + (bottom - top) * fy
}

/// Gaussian blur for wide sigmas: blurred on a shrunk copy and blown up again.
pub fn gauss_wide(src: &[f32], w: usize, h: usize, sigma: f32) -> Vec<f32> {
    let f = ((sigma / 3.0).floor() as usize).max(1);
    if f == 1 {
        return gauss(src, w, h, sigma);
    }
    let (small, sw, sh) = shrink_plane(src, w, h, f);
    let blurred = gauss(&small, sw, sh, sigma / f as f32);
    let mut out = vec![0.0f32; w * h];
    out.par_chunks_exact_mut(w)
        .enumerate()
        .for_each(|(y, row)| {
            let sy = (y as f32 + 0.5) / f as f32 - 0.5;
            for (x, v) in row.iter_mut().enumerate() {
                let sx = (x as f32 + 0.5) / f as f32 - 0.5;
                *v = sample_bilinear(&blurred, sw, sh, sx, sy);
            }
        });
    out
}

fn box_rows(src: &[f32], w: usize, r: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; src.len()];
    out.par_chunks_exact_mut(w)
        .zip(src.par_chunks_exact(w))
        .for_each(|(o, s)| {
            let at = |i: isize| s[i.clamp(0, w as isize - 1) as usize];
            let mut sum: f32 = (-(r as isize)..=r as isize).map(at).sum();
            let n = (2 * r + 1) as f32;
            for (x, v) in o.iter_mut().enumerate() {
                *v = sum / n;
                sum += at(x as isize + r as isize + 1) - at(x as isize - r as isize);
            }
        });
    out
}

fn box_blur(src: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let rows = box_rows(src, w, r);
    let cols = box_rows(&transpose(&rows, w, h), h, r);
    transpose(&cols, h, w)
}

/// Minimum (`max == false`) or maximum over a square window.
fn extreme_rows(src: &[f32], w: usize, r: usize, max: bool) -> Vec<f32> {
    let mut out = vec![0.0f32; src.len()];
    out.par_chunks_exact_mut(w)
        .zip(src.par_chunks_exact(w))
        .for_each(|(o, s)| {
            for (x, v) in o.iter_mut().enumerate() {
                let window = &s[x.saturating_sub(r)..(x + r + 1).min(w)];
                *v = if max {
                    window.iter().copied().fold(f32::MIN, f32::max)
                } else {
                    window.iter().copied().fold(f32::MAX, f32::min)
                };
            }
        });
    out
}

fn extreme(src: &[f32], w: usize, h: usize, r: usize, max: bool) -> Vec<f32> {
    let rows = extreme_rows(src, w, r, max);
    let cols = extreme_rows(&transpose(&rows, w, h), h, r, max);
    transpose(&cols, h, w)
}

fn median(src: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; src.len()];
    out.par_chunks_exact_mut(w).enumerate().for_each_init(
        || Vec::with_capacity((2 * r + 1) * (2 * r + 1)),
        |window, (y, row)| {
            let (y0, y1) = (y.saturating_sub(r), (y + r + 1).min(h));
            for (x, v) in row.iter_mut().enumerate() {
                let (x0, x1) = (x.saturating_sub(r), (x + r + 1).min(w));
                window.clear();
                for sy in y0..y1 {
                    window.extend_from_slice(&src[sy * w + x0..sy * w + x1]);
                }
                let mid = window.len() / 2;
                *v = *window.select_nth_unstable_by(mid, f32::total_cmp).1;
            }
        },
    );
    out
}

// ---------------------------------------------------------------- measuring

/// The photo itself, without the white scanner lid and the paper border.
/// `inset` pulls the rectangle in by a share of its size.
pub fn photo_area(luma: &[f32], w: usize, h: usize, inset: f32) -> Rect {
    let full = Rect {
        x0: 0,
        y0: 0,
        x1: w,
        y1: h,
    };
    if w < 32 || h < 32 {
        return full;
    }
    let f = (w.max(h) / 400).max(1);
    let (small, sw, sh) = shrink_plane(luma, w, h, f);
    let small = box_blur(&small, sw, sh, 1);
    let dark = |x: usize, y: usize| small[y * sw + x] < PAPER_LEVEL;
    let rows: Vec<usize> = (0..sh)
        .filter(|&y| (0..sw).filter(|&x| dark(x, y)).count() as f32 > PHOTO_SHARE * sw as f32)
        .collect();
    let cols: Vec<usize> = (0..sw)
        .filter(|&x| (0..sh).filter(|&y| dark(x, y)).count() as f32 > PHOTO_SHARE * sh as f32)
        .collect();
    let (Some(&r0), Some(&r1), Some(&c0), Some(&c1)) =
        (rows.first(), rows.last(), cols.first(), cols.last())
    else {
        return full;
    };
    if r1 - r0 < sh / 8 || c1 - c0 < sw / 8 {
        return full;
    }
    let (x0, x1) = (c0 * f, ((c1 + 1) * f).min(w));
    let (y0, y1) = (r0 * f, ((r1 + 1) * f).min(h));
    let (dx, dy) = (
        ((x1 - x0) as f32 * inset) as usize,
        ((y1 - y0) as f32 * inset) as usize,
    );
    Rect {
        x0: x0 + dx,
        y0: y0 + dy,
        x1: x1 - dx,
        y1: y1 - dy,
    }
}

const BINS: usize = 1024;

fn histogram(luma: &[f32], w: usize, area: Rect) -> (Vec<u32>, u32) {
    let mut bins = vec![0u32; BINS];
    let mut count = 0;
    for y in area.y0..area.y1 {
        for v in &luma[y * w + area.x0..y * w + area.x1] {
            bins[((v.clamp(0.0, 1.0) * (BINS - 1) as f32) as usize).min(BINS - 1)] += 1;
            count += 1;
        }
    }
    (bins, count)
}

fn percentile(bins: &[u32], count: u32, share: f32) -> f32 {
    let target = (count as f32 * share) as u32;
    let mut seen = 0;
    for (i, n) in bins.iter().enumerate() {
        seen += n;
        if seen > target {
            return i as f32 / (BINS - 1) as f32;
        }
    }
    1.0
}

/// Black point, white point and mid-tone gamma of the tone button.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToneCurve {
    pub black: f32,
    pub white: f32,
    pub gamma: f32,
}

pub fn measure_tone(luma: &[f32], w: usize, h: usize) -> ToneCurve {
    let area = photo_area(luma, w, h, AREA_INSET);
    let (bins, count) = histogram(luma, w, area);
    if count < 64 {
        return ToneCurve {
            black: 0.0,
            white: 1.0,
            gamma: 1.0,
        };
    }
    let black = percentile(&bins, count, 0.003);
    let white = percentile(&bins, count, 0.997).max(black + 40.0 / 255.0);
    // median of the stretched values that are neither clipped black nor paper white
    let stretch = |i: usize| (i as f32 / (BINS - 1) as f32 - black) / (white - black);
    let core: u32 = (0..BINS)
        .filter(|&i| (0.03..0.97).contains(&stretch(i)))
        .map(|i| bins[i])
        .sum();
    let mut median = 0.45;
    if core > 1000 {
        let mut seen = 0;
        for i in (0..BINS).filter(|&i| (0.03..0.97).contains(&stretch(i))) {
            seen += bins[i];
            if seen * 2 >= core {
                median = stretch(i);
                break;
            }
        }
    }
    let gamma = (0.45f32.ln() / median.clamp(0.05, 0.95).ln()).clamp(0.7, 1.45);
    ToneCurve {
        black,
        white,
        gamma: 1.0 + (gamma - 1.0) * 0.6,
    }
}

impl ToneCurve {
    pub fn apply(&self, value: f32, strength: f32) -> f32 {
        let t = (value - self.black) / (self.white - self.black);
        let mapped = if t <= 0.0 {
            TARGET_BLACK
        } else if t < 1.0 {
            let g = t.powf(self.gamma);
            let s = g - 0.05 * (std::f32::consts::TAU * g).sin();
            TARGET_BLACK + (TARGET_WHITE - TARGET_BLACK) * s.clamp(0.0, 1.0)
        } else {
            // paper white above the white point runs out softly
            (TARGET_WHITE + (t - 1.0) * (1.0 - TARGET_WHITE) * 4.0).min(1.0)
        };
        value + (mapped - value) * strength
    }
}

// ---------------------------------------------------------------- repair

/// Solves a small linear system in place (Gauss elimination with pivoting).
fn solve<const N: usize>(mut a: [[f64; N]; N], mut b: [f64; N]) -> Option<[f64; N]> {
    for i in 0..N {
        let pivot = (i..N).max_by(|&p, &q| a[p][i].abs().total_cmp(&a[q][i].abs()))?;
        if a[pivot][i].abs() < 1e-12 {
            return None;
        }
        a.swap(i, pivot);
        b.swap(i, pivot);
        for r in i + 1..N {
            let f = a[r][i] / a[i][i];
            for c in i..N {
                a[r][c] -= f * a[i][c];
            }
            b[r] -= f * b[i];
        }
    }
    let mut x = [0.0; N];
    for i in (0..N).rev() {
        let sum: f64 = (i + 1..N).map(|c| a[i][c] * x[c]).sum();
        x[i] = (b[i] - sum) / a[i][i];
    }
    Some(x)
}

/// Evens out brightness that drifts across the print (faded edges, one side
/// paler): a gently curved surface is fitted to the brightness and divided out.
fn even_out(rgb: &mut [f32], w: usize, h: usize, strength: f32) {
    let luma = luma_plane(rgb);
    let area = photo_area(&luma, w, h, AREA_INSET);
    let f = (w.max(h) / 96).max(1);
    let (small, sw, sh) = shrink_plane(&luma, w, h, f);
    let basis = |x: f32, y: f32| [1.0, x, y, x * x, x * y, y * y].map(f64::from);
    let norm = |v: usize, lo: usize, hi: usize| {
        ((v as f32 - lo as f32) / (hi - lo).max(1) as f32).clamp(0.0, 1.0) * 2.0 - 1.0
    };
    let mut ata = [[0.0f64; 6]; 6];
    let mut atb = [0.0f64; 6];
    let mut n = 0;
    for sy in 0..sh {
        for sx in 0..sw {
            let (x, y) = (sx * f + f / 2, sy * f + f / 2);
            if x < area.x0 || x >= area.x1 || y < area.y0 || y >= area.y1 {
                continue;
            }
            let v = small[sy * sw + sx];
            if v >= PAPER_LEVEL {
                continue;
            }
            let b = basis(norm(x, area.x0, area.x1), norm(y, area.y0, area.y1));
            let target = f64::from(v.max(0.02).ln());
            for i in 0..6 {
                for j in 0..6 {
                    ata[i][j] += b[i] * b[j];
                }
                atb[i] += b[i] * target;
            }
            n += 1;
        }
    }
    // too little of the photo to judge the drift by (high-key picture, mostly paper white)
    let cells = ((area.x1 - area.x0) / f) * ((area.y1 - area.y0) / f);
    if n < 200 || n * 2 < cells {
        return;
    }
    let Some(coeff) = solve(ata, atb) else {
        return;
    };
    // the constant term is the level at the centre; only the drift is removed
    rgb.par_chunks_exact_mut(w * 3)
        .enumerate()
        .for_each(|(y, row)| {
            let ny = norm(y, area.y0, area.y1);
            for (x, p) in row.as_chunks_mut::<3>().0.iter_mut().enumerate() {
                let b = basis(norm(x, area.x0, area.x1), ny);
                let drift: f64 = (1..6).map(|i| coeff[i] * b[i]).sum();
                let gain = ((-drift as f32 * strength).exp()).clamp(0.7, 1.45);
                let paper = (LUMA[0] * p[0] + LUMA[1] * p[1] + LUMA[2] * p[2] - PAPER_LEVEL) / 0.1;
                let gain = 1.0 + (gain - 1.0) * (1.0 - paper.clamp(0.0, 1.0));
                for c in p {
                    *c = (*c * gain).clamp(0.0, 1.0);
                }
            }
        });
}

struct Component {
    pixels: Vec<u32>,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
}

/// Connected groups (8 neighbours) of set pixels.
fn components(mask: &[bool], w: usize, h: usize) -> Vec<Component> {
    let mut seen = vec![false; mask.len()];
    let mut out = Vec::new();
    let mut stack = Vec::new();
    for start in 0..mask.len() {
        if !mask[start] || seen[start] {
            continue;
        }
        let mut comp = Component {
            pixels: Vec::new(),
            x0: usize::MAX,
            y0: usize::MAX,
            x1: 0,
            y1: 0,
        };
        seen[start] = true;
        stack.push(start);
        while let Some(i) = stack.pop() {
            let (x, y) = (i % w, i / w);
            comp.pixels.push(i as u32);
            comp.x0 = comp.x0.min(x);
            comp.y0 = comp.y0.min(y);
            comp.x1 = comp.x1.max(x);
            comp.y1 = comp.y1.max(y);
            for ny in y.saturating_sub(1)..(y + 2).min(h) {
                for nx in x.saturating_sub(1)..(x + 2).min(w) {
                    let n = ny * w + nx;
                    if mask[n] && !seen[n] {
                        seen[n] = true;
                        stack.push(n);
                    }
                }
            }
        }
        out.push(comp);
    }
    out
}

fn dilate(mask: &[bool], w: usize, h: usize, r: usize) -> Vec<bool> {
    let plane: Vec<f32> = mask.iter().map(|&m| if m { 1.0 } else { 0.0 }).collect();
    extreme(&plane, w, h, r, true)
        .iter()
        .map(|&v| v > 0.5)
        .collect()
}

/// Noise level of a plane from the median of its absolute values.
fn noise_level(detail: &[f32]) -> f32 {
    let mut sample: Vec<f32> = detail.iter().step_by(7).map(|v| v.abs()).collect();
    if sample.is_empty() {
        return 0.0;
    }
    let mid = sample.len() / 2;
    1.4826 * *sample.select_nth_unstable_by(mid, f32::total_cmp).1
}

/// Small specks that stand out from their surroundings: dust, lint, pin holes.
pub fn dust_mask(luma: &[f32], w: usize, h: usize, strength: f32) -> Vec<bool> {
    let scale = pixel_scale(w, h);
    let r = ((3.0 * scale).round() as usize).clamp(1, 5);
    let med = median(luma, w, h, r);
    let diff: Vec<f32> = luma.iter().zip(&med).map(|(a, b)| a - b).collect();
    let noise = noise_level(&diff);
    let threshold = (0.15 - 0.09 * strength).max((9.0 - 4.0 * strength) * noise);
    let raw: Vec<bool> = diff.iter().map(|d| d.abs() > threshold).collect();
    let max_side = (9.0 * scale).ceil() as usize + 1;
    let max_area = (40.0 * scale * scale).ceil() as usize + 2;
    let mut mask = vec![false; raw.len()];
    for comp in components(&raw, w, h) {
        let (bw, bh) = (comp.x1 - comp.x0 + 1, comp.y1 - comp.y0 + 1);
        if bw.max(bh) <= max_side && comp.pixels.len() <= max_area {
            for &i in &comp.pixels {
                mask[i as usize] = true;
            }
        }
    }
    dilate(&mask, w, h, 1)
}

/// Thin bright lines where the emulsion has cracked or the print was folded and
/// the white paper shows.
pub fn crack_mask(luma: &[f32], w: usize, h: usize, strength: f32) -> Vec<bool> {
    let scale = pixel_scale(w, h);
    let r = ((3.0 * scale).round() as usize).clamp(1, 8);
    let opened = extreme(&extreme(luma, w, h, r, false), w, h, r, true);
    let threshold = 0.17 - 0.11 * strength;
    let raw: Vec<bool> = luma
        .iter()
        .zip(&opened)
        .map(|(v, o)| v - o > threshold)
        .collect();
    // cracks come in broken pieces: join what lies close together before judging the shape
    let join = ((2.0 * scale).round() as usize).max(1);
    let joined = dilate(&raw, w, h, join);
    let min_length = (45.0 * scale) as usize;
    let mut mask = vec![false; raw.len()];
    for comp in components(&joined, w, h) {
        let (bw, bh) = (comp.x1 - comp.x0 + 1, comp.y1 - comp.y0 + 1);
        let length = bw.max(bh);
        // a line: long, and far fewer pixels than a patch of that size would hold
        let thin = comp.pixels.len() <= length * (2 * (r + join) + 2) * 2;
        let sparse = comp.pixels.len() * 3 <= bw * bh || bw.min(bh) <= 2 * (r + join) + 2;
        if length >= min_length && thin && sparse {
            for &i in &comp.pixels {
                mask[i as usize] = raw[i as usize];
            }
        }
    }
    dilate(&mask, w, h, ((1.5 * scale).round() as usize).max(1))
}

/// Fills the masked pixels from their surroundings, working inwards, then
/// smooths the filled part.
pub fn inpaint(rgb: &mut [f32], w: usize, h: usize, mask: &[bool]) {
    let mut open: Vec<bool> = mask.to_vec();
    let mut front: Vec<usize> = (0..mask.len()).filter(|&i| mask[i]).collect();
    if front.is_empty() {
        return;
    }
    let filled = front.clone();
    let neighbours = |i: usize| {
        let (x, y) = (i % w, i / w);
        (y.saturating_sub(1)..(y + 2).min(h))
            .flat_map(move |ny| (x.saturating_sub(1)..(x + 2).min(w)).map(move |nx| ny * w + nx))
            .filter(move |&n| n != i)
    };
    while !front.is_empty() {
        let mut next = Vec::new();
        let mut done = Vec::new();
        for &i in &front {
            let mut sum = [0.0f32; 3];
            let mut n = 0.0;
            for j in neighbours(i).filter(|&j| !open[j]) {
                for c in 0..3 {
                    sum[c] += rgb[j * 3 + c];
                }
                n += 1.0;
            }
            if n >= 2.0 {
                done.push((i, sum.map(|s| s / n)));
            } else {
                next.push(i);
            }
        }
        if done.is_empty() {
            break;
        }
        for (i, value) in done {
            rgb[i * 3..i * 3 + 3].copy_from_slice(&value);
            open[i] = false;
        }
        front = next;
    }
    for _ in 0..3 {
        let values: Vec<[f32; 3]> = filled
            .iter()
            .map(|&i| {
                let mut sum = [0.0f32; 3];
                let mut n = 0.0;
                for j in neighbours(i) {
                    for c in 0..3 {
                        sum[c] += rgb[j * 3 + c];
                    }
                    n += 1.0;
                }
                sum.map(|s| s / n)
            })
            .collect();
        for (&i, value) in filled.iter().zip(values) {
            rgb[i * 3..i * 3 + 3].copy_from_slice(&value);
        }
    }
}

/// Takes out paper texture and scanner noise, keeps edges (guided filter on the brightness).
fn smooth(rgb: &mut [f32], w: usize, h: usize, strength: f32) {
    let luma = luma_plane(rgb);
    let r = ((2.0 * pixel_scale(w, h)).round() as usize).clamp(1, 6);
    let eps = (0.012 + 0.05 * strength).powi(2);
    let mean = box_blur(&luma, w, h, r);
    let squares: Vec<f32> = luma.iter().map(|v| v * v).collect();
    let mean_sq = box_blur(&squares, w, h, r);
    let (a, b): (Vec<f32>, Vec<f32>) = mean
        .par_iter()
        .zip(mean_sq.par_iter())
        .map(|(m, sq)| {
            let var = (sq - m * m).max(0.0);
            let a = var / (var + eps);
            (a, m * (1.0 - a))
        })
        .unzip();
    let (a, b) = (box_blur(&a, w, h, r), box_blur(&b, w, h, r));
    let delta: Vec<f32> = luma
        .par_iter()
        .zip(a.par_iter().zip(b.par_iter()))
        .map(|(v, (a, b))| (a * v + b - v) * strength.min(1.0))
        .collect();
    add_luma_delta(rgb, &delta);
}

pub fn repair(rgb: &mut [f32], w: usize, h: usize, params: &Repair) {
    if w < 8 || h < 8 {
        return;
    }
    if params.even > 0.0 {
        even_out(rgb, w, h, params.even);
    }
    if params.dust > 0.0 || params.cracks > 0.0 {
        let luma = luma_plane(rgb);
        let mut mask = vec![false; w * h];
        if params.cracks > 0.0 {
            mask = crack_mask(&luma, w, h, params.cracks);
        }
        if params.dust > 0.0 {
            for (m, d) in mask.iter_mut().zip(dust_mask(&luma, w, h, params.dust)) {
                *m |= d;
            }
        }
        inpaint(rgb, w, h, &mask);
    }
    if params.smooth > 0.0 {
        smooth(rgb, w, h, params.smooth);
    }
}

// ---------------------------------------------------------------- finish

fn tone_pixel(p: &mut [f32], toning: Toning, amount: f32) {
    // the red channel shows yellowing, foxing and red or pink stains least
    let grey = 0.8 * p[0] + 0.2 * p[1];
    let target = match toning {
        Toning::Keep => return,
        Toning::Neutral => [grey; 3],
        Toning::Sepia => [grey.powf(0.88), grey.powf(1.02), grey.powf(1.30)],
    };
    for c in 0..3 {
        p[c] += (target[c] - p[c]) * amount;
    }
}

fn exposure_and_contrast(rgb: &mut [f32], w: usize, h: usize, strength: f32) {
    let luma = luma_plane(rgb);
    let curve = measure_tone(&luma, w, h);
    rgb.par_iter_mut()
        .for_each(|v| *v = curve.apply(*v, strength));
    // local contrast: lift what differs from its wider surroundings, leave paper white alone
    let luma = luma_plane(rgb);
    let wide = gauss_wide(&luma, w, h, w.max(h) as f32 / 45.0);
    let delta: Vec<f32> = luma
        .par_iter()
        .zip(wide.par_iter())
        .map(|(v, m)| {
            let keep = ((0.97 - v) / 0.12).clamp(0.0, 1.0) * (v / 0.06).clamp(0.0, 1.0);
            (v - m).clamp(-0.25, 0.25) * 0.22 * strength * keep
        })
        .collect();
    add_luma_delta(rgb, &delta);
}

fn sharpen(rgb: &mut [f32], w: usize, h: usize, strength: f32) {
    const RADIUS: f32 = 1.8;
    let luma = luma_plane(rgb);
    let fine = gauss(&luma, w, h, 0.8);
    let detail_noise: Vec<f32> = luma.iter().zip(&fine).map(|(a, b)| a - b).collect();
    let noise = noise_level(&detail_noise) + 0.3 / 255.0;
    let soft = gauss(&luma, w, h, RADIUS);
    let detail: Vec<f32> = luma
        .par_iter()
        .zip(soft.par_iter())
        .map(|(a, b)| a - b)
        .collect();
    let edge_strength: Vec<f32> = detail.par_iter().map(|d| d.abs()).collect();
    let edge = gauss(&edge_strength, w, h, RADIUS * 1.5);
    let wide = gauss_wide(&luma, w, h, RADIUS * 4.0);
    let delta: Vec<f32> = (0..luma.len())
        .into_par_iter()
        .map(|i| {
            // only real edges are sharpened, not paper grain
            let m = ((edge[i] - 1.8 * noise) / (4.0 * noise)).clamp(0.0, 1.0);
            let m = m * m * (3.0 - 2.0 * m);
            let fine = (detail[i] * 0.9 * m).clamp(-20.0 / 255.0, 20.0 / 255.0);
            let broad = ((luma[i] - wide[i]) * 0.25).clamp(-12.0 / 255.0, 12.0 / 255.0) * m;
            (fine + broad) * strength
        })
        .collect();
    add_luma_delta(rgb, &delta);
}

pub fn finish(rgb: &mut [f32], w: usize, h: usize, params: &Finish) {
    if w < 8 || h < 8 {
        return;
    }
    if params.toning != Toning::Keep && params.toning_amount > 0.0 {
        let amount = params.toning_amount.min(1.0);
        rgb.par_chunks_exact_mut(3)
            .for_each(|p| tone_pixel(p, params.toning, amount));
    }
    if params.tone > 0.0 {
        exposure_and_contrast(rgb, w, h, params.tone);
    }
    if params.sharpen > 0.0 {
        sharpen(rgb, w, h, params.sharpen);
    }
}

// ---------------------------------------------------------------- border and skew

/// Where the photo lies on the scan: rotation that makes its edges level, and
/// the crop (in pixels of the picture rotated about its centre) that drops lid and border.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// Degrees, positive turns the picture clockwise on screen (y axis down).
    pub rotation: f32,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

fn fit_line(points: &[(f32, f32)]) -> Option<(f32, f32)> {
    // robust: fit, drop the worst third, fit again
    let fit = |pts: &[(f32, f32)]| {
        let n = pts.len() as f32;
        let (mx, my) = (
            pts.iter().map(|p| p.0).sum::<f32>() / n,
            pts.iter().map(|p| p.1).sum::<f32>() / n,
        );
        let sxx: f32 = pts.iter().map(|p| (p.0 - mx).powi(2)).sum();
        let sxy: f32 = pts.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum();
        (sxx > 1e-6).then(|| (sxy / sxx, my - sxy / sxx * mx))
    };
    if points.len() < 12 {
        return None;
    }
    let (slope, offset) = fit(points)?;
    let mut sorted: Vec<(f32, f32)> = points.to_vec();
    sorted.sort_by(|a, b| {
        (a.1 - slope * a.0 - offset)
            .abs()
            .total_cmp(&(b.1 - slope * b.0 - offset).abs())
    });
    sorted.truncate(points.len() * 2 / 3);
    let (slope, offset) = fit(&sorted)?;
    // a paper edge is straight; a wobbly line is motif, not edge
    let error = sorted
        .iter()
        .map(|p| (p.1 - slope * p.0 - offset).powi(2))
        .sum::<f32>()
        / sorted.len() as f32;
    (error.sqrt() < 1.5).then_some((slope, offset))
}

pub fn find_frame(luma: &[f32], w: usize, h: usize) -> Option<Frame> {
    let f = (w.max(h) / 600).max(1);
    let (small, sw, sh) = shrink_plane(luma, w, h, f);
    let small = box_blur(&small, sw, sh, 1);
    let area = photo_area(&small, sw, sh, 0.0);
    let (aw, ah) = (area.x1 - area.x0, area.y1 - area.y0);
    if aw < sw / 8 || ah < sh / 8 || (aw >= sw && ah >= sh) {
        return None;
    }
    let dark = |x: usize, y: usize| small[y * sw + x] < PAPER_LEVEL;
    // edge points: first and last dark pixel of each row and column in the middle 70 %
    let (mut left, mut right, mut top, mut bottom) = (vec![], vec![], vec![], vec![]);
    for y in area.y0 + ah * 15 / 100..area.y1 - ah * 15 / 100 {
        let run: Vec<usize> = (0..sw).filter(|&x| dark(x, y)).collect();
        if let (Some(&a), Some(&b)) = (run.first(), run.last()) {
            if a > 0 {
                left.push((y as f32, a as f32));
            }
            if b + 1 < sw {
                right.push((y as f32, b as f32));
            }
        }
    }
    for x in area.x0 + aw * 15 / 100..area.x1 - aw * 15 / 100 {
        let run: Vec<usize> = (0..sh).filter(|&y| dark(x, y)).collect();
        if let (Some(&a), Some(&b)) = (run.first(), run.last()) {
            if a > 0 {
                top.push((x as f32, a as f32));
            }
            if b + 1 < sh {
                bottom.push((x as f32, b as f32));
            }
        }
    }
    // slope of a horizontal edge is dy/dx; of a vertical edge dx/dy, which is the
    // same turn with the opposite sign
    let mut angles: Vec<f32> = Vec::new();
    for edge in [&top, &bottom] {
        if let Some((slope, _)) = fit_line(edge) {
            angles.push(slope.atan().to_degrees());
        }
    }
    for edge in [&left, &right] {
        if let Some((slope, _)) = fit_line(edge) {
            angles.push(-slope.atan().to_degrees());
        }
    }
    angles.sort_by(f32::total_cmp);
    // only believed if at least two straight edges agree
    let skew = match angles.len() {
        n if n >= 2 && angles[n - 1] - angles[0] < 0.8 => angles[n / 2].clamp(-12.0, 12.0),
        _ => 0.0,
    };
    let skew = if skew.abs() < 0.15 { 0.0 } else { skew };
    // turning the picture by -skew levels the edges
    let rotation = -skew;
    let (sin, cos) = rotation.to_radians().sin_cos();
    let (cx, cy) = (sw as f32 / 2.0, sh as f32 / 2.0);
    // dark pixels in the turned picture: inner box that is photo on every side
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    for y in 0..sh {
        for x in 0..sw {
            if dark(x, y) {
                let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                xs.push(cx + px * cos - py * sin);
                ys.push(cy + px * sin + py * cos);
            }
        }
    }
    if xs.len() < 100 {
        return None;
    }
    // edges of the turned photo: the outermost lines that are photo for a good share
    let edges = |values: &[f32], size: usize| {
        let mut counts = vec![0u32; size];
        for v in values {
            let i = v.floor();
            if i >= 0.0 && (i as usize) < size {
                counts[i as usize] += 1;
            }
        }
        let extent = counts.iter().copied().max().unwrap_or(0) as f32;
        let inside = |i: usize| counts[i] as f32 > 0.5 * extent;
        let first = (0..size).find(|&i| inside(i))?;
        let last = (0..size).rev().find(|&i| inside(i))?;
        Some((first as f32, last as f32 + 1.0))
    };
    let (x0, x1) = edges(&xs, sw)?;
    let (y0, y1) = edges(&ys, sh)?;
    // a bright motif (sky, white wall) looks like paper: rather find nothing than cut into the photo
    if (x1 - x0) < 0.75 * aw as f32 || (y1 - y0) < 0.75 * ah as f32 {
        return None;
    }
    if (aw as f32) < 0.6 * sw as f32 && (ah as f32) < 0.6 * sh as f32 {
        return None;
    }
    // a little inside, so no sliver of paper stays
    let inset = 0.006 * (x1 - x0).max(y1 - y0) + 1.0;
    let (x0, x1, y0, y1) = (x0 + inset, x1 - inset, y0 + inset, y1 - inset);
    if x1 - x0 < 16.0 || y1 - y0 < 16.0 {
        return None;
    }
    let scale = f as f32;
    Some(Frame {
        rotation,
        x: (x0 * scale).max(0.0),
        y: (y0 * scale).max(0.0),
        width: ((x1 - x0) * scale).min(w as f32),
        height: ((y1 - y0) * scale).min(h as f32),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A grey photo with a ramp on a white scanner lid.
    fn scan(w: usize, h: usize, photo: Rect) -> Vec<f32> {
        let mut rgb = vec![1.0f32; w * h * 3];
        for y in photo.y0..photo.y1 {
            for x in photo.x0..photo.x1 {
                let v = 0.3 + 0.4 * (x - photo.x0) as f32 / (photo.x1 - photo.x0) as f32;
                rgb[(y * w + x) * 3..(y * w + x) * 3 + 3].copy_from_slice(&[v; 3]);
            }
        }
        rgb
    }

    const PHOTO: Rect = Rect {
        x0: 40,
        y0: 30,
        x1: 360,
        y1: 250,
    };

    #[test]
    fn photo_area_leaves_out_the_lid() {
        let rgb = scan(400, 300, PHOTO);
        let area = photo_area(&luma_plane(&rgb), 400, 300, 0.0);
        assert!(
            area.x0.abs_diff(40) <= 2 && area.x1.abs_diff(360) <= 2,
            "{area:?}"
        );
        assert!(
            area.y0.abs_diff(30) <= 2 && area.y1.abs_diff(250) <= 2,
            "{area:?}"
        );
    }

    #[test]
    fn tone_button_stretches_a_flat_picture() {
        let mut rgb = scan(400, 300, PHOTO);
        finish(
            &mut rgb,
            400,
            300,
            &Finish {
                tone: 1.0,
                ..Default::default()
            },
        );
        let at = |x: usize| rgb[(140 * 400 + x) * 3];
        assert!(at(50) < 0.12, "dark end {}", at(50));
        assert!(at(350) > 0.9, "bright end {}", at(350));
        // the lid stays white
        assert!(rgb[0] > 0.99);
    }

    #[test]
    fn nothing_switched_on_changes_nothing() {
        let before = scan(
            200,
            150,
            Rect {
                x0: 20,
                y0: 20,
                x1: 180,
                y1: 130,
            },
        );
        let mut after = before.clone();
        repair(&mut after, 200, 150, &Repair::default());
        finish(&mut after, 200, 150, &Finish::default());
        assert_eq!(before, after);
        assert!(Repair::default().is_noop() && Finish::default().is_noop());
    }

    #[test]
    fn dust_and_cracks_are_filled() {
        let (w, h) = (400, 300);
        let mut rgb = scan(w, h, PHOTO);
        let clean = rgb.clone();
        // a speck and a crack
        for (x, y) in [(100, 100), (101, 100), (100, 101), (101, 101)] {
            rgb[(y * w + x) * 3..(y * w + x) * 3 + 3].copy_from_slice(&[0.02; 3]);
        }
        for i in 0..80 {
            let (x, y) = (150 + i, 80 + i);
            rgb[(y * w + x) * 3..(y * w + x) * 3 + 3].copy_from_slice(&[0.98; 3]);
        }
        repair(
            &mut rgb,
            w,
            h,
            &Repair {
                dust: 0.6,
                cracks: 0.6,
                ..Default::default()
            },
        );
        for (x, y) in [(100, 100), (101, 101), (170, 100), (200, 130)] {
            let i = (y * w + x) * 3;
            assert!(
                (rgb[i] - clean[i]).abs() < 0.04,
                "({x},{y}): {} vs {}",
                rgb[i],
                clean[i]
            );
        }
    }

    #[test]
    fn neutral_toning_takes_the_colour_out() {
        let mut rgb = [0.6, 0.5, 0.3, 0.2, 0.15, 0.1].repeat(64 * 8);
        finish(
            &mut rgb,
            64,
            16,
            &Finish {
                toning: Toning::Neutral,
                toning_amount: 1.0,
                ..Default::default()
            },
        );
        assert!(
            rgb.as_chunks::<3>()
                .0
                .iter()
                .all(|p| p[0] == p[1] && p[1] == p[2])
        );
    }

    #[test]
    fn frame_finds_border_and_skew() {
        let (w, h) = (800usize, 600usize);
        let mut luma = vec![1.0f32; w * h];
        // a photo turned by 3 degrees clockwise around the centre
        let (sin, cos) = 3.0f32.to_radians().sin_cos();
        for y in 0..h {
            for x in 0..w {
                let (px, py) = (x as f32 - 400.0, y as f32 - 300.0);
                let (ux, uy) = (px * cos + py * sin, -px * sin + py * cos);
                if ux.abs() < 300.0 && uy.abs() < 200.0 {
                    luma[y * w + x] = 0.4;
                }
            }
        }
        let frame = find_frame(&luma, w, h).expect("frame");
        assert!((frame.rotation + 3.0).abs() < 0.5, "{frame:?}");
        assert!(
            (frame.width - 600.0).abs() < 24.0 && (frame.height - 400.0).abs() < 24.0,
            "{frame:?}"
        );
        assert!(
            (frame.x - 100.0).abs() < 12.0 && (frame.y - 100.0).abs() < 12.0,
            "{frame:?}"
        );
    }
}

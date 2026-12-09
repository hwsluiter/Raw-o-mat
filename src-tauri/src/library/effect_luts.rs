// Raw-o-mat: colour-only effect looks, generated as .cube files on first start.
//
// Each look is a plain function from display sRGB to display sRGB, so it fits a
// 3D LUT. The files are written to the user's LUT folder (not to the bundled
// film LUT folder, whose LUTs are treated as scene-referred) and the built-in
// presets of the folder "Effekte" point at them with `effect-lut:<file>`.

use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::Path;

type Rgb = [f32; 3];

pub const EFFECT_LUT_PREFIX: &str = "effect-lut:";
const LUT_SIZE: usize = 33;
/// Bump when a formula changes, so existing files are rewritten.
const VERSION_LINE: &str = "# raw-o-mat effect lut v2";

pub struct EffectLut {
    pub file: &'static str,
    pub look: fn(Rgb) -> Rgb,
}

pub const EFFECT_LUTS: &[EffectLut] = &[
    EffectLut {
        file: "Effekt Posterisation.cube",
        look: poster,
    },
    EffectLut {
        file: "Effekt Teilfarbe Rot.cube",
        look: partial_red,
    },
    EffectLut {
        file: "Effekt Teilfarbe Gelb.cube",
        look: partial_yellow,
    },
    EffectLut {
        file: "Effekt Teilfarbe Gruen.cube",
        look: partial_green,
    },
    EffectLut {
        file: "Effekt Teilfarbe Blau.cube",
        look: partial_blue,
    },
    EffectLut {
        file: "Effekt Spielzeugkamera.cube",
        look: toy,
    },
    EffectLut {
        file: "Effekt Cross-Processing.cube",
        look: cross,
    },
    EffectLut {
        file: "Effekt Bleach Bypass.cube",
        look: bleach,
    },
    EffectLut {
        file: "Effekt Aerochrome.cube",
        look: aero,
    },
    EffectLut {
        file: "Effekt Purple.cube",
        look: purple,
    },
    EffectLut {
        file: "Effekt Redscale.cube",
        look: redscale,
    },
    EffectLut {
        file: "Effekt Zweifarben.cube",
        look: two_color,
    },
    EffectLut {
        file: "Effekt Waermebild.cube",
        look: thermal,
    },
    EffectLut {
        file: "Effekt Cyanotypie.cube",
        look: cyanotype,
    },
    EffectLut {
        file: "Effekt Solarisation.cube",
        look: solarisation,
    },
    EffectLut {
        file: "Effekt Pop-Art 1.cube",
        look: pop_art_1,
    },
    EffectLut {
        file: "Effekt Pop-Art 2.cube",
        look: pop_art_2,
    },
    EffectLut {
        file: "Effekt Pop-Art 3.cube",
        look: pop_art_3,
    },
    EffectLut {
        file: "Effekt Pop-Art 4.cube",
        look: pop_art_4,
    },
];

fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

fn clamp_rgb(c: Rgb) -> Rgb {
    [clamp01(c[0]), clamp01(c[1]), clamp01(c[2])]
}

fn luma(c: Rgb) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

fn saturate(c: Rgb, amount: f32) -> Rgb {
    let l = luma(c);
    clamp_rgb([
        l + (c[0] - l) * amount,
        l + (c[1] - l) * amount,
        l + (c[2] - l) * amount,
    ])
}

fn contrast1(x: f32, amount: f32) -> f32 {
    clamp01((x - 0.5) * amount + 0.5)
}

fn contrast(c: Rgb, amount: f32) -> Rgb {
    [
        contrast1(c[0], amount),
        contrast1(c[1], amount),
        contrast1(c[2], amount),
    ]
}

fn smooth(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// Piecewise linear colour ramp over 0..1.
fn ramp(x: f32, stops: &[(f32, Rgb)]) -> Rgb {
    let x = clamp01(x);
    for pair in stops.windows(2) {
        let (x0, c0) = pair[0];
        let (x1, c1) = pair[1];
        if x <= x1 {
            return mix(c0, c1, ((x - x0) / (x1 - x0)).clamp(0.0, 1.0));
        }
    }
    stops[stops.len() - 1].1
}

/// Hue in degrees, saturation and value.
fn to_hsv(c: Rgb) -> (f32, f32, f32) {
    let max = c[0].max(c[1]).max(c[2]);
    let min = c[0].min(c[1]).min(c[2]);
    let d = max - min;
    if d < 1e-6 {
        return (0.0, 0.0, max);
    }
    let h = if max == c[0] {
        ((c[1] - c[2]) / d).rem_euclid(6.0)
    } else if max == c[1] {
        (c[2] - c[0]) / d + 2.0
    } else {
        (c[0] - c[1]) / d + 4.0
    };
    (h * 60.0, d / max, max)
}

fn from_hsv(h: f32, s: f32, v: f32) -> Rgb {
    let h = h.rem_euclid(360.0) / 60.0;
    let c = v * s;
    let x = c * (1.0 - (h.rem_euclid(2.0) - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    [r + m, g + m, b + m]
}

fn poster(c: Rgb) -> Rgb {
    let c = contrast(saturate(c, 1.3), 1.2);
    let step = |x: f32| (x.min(0.999) * 4.0).floor() / 3.0;
    [step(c[0]), step(c[1]), step(c[2])]
}

fn partial(c: Rgb, hue: f32, width: f32) -> Rgb {
    let (h, s, _) = to_hsv(c);
    let distance = (h - hue).abs().min(360.0 - (h - hue).abs());
    let keep = clamp01((width - distance) / 8.0) * clamp01((s - 0.3) / 0.15);
    let grey = contrast1(luma(c), 1.15);
    mix([grey, grey, grey], saturate(c, 1.2), keep)
}

fn partial_red(c: Rgb) -> Rgb {
    partial(c, 2.0, 26.0)
}

fn partial_yellow(c: Rgb) -> Rgb {
    partial(c, 52.0, 24.0)
}

fn partial_green(c: Rgb) -> Rgb {
    partial(c, 115.0, 42.0)
}

fn partial_blue(c: Rgb) -> Rgb {
    partial(c, 222.0, 36.0)
}

// The corner shading of the toy camera comes from the vignette in the preset.
fn toy(c: Rgb) -> Rgb {
    let c = contrast(saturate(c, 1.5), 1.25);
    clamp_rgb([c[0] * 1.04, c[1], c[2] * 0.9])
}

fn cross(c: Rgb) -> Rgb {
    let r = smooth(smooth(c[0]));
    let g = clamp01(smooth(c[1]).powf(0.8) * 1.08);
    let b = 0.16 + 0.62 * c[2];
    saturate([r, g, b], 1.25)
}

fn bleach(c: Rgb) -> Rgb {
    let l = luma(c);
    let overlay = |x: f32| {
        if x < 0.5 {
            2.0 * x * l
        } else {
            1.0 - 2.0 * (1.0 - x) * (1.0 - l)
        }
    };
    contrast(
        saturate([overlay(c[0]), overlay(c[1]), overlay(c[2])], 0.45),
        1.15,
    )
}

// Imitation only: turns foliage-like greens red. Real colour infrared film
// records infrared light, which an ordinary photo does not contain.
/// Infrared colour film: everything that is green or yellow-green (leaves, grass, vines)
/// turns magenta-red, sky stays blue. Chosen by hue, because real foliage is often only
/// slightly greener than it is red.
fn aero(c: Rgb) -> Rgb {
    let (h, s, v) = to_hsv(c);
    let ramp = |x: f32, a: f32, b: f32| smooth(clamp01((x - a) / (b - a)));
    let foliage = ramp(h, 45.0, 75.0) * (1.0 - ramp(h, 165.0, 195.0)) * clamp01(s * 4.0);
    let vegetation = [clamp01(v * 1.05 + 0.08), v * 0.28, clamp01(v * 0.62 + 0.04)];
    let rest = saturate([c[0] * 0.97, c[1] * 0.93, clamp01(c[2] * 1.1)], 1.1);
    clamp_rgb(mix(rest, vegetation, foliage))
}

// Green turns purple, blue turns green, yellow turns pink, red stays.
fn purple(c: Rgb) -> Rgb {
    let (h, s, v) = to_hsv(c);
    let stops = [
        (0.0, 0.0),
        (60.0, -30.0),
        (120.0, -80.0),
        (240.0, -200.0),
        (360.0, -360.0),
    ];
    let mut shifted = -360.0;
    for pair in stops.windows(2) {
        if h <= pair[1].0 {
            let t = (h - pair[0].0) / (pair[1].0 - pair[0].0);
            shifted = pair[0].1 + (pair[1].1 - pair[0].1) * t;
            break;
        }
    }
    clamp_rgb(from_hsv(shifted, clamp01(s * 1.05), v))
}

fn redscale(c: Rgb) -> Rgb {
    let l = contrast1(luma(c), 1.15);
    clamp_rgb([
        l.powf(0.55) * 0.88 + c[0] * 0.12,
        l.powf(1.5) * 0.72 * 0.88 + c[1] * 0.06,
        l.powf(3.2) * 0.25 * 0.88,
    ])
}

// Red record printed red-orange, green record printed blue-green.
fn two_color(c: Rgb) -> Rgb {
    clamp_rgb([c[0], c[0] * 0.22 + c[1] * 0.74, c[0] * 0.12 + c[1] * 0.72])
}

fn thermal(c: Rgb) -> Rgb {
    ramp(
        luma(c),
        &[
            (0.0, [0.0, 0.0, 0.04]),
            (0.15, [0.12, 0.0, 0.45]),
            (0.38, [0.6, 0.0, 0.62]),
            (0.6, [0.93, 0.28, 0.12]),
            (0.82, [1.0, 0.78, 0.1]),
            (1.0, [1.0, 1.0, 0.95]),
        ],
    )
}

fn cyanotype(c: Rgb) -> Rgb {
    ramp(
        smooth(clamp01(luma(c))),
        &[
            (0.0, [0.03, 0.09, 0.2]),
            (0.5, [0.12, 0.36, 0.58]),
            (1.0, [0.92, 0.95, 0.96]),
        ],
    )
}

/// Sabattier effect: dark tones as usual, everything above the turning point runs back
/// to black. The turning point sits below middle grey so the reversal shows in most photos.
fn solarisation(c: Rgb) -> Rgb {
    let l = luma(c);
    const TURN: f32 = 0.4;
    let y = clamp01(if l < TURN {
        l / TURN
    } else {
        (1.0 - l) / (1.0 - TURN)
    });
    [y, y, y]
}

/// Four flat inks, chosen by brightness. The edges between two inks are kept
/// narrow but not hard, so a 33-point LUT can hold them.
fn pop_art(c: Rgb, inks: [[u8; 3]; 4]) -> Rgb {
    let l = contrast1(luma(c), 1.5);
    let ink = |i: usize| {
        [
            inks[i][0] as f32 / 255.0,
            inks[i][1] as f32 / 255.0,
            inks[i][2] as f32 / 255.0,
        ]
    };
    let mut out = ink(0);
    for (i, edge) in [0.3f32, 0.52, 0.74].iter().enumerate() {
        out = mix(out, ink(i + 1), clamp01((l - edge) / 0.03 + 0.5));
    }
    out
}

fn pop_art_1(c: Rgb) -> Rgb {
    pop_art(
        c,
        [
            [20, 20, 90],
            [230, 40, 120],
            [250, 200, 40],
            [255, 245, 200],
        ],
    )
}

fn pop_art_2(c: Rgb) -> Rgb {
    pop_art(
        c,
        [[40, 10, 40], [0, 150, 200], [250, 120, 40], [255, 240, 120]],
    )
}

fn pop_art_3(c: Rgb) -> Rgb {
    pop_art(
        c,
        [
            [10, 60, 50],
            [120, 200, 60],
            [250, 80, 160],
            [250, 250, 250],
        ],
    )
}

fn pop_art_4(c: Rgb) -> Rgb {
    pop_art(
        c,
        [[60, 10, 10], [230, 60, 30], [60, 200, 200], [255, 220, 230]],
    )
}

/// The look as text of a .cube file (red changes fastest).
pub fn cube_text(look: fn(Rgb) -> Rgb, size: usize) -> String {
    let mut text = String::with_capacity(size * size * size * 27 + 64);
    let _ = writeln!(text, "{VERSION_LINE}");
    let _ = writeln!(text, "LUT_3D_SIZE {size}");
    let max = (size - 1) as f32;
    for b in 0..size {
        for g in 0..size {
            for r in 0..size {
                let out = clamp_rgb(look([r as f32 / max, g as f32 / max, b as f32 / max]));
                let _ = writeln!(text, "{:.5} {:.5} {:.5}", out[0], out[1], out[2]);
            }
        }
    }
    text
}

/// Writes every effect LUT that is missing or from an older version.
pub fn ensure_effect_luts(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    for lut in EFFECT_LUTS {
        let path = dir.join(lut.file);
        let current = fs::read_to_string(&path)
            .map(|text| text.starts_with(VERSION_LINE))
            .unwrap_or(false);
        if !current {
            fs::write(&path, cube_text(lut.look, LUT_SIZE))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_look_stays_in_range_and_is_finite() {
        for lut in EFFECT_LUTS {
            for i in 0..=1000 {
                let t = i as f32 / 1000.0;
                for c in [
                    [t, t, t],
                    [t, 0.0, 1.0 - t],
                    [1.0, t, 0.0],
                    [0.2, 1.0 - t, t],
                ] {
                    let out = (lut.look)(c);
                    for v in out {
                        assert!(
                            v.is_finite() && (-0.001..=1.001).contains(&v),
                            "{} {:?} -> {:?}",
                            lut.file,
                            c,
                            out
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn cube_text_has_header_and_all_rows() {
        let text = cube_text(cyanotype, 5);
        let rows = text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("LUT"))
            .count();
        assert_eq!(rows, 125);
        assert!(text.contains("LUT_3D_SIZE 5"));
    }

    #[test]
    fn looks_do_what_their_name_says() {
        // Foliage green turns red, a neutral grey stays neutral.
        let leaf = aero([0.25, 0.55, 0.2]);
        assert!(leaf[0] > leaf[1] && leaf[0] > leaf[2]);
        let grey = aero([0.5, 0.5, 0.5]);
        assert!((grey[0] - grey[1]).abs() < 0.05);
        // Yellow-green vine leaves and dull olive grass turn too, sky stays blue.
        for foliage in [[0.45, 0.55, 0.2], [0.35, 0.4, 0.25]] {
            let out = aero(foliage);
            assert!(
                out[0] > out[1] + 0.15 && out[2] > out[1],
                "{foliage:?} -> {out:?}"
            );
        }
        let sky = aero([0.4, 0.6, 0.9]);
        assert!(sky[2] > sky[0] && sky[2] > sky[1]);
        // Red survives partial colour, green does not.
        let red = partial_red([0.8, 0.1, 0.1]);
        assert!(red[0] - red[1] > 0.4);
        let green = partial_red([0.1, 0.7, 0.1]);
        assert!((green[0] - green[1]).abs() < 1e-4);
        // Solarisation: white comes out black.
        assert!(solarisation([1.0, 1.0, 1.0])[0] < 0.01);
        // A light grey is already on the way back down.
        assert!(solarisation([0.7, 0.7, 0.7])[0] < solarisation([0.4, 0.4, 0.4])[0] - 0.3);
        // Green becomes purple, red stays red.
        let p = purple([0.1, 0.8, 0.1]);
        assert!(p[2] > p[1] && p[0] > p[1]);
        let r = purple([0.9, 0.1, 0.1]);
        assert!(r[0] > 0.8 && r[1] < 0.2 && r[2] < 0.2);
    }

    #[test]
    fn files_are_written_once_and_names_are_unique() {
        let dir =
            std::env::temp_dir().join(format!("raw-o-mat-effect-luts-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        ensure_effect_luts(&dir).unwrap();
        let first = dir.join(EFFECT_LUTS[0].file);
        fs::write(&first, format!("{VERSION_LINE}\nkept")).unwrap();
        fs::write(dir.join(EFFECT_LUTS[1].file), "old").unwrap();
        ensure_effect_luts(&dir).unwrap();
        assert!(fs::read_to_string(&first).unwrap().ends_with("kept"));
        assert!(
            fs::read_to_string(dir.join(EFFECT_LUTS[1].file))
                .unwrap()
                .contains("LUT_3D_SIZE 33")
        );
        assert_eq!(fs::read_dir(&dir).unwrap().count(), EFFECT_LUTS.len());
        let _ = fs::remove_dir_all(&dir);
    }
}

//! Raw-o-mat: effects where every pixel depends on what happened to its neighbours before
//! it, so they cannot run per pixel on the GPU. They work on the finished frame on the CPU:
//! Atkinson dithering (error diffusion into a retro palette) and pixel sorting.
use std::sync::OnceLock;

use half::f16;
use rayon::prelude::*;

use crate::render::gpu::processor::{RenderOutputPrecision, RenderedPixels};
use crate::render::uniforms::AllAdjustments;

/// Retro palettes 1 to 13 with the Atkinson raster travel as 101 to 113.
pub const ATKINSON_OFFSET: f32 = 100.0;
pub const SORT_ROWS: u32 = 21;
pub const SORT_COLUMNS: u32 = 22;

const LUMA: [f32; 3] = [0.299, 0.587, 0.114];
// Atkinson hands on six eighths of the error, an eighth each to these neighbours.
const ATKINSON_NEIGHBOURS: [(isize, isize); 6] = [(1, 0), (2, 0), (-1, 1), (0, 1), (1, 1), (0, 2)];

/// The retro palette (1 to 13) behind an Atkinson id, if it is one.
pub fn atkinson_palette(retro_palette: f32) -> Option<u32> {
    let id = retro_palette.round() - ATKINSON_OFFSET;
    (1.0..=13.0).contains(&id).then_some(id as u32)
}

// The palette colours live in the develop shader; read them from there so that the ordered
// raster on the GPU and the Atkinson raster here can never drift apart.
fn palette_colours() -> &'static [[f32; 3]] {
    static COLOURS: OnceLock<Vec<[f32; 3]>> = OnceLock::new();
    COLOURS.get_or_init(|| {
        let shader = include_str!("../shaders/shader.wgsl");
        let table = shader
            .split_once("const RETRO_COLORS:")
            .and_then(|(_, rest)| rest.split_once('='))
            .and_then(|(_, rest)| rest.split_once(';'))
            .map_or("", |(table, _)| table);
        table
            .split("vec3<f32>(")
            .skip(1)
            .filter_map(|entry| {
                let mut values = entry
                    .split(')')
                    .next()?
                    .split(',')
                    .filter_map(|value| value.trim().parse::<f32>().ok());
                Some([values.next()?, values.next()?, values.next()?])
            })
            .collect()
    })
}

// start, count, brightness ramp: the same table as retro_range in the develop shader.
fn palette_range(id: u32) -> Option<(usize, usize, bool)> {
    Some(match id {
        1 => (0, 4, true),
        2 => (4, 4, true),
        3 => (8, 4, false),
        4 => (12, 4, false),
        5 => (16, 4, false),
        6 => (20, 4, false),
        7 => (24, 4, false),
        8 => (28, 4, false),
        9 => (32, 16, false),
        10 => (48, 2, true),
        11 => (50, 2, true),
        12 => (52, 2, true),
        13 => (54, 2, true),
        _ => return None,
    })
}

trait Sample: Copy + Send + Sync + bytemuck::Pod {
    fn unit(self, precision: RenderOutputPrecision) -> f32;
    fn from_unit(value: f32, precision: RenderOutputPrecision) -> Self;
}

impl Sample for u8 {
    fn unit(self, _: RenderOutputPrecision) -> f32 {
        self as f32 / 255.0
    }
    fn from_unit(value: f32, _: RenderOutputPrecision) -> Self {
        (value.clamp(0.0, 1.0) * 255.0).round() as u8
    }
}

impl Sample for u16 {
    fn unit(self, precision: RenderOutputPrecision) -> f32 {
        match precision {
            RenderOutputPrecision::Float => f16::from_bits(self).to_f32().clamp(0.0, 1.0),
            _ => self as f32 / 65535.0,
        }
    }
    fn from_unit(value: f32, precision: RenderOutputPrecision) -> Self {
        match precision {
            RenderOutputPrecision::Float => f16::from_f32(value.clamp(0.0, 1.0)).to_bits(),
            _ => (value.clamp(0.0, 1.0) * 65535.0).round() as u16,
        }
    }
}

fn luma<T: Sample>(pixel: &[T; 4], precision: RenderOutputPrecision) -> f32 {
    (0..3).map(|c| pixel[c].unit(precision) * LUMA[c]).sum()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PicturePost {
    Atkinson {
        palette: u32,
        cell: u32,
        strength: f32,
    },
    Sort {
        columns: bool,
        strength: f32,
    },
}

impl PicturePost {
    pub fn new(adjustments: &AllAdjustments, size: (u32, u32)) -> Option<Self> {
        let global = &adjustments.global;
        let strength = global.retro_dither.clamp(0.0, 1.0);
        if let Some(palette) = atkinson_palette(global.retro_palette) {
            let cell = crate::effects::pixelate::retro_cell(adjustments, size) as u32;
            return Some(Self::Atkinson {
                palette,
                cell: cell.max(1),
                strength,
            });
        }
        match global.retro_palette.round() as u32 {
            SORT_ROWS => Some(Self::Sort {
                columns: false,
                strength,
            }),
            SORT_COLUMNS => Some(Self::Sort {
                columns: true,
                strength,
            }),
            _ => None,
        }
    }

    pub fn apply(
        &self,
        pixels: &mut RenderedPixels,
        width: u32,
        height: u32,
        precision: RenderOutputPrecision,
    ) {
        match pixels {
            RenderedPixels::U8(data) => self.apply_to(data, width, height, precision),
            RenderedPixels::U16(data) => self.apply_to(data, width, height, precision),
        }
    }

    fn apply_to<T: Sample>(
        &self,
        data: &mut [T],
        width: u32,
        height: u32,
        precision: RenderOutputPrecision,
    ) {
        let (width, height) = (width as usize, height as usize);
        if width == 0 || height == 0 || data.len() != width * height * 4 {
            return;
        }
        let pixels: &mut [[T; 4]] = bytemuck::cast_slice_mut(data);
        match *self {
            Self::Atkinson {
                palette,
                cell,
                strength,
            } => atkinson(
                pixels,
                width,
                height,
                precision,
                palette,
                cell as usize,
                strength,
            ),
            Self::Sort { columns, strength } => {
                sort(pixels, width, height, precision, columns, strength)
            }
        }
    }
}

fn atkinson<T: Sample>(
    pixels: &mut [[T; 4]],
    width: usize,
    height: usize,
    precision: RenderOutputPrecision,
    palette: u32,
    cell: usize,
    strength: f32,
) {
    let Some((start, count, ramp)) = palette_range(palette) else {
        return;
    };
    let Some(colours) = palette_colours().get(start..start + count) else {
        return;
    };
    let steps = (count - 1) as f32;
    let (columns, rows) = (width.div_ceil(cell), height.div_ceil(cell));

    // One colour per cell. The pixelate pass has already flattened the cells, the middle
    // pixel stands for all of them. A ramp palette only looks at the brightness.
    let mut wanted: Vec<[f32; 3]> = (0..rows * columns)
        .map(|index| {
            let x = (index % columns * cell + cell / 2).min(width - 1);
            let y = (index / columns * cell + cell / 2).min(height - 1);
            let pixel = &pixels[y * width + x];
            if ramp {
                [luma(pixel, precision); 3]
            } else {
                [0, 1, 2].map(|c| pixel[c].unit(precision))
            }
        })
        .collect();

    let mut chosen = vec![0u8; rows * columns];
    for y in 0..rows {
        for x in 0..columns {
            let want = wanted[y * columns + x];
            let (index, got) = if ramp {
                let index = (want[0] * steps).round().clamp(0.0, steps);
                (index as usize, [index / steps; 3])
            } else {
                let distance = |colour: &[f32; 3]| -> f32 {
                    (0..3).map(|c| (want[c] - colour[c]).powi(2)).sum()
                };
                let index = (0..count)
                    .min_by(|a, b| distance(&colours[*a]).total_cmp(&distance(&colours[*b])))
                    .unwrap_or(0);
                (index, colours[index])
            };
            chosen[y * columns + x] = index as u8;
            for (dx, dy) in ATKINSON_NEIGHBOURS {
                let (nx, ny) = (x as isize + dx, y as isize + dy);
                if nx < 0 || nx >= columns as isize || ny >= rows as isize {
                    continue;
                }
                let neighbour = &mut wanted[ny as usize * columns + nx as usize];
                for c in 0..3 {
                    neighbour[c] += (want[c] - got[c]) * strength / 8.0;
                }
            }
        }
    }

    let inks: Vec<[T; 3]> = colours
        .iter()
        .map(|colour| colour.map(|value| T::from_unit(value, precision)))
        .collect();
    pixels
        .par_chunks_mut(width)
        .enumerate()
        .for_each(|(y, row)| {
            let cells = &chosen[y / cell * columns..][..columns];
            for (x, pixel) in row.iter_mut().enumerate() {
                pixel[..3].copy_from_slice(&inks[cells[x / cell] as usize]);
            }
        });
}

// Along a line, every run of pixels brighter than the threshold is put in order from dark
// to light. More strength lowers the threshold, so the runs grow longer.
fn sort_line<T: Sample>(line: &mut [[T; 4]], precision: RenderOutputPrecision, threshold: f32) {
    let keys: Vec<f32> = line.iter().map(|pixel| luma(pixel, precision)).collect();
    let mut run: Vec<(f32, [T; 4])> = Vec::new();
    let mut start = 0;
    while start < line.len() {
        if keys[start] <= threshold {
            start += 1;
            continue;
        }
        let end = (start..line.len())
            .find(|index| keys[*index] <= threshold)
            .unwrap_or(line.len());
        run.clear();
        run.extend((start..end).map(|index| (keys[index], line[index])));
        run.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (slot, (_, pixel)) in line[start..end].iter_mut().zip(&run) {
            *slot = *pixel;
        }
        start = end;
    }
}

fn sort<T: Sample>(
    pixels: &mut [[T; 4]],
    width: usize,
    height: usize,
    precision: RenderOutputPrecision,
    columns: bool,
    strength: f32,
) {
    let threshold = 0.9 - 0.8 * strength;
    if !columns {
        pixels
            .par_chunks_mut(width)
            .for_each(|row| sort_line(row, precision, threshold));
        return;
    }
    // Columns: a band of columns at a time is turned on its side, sorted and turned back.
    const BAND: usize = 256;
    let mut band = vec![[<T as bytemuck::Zeroable>::zeroed(); 4]; BAND * height];
    for left in (0..width).step_by(BAND) {
        let count = BAND.min(width - left);
        let lines = &mut band[..count * height];
        lines
            .par_chunks_mut(height)
            .enumerate()
            .for_each(|(column, line)| {
                for (y, pixel) in line.iter_mut().enumerate() {
                    *pixel = pixels[y * width + left + column];
                }
                sort_line(line, precision, threshold);
            });
        for (column, line) in lines.chunks(height).enumerate() {
            for (y, pixel) in line.iter().enumerate() {
                pixels[y * width + left + column] = *pixel;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EIGHT: RenderOutputPrecision = RenderOutputPrecision::EightBit;

    fn grey(width: usize, height: usize, level: impl Fn(usize, usize) -> u8) -> Vec<u8> {
        (0..width * height)
            .flat_map(|index| {
                let value = level(index % width, index / width);
                [value, value, value, 255]
            })
            .collect()
    }

    #[test]
    fn palette_table_is_read_from_the_shader() {
        let colours = palette_colours();
        assert_eq!(colours.len(), 56);
        assert_eq!(colours[0], [0.05882, 0.21961, 0.05882]);
        assert_eq!(colours[55], [1.0, 1.0, 1.0]);
        for id in 1..=13 {
            let (start, count, _) = palette_range(id).unwrap();
            assert!(start + count <= colours.len());
        }
        assert_eq!(atkinson_palette(113.0), Some(13));
        assert_eq!(atkinson_palette(13.0), None);
        assert_eq!(atkinson_palette(121.0), None);
    }

    #[test]
    fn atkinson_keeps_the_brightness_of_a_grey_area_with_two_inks() {
        // 1 bit palette, mid grey: about half the cells white, none of them grey.
        let (width, height) = (96, 64);
        let mut data = grey(width, height, |_, _| 128);
        PicturePost::Atkinson {
            palette: 13,
            cell: 1,
            strength: 1.0,
        }
        .apply_to(&mut data, width as u32, height as u32, EIGHT);
        let white = data.chunks(4).filter(|pixel| pixel[0] == 255).count();
        let black = data.chunks(4).filter(|pixel| pixel[0] == 0).count();
        assert_eq!(white + black, width * height);
        let share = white as f32 / (width * height) as f32;
        assert!((0.4..0.6).contains(&share), "white share {share}");
        assert!(data.chunks(4).all(|pixel| pixel[3] == 255));
    }

    #[test]
    fn atkinson_without_strength_is_a_plain_threshold_and_fills_whole_cells() {
        let (width, height) = (40, 20);
        let mut data = grey(width, height, |x, _| if x < 20 { 100 } else { 160 });
        PicturePost::Atkinson {
            palette: 13,
            cell: 4,
            strength: 0.0,
        }
        .apply_to(&mut data, width as u32, height as u32, EIGHT);
        for (index, pixel) in data.chunks(4).enumerate() {
            assert_eq!(pixel[0], if index % width < 20 { 0 } else { 255 });
        }
    }

    #[test]
    fn atkinson_picks_cga_colours_only() {
        let (width, height) = (64, 32);
        let mut data: Vec<u8> = (0..width * height)
            .flat_map(|index| {
                let (x, y) = (index % width, index / width);
                [(x * 4) as u8, (y * 8) as u8, 200 - (x * 2) as u8, 255]
            })
            .collect();
        PicturePost::Atkinson {
            palette: 3,
            cell: 2,
            strength: 1.0,
        }
        .apply_to(&mut data, width as u32, height as u32, EIGHT);
        let cga = [[0, 0, 0], [85, 255, 255], [255, 85, 255], [255, 255, 255]];
        let mut used = std::collections::HashSet::new();
        for pixel in data.chunks(4) {
            assert!(cga.contains(&[pixel[0], pixel[1], pixel[2]]), "{pixel:?}");
            used.insert([pixel[0], pixel[1], pixel[2]]);
        }
        assert!(used.len() >= 3);
    }

    #[test]
    fn sorting_orders_bright_runs_and_keeps_every_pixel() {
        // Row: dark, a bright run in falling order, dark, a second bright run.
        let levels = [10u8, 250, 240, 230, 220, 10, 200, 255, 210, 10];
        let mut data = grey(levels.len(), 2, |x, _| levels[x]);
        PicturePost::Sort {
            columns: false,
            strength: 0.5,
        }
        .apply_to(&mut data, levels.len() as u32, 2, EIGHT);
        let row: Vec<u8> = data.chunks(4).take(levels.len()).map(|p| p[0]).collect();
        assert_eq!(row, [10, 220, 230, 240, 250, 10, 200, 210, 255, 10]);
    }

    #[test]
    fn sorting_columns_matches_sorting_rows_of_the_turned_picture() {
        let (width, height) = (300, 37);
        let level = |x: usize, y: usize| ((x * 37 + y * 101 + x * y) % 256) as u8;
        let mut upright = grey(width, height, level);
        let mut turned = grey(height, width, |x, y| level(y, x));
        let sort = |columns| PicturePost::Sort {
            columns,
            strength: 0.6,
        };
        sort(true).apply_to(&mut upright, width as u32, height as u32, EIGHT);
        sort(false).apply_to(&mut turned, height as u32, width as u32, EIGHT);
        for y in 0..height {
            for x in 0..width {
                assert_eq!(upright[(y * width + x) * 4], turned[(x * height + y) * 4]);
            }
        }
        let mut before: Vec<u8> = grey(width, height, level).chunks(4).map(|p| p[0]).collect();
        let mut after: Vec<u8> = upright.chunks(4).map(|p| p[0]).collect();
        before.sort_unstable();
        after.sort_unstable();
        assert_eq!(before, after);
    }

    #[test]
    fn sixteen_bit_and_float_samples_round_trip() {
        for precision in [
            RenderOutputPrecision::SixteenBit,
            RenderOutputPrecision::Float,
        ] {
            for value in [0.0f32, 0.25, 1.0] {
                let back = <u16 as Sample>::from_unit(value, precision).unit(precision);
                assert!((back - value).abs() < 1e-3);
            }
        }
    }
}

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::render::gpu::compute::{Bind, ComputeEncoder, Grid, Group, IMAGE_FORMAT, Out, Slot};
use crate::render::uniforms::{AllAdjustments, MAX_MASKS};

const MAX_CELL_SHARE: f32 = 0.08;
const MIN_CELL: f32 = 2.0;
const CELL_GROUPS: usize = MAX_MASKS / 4;
const PHASE_GROUPS: usize = MAX_MASKS / 2;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    grid: Grid,
    global: [f32; 4],
    cells: [[f32; 4]; CELL_GROUPS],
    phases: [[f32; 4]; PHASE_GROUPS],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pixelation {
    global: f32,
    global_phase: [f32; 2],
    /// Raw-o-mat: 17 pop art tiles, 18 glitch, 19 oil paint; 0 for none.
    effect: u32,
    effect_strength: f32,
    cells: [f32; MAX_MASKS],
    phases: [[f32; 2]; MAX_MASKS],
    count: u32,
}

fn phase(amount: f32) -> [f32; 2] {
    let mut state = (amount.to_bits() as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut next = || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    };
    [next(), next()]
}

/// Edge length in pixels of one retro-palette cell: the long edge of the picture is cut
/// into `retro_resolution` cells. Always a whole number, so that the mosaic drawn here and
/// the raster in the develop shader land on the same grid. 1.0 means no mosaic.
pub fn retro_cell(adjustments: &AllAdjustments, size: (u32, u32)) -> f32 {
    let global = &adjustments.global;
    let atkinson = crate::effects::picture_post::atkinson_palette(global.retro_palette).is_some();
    if global.retro_palette < 0.5 || (global.retro_palette > 16.5 && !atkinson) {
        return 1.0;
    }
    let long_edge = size.0.max(size.1) as f32;
    let resolution = global.retro_resolution.clamp(16.0, 2000.0);
    (long_edge / resolution).round().max(1.0)
}

impl Pixelation {
    pub fn new(adjustments: &AllAdjustments, size: (u32, u32), mask_layers: u32) -> Option<Self> {
        let long_edge = size.0.max(size.1) as f32;
        let cell = |amount: f32| {
            let cell = amount.clamp(0.0, 100.0) / 100.0 * MAX_CELL_SHARE * long_edge;
            if cell >= MIN_CELL { cell } else { 0.0 }
        };
        let count = adjustments
            .mask_count
            .min(mask_layers)
            .min(MAX_MASKS as u32);
        let mut cells = [0.0; MAX_MASKS];
        let mut phases = [[0.0; 2]; MAX_MASKS];
        for index in 0..count as usize {
            let amount = adjustments.mask_adjustments[index].pixelate;
            cells[index] = cell(amount);
            phases[index] = phase(amount);
        }
        let retro = retro_cell(adjustments, size);
        let palette = adjustments.global.retro_palette.round() as u32;
        let retro_active = palette >= 1;
        let effect = if (17..=19).contains(&palette) {
            palette
        } else {
            0
        };
        let (global, global_phase) = if retro_active {
            (if retro >= MIN_CELL { retro } else { 0.0 }, [0.0, 0.0])
        } else {
            (
                cell(adjustments.global.pixelate),
                phase(adjustments.global.pixelate),
            )
        };
        (global > 0.0 || effect > 0 || cells.iter().any(|cell| *cell > 0.0)).then_some(Self {
            global,
            global_phase,
            effect,
            effect_strength: adjustments.global.retro_dither,
            cells,
            phases,
            count,
        })
    }

    pub fn cache_key(&self, input_id: u64, mask_key: u64) -> u64 {
        let mut hasher = DefaultHasher::new();
        (input_id, mask_key, self.global.to_bits(), self.count).hash(&mut hasher);
        (self.effect, self.effect_strength.to_bits()).hash(&mut hasher);
        self.global_phase
            .iter()
            .for_each(|phase| phase.to_bits().hash(&mut hasher));
        self.cells
            .iter()
            .for_each(|cell| cell.to_bits().hash(&mut hasher));
        hasher.finish()
    }

    pub fn encode(
        &self,
        enc: &mut ComputeEncoder,
        source: &wgpu::TextureView,
        size: (u32, u32),
        masks: &wgpu::TextureView,
    ) -> Slot {
        let mut cells = [[0.0; 4]; CELL_GROUPS];
        for (index, cell) in self.cells.iter().enumerate() {
            cells[index / 4][index % 4] = *cell;
        }
        let mut phases = [[0.0; 4]; PHASE_GROUPS];
        for (index, phase) in self.phases.iter().enumerate() {
            phases[index / 2][index % 2 * 2] = phase[0];
            phases[index / 2][index % 2 * 2 + 1] = phase[1];
        }
        let mut grid = Grid::new(size);
        grid.flags = self.effect;
        grid.eps = self.effect_strength;
        // Oil paint: brush size follows the picture, bigger with more strength.
        let short_edge = size.0.min(size.1) as f32;
        grid.radius = (short_edge * 0.0035 * (0.5 + self.effect_strength))
            .round()
            .clamp(2.0, 8.0) as u32;
        let params = Params {
            grid,
            global: [
                self.global,
                self.count as f32,
                self.global_phase[0],
                self.global_phase[1],
            ],
            cells,
            phases,
        };
        let output = enc.texture("Pixelate", size, IMAGE_FORMAT);
        enc.run(
            Group::Pixelate,
            "px_apply",
            &params,
            size,
            &[source],
            Out::F16(&output.view),
            Bind {
                layers: Some(masks),
                ..Default::default()
            },
        );
        output.detach()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn adjustments(palette: f32, resolution: f32, pixelate: f32) -> AllAdjustments {
        let mut all = AllAdjustments::default();
        all.global.retro_palette = palette;
        all.global.retro_resolution = resolution;
        all.global.pixelate = pixelate;
        all
    }

    #[test]
    fn retro_cell_is_whole_and_follows_the_long_edge() {
        assert_eq!(
            retro_cell(&adjustments(1.0, 160.0, 0.0), (1600, 1067)),
            10.0
        );
        assert_eq!(
            retro_cell(&adjustments(1.0, 160.0, 0.0), (1067, 1600)),
            10.0
        );
        assert_eq!(
            retro_cell(&adjustments(9.0, 320.0, 0.0), (6000, 4000)),
            19.0
        );
        assert_eq!(retro_cell(&adjustments(1.0, 720.0, 0.0), (500, 300)), 1.0);
        assert_eq!(retro_cell(&adjustments(0.0, 160.0, 0.0), (1600, 1067)), 1.0);
    }

    #[test]
    fn retro_palette_drives_the_mosaic_without_a_phase() {
        let retro = Pixelation::new(&adjustments(1.0, 160.0, 50.0), (1600, 1067), 0).unwrap();
        assert_eq!(retro.global, 10.0);
        assert_eq!(retro.global_phase, [0.0, 0.0]);
        let plain = Pixelation::new(&adjustments(0.0, 160.0, 50.0), (1600, 1067), 0).unwrap();
        assert_eq!(plain.global, 64.0);
        assert!(Pixelation::new(&adjustments(1.0, 720.0, 0.0), (500, 300), 0).is_none());
        assert_ne!(retro.cache_key(1, 1), plain.cache_key(1, 1));

        // Glitch, oil paint and the pop art tiles run without a mosaic.
        let glitch = Pixelation::new(&adjustments(18.0, 160.0, 0.0), (1600, 1067), 0).unwrap();
        assert_eq!((glitch.global, glitch.effect), (0.0, 18));
        assert_eq!(
            retro_cell(&adjustments(18.0, 160.0, 0.0), (1600, 1067)),
            1.0
        );
        let leak = Pixelation::new(&adjustments(20.0, 160.0, 0.0), (1600, 1067), 0);
        assert!(leak.is_none());
    }
}

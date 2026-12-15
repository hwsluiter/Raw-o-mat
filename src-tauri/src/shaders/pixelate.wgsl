struct Params {
    grid: Grid,
    global: vec4<f32>,
    cells: array<vec4<f32>, 8>,
    phases: array<vec4<f32>, 16>,
    // exposure gain, 1 for linear (raw) data, Atkinson cell edge in pixels, contrast (-1 to 1)
    extra: vec4<f32>,
}

@group(0) @binding(7) var<uniform> params: Params;

const SAMPLES: u32 = 4u;

fn cell_origin(p: vec2<u32>, cell: f32, phase: vec2<f32>) -> vec2<f32> {
    let shift = phase * cell;
    return floor((vec2<f32>(p) + shift) / cell) * cell - shift;
}

fn mosaic(p: vec2<u32>, cell: f32, phase: vec2<f32>) -> vec4<f32> {
    let last = vec2<f32>(params.grid.dst) - 1.0;
    let origin = cell_origin(p, cell, phase);
    let step = cell / f32(SAMPLES);
    var sum = vec4<f32>(0.0);
    for (var j = 0u; j < SAMPLES; j = j + 1u) {
        for (var i = 0u; i < SAMPLES; i = i + 1u) {
            let q = clamp(origin + (vec2<f32>(f32(i), f32(j)) + 0.5) * step, vec2<f32>(0.0), last);
            sum = sum + textureLoad(t0, vec2<u32>(q), 0);
        }
    }
    return sum / f32(SAMPLES * SAMPLES);
}

fn phase_of(index: u32) -> vec2<f32> {
    let group = params.phases[index / 2u];
    return select(group.xy, group.zw, index % 2u == 1u);
}

fn cell_of(index: u32) -> f32 {
    let group = params.cells[index / 4u];
    switch index % 4u {
        case 0u: { return group.x; }
        case 1u: { return group.y; }
        case 2u: { return group.z; }
        default: { return group.w; }
    }
}

// Raw-o-mat: whole-picture effects that need neighbouring pixels. params.grid.flags names
// the effect (17 pop art tiles, 18 glitch, 19 oil paint, 21 Atkinson dithering, 22 pixel
// sorting), params.grid.eps its strength.
fn fx_load(p: vec2<i32>) -> vec4<f32> {
    let last = vec2<i32>(params.grid.dst) - 1;
    return textureLoad(t0, vec2<u32>(clamp(p, vec2<i32>(0), last)), 0);
}

fn fx_hash(n: u32) -> f32 {
    var x = n * 747796405u + 2891336453u;
    x = ((x >> ((x >> 28u) + 4u)) ^ x) * 277803737u;
    x = (x >> 22u) ^ x;
    return f32(x & 0xffffffu) / 16777216.0;
}

// The picture four times, half size each.
fn fx_tiles(p: vec2<u32>) -> vec4<f32> {
    let dims = params.grid.dst;
    let half = max(dims / 2u, vec2<u32>(1u));
    let q = vec2<i32>((p % half) * 2u);
    return (fx_load(q) + fx_load(q + vec2<i32>(1, 0)) + fx_load(q + vec2<i32>(0, 1)) + fx_load(q + vec2<i32>(1, 1))) * 0.25;
}

// Bands of rows slide sideways, red and blue drift apart.
fn fx_glitch(p: vec2<u32>, strength: f32) -> vec4<f32> {
    let dims = vec2<f32>(params.grid.dst);
    let width = i32(params.grid.dst.x);
    let coarse = u32(f32(p.y) / dims.y * 18.0);
    let fine = u32(f32(p.y) / dims.y * 140.0);
    var shift = 0.0;
    if (fx_hash(coarse + 11u) > 0.62) { shift = (fx_hash(coarse + 97u) - 0.5) * 0.16; }
    if (fx_hash(fine + 1009u) > 0.9) { shift = shift + (fx_hash(fine + 2003u) - 0.5) * 0.05; }
    let x = i32(p.x) + i32(shift * strength * dims.x);
    let split = i32(max(1.0, 0.006 * strength * dims.x));
    let wrap = vec3<i32>((x + split) % width + width, x % width + width, (x - split) % width + width) % width;
    let y = i32(p.y);
    let centre = fx_load(vec2<i32>(wrap.y, y));
    return vec4<f32>(fx_load(vec2<i32>(wrap.x, y)).r, centre.g, fx_load(vec2<i32>(wrap.z, y)).b, centre.a);
}

// Kuwahara filter: of the four quarters around a pixel, the calmest one gives its mean.
fn fx_oil(p: vec2<u32>) -> vec4<f32> {
    let r = i32(clamp(params.grid.radius, 1u, 8u));
    let centre = vec2<i32>(p);
    let count = f32((r + 1) * (r + 1));
    var best = vec4<f32>(0.0);
    var best_variance = 1e30;
    for (var quarter = 0; quarter < 4; quarter = quarter + 1) {
        let sx = select(-1, 1, quarter % 2 == 1);
        let sy = select(-1, 1, quarter >= 2);
        var sum = vec4<f32>(0.0);
        var sum_sq = 0.0;
        for (var j = 0; j <= r; j = j + 1) {
            for (var i = 0; i <= r; i = i + 1) {
                let c = fx_load(centre + vec2<i32>(i * sx, j * sy));
                let l = dot(c.rgb, vec3<f32>(0.299, 0.587, 0.114));
                sum = sum + c;
                sum_sq = sum_sq + l * l;
            }
        }
        let mean = sum / count;
        let mean_l = dot(mean.rgb, vec3<f32>(0.299, 0.587, 0.114));
        let variance = sum_sq / count - mean_l * mean_l;
        if (variance < best_variance) {
            best_variance = variance;
            best = mean;
        }
    }
    return best;
}

// Brightness roughly as the developed picture will show it, 0 to 1. This pass runs before
// the develop shader, so it only knows exposure and contrast: linear (raw) data takes the
// standard curve of the develop shader (basic_raw_curve with its constants 1.1 and 0.75
// from render/hdr.rs), display data is used as it is.
fn fx_tone(rgb: vec3<f32>) -> f32 {
    let luma = max(dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722)), 0.0);
    var tone = clamp(luma * pow(params.extra.x, 1.0 / 2.2), 0.0, 1.0);
    if (params.extra.y > 0.5) {
        let linear = clamp(luma * params.extra.x, 0.0, 1.0);
        let srgb = select(1.055 * pow(linear, 1.0 / 2.4) - 0.055, linear * 12.92, linear <= 0.0031308);
        let lifted = pow(srgb, 1.0 / 1.1);
        tone = mix(lifted, lifted * lifted * (3.0 - 2.0 * lifted), 0.75);
    }
    return clamp(0.5 + (tone - 0.5) * (1.0 + params.extra.w), 0.0, 1.0);
}

// Raw-o-mat: pixel sorting (22). Runs of bright pixels in a row are sorted from dark to
// light. The run is found by walking outwards from the pixel, first in strides on a grid
// shared by the whole row, then pixel by pixel; the sorted colour for this place in the run
// comes from a histogram of up to SORT_TAPS samples of the run.
const SORT_TAPS: i32 = 64;
const SORT_BINS: i32 = 32;
const SORT_STRIDES: i32 = 256;

fn sort_in_run(x: i32, y: i32, low: f32) -> bool {
    return fx_tone(fx_load(vec2<i32>(x, y)).rgb) >= low;
}

// Last pixel of the run that holds x, walking in direction dir (-1 or 1).
fn sort_edge(x: i32, y: i32, dir: i32, stride: i32, low: f32) -> i32 {
    let width = i32(params.grid.dst.x);
    var at = x;
    // to the next grid line
    for (var k = 0; k < stride; k = k + 1) {
        if (at % stride == 0) { break; }
        let next = at + dir;
        if (next < 0 || next >= width || !sort_in_run(next, y, low)) { return at; }
        at = next;
    }
    for (var k = 0; k < SORT_STRIDES; k = k + 1) {
        let next = at + dir * stride;
        if (next < 0 || next >= width || !sort_in_run(next, y, low)) { break; }
        at = next;
    }
    for (var k = 0; k < stride; k = k + 1) {
        let next = at + dir;
        if (next < 0 || next >= width || !sort_in_run(next, y, low)) { break; }
        at = next;
    }
    return at;
}

fn fx_sort(p: vec2<u32>, strength: f32) -> vec4<f32> {
    let x = i32(p.x);
    let y = i32(p.y);
    let here = fx_load(vec2<i32>(x, y));
    let low = mix(0.88, 0.12, clamp(strength, 0.0, 1.0));
    if (fx_tone(here.rgb) < low) { return here; }
    let stride = max(i32(params.grid.dst.x) / SORT_STRIDES, 1);
    let first = sort_edge(x, y, -1, stride, low);
    let last = sort_edge(x, y, 1, stride, low);
    let length = last - first + 1;
    if (length < 3) { return here; }

    let taps = min(length, SORT_TAPS);
    let pitch = f32(length) / f32(taps);
    var keys: array<f32, 64>;
    var lowest = 1e30;
    var highest = -1e30;
    for (var j = 0; j < taps; j = j + 1) {
        let q = first + i32((f32(j) + 0.5) * pitch);
        let c = fx_load(vec2<i32>(q, y)).rgb;
        let key = sqrt(max(dot(c, vec3<f32>(0.2126, 0.7152, 0.0722)), 0.0));
        keys[j] = key;
        lowest = min(lowest, key);
        highest = max(highest, key);
    }
    let range = max(highest - lowest, 1e-6);
    var bins: array<u32, 32>;
    for (var j = 0; j < taps; j = j + 1) {
        let bin = min(i32((keys[j] - lowest) / range * f32(SORT_BINS)), SORT_BINS - 1);
        bins[bin] = bins[bin] + 1u;
    }
    // The place of this pixel in the run, as a rank among the samples.
    let rank = u32(clamp((f32(x - first) + 0.5) / f32(length) * f32(taps), 0.0, f32(taps) - 1.0));
    var wanted = SORT_BINS - 1;
    var seen = 0u;
    for (var b = 0; b < SORT_BINS; b = b + 1) {
        seen = seen + bins[b];
        if (seen > rank) {
            wanted = b;
            break;
        }
    }
    var sum = vec4<f32>(0.0);
    var count = 0.0;
    for (var j = 0; j < taps; j = j + 1) {
        let bin = min(i32((keys[j] - lowest) / range * f32(SORT_BINS)), SORT_BINS - 1);
        if (bin == wanted) {
            let q = first + i32((f32(j) + 0.5) * pitch);
            sum = sum + fx_load(vec2<i32>(q, y));
            count = count + 1.0;
        }
    }
    if (count < 0.5) { return here; }
    return sum / count;
}

// Raw-o-mat: Atkinson dithering (21), first pass. params.grid.dst counts cells, grid.src
// pixels. One invocation works through a block of AT_BLOCK cells per edge in reading order,
// because every cell needs the error its neighbours passed on. It starts AT_MARGIN cells
// early (left, above, right) so that the pattern has settled where the block begins and
// neighbouring blocks meet without a seam. Stored per cell: mean colour, and in alpha the
// verdict, 1 for white and 0 for black.
const AT_BLOCK: i32 = 32;
const AT_MARGIN: i32 = 8;

fn at_mean(cell: vec2<i32>) -> vec3<f32> {
    let edge = max(params.extra.z, 1.0);
    let last = vec2<f32>(params.grid.src) - 1.0;
    let origin = vec2<f32>(cell) * edge;
    let step = edge / f32(SAMPLES);
    var sum = vec3<f32>(0.0);
    for (var j = 0u; j < SAMPLES; j = j + 1u) {
        for (var i = 0u; i < SAMPLES; i = i + 1u) {
            let q = clamp(origin + (vec2<f32>(f32(i), f32(j)) + 0.5) * step, vec2<f32>(0.0), last);
            sum = sum + textureLoad(t0, vec2<u32>(q), 0).rgb;
        }
    }
    return sum / f32(SAMPLES * SAMPLES);
}

@compute @workgroup_size(1, 1, 1)
fn px_atkinson(@builtin(global_invocation_id) id: vec3<u32>) {
    let cells = vec2<i32>(params.grid.dst);
    let origin = vec2<i32>(id.xy) * AT_BLOCK;
    if (origin.x >= cells.x || origin.y >= cells.y) { return; }
    let share = 0.125 * clamp(params.grid.eps, 0.0, 1.0);
    let left = origin.x - AT_MARGIN;
    // Errors waiting for this row, the next and the one after; index 1 is the cell at `left`.
    var row0: array<f32, 52>;
    var row1: array<f32, 52>;
    var row2: array<f32, 52>;
    for (var y = origin.y - AT_MARGIN; y < origin.y + AT_BLOCK; y = y + 1) {
        if (y >= 0 && y < cells.y) {
            for (var x = left; x < origin.x + AT_BLOCK + AT_MARGIN; x = x + 1) {
                if (x < 0 || x >= cells.x) { continue; }
                let i = x - left + 1;
                let mean = at_mean(vec2<i32>(x, y));
                let total = fx_tone(mean) + row0[i];
                let white = select(0.0, 1.0, total > 0.5);
                let spread = (total - white) * share;
                row0[i + 1] = row0[i + 1] + spread;
                row0[i + 2] = row0[i + 2] + spread;
                row1[i - 1] = row1[i - 1] + spread;
                row1[i] = row1[i] + spread;
                row1[i + 1] = row1[i + 1] + spread;
                row2[i] = row2[i] + spread;
                if (x >= origin.x && x < origin.x + AT_BLOCK && y >= origin.y) {
                    textureStore(out_f16, vec2<u32>(vec2<i32>(x, y)), vec4<f32>(mean, white));
                }
            }
        }
        row0 = row1;
        row1 = row2;
        row2 = array<f32, 52>();
    }
}

@compute @workgroup_size(8, 8, 1)
fn px_apply(@builtin(global_invocation_id) id: vec3<u32>) {
    if (outside(id)) { return; }
    var color = textureLoad(t0, id.xy, 0);
    if (params.grid.flags == 17u) {
        color = fx_tiles(id.xy);
    } else if (params.grid.flags == 18u) {
        color = fx_glitch(id.xy, params.grid.eps);
    } else if (params.grid.flags == 19u) {
        color = mix(color, fx_oil(id.xy), clamp(params.grid.eps * 2.0, 0.0, 1.0));
    } else if (params.grid.flags == 22u) {
        color = fx_sort(id.xy, params.grid.eps);
    }
    if (params.global.x > 1.0) {
        color = mosaic(id.xy, params.global.x, params.global.zw);
    }
    if (params.grid.flags == 21u) {
        // Cell colour and, in alpha, black or white for the develop shader.
        let edge = u32(max(params.extra.z, 1.0));
        let last_cell = textureDimensions(t1) - vec2<u32>(1u);
        color = textureLoad(t1, min(id.xy / edge, last_cell), 0);
    }
    let last = vec2<f32>(params.grid.dst) - 1.0;
    for (var index = 0u; index < u32(params.global.y); index = index + 1u) {
        let cell = cell_of(index);
        if (cell > 1.0) {
            let phase = phase_of(index);
            let center = clamp(cell_origin(id.xy, cell, phase) + 0.5 * cell, vec2<f32>(0.0), last);
            let weight = textureLoad(layers, vec2<u32>(center), i32(index), 0).r;
            if (weight > 0.0) {
                color = mix(color, mosaic(id.xy, cell, phase), weight);
            }
        }
    }
    textureStore(out_f16, id.xy, color);
}

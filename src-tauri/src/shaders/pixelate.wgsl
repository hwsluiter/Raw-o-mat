struct Params {
    grid: Grid,
    global: vec4<f32>,
    cells: array<vec4<f32>, 8>,
    phases: array<vec4<f32>, 16>,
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
// the effect (17 pop art tiles, 18 glitch, 19 oil paint), params.grid.eps its strength.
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
    }
    if (params.global.x > 1.0) {
        color = mosaic(id.xy, params.global.x, params.global.zw);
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

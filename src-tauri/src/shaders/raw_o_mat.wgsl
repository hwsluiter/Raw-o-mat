// Raw-o-mat: functions of our own, appended to shader.wgsl when the shader is built
// (see output_shader_source in render/gpu/pipelines.rs).

// Raw-o-mat: saturation boost modelled on darktable's velvia module. It lifts
// weakly saturated colours most; `bias` (0..1) protects shadows and highlights.
// Formula taken from darktable, src/iop/velvia.c, Copyright (C) 2010-2025
// darktable developers, GPL-3.0-or-later (usable in this AGPL-3.0 program via
// section 13 of both licences). Unlike darktable the result is not clamped to
// 1.0, because this runs on scene-linear data ahead of the tone mapper.
fn apply_velvia(color: vec3<f32>, strength: f32, bias: f32) -> vec3<f32> {
    if (strength <= 0.0) {
        return color;
    }
    let c = max(color, vec3<f32>(0.0));
    let pmax = max(c.r, max(c.g, c.b));
    let pmin = min(c.r, min(c.g, c.b));
    let plum = clamp((pmax + pmin) * 0.5, 0.0, 1.0);
    var psat = (pmax - pmin) / (1e-5 + pmax + pmin);
    if (plum > 0.5) {
        psat = (pmax - pmin) / (1e-5 + max(0.0, 2.0 - pmax - pmin));
    }
    psat = clamp(psat, 0.0, 1.0);
    let b = 1.0 - clamp(bias, 0.0, 1.0);
    let pweight = clamp(((1.0 - 1.5 * psat) + (1.0 + abs(plum - 0.5) * 2.0) * b) / (1.0 + b), 0.0, 1.0);
    let saturation = strength * pweight;
    let others = vec3<f32>(c.g + c.b, c.b + c.r, c.r + c.g);
    return max(c + saturation * (c - 0.5 * others), vec3<f32>(0.0));
}

// Raw-o-mat: takes the colour cast out of faded prints and slides. Per channel a
// black point, a white point and a mid-tone gamma, measured once per picture in
// adjustments/fade_correction.rs on the unexposed picture, so the exposure that
// was applied before is taken off for the levels and put back afterwards.
// Runs on sRGB primaries in display gamma, like the measurement.
const FADE_GAMMA: f32 = 2.2;

fn apply_fade_correction(color: vec3<f32>, exposure: f32) -> vec3<f32> {
    let amount = adjustments.global.fade_black.w;
    if (amount <= 0.0) {
        return color;
    }
    let gain = pow(2.0, exposure);
    let srgb = max(WORKING_TO_SRGB * (color / gain), vec3<f32>(0.0));
    let encoded = pow(srgb, vec3<f32>(1.0 / FADE_GAMMA));
    let black = adjustments.global.fade_black.xyz;
    let range = max(adjustments.global.fade_white.xyz - black, vec3<f32>(0.05));
    let levelled = pow(max((encoded - black) / range, vec3<f32>(0.0)), adjustments.global.fade_gamma.xyz);
    let result = pow(mix(encoded, levelled, amount), vec3<f32>(FADE_GAMMA));
    return SRGB_TO_WORKING * result * gain;
}

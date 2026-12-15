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

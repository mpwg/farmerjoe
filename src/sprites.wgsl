// SPDX-License-Identifier: AGPL-3.0-or-later
@group(0) @binding(0) var<uniform> viewport: vec2f;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var linear_filter: sampler;

struct Sprite {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) tint: vec4f,
}

@vertex
fn vertex(@location(0) pixel: vec2f, @location(1) uv: vec2f, @location(2) tint: vec4f) -> Sprite {
    let ndc = pixel / viewport * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0);
    return Sprite(vec4f(ndc, 0.0, 1.0), uv, tint);
}

// Der Atlas enthält sRGB-Bytes in einer UNORM-Textur. Auch der Farbton ist sRGB.
fn sample_sprite(input: Sprite) -> vec4f {
    return textureSample(atlas, linear_filter, input.uv) * input.tint;
}

// Das sRGB-Farbziel mischt in linearem Licht und kodiert beim Schreiben.
@fragment
fn srgb_target(input: Sprite) -> @location(0) vec4f {
    let color = sample_sprite(input);
    let rgb = color.rgb;
    let linear = select(pow((rgb + 0.055) / 1.055, vec3f(2.4)),
                        rgb / 12.92, rgb <= vec3f(0.04045));
    return vec4f(linear, color.a);
}

@fragment
fn unorm_target(input: Sprite) -> @location(0) vec4f {
    return sample_sprite(input);
}

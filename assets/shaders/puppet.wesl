// A painted cut-out: two poses to mix, a bend that grows from the feet up, and light on top.
import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;
@if(SRGB_OUTPUT)
import bevy_render::color_operations::linear_to_srgb;

struct Puppet {
    frame: vec4<f32>, // pose, last pose, mix, poses on the sheet (negative: mirrored)
    tint: vec4<f32>,
    flash: vec4<f32>,
    glow: vec4<f32>,
    warp: vec4<f32>, // sway, breath, grey, burn
}
@group(2) @binding(0) var<uniform> p: Puppet;
@group(2) @binding(1) var sheet: texture_2d<f32>;
@group(2) @binding(2) var smooth_sampler: sampler;

fn cell(uv: vec2<f32>, pose: f32) -> vec4<f32> {
    let n = abs(p.frame.w);
    let at = vec2<f32>((pose + clamp(uv.x, 0.004, 0.996)) / n, clamp(uv.y, 0.004, 0.996));
    let c = textureSample(sheet, smooth_sampler, at);
    let inside = step(0.0, uv.x) * step(uv.x, 1.0) * step(0.0, uv.y) * step(uv.y, 1.0);
    return vec4<f32>(c.rgb * c.a, c.a) * inside;
}
fn body(uv: vec2<f32>) -> vec4<f32> {
    return mix(cell(uv, p.frame.y), cell(uv, p.frame.x), p.frame.z);
}
fn grain(q: vec2<f32>) -> f32 {
    return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453);
}
fn cloud(q: vec2<f32>) -> f32 {
    let i = floor(q);
    let f = fract(q);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(grain(i), grain(i + vec2<f32>(1.0, 0.0)), u.x);
    let b = mix(grain(i + vec2<f32>(0.0, 1.0)), grain(i + vec2<f32>(1.0, 1.0)), u.x);
    return mix(a, b, u.y);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    if (p.glow.a < 0.0) {
        // A shadow: the picture laid down to the lower left, softer the farther it falls.
        let up = (in.uv.y - 0.166) / 0.834;
        let x = in.uv.x * (1.0 + p.warp.x) - p.warp.x + p.warp.x * up;
        let at = vec2<f32>(select(x, 1.0 - x, p.frame.w < 0.0), p.warp.y * (1.0 - up));
        let soft = 0.006 + 0.02 * max(up, 0.0);
        var a = cell(at, p.frame.x).a * 0.28;
        for (var i = 0; i < 6; i++) {
            a += cell(at + soft * vec2<f32>(cos(f32(i) * 1.047), sin(f32(i) * 1.047)), p.frame.x).a * 0.12;
        }
        return vec4<f32>(0.0, 0.0, 0.0, a * p.tint.a);
    }
    var uv = (in.uv - 0.5) * 1.12 + 0.5;
    if (p.frame.w < 0.0) {
        uv.x = 1.0 - uv.x;
    }
    let up = clamp(0.96 - uv.y, 0.0, 1.0);
    uv.x += p.warp.x * up * up;
    uv.y = 0.96 - (0.96 - uv.y) * (1.0 - p.warp.y * smoothstep(0.0, 0.5, up));

    var c = body(uv);
    let burn = p.warp.w;
    let ash = cloud(uv * vec2<f32>(11.0, 9.0)) * 0.7 + cloud(uv * 31.0) * 0.3;
    let left = smoothstep(burn * 1.25 - 0.12, burn * 1.25 - 0.06, ash + (1.0 - uv.y) * 0.12);
    let rim = left * (1.0 - smoothstep(burn * 1.25, burn * 1.25 + 0.1, ash + (1.0 - uv.y) * 0.12)) * step(0.001, burn);

    var rgb = c.rgb / max(c.a, 0.001);
    let luma = dot(rgb, vec3<f32>(0.3, 0.59, 0.11));
    rgb = mix(rgb, vec3<f32>(luma) * vec3<f32>(0.72, 0.8, 0.95), p.warp.z) * p.tint.rgb;
    // Light from the upper right finds the edge of the paper.
    let away = body(uv + vec2<f32>(0.011, -0.013)).a;
    rgb += vec3<f32>(1.0, 0.8, 0.5) * clamp(c.a - away, 0.0, 1.0) * 0.45 * p.tint.rgb;
    rgb = mix(rgb, p.flash.rgb, p.flash.a);
    rgb = mix(rgb, vec3<f32>(1.6, 0.62, 0.16), rim);
    var a = c.a * left;

    if (p.glow.a > 0.0) {
        var halo = 0.0;
        for (var i = 0; i < 12; i++) {
            let turn = f32(i) * 0.5236;
            let far = select(0.0075, 0.014, i % 2 == 0);
            halo = max(halo, body(uv + vec2<f32>(cos(turn) * 0.85, sin(turn)) * far).a * select(1.0, 0.6, i % 2 == 0));
        }
        let edge = halo * (1.0 - a) * p.glow.a * left;
        rgb = mix(rgb, p.glow.rgb, edge / max(a + edge, 0.001));
        a = a + edge;
    }
@if(SRGB_OUTPUT)
    rgb = linear_to_srgb(rgb);
    return vec4<f32>(rgb, a * p.tint.a);
}

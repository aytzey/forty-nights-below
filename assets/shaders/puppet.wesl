// A painted cut-out that bends at its joints. Without bones it is a card: two poses to mix, a bend that grows from the feet up.
import bevy_sprite_render::mesh2d::{functions as mesh_functions, vertex_output::VertexOutput};
@if(SRGB_OUTPUT)
import bevy_render::color_operations::linear_to_srgb;

struct Puppet {
    frame: vec4<f32>, // pose, last pose, mix, poses on the sheet (negative: mirrored)
    tint: vec4<f32>,
    flash: vec4<f32>,
    glow: vec4<f32>,
    warp: vec4<f32>, // sway, breath, grey, burn
    grid: vec4<f32>, // size of a mesh square and its first corner, in parts of the cell
    size: vec4<f32>, // the cell in the pixels of the bones, where the feet are, how far a shadow leans
    bones: array<vec4<f32>, 32>,
}
@group(2) @binding(0) var<uniform> p: Puppet;
@group(2) @binding(1) var sheet: texture_2d<f32>;
@group(2) @binding(2) var smooth_sampler: sampler;

@vertex
fn vertex(@builtin(instance_index) i: u32, @location(0) corner: vec4<u32>, @location(1) bones: vec4<u32>, @location(2) shares: vec4<f32>) -> VertexOutput {
    var out: VertexOutput;
    out.uv = vec2<f32>(corner.xy) * p.grid.xy + p.grid.zw;
    let at = vec3<f32>(out.uv * p.size.xy, 1.0);
    var to = vec2<f32>(0.0);
    for (var k = 0; k < 4; k++) {
        let b = bones[k] * 2u;
        to += shares[k] * vec2<f32>(dot(p.bones[b].xyz, at), dot(p.bones[b + 1u].xyz, at));
    }
    to /= p.size.xy;
    var q = vec2<f32>(to.x - 0.5, 0.5 - to.y);
    if (p.frame.w < 0.0) {
        q.x = -q.x;
    }
    if (p.glow.a < 0.0) {
        // A shadow is the same body laid down to the lower left.
        let up = p.size.z - to.y;
        q = vec2<f32>(q.x - p.size.w * up, -0.2 * up);
    }
    out.world_position = mesh_functions::mesh2d_position_local_to_world(mesh_functions::get_world_from_local(i), vec4<f32>(q, 0.0, 1.0));
    out.position = mesh_functions::mesh2d_position_world_to_clip(out.world_position);
    out.instance_index = i;
    return out;
}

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

struct Out {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}
@fragment
fn fragment(in: VertexOutput) -> Out {
    if (p.glow.a < 0.0) {
        // Softer the farther it falls.
        let soft = 0.006 + 0.02 * max(p.size.z - in.uv.y, 0.0);
        var a = cell(in.uv, p.frame.x).a * 0.28;
        for (var i = 0; i < 6; i++) {
            a += cell(in.uv + soft * vec2<f32>(cos(f32(i) * 1.047), sin(f32(i) * 1.047)), p.frame.x).a * 0.12;
        }
        if (a < 0.02) {
            discard;
        }
        // Where a shadow folds over itself it stays one shadow: only a solid part may cover a faint edge.
        return Out(vec4<f32>(0.0, 0.0, 0.0, a * p.tint.a), in.position.z - select(0.0, 1e-6, a < 0.6));
    }
    var uv = in.uv;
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
    let away = body(uv + vec2<f32>(0.011 * sign(p.frame.w), -0.013)).a;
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
    return Out(vec4<f32>(rgb, a * p.tint.a), in.position.z);
}

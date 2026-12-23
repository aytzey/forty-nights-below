// The light of a valley: one page-wide sheet that multiplies what lies under it by up to two.
import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

struct Light {
    room: vec4<f32>,                // the hour's own light, and how much sun is left
    lamps: array<vec4<f32>, 16>,    // x, y on the page, reach, strength
    hues: array<vec4<f32>, 16>,
}
@group(2) @binding(0) var<uniform> l: Light;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let at = in.uv * vec2<f32>(1600.0, 900.0);
    let sun = clamp((at.x - 300.0) / 1500.0 + (500.0 - at.y) / 1400.0, 0.0, 1.0) * l.room.a;
    var c = l.room.rgb * (0.8 + 0.62 * sun);
    for (var i = 0; i < 16; i++) {
        let lamp = l.lamps[i];
        if (lamp.w > 0.0) {
            let d = length((at - lamp.xy) * vec2<f32>(1.0, 1.6)) / lamp.z;
            c += l.hues[i].rgb * lamp.w * pow(max(1.0 - d, 0.0), 1.7);
        }
    }
    // The scenery above the ground only takes the hour, not the lamps.
    let ground = clamp((at.y - 150.0) / 80.0, 0.0, 1.0);
    c = mix(l.room.rgb * 0.5 + 0.35, c, ground);
    return vec4<f32>(c * 0.5, 1.0);
}

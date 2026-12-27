// Rooms, plants, rocks and props. Nine tileable reliefs are projected along the
// axes of every object, so nothing needs texture coordinates. Leaves and grass
// sway, give way to Leonie and light up as the wave of the Heartstone passes.
@if(PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::io::{Vertex, VertexOutput, decompress_vertex},
    render::{mesh_functions, view_transformations::position_world_to_clip},
};
@if(!PREPASS_PIPELINE)
import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    mesh_functions,
    view_transformations::position_world_to_clip,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
};

struct Look {
    // layer (−1 smooth, −2 water), metres per tile (negative: grain runs sideways), relief, tone
    surface: vec4<f32>,
    // pile, lift of the shadows, wind in metres, mottling
    body: vec4<f32>,
    // time, sparkle, magic, light of its own colour
    life: vec4<f32>,
    // light of its own, strength of a slow pulse
    glow: vec4<f32>,
    // Leonie's feet and how far the plants give way
    walker: vec4<f32>,
    // centre and radius of the wave
    wave: vec4<f32>,
    // its colour and strength
    shine: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: Look;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var patterns: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var patterns_sampler: sampler;

fn band(p: vec3<f32>) -> f32 {
    let off = (distance(p.xz, look.wave.xz) - look.wave.w) / 0.42;
    return exp(-off * off) * look.shine.a;
}

// The weight comes from the vertex colours: 0 at the root, 1 at a loose tip.
fn sway(p: vec3<f32>, weight: f32) -> vec3<f32> {
    let t = look.life.x;
    let gust = 0.5 + 0.5 * sin(dot(p.xz, vec2(0.55, 0.38)) - t * 1.25 + 1.3 * sin(p.z * 0.31 + t * 0.37));
    let slow = sin(t * 1.7 + p.x * 1.9 + p.z * 1.3 + p.y);
    let quick = sin(t * 5.3 + p.x * 11.0 + p.z * 8.0 + p.y * 6.0);
    let lean = vec3(0.80, 0.0, 0.46) * (0.20 + 0.80 * gust) + vec3(0.30, 0.0, -0.55) * slow * 0.32;
    var shift = (lean + vec3(0.10, 0.12, 0.09) * quick * (0.4 + gust)) * look.body.z * weight;
    shift.y -= 0.35 * length(shift.xz) * weight;
    if look.walker.w > 0.0 {
        let away = p.xz - look.walker.xz;
        let r = length(away);
        let near = smoothstep(0.62, 0.08, r) * smoothstep(0.75, 0.25, abs(p.y - look.walker.y - 0.1));
        let side = away / max(r, 0.02) * near * weight * look.walker.w;
        shift += vec3(side.x, -0.75 * near * weight * look.walker.w, side.y);
    }
    let push = band(p) * weight * min(look.body.z * 2.5, 0.10);
    let out = normalize(p.xz - look.wave.xz + vec2(0.001, 0.0));
    return p + shift + vec3(out.x * push, push * 0.5, out.y * push);
}

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let id = packed.instance_index;
    let vertex = decompress_vertex(packed, id);
    let world = mesh_functions::get_world_from_local(id);
    var p = mesh_functions::mesh_position_local_to_world(world, vec4(vertex.position, 1.0));
@if(VERTEX_COLORS) {
    if look.body.z > 0.0 {
        p = vec4(sway(p.xyz, 1.0 - vertex.color.a), 1.0);
    }
    out.color = vec4(vertex.color.rgb, select(vertex.color.a, 1.0, look.body.z > 0.0));
}
    out.world_position = p;
    out.position = position_world_to_clip(p.xyz);
@if(PREPASS_PIPELINE && UNCLIPPED_DEPTH_ORTHO_EMULATION) {
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.0);
}
@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;
@if(!PREPASS_PIPELINE || NORMAL_PREPASS_OR_DEFERRED_PREPASS) {
@if(VERTEX_NORMALS)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, id);
@if(VERTEX_TANGENTS)
    out.world_tangent = mesh_functions::mesh_tangent_local_to_world(world, vertex.tangent, id);
}
@if(PREPASS_PIPELINE && MOTION_VECTOR_PREPASS)
    out.previous_world_position = p;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = id;
@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(id, world[3]);
    return out;
}

@if(!PREPASS_PIPELINE)
fn luminance(c: vec3<f32>) -> f32 {
    return dot(c, vec3(0.2126, 0.7152, 0.0722));
}

@if(!PREPASS_PIPELINE)
fn hash(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.3183099 + vec3(0.71, 0.113, 0.419));
    q += dot(q, q.yzx + 19.19);
    return fract((q.x + q.y) * q.z);
}

@if(!PREPASS_PIPELINE)
struct Grain {
    slope: vec3<f32>,
    height: f32,
    cloud: f32,
}

// Project the relief along the three axes and blend by direction.
@if(!PREPASS_PIPELINE)
fn grain(q: vec3<f32>, n: vec3<f32>) -> Grain {
    let layer = i32(look.surface.x + 0.5);
    let size = 1.0 / abs(look.surface.y);
    var w = pow(abs(n), vec3(5.0));
    w /= w.x + w.y + w.z;
    var out: Grain;
    var side = vec2(q.z, q.y);
    var front = vec2(q.x, q.y);
    let turned = look.surface.y < 0.0;
    if turned {
        side = side.yx;
        front = front.yx;
    }
    let a = textureSample(patterns, patterns_sampler, side * size, layer);
    let b = textureSample(patterns, patterns_sampler, vec2(q.z, q.x) * size + 0.37, layer);
    let c = textureSample(patterns, patterns_sampler, front * size + 0.61, layer);
    var sa = a.xy * 2.0 - 1.0;
    let sb = b.xy * 2.0 - 1.0;
    var sc = c.xy * 2.0 - 1.0;
    if turned {
        sa = sa.yx;
        sc = sc.yx;
    }
    out.slope = vec3(0.0, sa.y, sa.x) * w.x + vec3(sb.y, 0.0, sb.x) * w.y + vec3(sc.x, sc.y, 0.0) * w.z;
    let mixed = a.zw * w.x + b.zw * w.y + c.zw * w.z;
    out.height = mixed.x;
    // The slow change of tone spans several tiles, so repeats do not show.
    let wide = textureSample(patterns, patterns_sampler, (q.xz + q.y * 0.6) * size * 0.23, layer).w;
    out.cloud = 0.5 * mixed.y + 0.5 * wide;
    return out;
}

// Small waves run over the pond and around Leonie. The third value is the
// bright net that the sun draws on the bed.
@if(!PREPASS_PIPELINE)
fn ripples(p: vec2<f32>) -> vec3<f32> {
    let t = look.life.x;
    var slope = vec2(0.0);
    var dir = vec2(0.80, 0.60);
    var k = 5.0;
    for (var i = 0; i < 5; i++) {
        let a = dot(p, dir) * k + t * (0.9 + 0.35 * f32(i)) + 1.7 * sin(dot(p, dir.yx) * k * 0.37 + f32(i));
        slope += dir * cos(a) * 0.045;
        dir = mat2x2(0.36, 0.93, -0.93, 0.36) * dir;
        k *= 1.55;
    }
    let to = p - look.walker.xz;
    let r = length(to);
    slope += to / max(r, 0.05) * cos(r * 21.0 - t * 8.0) * exp(-r * 1.9) * 0.34 * smoothstep(1.6, 0.3, r);
    var q = p * 2.6;
    var net = 1.0;
    for (var i = 0; i < 3; i++) {
        q += vec2(sin(q.y * 1.3 + t * 0.7 + f32(i) * 2.0), cos(q.x * 1.2 - t * 0.6 + f32(i))) * 0.55;
        net = min(net, 0.35 + 0.55 * abs(sin(q.x) + sin(q.y)));
    }
    return vec3(slope, pow(1.0 - clamp(net, 0.0, 1.0), 2.5) * 2.2);
}

@if(!PREPASS_PIPELINE)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    pbr.material.base_color = alpha_discard(
        pbr.material.flags,
        pbr.material.alpha_cutoff,
        pbr.material.base_color
    );
    var out: FragmentOutput;
    let world = mesh_functions::get_world_from_local(in.instance_index);
    // Axes of the object in metres: the grain travels with whatever moves.
    let x = normalize(world[0].xyz);
    let y = normalize(world[1].xyz);
    let z = normalize(world[2].xyz);
    let d = in.world_position.xyz - world[3].xyz;
    let q = vec3(dot(x, d), dot(y, d), dot(z, d));
    var base = pbr.material.base_color.rgb;
    var height = 0.55;
    if look.surface.x >= 0.0 {
        let n = vec3(dot(x, pbr.N), dot(y, pbr.N), dot(z, pbr.N));
        let g = grain(q, n);
        height = g.height;
        let slope = x * g.slope.x + y * g.slope.y + z * g.slope.z;
        pbr.N = normalize(pbr.N + slope * look.surface.z);
        base *= 1.0 + look.surface.w * (g.height - 0.55) * 1.5;
        // Dyed and painted things vary a little in warmth as well as in value.
        let drift = (g.cloud - 0.5) * look.body.w;
        base *= vec3(1.0 + drift * 1.15, 1.0 + drift, 1.0 + drift * 0.75);
        pbr.material.perceptual_roughness = clamp(
            pbr.material.perceptual_roughness + (0.5 - g.height) * 0.22 * look.surface.w, 0.08, 1.0);
    }
    let water = look.surface.x < -1.5;
    var near = 1.0;
    if water {
        var wave = ripples(in.world_position.xz);
        // Far away single waves are smaller than a pixel.
        near = smoothstep(0.028, 0.006, length(fwidth(in.world_position.xz)));
        wave *= mix(0.25, 1.0, near);
        pbr.N = normalize(vec3(-wave.x, 1.0, -wave.y));
        base = base * 0.85 + vec3(0.30, 0.48, 0.44) * wave.z * (0.25 + 0.75 * base.g);
    }
    base = max(base, vec3(0.0));
    pbr.material.base_color = vec4(base, pbr.material.base_color.a);
    let edge = 1.0 - saturate(dot(pbr.N, pbr.V));
    var lit = pbr.material.base_color;
    if (pbr.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        lit = apply_pbr_lighting(pbr);
        // Coloured, open shadows as in a painted picture book
        let raw = luminance(lit.rgb) / max(luminance(base), 0.02);
        let open = smoothstep(1.05, 0.05, raw);
        lit = vec4(lit.rgb * (1.0 + look.body.y * mix(0.30, 1.0, open)), lit.a);
        let own = base / max(max(base.r, max(base.g, base.b)), 0.02);
        lit = vec4(lit.rgb * mix(vec3(1.0), 0.80 + 0.34 * own, 0.55 * open), lit.a);
        let light = clamp(luminance(lit.rgb) / max(luminance(base), 0.02), 0.0, 4.0);
        if look.body.x > 0.0 {
            let glow = pow(edge, 2.2) * look.body.x;
            let fibre = mix(base, vec3(luminance(base)), 0.12) + 0.02;
            lit = vec4(lit.rgb * (1.0 + 0.30 * glow) + fibre * glow * (0.50 * light + 0.02), lit.a);
        }
        if look.life.y > 0.0 && !water {
            // Single grains flash up as the view or the time moves on.
            let cell = floor(q * 38.0);
            let h = hash(cell);
            let turn = 0.5 + 0.5 * sin(look.life.x * (0.8 + 2.4 * h) + h * 90.0 + dot(pbr.V, vec3(17.0, 11.0, 23.0)));
            let dot_ = smoothstep(0.42, 0.10, length(fract(q * 38.0) - 0.5));
            lit = vec4(lit.rgb + vec3(1.5, 1.35, 1.15) * dot_ * step(0.86, h) * pow(turn, 9.0) * look.life.y * (0.35 + light), lit.a);
        }
        if water {
            // The evening sky mirrors in the flat angles, the sun in single waves.
            let sky = mix(vec3(1.05, 0.80, 0.74), vec3(0.36, 0.60, 1.0), smoothstep(0.1, 0.9, reflect(-pbr.V, pbr.N).y));
            let glint = pow(max(dot(reflect(-pbr.V, pbr.N), normalize(vec3(-0.30, 0.72, -0.62))), 0.0), 520.0);
            lit = vec4(mix(lit.rgb, sky, 0.10 + 0.75 * pow(edge, 2.6)) + vec3(1.5, 1.3, 1.05) * glint * (0.25 + 0.75 * near), lit.a);
        }
        // Once the garden is awake its colours carry a light of their own.
        lit = vec4(lit.rgb + base * base * look.life.z * (0.55 + 0.45 * height), lit.a);
    }
    let pulse = 1.0 + look.glow.a * sin(look.life.x * 2.2 + q.x * 1.7 + q.y * 2.3);
    lit = vec4(lit.rgb + (look.glow.rgb * (0.62 + 0.62 * height) + base * look.life.w * (0.55 + 0.75 * edge)) * pulse, lit.a);
    if look.shine.a > 0.0 {
        let ring = band(in.world_position.xyz);
        lit = vec4(lit.rgb + (base * 1.6 + 0.10) * look.shine.rgb * ring, lit.a);
    }
    out.color = main_pass_post_lighting_processing(pbr, lit);
    return out;
}

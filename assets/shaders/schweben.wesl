// Wings of light, glitter, ribbons and the landing circle while Leonie floats.
// Colours are premultiplied: they glow, but still cover the bright garden a bit.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::globals,
};

struct Shimmer {
    wing: f32,
    gleam: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> shimmer: Shimmer;

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

fn wing(uv: vec2<f32>) -> vec4<f32> {
    let u = uv.x;
    let v = uv.y;
    let time = globals.time;
    // Gold at the shoulder, rose, lilac, then a turquoise edge
    var hue = mix(vec3(1.0, 0.74, 0.36), vec3(1.0, 0.38, 0.62), smoothstep(0.08, 0.42, u));
    hue = mix(hue, vec3(0.60, 0.44, 1.0), smoothstep(0.42, 0.74, u + 0.05 * sin(v * 22.0)));
    hue = mix(hue, vec3(0.34, 0.86, 1.0), smoothstep(0.76, 0.98, u));
    // Veins spread from the shoulder and end between the scallops.
    let lane = v * 7.0;
    let off = abs(fract(lane + 0.5) - 0.5);
    let soft = fwidth(lane) * 1.2 + 0.012;
    let thick = mix(0.10, 0.035, u);
    let vein = (1.0 - smoothstep(thick, thick + soft, off)) * smoothstep(0.02, 0.12, u);
    let rim = smoothstep(0.915, 0.955, u);
    let border = smoothstep(0.10, 0.0, min(v, 1.0 - v) * 7.0);
    // A pearl in every scallop, as on the wings of the guide butterfly
    let bead = vec2((fract(lane) - 0.5) * 0.62, (u - 0.845) * 3.4);
    let pearl = 1.0 - smoothstep(0.075, 0.105, length(bead));
    // Slow bands of light travel outwards and tiny scales flash up.
    let band = 0.5 + 0.5 * sin(u * 11.0 - time * 4.2 + 2.0 * sin(v * 5.0));
    let cell = floor(vec2(u * 26.0, v * 58.0));
    let flash = pow(0.5 + 0.5 * sin(time * (2.0 + 5.0 * hash(cell)) + 40.0 * hash(cell + 7.0)), 24.0);
    let scale = flash * step(0.72, hash(cell + 3.0));

    let line = max(max(vein, rim), border);
    var light = hue * (0.62 + 0.36 * band);
    light = mix(light, hue * 0.55 + vec3(0.85, 0.74, 0.70), line * 0.85);
    light = mix(light, vec3(1.5, 1.38, 1.25), pearl);
    light += vec3(1.3, 1.15, 1.0) * scale * 0.9;
    light *= 1.15 + 1.3 * shimmer.gleam;
    let root = smoothstep(0.02, 0.20, u);
    let cover = clamp(0.52 + 0.12 * band + 0.34 * line + 0.4 * pearl + 0.4 * scale, 0.0, 1.0) * root;
    return vec4(light * cover, cover * 0.72);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x),
        mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}
fn cloud(p: vec2<f32>) -> f32 {
    return 0.5 * noise(p) + 0.27 * noise(p * 2.1 + 3.7) + 0.15 * noise(p * 4.3 + 9.1) + 0.08 * noise(p * 8.9 + 1.3);
}

// A thin film: colours gather at the rim, windows mirror in the upper half.
fn soap(p: vec2<f32>, phase: f32) -> vec4<f32> {
    let r = length(p);
    let body = smoothstep(1.0, 0.965, r);
    let z = sqrt(max(1.0 - r * r, 0.0));
    let rim = pow(1.0 - z, 2.6);
    let film = 6.2831853 * (phase + 0.55 * p.y + 0.30 * noise(p * 2.3 + phase * 3.0) + 1.1 * rim);
    let hue = 0.55 + 0.45 * cos(film + vec3(0.0, 2.1, 4.2));
    var light = mix(vec3(0.75, 0.92, 1.0), hue * vec3(1.25, 1.1, 1.3), 0.72) * (0.10 + 1.05 * rim);
    let q = p - vec2(-0.40, 0.48);
    let window = smoothstep(0.23, 0.17, length(q * vec2(1.0, 1.45) + vec2(0.0, 0.5 * q.x * q.x)));
    let bars = smoothstep(0.012, 0.035, abs(q.x + 0.12 * q.y)) * smoothstep(0.010, 0.030, abs(q.y - 0.10 * q.x));
    light += vec3(1.5, 1.45, 1.4) * window * mix(0.45, 1.0, bars);
    light += vec3(0.75, 0.80, 1.0) * smoothstep(0.085, 0.0, length(p - vec2(0.48, -0.50)));
    let crescent = smoothstep(0.80, 0.93, r) * smoothstep(0.99, 0.95, r) * smoothstep(0.1, 0.9, dot(normalize(p + 0.0001), vec2(0.6, -0.8)));
    light += hue * crescent * 0.7;
    return vec4(light * body, body * (0.05 + 0.32 * rim + 0.7 * window));
}

// The gate: arms of light turn into a night sky with a bright far end.
fn gate(p: vec2<f32>, color: vec4<f32>) -> vec4<f32> {
    let t = color.r;
    let pull = color.g;
    let r = length(p);
    let a = atan2(p.y, p.x);
    let depth = 0.42 / (r + 0.12);
    let twist = a + depth * (1.7 + pull) - t * 0.55;
    let q = vec2(cos(twist), sin(twist));
    let mist = cloud(q * 2.2 + vec2(depth * 2.6 - t * (0.35 + pull), 4.0));
    let arms = pow(0.5 + 0.5 * sin(twist * 3.0 + 4.5 * mist + depth * 2.0), 2.2);
    var light = mix(vec3(0.045, 0.035, 0.20), vec3(0.23, 0.13, 0.62), mist);
    light += mix(vec3(0.12, 0.62, 1.05), vec3(1.05, 0.30, 0.78), 0.5 + 0.5 * sin(a + t * 0.4)) * arms * (0.25 + mist);
    // Stars fly outwards.
    for (var i = 0; i < 2; i++) {
        let f = f32(i);
        let s = vec2(a / 6.2831853 * (22.0 + 14.0 * f), log(r + 0.03) * 5.0 - t * (0.9 + 0.5 * f + 2.0 * pull));
        let cell = floor(s);
        let h = hash(cell + f * 17.0);
        let d = length((fract(s) - 0.5) * vec2(1.0, 0.8));
        light += vec3(1.5, 1.4, 1.7) * step(0.72, h) * smoothstep(0.24, 0.0, d) * smoothstep(0.04, 0.3, r);
    }
    light += vec3(1.5, 1.15, 1.25) * exp(-r * (7.5 - 5.0 * pull)) * (0.9 + 1.6 * pull);
    // A frayed, glowing rim
    let edge = 0.93 + 0.05 * (cloud(vec2(a * 3.0, t * 0.5)) - 0.5) + 0.015 * sin(a * 7.0 - t * 2.0);
    let rim = exp(-abs(r - edge) * 20.0);
    light += mix(vec3(1.7, 1.15, 0.45), vec3(0.65, 1.35, 1.6), 0.5 + 0.5 * sin(a * 2.0 - t * 0.9)) * rim * 1.2;
    let cover = smoothstep(edge + 0.045, edge - 0.02, r) * color.a;
    return vec4(light * cover, cover);
}

fn glitter(kind: i32, p: vec2<f32>, color: vec4<f32>) -> vec4<f32> {
    let r = length(p);
    var shape = 0.0;
    var white = 0.0;
    var cover = 0.35;
    if kind == 0 {
        // Four long rays, four short ones and a round halo
        let a = abs(p);
        let long = max(0.0, 1.0 - sqrt(a.x) - sqrt(a.y) * 0.95);
        let q = abs(vec2(p.x + p.y, p.x - p.y)) * 0.98;
        let short = max(0.0, 1.0 - 1.35 * (sqrt(q.x) + sqrt(q.y)));
        white = smoothstep(0.0, 0.34, long + short);
        shape = white + 0.30 * pow(max(0.0, 1.0 - r), 2.4);
        cover = 0.55;
    } else if kind == 1 {
        white = smoothstep(0.42, 0.10, r);
        shape = white + 0.38 * pow(max(0.0, 1.0 - r), 2.0);
    } else if kind == 2 {
        let q = vec2(abs(p.x), p.y + 0.18) * 1.55;
        let d = q.x * q.x + pow(q.y - 0.72 * sqrt(q.x), 2.0);
        shape = smoothstep(0.80, 0.62, d);
        white = 0.35 * smoothstep(0.40, 0.0, d);
        cover = 0.80;
    } else if kind == 3 {
        let across = 1.0 - abs(p.y);
        white = 0.55 * smoothstep(0.72, 1.0, across);
        shape = across * across * 0.70 + 0.55 * white;
        cover = 0.45;
    } else if kind == 4 {
        shape = pow(max(0.0, 1.0 - r), 1.7);
        cover = 0.25;
    } else if kind == 6 {
        // A petal is matt and hides what lies behind it.
        let q = vec2(p.x * (1.18 + 0.30 * p.y), p.y);
        let d = length(q) + 0.16 * smoothstep(0.30, 0.0, abs(p.x)) * smoothstep(0.55, 1.0, p.y);
        let body = smoothstep(0.95, 0.80, d) * color.a;
        let shade = 0.62 + 0.30 * p.y + 0.12 * p.x;
        return vec4((color.rgb * color.rgb * shade + 0.10) * body, body);
    } else if kind == 7 {
        return gate(p, color);
    } else if kind == 8 {
        return soap(p, color.r);
    } else if kind == 9 {
        let q = smoothstep(vec2(1.0), vec2(0.72), abs(p));
        return vec4(color.rgb * q.x * q.y * color.a, 0.0);
    } else if kind == 10 {
        let across = smoothstep(1.0, 0.15, abs(p.x));
        let along = smoothstep(1.0, 0.86, p.y) * pow(0.5 + 0.5 * p.y, 0.85);
        return vec4(color.rgb * across * along * color.a, 0.0);
    } else {
        // Landing circle: a fine ring, a crown of petals and a soft floor glow
        let angle = atan2(p.y, p.x);
        let petals = 0.70 + 0.085 * abs(cos(angle * 4.0));
        let ring = smoothstep(0.045, 0.012, abs(r - petals));
        let inner = smoothstep(0.022, 0.006, abs(r - 0.50));
        let beads = smoothstep(0.050, 0.025, length(vec2((fract(angle * 8.0 / 6.2831853) - 0.5) * 0.62, r - 0.90)));
        shape = ring + 0.55 * inner + beads + 0.34 * pow(max(0.0, 1.0 - r), 1.2);
        white = 0.5 * (ring + beads);
        cover = 0.40;
    }
    let light = mix(color.rgb, vec3(1.9, 1.8, 1.65), clamp(white, 0.0, 1.0) * 0.62);
    let alpha = clamp(shape, 0.0, 1.4) * color.a;
    return vec4(light * alpha, clamp(alpha * cover, 0.0, 1.0));
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    var out: FragmentOutput;
    if shimmer.wing > 0.5 {
        out.color = wing(in.uv);
    } else {
        let kind = i32(floor((in.uv.x + 2.0) / 4.0));
        let p = vec2(in.uv.x - f32(kind) * 4.0, in.uv.y);
        out.color = glitter(kind, p, in.color);
    }
    return out;
}

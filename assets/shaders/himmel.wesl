// The sky around every place, painted by direction: warm clouds and hazy ranges
// over the garden, a stream of light in the star tunnel, a night above a sea of
// clouds with aurora and moon around the island of the Heart Tree, and the light
// between the trunks of the Whispering Woods.
import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::view,
};

struct Sky {
    // place (0 garden, 1 tunnel, 2 island, 3 wood), time, flight 0..1, bloom of the tree
    scene: vec4<f32>,
    // direction of the sun or the moon, w: how much larger the moon is than usual
    lamp: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> sky: Sky;

fn hash2(p: vec2<f32>) -> f32 {
    var q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn hash3(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
    return fract((q.x + q.y) * q.z);
}
fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), u.x),
        mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), u.x), u.y);
}
fn noise3(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(mix(hash3(i), hash3(i + vec3(1.0, 0.0, 0.0)), u.x),
        mix(hash3(i + vec3(0.0, 1.0, 0.0)), hash3(i + vec3(1.0, 1.0, 0.0)), u.x), u.y);
    let b = mix(mix(hash3(i + vec3(0.0, 0.0, 1.0)), hash3(i + vec3(1.0, 0.0, 1.0)), u.x),
        mix(hash3(i + vec3(0.0, 1.0, 1.0)), hash3(i + vec3(1.0, 1.0, 1.0)), u.x), u.y);
    return mix(a, b, u.z);
}
fn cloud2(p: vec2<f32>, octaves: i32) -> f32 {
    var q = p;
    var sum = 0.0;
    var amp = 0.5;
    for (var i = 0; i < octaves; i++) {
        sum += amp * noise2(q);
        q = mat2x2(1.62, 1.18, -1.18, 1.62) * q + 7.3;
        amp *= 0.5;
    }
    return sum;
}
fn cloud3(p: vec3<f32>, octaves: i32) -> f32 {
    var q = p;
    var sum = 0.0;
    var amp = 0.5;
    for (var i = 0; i < octaves; i++) {
        sum += amp * noise3(q);
        q = q * 2.03 + vec3(3.1, 7.7, 1.9);
        amp *= 0.5;
    }
    return sum;
}

// Rounded lumps in several sizes, as in the head of a cauliflower
fn billow(p: vec2<f32>) -> f32 {
    var q = p;
    var sum = 0.0;
    var amp = 0.52;
    for (var i = 0; i < 4; i++) {
        sum += amp * (1.0 - abs(2.0 * noise2(q) - 1.0));
        q = mat2x2(1.70, 1.05, -1.05, 1.70) * q + 5.1;
        amp *= 0.48;
    }
    return sum;
}

// A bank of cumulus along the horizon. Rows of round heads, lit from one side.
struct Bank {
    cover: f32,
    light: f32,
}
fn bank(a: f32, y: f32, base: f32, size: f32, seed: f32) -> Bank {
    var out: Bank;
    let x = a / size + seed * 13.7;
    let v = (y - base) / size;
    let tall = smoothstep(0.34, 0.72, noise2(vec2(x * 0.27, seed * 5.0)));
    let q = vec2(x, v) * 2.3 + seed;
    let lump = billow(q);
    let relief = lump - billow(q + vec2(0.16, -0.20));
    var inside = -1.0;
    var round_ = 0.0;
    for (var k = 0; k < 3; k++) {
        let f = 1.0 + 0.9 * f32(k);
        let cell = floor(x * f);
        for (var j = -1; j <= 1; j++) {
            let c = cell + f32(j);
            let h = hash2(vec2(c, seed + f32(k) * 9.0));
            let r = (0.46 + 0.26 * h) / f * (0.35 + 0.95 * tall);
            let lift = tall * (0.25 + 0.75 * hash2(vec2(c * 1.7, seed))) * (0.35 + 0.42 * f32(k));
            let d = vec2(x - (c + 0.5 + 0.5 * (h - 0.5)) / f, v - lift);
            let i = 1.0 - length(d) / max(r, 0.05);
            if i > inside {
                inside = i;
                round_ = clamp(0.5 + 0.5 * d.y / max(r, 0.05) - 0.25 * d.x / max(r, 0.05), 0.0, 1.0);
            }
        }
    }
    let soft = inside + 0.85 * (lump - 0.62);
    out.cover = smoothstep(0.0, 0.09, max(soft, (0.10 * tall - v) * 3.0)) * smoothstep(-2.6, -0.5, v) * smoothstep(0.02, 0.20, tall);
    // Thin edges glow, folds lie in shade.
    out.light = clamp(0.20 + 0.62 * round_ + 2.4 * relief + 0.25 * smoothstep(0.35, 0.0, soft), 0.0, 1.2)
        * mix(0.55, 1.0, smoothstep(-0.9, 0.5, v));
    return out;
}

fn garden(dir: vec3<f32>) -> vec3<f32> {
    let t = sky.scene.y;
    let sun = normalize(sky.lamp.xyz);
    let y = dir.y;
    let a = atan2(dir.x, -dir.z);
    let near = max(dot(dir, sun), 0.0);
    var c = mix(vec3(1.05, 0.84, 0.66), vec3(0.50, 0.78, 1.05), smoothstep(-0.04, 0.17, y));
    c = mix(c, vec3(0.14, 0.38, 0.92), smoothstep(0.10, 0.80, y));
    c += vec3(1.0, 0.62, 0.34) * (0.45 * pow(near, 7.0) + 1.1 * pow(near, 90.0) + 9.0 * smoothstep(0.9988, 0.9994, near));
    // Fine streaks high up
    let p = dir.xz / (max(y, 0.0) + 0.16);
    let veil = cloud2(p * vec2(0.8, 2.1) + vec2(t * 0.012, 0.0), 5);
    c = mix(c, vec3(1.15, 1.05, 1.0), smoothstep(0.46, 0.78, veil) * 0.55 * smoothstep(0.10, 0.4, y));
    // Three rows of cumulus drift at different speeds.
    for (var i = 0; i < 3; i++) {
        let f = f32(i);
        let b = bank(a + t * (0.0016 + 0.0012 * f), y, 0.215 - 0.080 * f, 0.170 - 0.040 * f, 3.0 + f * 4.0);
        let lit = mix(vec3(0.50, 0.58, 0.92), vec3(1.42, 1.28, 1.14), smoothstep(0.15, 0.95, b.light));
        let haze = mix(vec3(1.02, 0.90, 0.86), lit, 0.66 + 0.14 * (2.0 - f));
        c = mix(c, haze + vec3(0.35, 0.18, 0.05) * pow(near, 4.0), b.cover * 0.94);
    }
    // Hazy ranges and forests down to the hills of the meadow
    for (var i = 0; i < 4; i++) {
        let f = f32(i);
        let crest = 0.075 - 0.042 * f
            + (0.060 - 0.011 * f) * (cloud2(vec2(a * (3.2 + 2.4 * f) + f * 17.0, f), 5) - 0.42) * 2.0;
        let tree = select(0.0, 0.010 * noise2(vec2(a * 210.0, f)) + 0.006 * noise2(vec2(a * 470.0, f)), i > 1);
        let edge = crest + tree - y;
        let blue = mix(vec3(0.80, 0.76, 0.88), vec3(0.33, 0.52, 0.47), f / 3.0);
        let mist = mix(blue, vec3(1.0, 0.84, 0.74), smoothstep(0.0, 0.10 - 0.012 * f, edge) * 0.55);
        c = mix(c, mist + vec3(0.32, 0.17, 0.05) * pow(near, 5.0), smoothstep(-0.0012, 0.0012, edge));
    }
    return c;
}

fn stars(dir: vec3<f32>, scale: f32, rare: f32, t: f32) -> vec3<f32> {
    let p = dir * scale;
    let cell = floor(p);
    let h = hash3(cell);
    if h < rare {
        return vec3(0.0);
    }
    let off = vec3(hash3(cell + 7.1), hash3(cell + 3.7), hash3(cell + 11.3)) * 0.6 + 0.2;
    let d = length(fract(p) - off);
    let twinkle = 0.55 + 0.45 * sin(t * (1.0 + 3.0 * off.x) + off.y * 40.0);
    let tint = mix(vec3(0.75, 0.86, 1.25), vec3(1.30, 0.98, 0.80), off.z * 1.4 - 0.2);
    return tint * (smoothstep(0.16, 0.0, d) * 2.4 + 0.25 * smoothstep(0.45, 0.0, d)) * twinkle;
}

fn aurora(dir: vec3<f32>, t: f32, high: f32) -> vec3<f32> {
    let a = atan2(dir.x, -dir.z);
    var sum = vec3(0.0);
    for (var i = 0; i < 3; i++) {
        let f = f32(i);
        let fold = 0.085 * sin(a * (2.3 + f) + t * 0.11 + f * 2.0) + 0.05 * sin(a * (5.1 - f) - t * 0.17);
        let foot = high + 0.13 * f + fold;
        let y = dir.y - foot;
        let ray = 0.40 + 0.60 * noise2(vec2(a * (38.0 + 9.0 * f) + 2.0 * sin(y * 9.0 + t * 0.2), t * 0.25 + f * 5.0));
        let body = smoothstep(-0.012, 0.018, y) * exp(-max(y, 0.0) * (7.5 - f)) * ray;
        let part = smoothstep(0.18, 0.62, noise2(vec2(a * 1.4 + t * 0.03, f * 3.3)));
        let hue = mix(vec3(0.20, 1.0, 0.78), vec3(1.0, 0.36, 0.86), smoothstep(0.0, 0.26, y + 0.08 * f));
        sum += hue * body * part;
    }
    // The pattern does not close behind the viewer, so it fades out there.
    return sum * smoothstep(0.02, 0.55, 3.14159 - abs(a));
}

fn island(dir: vec3<f32>) -> vec3<f32> {
    let t = sky.scene.y;
    let moon = normalize(sky.lamp.xyz);
    // Behind the letters of the start screen the night begins further down.
    let title = saturate(sky.lamp.w);
    let y = (dir.y + 0.17) * (1.0 + 0.75 * title);
    let a = atan2(dir.x, -dir.z);
    var c = mix(vec3(0.98, 0.42, 0.62), vec3(0.42, 0.20, 0.66), smoothstep(-0.03, 0.17, y));
    c = mix(c, vec3(0.085, 0.060, 0.290), smoothstep(0.10, 0.52, y));
    c = mix(c, vec3(0.020, 0.022, 0.120), smoothstep(0.45, 1.10, y));
    // The milky way and its dust
    let band = dot(dir, normalize(vec3(0.42, 0.50, 0.62)));
    let dust = cloud3(dir * 3.6 + vec3(0.0, t * 0.004, 0.0), 5);
    let milk = exp(-band * band * 14.0) * smoothstep(0.34, 0.80, dust);
    c += (vec3(0.34, 0.24, 0.62) + vec3(0.42, 0.12, 0.30) * smoothstep(0.5, 0.8, dust)) * milk * smoothstep(0.05, 0.35, y);
    let night = smoothstep(0.02, 0.26, y);
    c += (stars(dir, 46.0, 0.955, t) + 0.7 * stars(dir.zxy, 88.0, 0.955, t) + 0.55 * stars(dir.yzx, 150.0, 0.95, t)) * night;
    c += aurora(dir, t, 0.06) * (0.42 + 0.75 * sky.scene.w) * (1.0 - 0.35 * title);
    // Moon with seas, a soft rim and a wide halo
    let m = dot(dir, moon);
    let size = 0.105 * (1.0 + sky.lamp.w);
    let r = acos(clamp(m, -1.0, 1.0)) / size;
    let halo = exp(-max(r - 1.0, 0.0) * 1.6);
    c += vec3(0.95, 0.72, 0.62) * (0.42 * halo + 0.10 * exp(-r * 0.24));
    if r < 1.02 {
        let side = normalize(cross(vec3(0.0, 1.0, 0.0), moon));
        let q = vec2(dot(dir, side), dot(dir, cross(moon, side))) / size;
        let round_ = sqrt(max(1.0 - r * r, 0.0));
        let seas = smoothstep(0.42, 0.62, cloud2(q * 1.9 + 4.0, 5));
        var pits = 0.0;
        for (var i = 0; i < 7; i++) {
            let h = vec2(hash2(vec2(f32(i), 2.0)), hash2(vec2(f32(i), 5.0))) * 1.5 - 0.75;
            let s = 0.07 + 0.12 * hash2(vec2(f32(i), 9.0));
            let d = length(q - h) / s;
            pits += smoothstep(1.5, 1.0, d) * smoothstep(0.6, 1.05, d) * 0.07 - smoothstep(1.05, 0.55, d) * 0.10;
        }
        let face = mix(vec3(2.05, 1.62, 1.28), vec3(1.55, 1.05, 1.12), 0.75 * seas) * (0.92 + pits) * (0.66 + 0.34 * round_) * (1.0 + 0.30 * title);
        c = mix(c, face, smoothstep(1.02, 0.985, r));
    }
    // A shooting star every few seconds
    let shot = floor(t / 6.5);
    let u = fract(t / 6.5) * 5.0;
    if u < 1.0 {
        let from_ = normalize(vec3(hash2(vec2(shot, 1.0)) * 1.8 - 0.9, 0.30 + 0.35 * hash2(vec2(shot, 2.0)), -1.0));
        let go = normalize(cross(from_, normalize(vec3(0.35, 0.85, 0.2))));
        let head = normalize(from_ + go * u * 0.55);
        let along = dot(dir - head, go);
        let off = length(dir - head - go * along);
        c += vec3(1.8, 1.6, 1.9) * smoothstep(0.0035, 0.0, off) * smoothstep(-0.20, 0.0, along) * step(along, 0.0) * sin(u * 3.14);
    }
    // Rows of clouds rise out of the mist far below the island.
    let glow = 0.55 + 0.45 * pow(max(m, 0.0), 3.0);
    for (var i = 0; i < 4; i++) {
        let f = f32(i);
        let drift = t * (0.0018 + 0.0014 * f);
        let base = 0.012 - 0.085 * f - 0.02 * f * f;
        let size = 0.115 + 0.05 * f;
        var b = bank(a - drift, y, base, size, 21.0 + f * 6.0);
        // Behind the viewer both ends of the row pass over into each other.
        let back = 0.5 * smoothstep(2.65, 3.14159, abs(a));
        if back > 0.0 {
            let other = bank(a - sign(a) * 6.28319 - drift, y, base, size, 21.0 + f * 6.0);
            b.light = mix(b.light * b.cover, other.light * other.cover, back) / max(mix(b.cover, other.cover, back), 0.001);
            b.cover = mix(b.cover, other.cover, back);
        }
        // Away from the moon the far heads fade into the haze.
        b.cover *= mix(0.45 + 0.18 * f, 1.0, smoothstep(-0.1, 0.6, m));
        let lit = mix(vec3(0.34, 0.20, 0.58), vec3(1.06, 0.72, 0.92), smoothstep(0.10, 1.0, b.light) * glow);
        let deep = mix(vec3(0.86, 0.42, 0.66), lit, 0.45 + 0.17 * f);
        c = mix(c, deep, b.cover * 0.95);
    }
    let sea = dir.xz / max(-dir.y - 0.16, 0.02);
    let soft = cloud2(sea * 0.85 + vec2(t * 0.012, t * 0.007), 5);
    let lit = cloud2(sea * 0.85 + vec2(t * 0.012 + 0.22, t * 0.007 - 0.16), 4);
    let foam = mix(vec3(0.27, 0.17, 0.52), vec3(0.90, 0.62, 0.90), smoothstep(-0.10, 0.22, soft - lit + 0.05) * 0.7 + 0.35 * soft);
    return mix(c, foam, smoothstep(0.30, 0.46, -dir.y));
}

// The camera looks along −z. Distance along the tunnel is one over the radius.
fn tunnel(dir: vec3<f32>) -> vec3<f32> {
    let t = sky.scene.y;
    let u = sky.scene.z;
    let sway = vec2(0.10 * sin(t * 0.43), 0.07 * cos(t * 0.51));
    let p = dir.xy / max(-dir.z, 0.02) - sway * 0.5;
    let r = max(length(p), 0.001);
    let deep = 1.0 / r;
    let a = atan2(p.y, p.x) + 0.16 * deep - t * 0.05;
    let way = deep * 0.55 + t * 1.25;
    let ring = vec3(cos(a), sin(a), 0.0);
    // Folded veils of light stream past.
    let fold = cloud3(ring * 1.15 + vec3(0.0, 0.0, way * 0.55), 4);
    let veil = cloud3(ring * (1.7 + 1.1 * fold) + vec3(4.0, 1.0, way * 0.80 + fold), 5);
    let ridge = 1.0 - abs(2.0 * cloud3(ring * 1.35 + vec3(9.0, 3.0, way * 0.42 + 0.6 * fold), 4) - 0.94) * 2.2;
    var c = mix(vec3(0.034, 0.026, 0.150), vec3(0.13, 0.055, 0.42), smoothstep(0.25, 0.75, veil));
    let hue = 0.5 + 0.5 * sin(a * 1.0 + way * 0.35 + vec3(0.0, 1.9, 3.9));
    c += mix(vec3(0.16, 0.48, 1.0), vec3(1.0, 0.24, 0.66), hue.x) * smoothstep(0.46, 0.84, veil) * 0.80;
    c += mix(vec3(0.18, 0.95, 0.92), vec3(0.95, 0.42, 1.0), hue.y) * pow(clamp(ridge, 0.0, 1.0), 5.0) * 0.95;
    c *= smoothstep(9.0, 2.0, deep) * 0.75 + 0.42;
    // Small stars far away and long ones close to the wall
    for (var i = 0; i < 3; i++) {
        let f = f32(i);
        let lanes = 44.0 + 26.0 * f;
        let q = vec2(a / 6.2831853 * lanes, way * (0.55 + 0.42 * f) + f * 3.7);
        let lane = floor(q.x);
        let cell = floor(q.y + hash2(vec2(lane, f)) * 9.0);
        let h = hash2(vec2(lane, cell + f * 31.0));
        let v = fract(q.y + hash2(vec2(lane, f)) * 9.0);
        let w = (fract(q.x) - 0.5) / (0.10 + 0.35 * r);
        let tail = smoothstep(0.0, 0.05, v) * exp(-v * (3.5 + 5.0 * h));
        c += mix(vec3(0.70, 0.85, 1.6), vec3(1.6, 1.0, 1.25), h * 3.0 - 2.0) * exp(-w * w * 5.0) * tail
            * step(0.66, h) * smoothstep(0.06, 0.30, r) * 1.7;
    }
    // The far end opens up as the island comes closer.
    let open = 0.13 + 0.20 * u * u;
    let ray = 0.75 + 0.25 * sin(a * 9.0 + t * 1.1) * sin(a * 5.0 - t * 0.7);
    c += vec3(1.0, 0.56, 0.78) * exp(-r / open * 1.7) * 1.35 * ray;
    c += vec3(1.5, 1.25, 1.05) * exp(-pow(r / open, 2.0) * 3.2) * 1.2;
    return c;
}

// Rows of trunks that fade into the light, and a roof of leaves above them
fn wood(dir: vec3<f32>) -> vec3<f32> {
    let t = sky.scene.y;
    let sun = normalize(sky.lamp.xyz);
    let y = dir.y;
    let a = atan2(dir.x, -dir.z);
    let near = max(dot(dir, sun), 0.0);
    var c = mix(vec3(0.34, 0.62, 0.50), vec3(0.62, 0.88, 0.62), smoothstep(-0.10, 0.22, y));
    c += vec3(0.50, 0.42, 0.16) * pow(near, 3.0);
    for (var i = 0; i < 4; i++) {
        let f = f32(i);
        let count = 34.0 - 6.0 * f;
        let x = a / 6.2831853 * count + 0.10 * sin(y * 5.0 + f * 3.0);
        let cell = floor(x);
        let k = cell - count * floor(cell / count);
        let h = hash2(vec2(k, 3.0 + f));
        let wide = (0.10 + 0.13 * h) * (1.0 + 0.7 * smoothstep(0.02, -0.12, y));
        let d = abs(fract(x) - 0.32 - 0.36 * hash2(vec2(k, 8.0 + f)));
        let trunk = smoothstep(wide, wide * 0.72, d) * step(0.24, h);
        let shade = mix(vec3(0.30, 0.57, 0.46), vec3(0.120, 0.280, 0.235), f / 3.0);
        c = mix(c, shade + vec3(0.05, 0.06, 0.02) * pow(near, 3.0), trunk);
        // Bushes at the foot of every row
        let bush = -0.030 - 0.034 * f + 0.050 * (cloud2(vec2(sin(a) * 6.0 + f * 9.0, cos(a) * 6.0), 4) - 0.35);
        c = mix(c, shade * 1.12, smoothstep(0.006, -0.010, y - bush));
    }
    // Leaves with bright gaps, denser further up
    let p = dir.xz / (max(y, 0.0) + 0.30);
    let sway = 0.03 * vec2(sin(t * 0.5), cos(t * 0.4));
    let leaf = cloud2(p * 6.5 + sway, 5);
    let roof = smoothstep(0.10, 0.42, y + 0.34 * (leaf - 0.45));
    var green = mix(vec3(0.060, 0.200, 0.140), vec3(0.260, 0.520, 0.220), smoothstep(0.36, 0.66, leaf));
    let gap = smoothstep(0.60, 0.74, cloud2(p * 3.3 + 4.0 + sway, 4));
    green = mix(green, vec3(1.05, 1.12, 0.78), gap * 0.75);
    c = mix(c, green + vec3(0.45, 0.36, 0.12) * pow(near, 5.0), roof);
    // Slanting light between the trees
    let beam = pow(noise2(vec2(a * 7.0 + y * 2.6 + t * 0.02, 5.0)), 3.0);
    let back = smoothstep(0.02, 0.5, 3.14159 - abs(a));
    c += vec3(0.42, 0.40, 0.18) * beam * back * smoothstep(-0.05, 0.12, y) * smoothstep(0.55, 0.2, y);
    // Down at the ground everything ends in the haze of sky.rs.
    return mix(vec3(0.20, 0.44, 0.36), c, smoothstep(-0.13, 0.10, y));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let dir = normalize(in.world_position.xyz - view.world_position);
    var c: vec3<f32>;
    if sky.scene.x < 0.5 {
        c = garden(dir);
    } else if sky.scene.x < 1.5 {
        c = tunnel(dir);
    } else if sky.scene.x < 2.5 {
        c = island(dir);
    } else {
        c = wood(dir);
    }
    // Break up the bands in the soft gradients.
    c += (hash2(in.position.xy) - 0.5) / 200.0;
    return vec4(max(c, vec3(0.0)), 1.0);
}

// Cloth, fur, hair and skin for Leonie and Ina. The standard lighting stays in
// charge; this adds what plastic lacks: pile that catches light at the edge, a
// warm soft shadow side, strands with a moving sheen and glittering sequins.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::view,
};

struct Surface {
    // Pile: glow of the fine fibres at the silhouette
    pile: f32,
    // Skin: red light that travels through ears, nose and fingers
    warmth: f32,
    // Hair: strength of the two sheens along the strands
    sheen: f32,
    // Sequins: change of colour and glitter with the angle
    sparkle: f32,
    // Locks and fur: threshold of the cutout whose edge this pass softens
    fringe: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> surface: Surface;

fn luminance(c: vec3<f32>) -> f32 {
    return dot(c, vec3(0.2126, 0.7152, 0.0722));
}

// Direction in which the texture runs from the root to the tip.
fn strand(position: vec3<f32>, uv: vec2<f32>, normal: vec3<f32>) -> vec3<f32> {
    let px = dpdx(position);
    let py = dpdy(position);
    let ux = dpdx(uv);
    let uy = dpdy(uv);
    let along = (px * uy.x - py * ux.x) * sign(ux.x * uy.y - ux.y * uy.x);
    let flat = along - normal * dot(along, normal);
    return flat / max(length(flat), 1e-9);
}

fn lobe(t: vec3<f32>, h: vec3<f32>, n: vec3<f32>, shift: f32, power: f32) -> f32 {
    let moved = normalize(t + n * shift);
    let d = dot(moved, h);
    return pow(sqrt(max(1.0 - d * d, 0.0)), power);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr = pbr_input_from_standard_material(in, is_front);
    if surface.fringe > 0.0 {
        // The solid pass has drawn the core. Only its thin outer hairs are left.
        let thin = pbr.material.base_color.a / surface.fringe;
        if thin >= 1.0 || thin < 0.04 {
            discard;
        }
        pbr.material.base_color.a = thin * thin;
    } else {
        pbr.material.base_color = alpha_discard(
            pbr.material.flags,
            pbr.material.alpha_cutoff,
            pbr.material.base_color
        );
    }
    if surface.sheen > 0.0 {
        // Hair scatters light around its volume instead of ending in black.
        pbr.N = normalize(pbr.N + pbr.V * 0.45);
    }
    let base = pbr.material.base_color.rgb;
    let facing = saturate(dot(pbr.N, pbr.V));
    let edge = 1.0 - facing;

    if surface.sparkle > 0.0 {
        // Every disc shifts from berry to gold and turquoise as it tilts.
        let turned = mix(base, base.gbr, 0.55 * smoothstep(0.25, 0.85, edge));
        pbr.material.base_color = vec4(mix(base, turned, surface.sparkle), 1.0);
    }

    var lit = apply_pbr_lighting(pbr);
    // Printed illustrations have no black shadows. Lift the dark side gently.
    let raw = luminance(lit.rgb) / max(luminance(base), 0.02);
    lit = vec4(lit.rgb * mix(2.15 + 0.5 * surface.sheen, 1.36, smoothstep(0.05, 1.05, raw)), lit.a);
    // How strongly this point is lit, independent of its own colour.
    let light = clamp(luminance(lit.rgb) / max(luminance(base), 0.02), 0.0, 4.0);
    // A soft lamp beside the camera carries the sheen of strands and sequins.
    let right = view.world_from_view[0].xyz;
    let up = view.world_from_view[1].xyz;
    let lamp = normalize(pbr.V * 0.75 + up * 0.80 - right * 0.35);
    let middle = normalize(lamp + pbr.V);

    if surface.pile > 0.0 {
        let glow = pow(edge, 2.2) * surface.pile;
        let fibre = mix(base, vec3(luminance(base)), 0.12) + 0.03;
        lit = vec4(lit.rgb * (1.0 + 0.35 * glow) + fibre * glow * (0.55 * light + 0.02), lit.a);
    }
    if surface.warmth > 0.0 {
        let shade = 1.0 - smoothstep(0.05, 0.75, light);
        let warm = mix(vec3(1.0), vec3(1.16, 0.95, 0.86), shade * surface.warmth);
        let rim = pow(edge, 3.0) * surface.warmth * 0.30;
        lit = vec4(lit.rgb * warm + base * vec3(1.0, 0.62, 0.48) * rim * light, lit.a);
    }
    if surface.sheen > 0.0 {
        let t = strand(in.world_position.xyz, in.uv, pbr.N);
        let grain = luminance(base) * 3.0 - 0.15;
        let cool = lobe(t, middle, pbr.N, 0.10 + 0.10 * grain, 90.0) * 0.16;
        let gold = lobe(t, middle, pbr.N, -0.16 + 0.10 * grain, 26.0) * 0.42;
        let front = smoothstep(-0.05, 0.45, dot(pbr.N, lamp));
        let color = (base + 0.05) * vec3(1.0, 0.86, 0.74) * cool + base * vec3(1.35, 1.0, 0.78) * gold * 1.5;
        lit = vec4(lit.rgb + color * front * light * surface.sheen, lit.a);
    }
    if surface.sparkle > 0.0 {
        let hit = saturate(dot(pbr.N, middle));
        let gloss = base * (0.72 + 1.5 * pow(hit, 14.0)) + vec3(0.9) * pow(hit, 160.0);
        lit = vec4(mix(lit.rgb, lit.rgb * 0.35 + gloss * light * 0.72, surface.sparkle), lit.a);
    }

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr, lit);
    return out;
}

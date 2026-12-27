//! Surfaces of Leonie, Ina and the plush friends. The Blender materials carry colour and weave;
//! here they gain pile, warm skin, hair sheen and clean distant detail.
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::VisibilityRange,
    gltf::GltfMaterialName,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    light::NotShadowCaster,
    mesh::skinning::SkinnedMesh,
    pbr::{ExtendedMaterial, MaterialExtension},
    platform::collections::{HashMap, HashSet},
    prelude::*,
    render::render_resource::{AsBindGroup, TextureFormat},
    shader::ShaderRef,
};

pub type Fabric = ExtendedMaterial<StandardMaterial, Surface>;

pub struct Fabrics;
impl Plugin for Fabrics {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<Fabric>::default())
            .add_systems(Update, dress);
    }
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct Surface {
    #[uniform(100)]
    pile: f32,
    #[uniform(100)]
    warmth: f32,
    #[uniform(100)]
    sheen: f32,
    #[uniform(100)]
    sparkle: f32,
    /// Set on the second, blended pass that softens the edge of a cutout
    #[uniform(100)]
    fringe: f32,
}
impl MaterialExtension for Surface {
    fn fragment_shader() -> ShaderRef {
        "shaders/figuren.wesl".into()
    }
}

/// Names come from the models in art/leonie, art/ina and art/freunde.
fn surface(name: &str) -> Option<Surface> {
    let mut s = Surface::default();
    match name {
        "Haut" => s.warmth = 1.,
        "Fleece" => s.pile = 1.,
        "Filz" | "Futter" => s.pile = 0.7,
        "Trikot" => s.pile = 0.5,
        "Fischgrat" | "Strick" => s.pile = 0.6,
        "Flor" => s.pile = 0.45,
        "Haar" | "Haarfest" => s.sheen = 1.,
        "Paillette" => s.sparkle = 1.,
        "Auge" | "Glatt" | "Perle" | "Satin" | "Knopf" => {}
        _ => return None,
    }
    Some(s)
}

fn finish(name: &str, base: &mut StandardMaterial) {
    // Light passes a little way through cloth, skin and hair, which softens the
    // edge of the shadow side.
    base.diffuse_transmission = match name {
        "Haut" => 0.16,
        "Fleece" | "Flor" => 0.24,
        "Filz" | "Futter" | "Fischgrat" | "Trikot" | "Strick" => 0.16,
        "Haar" => 0.12,
        _ => 0.,
    };
    base.reflectance = match name {
        "Fleece" | "Filz" | "Futter" | "Flor" | "Fischgrat" | "Trikot" | "Strick" => 0.12,
        "Haut" => 0.34,
        "Haar" | "Haarfest" => 0.20,
        _ => 0.5,
    };
    if matches!(name, "Haar" | "Flor") {
        // The locks carry the normals of the whole head, so both of their sides
        // must be lit alike.
        base.double_sided = false;
        base.cull_mode = None;
    }
    if name == "Auge" {
        // The painted highlights stay readable without a grey lamp on top.
        base.reflectance = 0.22;
    }
    if name == "Paillette" {
        base.metallic = 0.25;
        base.perceptual_roughness = 0.28;
    }
}

/// A mesh that has just arrived with its glTF scene
type Arrival = (
    Entity,
    &'static GltfMaterialName,
    &'static MeshMaterial3d<StandardMaterial>,
    &'static Mesh3d,
    Option<&'static SkinnedMesh>,
);
/// The fabric for a material and, for cutouts, its soft fringe
type Look = (Handle<Fabric>, Option<Handle<Fabric>>);

fn dress(
    mut commands: Commands,
    parts: Query<Arrival, Added<GltfMaterialName>>,
    standard: Res<Assets<StandardMaterial>>,
    mut fabrics: ResMut<Assets<Fabric>>,
    mut images: ResMut<Assets<Image>>,
    mut made: Local<HashMap<AssetId<StandardMaterial>, Look>>,
    mut smooth: Local<HashSet<AssetId<Image>>>,
) {
    for (entity, name, handle, mesh, skin) in &parts {
        let (Some(surface), Some(source)) = (surface(&name.0), standard.get(handle)) else {
            continue;
        };
        let (fabric, fringe) = made.entry(handle.id()).or_insert_with(|| {
            let mut base = source.clone();
            finish(&name.0, &mut base);
            let cutout = match base.alpha_mode {
                AlphaMode::Mask(at) => Some(at),
                _ => None,
            };
            for (texture, kind) in [
                (&base.base_color_texture, Kind::Color(cutout)),
                (&base.normal_map_texture, Kind::Normal),
            ] {
                if let Some(id) = texture.as_ref().map(Handle::id)
                    && smooth.insert(id)
                    && let Some(mut image) = images.get_mut(id)
                {
                    shrink(&mut image, kind);
                }
            }
            // Hard cutouts look like cut paper. Blend the hairs thinner than the
            // threshold over the solid ones.
            let fringe = cutout.map(|at| {
                let mut base = base.clone();
                base.alpha_mode = AlphaMode::Blend;
                fabrics.add(Fabric {
                    base,
                    extension: Surface {
                        fringe: at,
                        ..surface.clone()
                    },
                })
            });
            let solid = fabrics.add(Fabric {
                base,
                extension: surface,
            });
            (solid, fringe)
        });
        commands
            .entity(entity)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert(MeshMaterial3d(fabric.clone()));
        if name.0.starts_with("Flor") {
            // The body below the coat already throws the shadow.
            commands.entity(entity).insert(NotShadowCaster);
        }
        if let Some(fringe) = fringe {
            let mut edge = commands.spawn((
                ChildOf(entity),
                mesh.clone(),
                MeshMaterial3d(fringe.clone()),
                NotShadowCaster,
            ));
            if let Some(skin) = skin {
                edge.insert(skin.clone());
            }
            if name.0.starts_with("Flor") {
                // From here on single hairs of a coat are thinner than a pixel.
                edge.insert(VisibilityRange::abrupt(0., 7.));
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Kind {
    /// With the threshold of a cutout, whose share of solid texels must survive.
    Color(Option<f32>),
    Normal,
}

/// Append smaller versions. Without them weave and strands flicker from afar.
fn shrink(image: &mut Image, kind: Kind) {
    let (mut w, mut h) = (image.width() as usize, image.height() as usize);
    let srgb = match image.texture_descriptor.format {
        TextureFormat::Rgba8UnormSrgb => true,
        TextureFormat::Rgba8Unorm => false,
        _ => return,
    };
    if image.texture_descriptor.mip_level_count > 1 {
        return;
    }
    let Some(data) = &mut image.data else { return };
    if data.len() != w * h * 4 {
        return;
    }
    let decode: Vec<f32> = (0..256)
        .map(|i| {
            let v = i as f32 / 255.;
            if srgb {
                Color::srgb(v, v, v).to_linear().red
            } else {
                v
            }
        })
        .collect();
    let mut level: Vec<[f32; 4]> = data
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| {
            let [r, g, b] = [p[0], p[1], p[2]].map(|v| decode[v as usize]);
            [r, g, b, p[3] as f32 / 255.]
        })
        .collect();
    let share = |level: &[[f32; 4]], gain: f32, at: f32| {
        level.iter().filter(|p| p[3] * gain > at).count() as f32 / level.len() as f32
    };
    let solid = match kind {
        Kind::Color(Some(at)) => share(&level, 1., at),
        _ => 0.,
    };
    let mut count = 1;
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut next = Vec::with_capacity(nw * nh);
        for y in 0..nh {
            for x in 0..nw {
                let mut sum = [0.; 4];
                for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let p = level[(y * 2 + oy).min(h - 1) * w + (x * 2 + ox).min(w - 1)];
                    for (a, b) in sum.iter_mut().zip(p) {
                        *a += b * 0.25;
                    }
                }
                if matches!(kind, Kind::Normal) {
                    let n = Vec3::new(sum[0], sum[1], sum[2]) * 2. - 1.;
                    let n = n.normalize_or(Vec3::Z) * 0.5 + 0.5;
                    sum = [n.x, n.y, n.z, 1.];
                }
                next.push(sum);
            }
        }
        (level, w, h) = (next, nw, nh);
        let gain = match kind {
            Kind::Color(Some(at)) => {
                let (mut low, mut high) = (0.5, 6.);
                for _ in 0..10 {
                    let middle = (low + high) / 2.;
                    if share(&level, middle, at) < solid {
                        low = middle;
                    } else {
                        high = middle;
                    }
                }
                high
            }
            _ => 1.,
        };
        for p in &level {
            let [r, g, b] = [p[0], p[1], p[2]].map(|v| {
                let v = if srgb {
                    Color::linear_rgb(v, v, v).to_srgba().red
                } else {
                    v
                };
                (v * 255.).round() as u8
            });
            data.extend([r, g, b, (p[3] * gain * 255.).round().min(255.) as u8]);
        }
        count += 1;
    }
    image.texture_descriptor.mip_level_count = count;
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::render_resource::{Extent3d, TextureDimension};

    #[test]
    fn smaller_levels_keep_hair_dense_and_normals_upright() {
        let size = Extent3d {
            width: 64,
            height: 64,
            depth_or_array_layers: 1,
        };
        // Single hairs, two texels wide, on every eighth column
        let hair: Vec<u8> = (0..64 * 64)
            .flat_map(|i| [128, 128, 128, if i % 8 < 2 { 255 } else { 0 }])
            .collect();
        let mut image = Image::new(
            size,
            TextureDimension::D2,
            hair,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        shrink(&mut image, Kind::Color(Some(0.4)));
        assert_eq!(image.texture_descriptor.mip_level_count, 7);
        let data = image.data.unwrap();
        assert_eq!(
            data.len(),
            (0..7).map(|i| (64 >> i) * (64 >> i) * 4).sum::<usize>()
        );
        let third = &data[(64 * 64 + 32 * 32) * 4..][..16 * 16 * 4];
        // The shader keeps everything from the threshold upwards.
        let solid = third
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] >= 102)
            .count();
        assert!(solid * 5 >= 16 * 16, "{solid}");
        assert!(
            third
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| p[0].abs_diff(128) < 2)
        );

        let mut relief = Image::new_fill(
            size,
            TextureDimension::D2,
            &[128, 128, 255, 255],
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::default(),
        );
        shrink(&mut relief, Kind::Normal);
        assert!(
            relief
                .data
                .unwrap()
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| p[2] > 253)
        );
    }
}

//! Surfaces, weather and light of the places Leonie visits. One material covers
//! furniture, plants, rocks and props; its reliefs come from art/welt/muster.py.
use crate::movement::Journey;
use bevy::{
    asset::RenderAssetUsages,
    gltf::GltfMaterialName,
    image::{
        ImageAddressMode, ImageFilterMode, ImageLoaderSettings, ImageSampler,
        ImageSamplerDescriptor,
    },
    light::{NotShadowCaster, NotShadowReceiver},
    pbr::{ExtendedMaterial, MaterialExtension},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::{AsBindGroup, Extent3d, ShaderType},
    shader::ShaderRef,
};

pub type Scenery = ExtendedMaterial<StandardMaterial, World>;

pub struct Worlds;
impl Plugin for Worlds {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<Scenery>::default())
            .init_resource::<Patterns>()
            .add_systems(
                Update,
                (stack, dress, breathe.after(crate::view::Presenting)),
            );
    }
}

/// Values for the shader. See assets/shaders/welt.wesl for every component.
#[derive(ShaderType, Reflect, Debug, Clone, Copy, Default, PartialEq)]
pub struct Look {
    pub surface: Vec4,
    pub body: Vec4,
    pub life: Vec4,
    pub glow: Vec4,
    pub walker: Vec4,
    pub wave: Vec4,
    pub shine: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct World {
    #[uniform(100)]
    pub look: Look,
    #[texture(101, dimension = "2d_array")]
    #[sampler(102)]
    patterns: Handle<Image>,
}
impl MaterialExtension for World {
    fn vertex_shader() -> ShaderRef {
        "shaders/welt.wesl".into()
    }
    fn prepass_vertex_shader() -> ShaderRef {
        "shaders/welt.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "shaders/welt.wesl".into()
    }
}

/// Layers of assets/welt/Muster.png in the order of art/welt/muster.py
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Grain {
    Water = -2,
    Smooth = -1,
    Plush,
    Felt,
    Knit,
    Linen,
    Wood,
    Paper,
    Bark,
    Meadow,
    Rock,
}
const LAYERS: u32 = 9;

impl Look {
    fn new(grain: Grain, size: f32, relief: f32, tone: f32) -> Self {
        Self {
            surface: Vec4::new(grain as i32 as f32, size, relief, tone),
            body: Vec4::new(0., 0.45, 0., 0.16),
            life: Vec4::ZERO,
            glow: Vec4::ZERO,
            walker: Vec4::ZERO,
            wave: Vec4::ZERO,
            shine: Vec4::ZERO,
        }
    }
    fn pile(mut self, v: f32) -> Self {
        self.body.x = v;
        self
    }
    fn lift(mut self, v: f32) -> Self {
        self.body.y = v;
        self
    }
    fn wind(mut self, metres: f32) -> Self {
        self.body.z = metres;
        self
    }
    fn mottle(mut self, v: f32) -> Self {
        self.body.w = v;
        self
    }
    fn sparkle(mut self, v: f32) -> Self {
        self.life.y = v;
        self
    }
    /// Light of its own colour, with a slow pulse
    fn shines(mut self, strength: f32, pulse: f32) -> Self {
        self.life.w = strength;
        self.glow.w = pulse;
        self
    }
    fn yields(mut self, metres: f32) -> Self {
        self.walker.w = metres;
        self
    }
    /// The shader reads the time for these.
    fn lives(&self) -> bool {
        self.body.z > 0. || self.life.y > 0. || self.glow.w > 0. || self.walker.w > 0.
    }
}

/// The first word of a material in Blender names its surface.
pub fn look(name: &str) -> Option<Look> {
    use Grain::*;
    let kind = name.split([' ', '.']).next().unwrap_or(name);
    Some(match kind {
        "plüsch" => Look::new(Plush, 0.24, 0.9, 0.34).pile(1.),
        "filz" => Look::new(Felt, 0.22, 0.7, 0.30).pile(0.7),
        "strick" => Look::new(Knit, 0.30, 0.9, 0.42).pile(0.6),
        "leinen" | "cloth" => Look::new(Linen, 0.34, 0.5, 0.22).pile(0.55),
        // Heavy cloth of the tent, the quilt, velvet and the thick rug
        "zelt" => Look::new(Linen, 0.24, 0.45, 0.18).pile(0.7).mottle(0.12),
        "decke" => Look::new(Linen, 0.20, 0.4, 0.14).pile(0.7).mottle(0.10),
        "samt" => Look::new(Plush, 0.13, 0.35, 0.20).pile(1.3).lift(0.6),
        "flor" => Look::new(Plush, 0.30, 0.8, 0.30).pile(0.9),
        // Curtains and flags that move in the draught
        "gardine" => Look::new(Linen, 0.20, 0.35, 0.12)
            .wind(0.055)
            .pile(0.5)
            .lift(0.9),
        "anstrich" => Look::new(Wood, 0.9, 0.14, 0.07).mottle(0.08),
        "holz" | "wood" => Look::new(Wood, 1.1, 0.40, 0.42).mottle(0.30),
        "quer" => Look::new(Wood, -1.1, 0.40, 0.42).mottle(0.30),
        "papier" | "matte" => Look::new(Paper, 0.70, 0.35, 0.10).mottle(0.12),
        "putz" => Look::new(Paper, 1.9, 0.30, 0.08).mottle(0.14),
        "rinde" => Look::new(Bark, 1.0, 1.15, 0.62).mottle(0.42).pile(0.15),
        "wiese" => Look::new(Meadow, 0.85, 0.9, 0.55).mottle(0.40).pile(0.35),
        "fels" => Look::new(Rock, 1.5, 0.75, 0.40).mottle(0.40),
        // Damp sand of the playground with a few bright grains
        "sand" => Look::new(Paper, 2.6, 0.95, 0.34).mottle(0.26).sparkle(0.05),
        "blatt" => Look::new(Paper, 0.35, 0.35, 0.20)
            .wind(0.075)
            .mottle(0.30)
            .pile(0.25)
            .lift(0.7),
        "halm" => Look::new(Smooth, 1., 0., 0.)
            .wind(0.11)
            .yields(0.16)
            .pile(0.2)
            .lift(0.7),
        "blüte" => Look::new(Felt, 0.16, 0.45, 0.20)
            .wind(0.07)
            .yields(0.12)
            .pile(0.6)
            .lift(0.7),
        "lack" | "lacquer" | "glasur" | "glas" => Look::new(Smooth, 1., 0., 0.),
        "wasser" => Look::new(Water, 1., 0., 0.).sparkle(0.01).lift(0.8),
        "wolke" => Look::new(Smooth, 1., 0., 0.).pile(1.2).lift(1.1),
        // Hearts, stars and bells shine from within.
        "zauber" => Look::new(Smooth, 1., 0., 0.)
            .sparkle(0.35)
            .shines(0.52, 0.18),
        "kristall" | "crystal" => Look::new(Smooth, 1., 0., 0.)
            .sparkle(0.8)
            .shines(0.45, 0.25),
        "licht" | "glow" | "sky" | "himmel" => Look::new(Smooth, 1., 0., 0.),
        _ => return None,
    })
}

fn finish(name: &str, base: &mut StandardMaterial) {
    let kind = name.split([' ', '.']).next().unwrap_or(name);
    let (rough, shine, through) = match kind {
        "plüsch" | "filz" | "strick" => (0.95, 0.12, 0.10),
        "leinen" | "cloth" | "zelt" | "decke" => (0.92, 0.16, 0.14),
        "samt" | "flor" => (0.95, 0.12, 0.08),
        "gardine" => (0.94, 0.14, 0.55),
        "anstrich" => (0.42, 0.42, 0.),
        "holz" | "quer" | "wood" => (0.55, 0.34, 0.),
        "papier" | "matte" => (0.72, 0.30, 0.),
        "putz" => (0.92, 0.18, 0.),
        "rinde" | "wiese" | "fels" | "sand" => (0.94, 0.14, 0.),
        "blatt" => (0.62, 0.26, 0.42),
        "halm" => (0.68, 0.22, 0.36),
        "blüte" => (0.86, 0.16, 0.36),
        "lack" | "lacquer" | "glasur" => (0.24, 0.5, 0.),
        "wasser" => (0.10, 0.5, 0.),
        "zauber" => (0.22, 0.6, 0.2),
        "kristall" | "crystal" => (0.10, 0.8, 0.3),
        "wolke" => (0.97, 0.10, 0.45),
        "himmel" => {
            base.unlit = true;
            return;
        }
        // Clear panes catch the light of the lamps.
        "glas" => {
            base.base_color = Color::srgba(0.80, 0.95, 1., 0.10);
            base.alpha_mode = AlphaMode::Blend;
            (0.06, 0.6, 0.)
        }
        _ => return,
    };
    base.perceptual_roughness = rough;
    base.reflectance = shine;
    base.diffuse_transmission = through;
    if matches!(kind, "blatt" | "halm" | "blüte") {
        // Both sides carry the soft normals of the whole crown or tuft.
        base.cull_mode = None;
        base.double_sided = false;
    }
}

/// Stacked reliefs, available to every scenery material
#[derive(Resource)]
pub struct Patterns {
    source: Handle<Image>,
    pub stack: Handle<Image>,
}
impl FromWorld for Patterns {
    fn from_world(world: &mut bevy::ecs::world::World) -> Self {
        let source = world
            .resource::<AssetServer>()
            .load_builder()
            .with_settings(|s: &mut ImageLoaderSettings| s.is_srgb = false)
            .load("welt/Muster.png");
        let stack = world.resource::<Assets<Image>>().reserve_handle();
        Self { source, stack }
    }
}
impl Patterns {
    pub fn cover(&self, look: Look, base: StandardMaterial) -> Scenery {
        Scenery {
            base,
            extension: World {
                look,
                patterns: self.stack.clone(),
            },
        }
    }
    /// A plain colour with the surface of one of the materials from Blender
    pub fn paint(&self, name: &str, color: Color) -> Scenery {
        let mut base = StandardMaterial {
            base_color: color,
            ..default()
        };
        finish(name, &mut base);
        self.cover(look(name).expect("known surface"), base)
    }
    pub fn paint_light(&self, color: Color, strength: f32) -> Scenery {
        let base = StandardMaterial {
            base_color: (color.to_linear() * strength).with_alpha(1.).into(),
            unlit: true,
            ..default()
        };
        self.cover(look("licht").expect("known surface"), base)
    }
}

fn stack(patterns: Res<Patterns>, mut images: ResMut<Assets<Image>>, mut done: Local<bool>) {
    if *done {
        return;
    }
    let Some(image) = images.get(&patterns.source) else {
        return;
    };
    *done = true;
    let image = layered(image.clone());
    images.insert(&patterns.stack, image).expect("reserved");
    images.remove(&patterns.source);
}

/// Cut the tall picture into layers and append their smaller versions.
fn layered(mut image: Image) -> Image {
    let size = image.width() as usize;
    let data = image.data.take().expect("loaded pixels");
    let mut out = Vec::with_capacity(data.len() * 4 / 3);
    for layer in data.chunks_exact(size * size * 4) {
        let (mut level, mut n) = (layer.to_vec(), size);
        loop {
            out.extend_from_slice(&level);
            if n == 1 {
                break;
            }
            let half = n / 2;
            let mut next = Vec::with_capacity(half * half * 4);
            for y in 0..half {
                for x in 0..half {
                    for c in 0..4 {
                        let at = |x: usize, y: usize| u32::from(level[(y * n + x) * 4 + c]);
                        let (x, y) = (x * 2, y * 2);
                        let sum = at(x, y) + at(x + 1, y) + at(x, y + 1) + at(x + 1, y + 1);
                        next.push(((sum + 2) / 4) as u8);
                    }
                }
            }
            (level, n) = (next, half);
        }
    }
    image.texture_descriptor.size = Extent3d {
        width: size as u32,
        height: size as u32,
        depth_or_array_layers: LAYERS,
    };
    image.texture_descriptor.mip_level_count = size.ilog2() + 1;
    image.data = Some(out);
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
    image
}

/// Swap the plain materials of a Blender scene for scenery.
fn dress(
    mut commands: Commands,
    parts: Query<
        (Entity, &GltfMaterialName, &MeshMaterial3d<StandardMaterial>),
        Added<GltfMaterialName>,
    >,
    patterns: Res<Patterns>,
    standard: Res<Assets<StandardMaterial>>,
    mut scenery: ResMut<Assets<Scenery>>,
    mut made: Local<HashMap<AssetId<StandardMaterial>, Handle<Scenery>>>,
) {
    if standard.is_changed() {
        made.retain(|id, _| standard.contains(*id));
    }
    for (entity, name, handle) in &parts {
        let (Some(look), Some(source)) = (look(&name.0), standard.get(handle)) else {
            continue;
        };
        let paint = made.entry(handle.id()).or_insert_with(|| {
            let mut base = source.clone();
            finish(&name.0, &mut base);
            scenery.add(patterns.cover(look, base))
        });
        let mut e = commands.entity(entity);
        e.remove::<MeshMaterial3d<StandardMaterial>>()
            .insert(MeshMaterial3d(paint.clone()));
        // Light, thin pile and flat things. Every cascade would draw them again.
        let kind = name.0.split(' ').next().unwrap_or_default();
        if matches!(
            kind,
            "himmel" | "licht" | "flor" | "decke" | "halm" | "putz" | "glas"
        ) {
            e.insert(NotShadowCaster);
        }
        // The view from the window lies in the shadow of the house.
        if name.0.ends_with(" außen") {
            e.insert((NotShadowCaster, NotShadowReceiver));
        }
    }
}

/// Pass wind, steps and waves on to the materials that react to them. They
/// follow the clock of the game, so a pause holds every leaf.
fn breathe(
    game: Res<Journey>,
    frame: Res<crate::clock::Frame>,
    mut scenery: ResMut<Assets<Scenery>>,
    mut living: Local<Vec<AssetId<Scenery>>>,
    mut known: Local<usize>,
    mut last: Local<f32>,
) {
    if scenery.len() != *known || living.iter().any(|id| !scenery.contains(*id)) {
        *known = scenery.len();
        *living = scenery
            .iter()
            .filter(|(_, m)| m.extension.look.lives())
            .map(|(id, _)| id)
            .collect();
    }
    let now = frame.seconds(game.tick);
    if now == *last {
        return;
    }
    *last = now;
    let wave = game.heart.pulse.map(|wave| {
        let u = wave.progress(game.tick);
        (wave.origin, wave.mode.radius * u, (1. - u).clamp(0., 1.))
    });
    let awake = if game.outside() && game.awake() {
        0.16
    } else {
        0.
    };
    for id in &living {
        let Some(mut m) = scenery.get_mut(*id) else {
            continue;
        };
        let look = &mut m.extension.look;
        look.life.x = now;
        look.walker = game.player.feet.extend(look.walker.w);
        if look.body.z > 0. {
            look.life.z = awake;
        }
        (look.wave, look.shine) = match wave {
            Some((at, radius, f)) => (at.extend(radius), Vec4::new(1.5, 0.75, 1.05, f)),
            None => (Vec4::ZERO, Vec4::ZERO),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::render_resource::{TextureDimension, TextureFormat};

    /// Names of all materials in a GLB below assets
    fn materials(file: &str) -> Vec<String> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join(file);
        let b = std::fs::read(path).unwrap();
        let length = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
        let model: serde_json::Value = serde_json::from_slice(&b[20..20 + length]).unwrap();
        model["materials"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["name"].as_str().unwrap().to_string())
            .collect()
    }

    #[test]
    fn every_place_uses_known_surfaces() {
        for file in [
            "zimmer/Kinderzimmer.glb",
            "garten/Apfelgarten.glb",
            "insel/Herzinsel.glb",
            "lichtung/Lichtung.glb",
            "requisiten/Requisiten.glb",
            "wohnung/Wohnung.glb",
        ] {
            for name in materials(file) {
                assert!(look(&name).is_some(), "{file}: {name}");
            }
        }
        // The figures keep their own cloth from src/fabric.rs.
        assert!(look("Haut").is_none() && look("Fleece").is_none());
    }

    #[test]
    fn only_loose_or_shining_things_follow_the_clock() {
        for name in ["halm", "blatt", "gardine", "wasser", "zauber außen"] {
            assert!(look(name).unwrap().lives(), "{name}");
        }
        for name in ["holz", "wood e3b082", "putz", "samt", "himmel außen"] {
            assert!(!look(name).unwrap().lives(), "{name}");
        }
    }

    #[test]
    fn reliefs_become_layers_with_smaller_versions() {
        let mut data = Vec::new();
        for layer in 0..LAYERS {
            data.extend(std::iter::repeat_n(layer as u8 * 20, 4 * 4 * 4));
        }
        let tall = Image::new(
            Extent3d {
                width: 4,
                height: 4 * LAYERS,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::default(),
        );
        let image = layered(tall);
        assert_eq!(image.texture_descriptor.mip_level_count, 3);
        let size = image.texture_descriptor.size;
        assert_eq!((size.width, size.depth_or_array_layers), (4, LAYERS));
        // 16 + 4 + 1 texels per layer, and no colour runs into the next one
        let data = image.data.unwrap();
        assert_eq!(data.len(), LAYERS as usize * 21 * 4);
        for (layer, block) in data.as_chunks::<84>().0.iter().enumerate() {
            assert!(block.iter().all(|v| *v == layer as u8 * 20));
        }
    }
}

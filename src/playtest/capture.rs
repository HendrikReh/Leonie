use super::*;

#[derive(Resource)]
pub(crate) struct CaptureTarget(pub(super) Handle<Image>);

pub(crate) fn prepare_capture(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    camera: Single<Entity, With<Camera3d>>,
    window: Single<&Window, With<bevy::window::PrimaryWindow>>,
) {
    use bevy::{
        camera::RenderTarget,
        render::render_resource::{TextureFormat, TextureUsages},
    };
    if windowed_timing() {
        println!(
            "R0_WINDOW {}x{} scale={}",
            window.physical_width(),
            window.physical_height(),
            window.scale_factor()
        );
    }
    if std::env::var_os("LEONIE_OFFSCREEN").is_none() {
        return;
    }
    // There is no vertical sync on an image target. Use the same input duration
    // as the 60 Hz window route even when Metal renders several hundred FPS.
    commands.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_secs_f64(1. / 60.),
    ));
    // A window without focus would otherwise wait for the next 60th of a second.
    commands.insert_resource(bevy::winit::WinitSettings::continuous());
    let (width, height) = std::env::var("LEONIE_SIZE").map_or((1280, 800), |size| {
        let (w, h) = size.split_once('x').expect("such as 2560x1600");
        (w.parse().unwrap(), h.parse().unwrap())
    });
    let mut image = Image::new_target_texture(width, height, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let handle = images.add(image);
    commands.entity(*camera).insert((
        RenderTarget::Image(handle.clone().into()),
        IsDefaultUiCamera,
        bevy::camera::ShadowLodOrigin,
    ));
    commands.insert_resource(CaptureTarget(handle));
}

/// LEONIE_CLIP="300-900" films any offscreen route between these two frames, with 30
/// pictures per second. "0-20000/60" takes one picture per second to find a scene.
/// LEONIE_CLEAN=1 leaves out all signs and buttons.
pub(crate) fn clip(
    mut frame: Local<usize>,
    mut commands: Commands,
    profiles: Res<Profiles>,
    target: Option<Res<CaptureTarget>>,
    mut ui: Query<&mut Visibility, (With<Node>, Without<ChildOf>)>,
) {
    *frame += 1;
    if std::env::var_os("LEONIE_CLEAN").is_some() {
        for mut visibility in &mut ui {
            *visibility = Visibility::Hidden;
        }
    }
    let (Ok(range), Some(target)) = (std::env::var("LEONIE_CLIP"), target) else {
        return;
    };
    let (range, every) = range.split_once('/').unwrap_or((&range, "2"));
    let (first, last) = range.split_once('-').expect("such as 300-900");
    let [first, last, every] = [first, last, every].map(|n| n.parse::<usize>().unwrap());
    if (first..last).contains(&frame) && (*frame - first).is_multiple_of(every) {
        let path = format!("{}/clip-{:05}.png", profiles.directory(), *frame);
        capture(&mut commands, path, 4, Some(target.0.clone()));
    }
}

// A Metal surface can occasionally yield a uniform readback. Flag it explicitly
// and try the next rendered frame before accepting an image for visual review.
pub(super) fn capture(
    commands: &mut Commands,
    path: String,
    retries: u8,
    image: Option<Handle<Image>>,
) {
    let mut save = save_to_disk(path.clone());
    commands
        .spawn(
            image
                .clone()
                .map_or_else(Screenshot::primary_window, Screenshot::image),
        )
        .observe(
            move |event: On<ScreenshotCaptured>, mut commands: Commands| {
                let blank = event.image.data.as_ref().is_none_or(|data| {
                    data.as_chunks::<4>()
                        .0
                        .iter()
                        .step_by(101)
                        .all(|p| p == &data[..4])
                });
                if blank {
                    if retries > 0 {
                        capture(&mut commands, path.clone(), retries - 1, image.clone());
                        return;
                    }
                    eprintln!("Empty screenshot after retries: {path}");
                }
                save(event);
            },
        );
}

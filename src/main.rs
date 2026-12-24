mod battle;
mod film;
mod game;
mod life;
mod limb;
mod pages;
mod paint;
mod show;
mod sound;
mod town;
mod village;

use bevy::{
    prelude::*,
    render::{
        RenderPlugin,
        render_asset::RenderAssetBytesPerFrame,
        settings::{MemoryHints, WgpuSettings},
    },
    sprite_render::Material2dPlugin,
    window::{MonitorSelection, WindowPosition, WindowResizeConstraints},
};

/// Beside the program when it is installed, in the source tree otherwise.
pub fn assets() -> std::path::PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| {
            [exe.parent(), exe.ancestors().nth(3)].into_iter().flatten().map(|dir| dir.join("assets")).find(|path| path.join("art/below.png").is_file())
        })
        .unwrap_or_else(|| std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets"))
}
fn main() {
    let mut app = App::new();
    if std::env::var_os("NIGHTS_METRICS").is_some() {
        app.add_systems(Last, |time: Res<Time<Real>>, g: Res<game::Game>, window: Single<&Window>| {
            let busy = g.show.as_ref().is_some_and(|s| s.busy());
            eprintln!("FNB,{:.4},{:.3},{:?},{},{busy}", time.elapsed_secs_f64(), time.delta_secs_f64() * 1000., g.page, window.focused);
        });
    }
    app.insert_resource(game::Game::load())
        .insert_resource(bevy::winit::WinitSettings {
            unfocused_mode: bevy::winit::UpdateMode::reactive_low_power(std::time::Duration::from_millis(250)),
            ..bevy::winit::WinitSettings::game()
        })
        // Thirty paintings arrive at once when a valley opens. A few a frame reach the GPU.
        .insert_resource(RenderAssetBytesPerFrame::new(24 << 20))
        .insert_resource(ClearColor(paint::ink(paint::INK)))
        .add_plugins(
            DefaultPlugins
                .set(RenderPlugin {
                    // Large device-memory allocations can stall a turn on integrated graphics.
                    render_creation: WgpuSettings { memory_hints: MemoryHints::MemoryUsage, ..default() }.into(),
                    ..default()
                })
                .set(AssetPlugin { file_path: assets().to_string_lossy().into_owned(), ..default() })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Forty Nights Below".into(),
                        name: Some("dipkok".into()),
                        resolution: (1440, 810).into(),
                        resize_constraints: WindowResizeConstraints { min_width: 900., min_height: 540., ..default() },
                        position: WindowPosition::Centered(MonitorSelection::Primary),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins((Material2dPlugin::<paint::PuppetMaterial>::default(), Material2dPlugin::<paint::LightMaterial>::default()))
        .add_systems(Startup, (paint::setup, film::slow))
        .add_systems(Update, (game::frame, sound::play).chain().run_if(|| std::env::var_os("NIGHTS_FILM").is_none()))
        .add_systems(Update, film::roll.run_if(|| std::env::var_os("NIGHTS_FILM").is_some()))
        .run();
}

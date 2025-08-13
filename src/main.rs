use bevy::{prelude::*, window::PrimaryWindow};
use bevy_egui::{EguiContexts, EguiPlugin, EguiPrimaryContextPass, egui};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(EguiPlugin::default())
        .add_systems(Startup, setup_window)
        .add_systems(Startup, setup_view)
        .add_systems(EguiPrimaryContextPass, update_ui)
        .run();
}

fn setup_window(mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    for mut window in windows.iter_mut() {
        window.title = "Morse no Tatsujin".to_string();
    }
}

fn setup_view(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn setup_morse(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let shape_dit = meshes.add(Circle::new(32.0));
    let shape_dah = meshes.add(Rectangle::new(192.0, 64.0));
    let material = materials.add(Color::oklch(1.0, 0.0, 0.0));
}

fn update_ui(mut contexts: EguiContexts) -> Result {
    egui::Window::new("Inputs").show(contexts.ctx_mut()?, |ui| {
        ui.label("text");
    });
    Ok(())
}

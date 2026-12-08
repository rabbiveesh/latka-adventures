use bevy::prelude::*;

fn main() {
    let window = Window {
        title: "Latka Adventures".into(),
        // Web: render into the page's canvas and keep arrows/space from scrolling it.
        canvas: Some("#game".into()),
        fit_canvas_to_parent: true,
        prevent_default_event_handling: true,
        resolution: (768u32, 448u32).into(),
        ..default()
    };
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: Some(window), ..default() }).set(ImagePlugin::default_nearest()))
        .insert_resource(ClearColor(Color::srgb_u8(0x0c, 0x0a, 0x18)))
        .add_plugins(latka_game::plugin)
        .run();
}

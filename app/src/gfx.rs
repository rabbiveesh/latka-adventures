//! How Latka is drawn: Bevy sprites on a 384x224 pixel screen. The world camera and the HUD
//! camera render into one low-res image (so everything sits on the pixel grid, like the JS
//! canvas), and an outer camera shows that image scaled up to the window. The pixel art is baked
//! once into images ([`crate::canvas`]); text is baked from the 8 px font and cached.
//!
//! Coordinates: the levels think in the JS's pixels, y down; [`at`] turns those into a Bevy
//! translation (y up). World sprites take level coordinates, HUD sprites screen coordinates.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{RenderTarget, ScalingMode};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::sprite::Anchor;

use crate::canvas::{Canvas, H, Rgba, W};

/// The level's world (scrolls with the camera).
pub const WORLD: RenderLayers = RenderLayers::layer(0);
/// The screen: HUD, cards, darkness, title and level select.
pub const HUD: RenderLayers = RenderLayers::layer(1);
/// The window: just the pixel screen, scaled.
const OUTER: RenderLayers = RenderLayers::layer(2);

#[derive(Component)]
pub struct WorldCam;

/// The pixel screen's image and the text cache.
#[derive(Resource)]
pub struct Gfx {
    pub screen: Handle<Image>,
    text: HashMap<(String, [u8; 4]), Handle<Image>>,
}

/// Something that belongs to one screen (title, select, a level): despawned when it ends.
#[derive(Component)]
pub struct Scoped;

pub fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let screen = images.add(Image::new_target_texture(W as u32, H as u32, TextureFormat::Rgba8UnormSrgb, None));
    commands.spawn((
        Camera2d,
        Camera { order: -2, clear_color: ClearColorConfig::Custom(Color::srgb_u8(0x1c, 0x18, 0x30)), ..default() },
        RenderTarget::Image(screen.clone().into()),
        Msaa::Off,
        WORLD,
        WorldCam,
        Transform::from_xyz(W as f32 / 2.0, -(H as f32) / 2.0, 0.0),
    ));
    commands.spawn((
        Camera2d,
        Camera { order: -1, clear_color: ClearColorConfig::None, ..default() },
        RenderTarget::Image(screen.clone().into()),
        Msaa::Off,
        HUD,
        Transform::from_xyz(W as f32 / 2.0, -(H as f32) / 2.0, 0.0),
    ));
    commands.spawn((Sprite::from_image(screen.clone()), OUTER));
    commands.spawn((
        Camera2d,
        Camera { order: 0, clear_color: ClearColorConfig::Custom(Color::srgb_u8(0x0c, 0x0a, 0x18)), ..default() },
        Msaa::Off,
        OUTER,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin { min_width: W as f32, min_height: H as f32 },
            ..OrthographicProjection::default_2d()
        }),
    ));
    commands.insert_resource(Gfx { screen, text: HashMap::new() });
}

/// A Bevy translation for JS pixel (x, y) (y down) at depth z, on whole pixels.
pub fn at(x: f32, y: f32, z: f32) -> Transform {
    Transform::from_xyz(x.round(), -y.round(), z)
}

/// Turn a baked canvas into an image.
pub fn image_of(c: &Canvas) -> Image {
    Image::new(
        Extent3d { width: c.w as u32, height: c.h as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        c.px.clone(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
}

/// Bake a picture `w` x `h` with `draw`, into an image handle.
pub fn bake(images: &mut Assets<Image>, w: i32, h: i32, draw: impl FnOnce(&mut Canvas)) -> Handle<Image> {
    let mut c = Canvas::new(w, h);
    draw(&mut c);
    images.add(image_of(&c))
}

/// A sprite whose top-left corner sits at its translation.
pub fn sprite(image: Handle<Image>) -> (Sprite, Anchor) {
    (Sprite::from_image(image), Anchor::TOP_LEFT)
}

/// A plain rectangle, top-left anchored.
pub fn rect(col: Rgba, w: f32, h: f32) -> (Sprite, Anchor) {
    (Sprite { color: color(col), custom_size: Some(Vec2::new(w, h)), ..default() }, Anchor::TOP_LEFT)
}

pub fn color(c: Rgba) -> Color {
    Color::srgba_u8(c.0[0], c.0[1], c.0[2], c.0[3])
}

impl Gfx {
    /// The 8 px font's picture of `s` in `col` (cached).
    pub fn text(&mut self, images: &mut Assets<Image>, s: &str, col: Rgba) -> Handle<Image> {
        let key = (s.to_string(), col.0);
        if let Some(h) = self.text.get(&key) {
            return h.clone();
        }
        let w = (Canvas::text_width(s) as i32).max(1);
        let h = bake(images, w, 8, |c| c.text(s, 0.0, 0.0, col));
        self.text.insert(key, h.clone());
        h
    }
}

/// Width of `s` in the 8 px font.
pub fn text_w(s: &str) -> f32 {
    Canvas::text_width(s)
}

/// Despawn everything of the screen that ended.
pub fn clear_scope(commands: &mut Commands, scoped: &Query<Entity, With<Scoped>>) {
    for e in scoped.iter() {
        commands.entity(e).despawn();
    }
}

/// The JS's card: a dark box of centred lines, the first in gold (HUD layer, as entities).
pub fn card(commands: &mut Commands, gfx: &mut Gfx, images: &mut Assets<Image>, lines: &[&str], z: f32) -> Vec<Entity> {
    use crate::canvas::c;
    let (x, y, w, h) = (40.0, 30.0, W as f32 - 80.0, H as f32 - 60.0);
    let mut out = vec![commands.spawn((rect(c("#080614d1"), w, h), at(x, y, z), HUD, Scoped)).id()];
    for (rx, ry, rw, rh) in [(x, y, w, 1.0), (x, y + h - 1.0, w, 1.0), (x, y, 1.0, h), (x + w - 1.0, y, 1.0, h)] {
        out.push(commands.spawn((rect(c("#f0c35a"), rw, rh), at(rx, ry, z + 0.1), HUD, Scoped)).id());
    }
    for (i, l) in lines.iter().enumerate() {
        if l.is_empty() {
            continue;
        }
        let img = gfx.text(images, l, if i == 0 { c("#f0c35a") } else { c("#ecebf7") });
        out.push(commands.spawn((sprite(img), at(W as f32 / 2.0 - text_w(l) / 2.0, 44.0 + i as f32 * 15.0, z + 0.2), HUD, Scoped)).id());
    }
    out
}

/// Seconds since the app started (flicker, blinking), for the views.
#[derive(Resource, Default)]
pub struct Clock(pub f32);

/// Flame pictures: six sizes (0.6 to 1.1) by four flickers, 12x16, base at (6, 12).
#[derive(Resource)]
pub struct Flames(pub Vec<[Handle<Image>; 4]>);

const FLICKS: [f32; 4] = [0.88, 0.96, 1.04, 1.12];

pub fn bake_flames(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let sizes = (6..=11).map(|k| {
        let s = k as f32 / 10.0;
        FLICKS.map(|f| bake(&mut images, 12, 16, |c| crate::level::flame(c, 6.0, 12.0, s, f)))
    });
    commands.insert_resource(Flames(sizes.collect()));
}

/// A flame: its size (0.6..1.1) and where it flickers from (the JS's x phase).
#[derive(Component)]
pub struct Flame {
    pub size: f32,
    pub phase: f32,
}

/// A flame entity whose base sits at (x, y) (level or screen pixels).
pub fn flame(flames: &Flames, x: f32, y: f32, size: f32, z: f32) -> impl Bundle {
    let k = (((size * 10.0).round() as usize).clamp(6, 11)) - 6;
    (sprite(flames.0[k][0].clone()), at(x - 6.0, y - 12.0, z), Flame { size, phase: x })
}

pub fn flicker_flames(clock: Res<Clock>, flames: Res<Flames>, mut q: Query<(&Flame, &mut Sprite)>) {
    for (f, mut s) in &mut q {
        let k = (((f.size * 10.0).round() as usize).clamp(6, 11)) - 6;
        let fl = crate::level::flicker(f.phase, clock.0);
        let i = FLICKS.iter().enumerate().min_by(|a, b| (a.1 - fl).abs().total_cmp(&(b.1 - fl).abs())).map(|(i, _)| i).unwrap_or(0);
        if s.image != flames.0[k][i] {
            s.image = flames.0[k][i].clone();
        }
    }
}

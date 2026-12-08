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

/// The HUD's camera (on the pixel screen).
#[derive(Component)]
pub struct HudCam;

/// The window's camera (shows the pixel screen, scaled).
#[derive(Component)]
pub struct OuterCam;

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
        HudCam,
        Transform::from_xyz(W as f32 / 2.0, -(H as f32) / 2.0, 0.0),
    ));
    commands.spawn((Sprite::from_image(screen.clone()), OUTER));
    commands.spawn((
        Camera2d,
        Camera { order: 0, clear_color: ClearColorConfig::Custom(Color::srgb_u8(0x0c, 0x0a, 0x18)), ..default() },
        Msaa::Off,
        OUTER,
        OuterCam,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin { min_width: W as f32, min_height: H as f32 },
            ..OrthographicProjection::default_2d()
        }),
    ));
    commands.insert_resource(Gfx { screen, text: HashMap::new() });
}

/// Make the pixel screen `h` tall (384 wide): its image, the cameras on it, the window's scaling.
pub fn set_screen_h(h: i32, gfx: &Gfx, images: &mut Assets<Image>, world: &mut Transform, hud: &mut Transform, outer: &mut Projection) {
    if let Some(mut img) = images.get_mut(&gfx.screen) && img.height() != h as u32 {
        img.resize(Extent3d { width: W as u32, height: h as u32, depth_or_array_layers: 1 });
    }
    world.translation.y = -(h as f32) / 2.0;
    world.scale = Vec3::ONE;
    hud.translation.y = -(h as f32) / 2.0;
    if let Projection::Orthographic(o) = outer {
        o.scaling_mode = ScalingMode::AutoMin { min_width: W as f32, min_height: h as f32 };
    }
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

/// How a level's cards look: the box (x, y, w, h), its colours, and the first line's top.
#[derive(Clone, Copy)]
pub struct CardLook {
    pub rect: (f32, f32, f32, f32),
    pub bg: &'static str,
    pub border: &'static str,
    pub title: &'static str,
    pub text: &'static str,
    pub top: f32,
}

/// The shamash level's card.
pub const SHAMASH_CARD: CardLook = CardLook { rect: (40.0, 30.0, W as f32 - 80.0, H as f32 - 60.0), bg: "#080614d1", border: "#f0c35a", title: "#f0c35a", text: "#ecebf7", top: 44.0 };

/// The JS's card: a dark box of centred lines, the first in gold (HUD layer, as entities).
pub fn card(commands: &mut Commands, gfx: &mut Gfx, images: &mut Assets<Image>, lines: &[&str], z: f32) -> Vec<Entity> {
    card_look(commands, gfx, images, &SHAMASH_CARD, lines, z)
}

/// A card in a level's own look.
pub fn card_look(commands: &mut Commands, gfx: &mut Gfx, images: &mut Assets<Image>, look: &CardLook, lines: &[&str], z: f32) -> Vec<Entity> {
    use crate::canvas::c;
    let (x, y, w, h) = look.rect;
    let mut out = vec![commands.spawn((rect(c(look.bg), w, h), at(x, y, z), HUD, Scoped)).id()];
    for (rx, ry, rw, rh) in [(x, y, w, 1.0), (x, y + h - 1.0, w, 1.0), (x, y, 1.0, h), (x + w - 1.0, y, 1.0, h)] {
        out.push(commands.spawn((rect(c(look.border), rw, rh), at(rx, ry, z + 0.1), HUD, Scoped)).id());
    }
    for (i, l) in lines.iter().enumerate() {
        if l.is_empty() {
            continue;
        }
        let img = gfx.text(images, l, if i == 0 { c(look.title) } else { c(look.text) });
        out.push(commands.spawn((sprite(img), at(W as f32 / 2.0 - text_w(l) / 2.0, look.top + i as f32 * 15.0, z + 0.2), HUD, Scoped)).id());
    }
    out
}

/// Where a speech bubble for `text` pointing at screen (x, y) goes: its box's left, top and width.
pub fn bubble_at(text: &str, x: f32, y: f32) -> (f32, f32, f32) {
    let w = (W as f32 - 8.0).min(text_w(text) + 10.0);
    let bx = (x - w / 2.0).clamp(4.0, W as f32 - w - 4.0).round();
    let by = (y - 14.0).max(4.0).round();
    (bx, by, w)
}

/// How a flame is drawn: the candle levels' two-ellipse flame, or Aish's three (a red edge).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Candle,
    Fire,
}

/// Flame pictures: sizes 0.3 to 3.4 (by tenths) by four flickers, each with where its base is.
#[derive(Resource)]
pub struct Flames {
    candle: Vec<([Handle<Image>; 4], Vec2)>,
    fire: Vec<([Handle<Image>; 4], Vec2)>,
}

const FLICK: [f32; 4] = [-1.0, -0.33, 0.33, 1.0];
const SIZES: std::ops::RangeInclusive<usize> = 3..=34;

fn flame_set(images: &mut Assets<Image>, style: Style) -> Vec<([Handle<Image>; 4], Vec2)> {
    SIZES
        .map(|k| {
            let s = k as f32 / 10.0;
            let (w, h) = ((6.6 * s).ceil() as i32 + 4, (9.0 * s * 1.15).ceil() as i32 + 4);
            let base = Vec2::new((w / 2) as f32, (h - 2) as f32);
            let amp = if style == Style::Fire { 0.14 } else { 0.12 };
            let frames = FLICK.map(|q| {
                let f = 1.0 + q * amp;
                bake(images, w, h, |c| match style {
                    Style::Candle => crate::level::flame(c, base.x, base.y, s, f),
                    Style::Fire => crate::level::fire_flame(c, base.x, base.y, s, f),
                })
            });
            (frames, base)
        })
        .collect()
}

pub fn bake_flames(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let candle = flame_set(&mut images, Style::Candle);
    let fire = flame_set(&mut images, Style::Fire);
    commands.insert_resource(Flames { candle, fire });
}

impl Flames {
    fn get(&self, style: Style, size: f32) -> &([Handle<Image>; 4], Vec2) {
        let set = if style == Style::Fire { &self.fire } else { &self.candle };
        let k = ((size * 10.0).round() as usize).clamp(*SIZES.start(), *SIZES.end()) - SIZES.start();
        &set[k]
    }
}

/// A flame whose base sits at (x, y) (level or screen pixels; the view may move it or resize it).
#[derive(Component, Clone, Copy)]
pub struct Flame {
    pub style: Style,
    pub x: f32,
    pub y: f32,
    pub size: f32,
    /// Where it flickers from (the JS's phase: x, plus k for Aish's tiles).
    pub phase: f32,
    pub z: f32,
}

/// A candle flame with its base at (x, y).
pub fn flame(flames: &Flames, x: f32, y: f32, size: f32, z: f32) -> impl Bundle {
    fire_or_candle(flames, Style::Candle, x, y, size, x, z)
}

pub fn fire_or_candle(flames: &Flames, style: Style, x: f32, y: f32, size: f32, phase: f32, z: f32) -> impl Bundle {
    let (frames, base) = flames.get(style, size);
    (sprite(frames[0].clone()), at(x - base.x, y - base.y, z), Flame { style, x, y, size, phase, z })
}

pub fn flicker_flames(clock: Res<Clock>, flames: Res<Flames>, mut q: Query<(&Flame, &mut Sprite, &mut Transform)>) {
    for (f, mut s, mut tf) in &mut q {
        let (frames, base) = flames.get(f.style, f.size);
        let amp = if f.style == Style::Fire { 0.14 } else { 0.12 };
        let q = (clock.0 * 17.0 + f.phase).sin();
        let i = FLICK.iter().enumerate().min_by(|a, b| (a.1 - q).abs().total_cmp(&(b.1 - q).abs())).map(|(i, _)| i).unwrap_or(0);
        let _ = amp;
        if s.image != frames[i] {
            s.image = frames[i].clone();
        }
        *tf = at(f.x - base.x, f.y - base.y, f.z);
    }
}

/// Seconds since the app started (flicker, blinking), for the views.
#[derive(Resource, Default)]
pub struct Clock(pub f32);

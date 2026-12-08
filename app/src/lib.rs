//! Latka Adventures as a Bevy app: the levels on Nat Han's body physics (`tilebody`) and
//! adaptive engine (`adapt_engine`), their bands from the `latka` crate through kira. Levels step
//! in fixed 1/120 s steps (`FixedUpdate`); their looks are Bevy sprites that follow them, drawn
//! between steps, on a 384x224 pixel screen ([`gfx`]). Progress is the JS game's save, same key,
//! same shape ([`save`]).

pub mod audio;
pub mod bars;
pub mod bars_view;
pub mod canvas;
pub mod cheese;
pub mod cheese_view;
pub mod fire;
pub mod donut;
pub mod dreidel;
pub mod dreidel_view;
pub mod elephant;
pub mod elephant_view;
pub mod donut_view;
pub mod fire_view;
pub mod font;
pub mod gfx;
pub mod latke;
pub mod level;
pub mod levels;
pub mod medley;
pub mod save;
pub mod shamash;
pub mod shamash_view;
pub mod skills;
pub mod temple;
pub mod temple_view;

use adapt_engine::{StoryAssist, StoryEvent, reduce_story};
use bevy::prelude::*;

use audio::{Heard, Music};
use canvas::{W, c};
use gfx::{Clock, Flames, Gfx, HUD, Scoped, WorldCam, at, rect, sprite, text_w};
use latke::{Controls, Pad, Raw};
use level::{Ctx, Level, LevelEvent};
use levels::LEVELS;
use save::Progress;

/// Where the app is.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub enum Screen {
    Title,
    Select,
    Play,
}

/// The level playing, if any (its index in [`LEVELS`]).
#[derive(Resource, Default)]
pub struct Playing {
    pub level: Option<Box<dyn Level>>,
    pub index: usize,
    /// Seconds into the level (the clock when no band plays).
    pub t: f64,
    pub cleared: bool,
}

/// The pad as held this frame, and whether anything went down.
#[derive(Resource, Default, Clone, Copy)]
pub struct Input {
    pub pad: Pad,
    /// The keys and touches as held (each level reads them its own way).
    pub raw: Raw,
    /// Something went down this frame (the menus).
    pub pressed: bool,
    /// Something went down since the level's last step (the level's cards).
    pub latched: bool,
    pub up: bool,
    pub down: bool,
    pub back: bool,
    pub restart: bool,
    pub mute: bool,
}

/// The title and level select's state.
#[derive(Resource)]
pub struct Menu {
    pub sel: usize,
    pub note: String,
    pub note_t: f32,
    /// `?all=1` / `LATKA_ALL=1`: every level open.
    pub all: bool,
    /// The medley is playing (title and level select).
    pub medley: bool,
    /// The select's entities need redoing.
    dirty: bool,
}

/// The silent assists (the story dial, saved across levels for the session).
#[derive(Resource, Default)]
pub struct Assist(pub StoryAssist);

pub fn plugin(app: &mut App) {
    app.insert_resource(Screen::Title)
        .insert_resource(Progress::load())
        .insert_resource(Time::<Fixed>::from_hz(120.0))
        .insert_resource(Menu { sel: levels::first_pick(), note: String::new(), note_t: 0.0, all: all_open(), medley: false, dirty: true })
        .insert_non_send(Music::default())
        .init_resource::<Playing>()
        .init_resource::<Input>()
        .init_resource::<Assist>()
        .init_resource::<Clock>()
        .add_systems(Startup, (gfx::setup, gfx::bake_flames))
        .add_systems(PreUpdate, read_input)
        .add_systems(FixedUpdate, step_level)
        .add_systems(Update, (menus, play_control, enter_screen, menu_view, shamash_view::sync, fire_view::sync, donut_view::sync, bars_view::sync, cheese_view::sync, dreidel_view::sync, temple_view::sync, elephant_view::sync, gfx::flicker_flames).chain());
}

fn all_open() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window().and_then(|w| w.location().search().ok()).is_some_and(|s| s.contains("all=1"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var("LATKA_ALL").is_ok_and(|v| v == "1")
    }
}

/// `?try=<word>` / `LATKA_TRY=<word>`: a level starts somewhere to look at (a dev hook).
fn try_word() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let s = web_sys::window().and_then(|w| w.location().search().ok())?;
        s.trim_start_matches('?').split('&').find_map(|kv| kv.strip_prefix("try=").map(str::to_string))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::var("LATKA_TRY").ok()
    }
}

fn read_input(keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, touches: Res<Touches>, windows: Query<&Window>, mut input: ResMut<Input>) {
    let any = |ks: &[KeyCode]| ks.iter().any(|k| keys.pressed(*k));
    let hit = |ks: &[KeyCode]| ks.iter().any(|k| keys.just_pressed(*k));
    let width = windows.iter().next().map(|w| w.width()).unwrap_or(1.0).max(1.0);
    let mut raw = Raw {
        l: any(&[KeyCode::ArrowLeft, KeyCode::KeyA]),
        r: any(&[KeyCode::ArrowRight, KeyCode::KeyD]),
        up: any(&[KeyCode::ArrowUp, KeyCode::KeyW, KeyCode::KeyZ]),
        space: any(&[KeyCode::Space]),
        c: any(&[KeyCode::KeyC]),
        x: any(&[KeyCode::KeyX]),
        shift: any(&[KeyCode::ShiftLeft, KeyCode::ShiftRight]),
        enter: any(&[KeyCode::Enter, KeyCode::NumpadEnter]),
        down: any(&[KeyCode::ArrowDown, KeyCode::KeyS]),
        ..Raw::default()
    };
    for t in touches.iter() {
        if raw.touches < raw.touch.len() {
            raw.touch[raw.touches] = t.position().x / width;
            raw.touches += 1;
        }
    }
    let pad = Pad::from_raw(&raw, Controls::Simple);
    let tapped = touches.any_just_pressed() || mouse.just_pressed(MouseButton::Left);
    let pressed = tapped || keys.get_just_pressed().next().is_some();
    *input = Input {
        pad,
        raw,
        pressed,
        latched: input.latched || pressed,
        up: hit(&[KeyCode::ArrowUp, KeyCode::KeyW]),
        down: hit(&[KeyCode::ArrowDown, KeyCode::KeyS]),
        back: hit(&[KeyCode::Escape]),
        restart: hit(&[KeyCode::KeyR]),
        mute: hit(&[KeyCode::KeyM]),
    };
}

/// Make the level at `i` (the ported ones).
pub fn make_level(id: &str) -> Option<Box<dyn Level>> {
    let mut l = make_level_plain(id)?;
    if let Some(w) = try_word() {
        l.try_out(&w);
    }
    Some(l)
}

fn make_level_plain(id: &str) -> Option<Box<dyn Level>> {
    match id {
        "shamash" => Some(Box::new(shamash::ShamashLevel::new())),
        "fire" => Some(Box::new(fire::FireLevel::new())),
        "donut" => Some(Box::new(donut::DonutLevel::new())),
        "bars" => Some(Box::new(bars::BarsLevel::new())),
        "cheese" => Some(Box::new(cheese::CheeseLevel::new())),
        "dreidel" => Some(Box::new(dreidel::DreidelLevel::new())),
        "temple" => Some(Box::new(temple::TempleLevel::new())),
        "elephant" => Some(Box::new(elephant::ElephantLevel::new())),
        _ => None,
    }
}

/// One fixed step of the level playing.
fn step_level(screen: Res<Screen>, mut input: ResMut<Input>, mut playing: ResMut<Playing>, mut music: NonSendMut<Music>, mut progress: ResMut<Progress>, mut assist: ResMut<Assist>) {
    if *screen != Screen::Play {
        return;
    }
    let dt = 1.0 / 120.0;
    let Playing { level, index, t, cleared } = &mut *playing;
    let Some(level) = level.as_mut() else { return };
    *t += dt as f64;
    let heard = music.heard().unwrap_or_else(|| Heard::fake(*t, level.bpm()));
    let pad = Pad::from_raw(&input.raw, level.controls());
    let mut cx = Ctx { pad, pressed: input.latched, heard, music: &mut music, assists: assist.0.levers(), events: Vec::new() };
    input.latched = false;
    level.update(&mut cx, dt);
    for e in cx.events {
        let ev = match e {
            LevelEvent::Died => StoryEvent::Died,
            LevelEvent::Checkpoint => StoryEvent::CheckpointReached,
        };
        assist.0 = reduce_story(std::mem::take(&mut assist.0), ev);
    }
    if level.won() && !*cleared {
        *cleared = true;
        progress.clear(LEVELS[*index].id);
        assist.0 = reduce_story(std::mem::take(&mut assist.0), StoryEvent::LevelCompleted);
    }
}

/// The title and the level select.
#[allow(clippy::too_many_arguments)]
fn menus(time: Res<Time>, input: Res<Input>, mut screen: ResMut<Screen>, mut menu: ResMut<Menu>, mut playing: ResMut<Playing>, mut music: NonSendMut<Music>, progress: Res<Progress>, mut assist: ResMut<Assist>, mut clock: ResMut<Clock>) {
    clock.0 += time.delta_secs();
    if input.pressed {
        music.wake();
    }
    if input.mute {
        music.muted = !music.muted;
    }
    if *screen != Screen::Play && !menu.medley && music.playing() {
        menu.medley = true;
        medley::play(&mut music, LEVELS.iter().filter(|l| progress.cleared(l.id)).count() as u32);
    }
    if menu.note_t > 0.0 {
        menu.note_t -= time.delta_secs();
        if menu.note_t <= 0.0 {
            menu.dirty = true;
        }
    }
    match *screen {
        Screen::Title => {
            if input.pressed {
                *screen = Screen::Select;
            }
        }
        Screen::Select => {
            let n = LEVELS.len();
            if input.up {
                menu.sel = (menu.sel + n - 1) % n;
                menu.dirty = true;
            }
            if input.down {
                menu.sel = (menu.sel + 1) % n;
                menu.dirty = true;
            }
            if input.back {
                *screen = Screen::Title;
            }
            if input.pressed && !input.up && !input.down && !input.back {
                let i = menu.sel;
                if !levels::open(i, &progress, menu.all) {
                    menu.note = "Clear the levels before it first!".into();
                    menu.note_t = 2.5;
                    menu.dirty = true;
                } else if let Some(mut l) = make_level(LEVELS[i].id) {
                    l.start_music(&mut music);
                    menu.medley = false;
                    assist.0 = reduce_story(std::mem::take(&mut assist.0), StoryEvent::LevelStarted { expected_deaths_per_segment: 1 });
                    *playing = Playing { level: Some(l), index: i, t: 0.0, cleared: false };
                    *screen = Screen::Play;
                } else {
                    menu.note = "Not in the Bevy build yet!".into();
                    menu.note_t = 2.5;
                    menu.dirty = true;
                }
            }
        }
        Screen::Play => {}
    }
}

/// Back, restart, and the tap that ends a won level.
fn play_control(input: Res<Input>, mut screen: ResMut<Screen>, mut playing: ResMut<Playing>, mut music: NonSendMut<Music>, mut assist: ResMut<Assist>) {
    if *screen != Screen::Play {
        return;
    }
    let Some(level) = playing.level.as_mut() else {
        *screen = Screen::Select;
        return;
    };
    if input.restart {
        level.restart();
        assist.0 = reduce_story(std::mem::take(&mut assist.0), StoryEvent::LevelRestarted);
    }
    if input.back || (level.done() && input.pressed) {
        music.stop();
        *screen = Screen::Select;
        playing.level = None;
    }
}

/// A new screen: clear the old one's entities and put up the new one's.
#[allow(clippy::too_many_arguments)]
fn enter_screen(screen: Res<Screen>, mut menu: ResMut<Menu>, playing: Res<Playing>, scoped: Query<Entity, With<Scoped>>, mut commands: Commands, mut images: ResMut<Assets<Image>>, mut gfx: ResMut<Gfx>, flames: Res<Flames>, mut cam: Single<&mut Transform, With<WorldCam>>, mut hud: Single<&mut Transform, (With<gfx::HudCam>, Without<WorldCam>)>, mut outer: Single<&mut Projection, With<gfx::OuterCam>>) {
    if !screen.is_changed() {
        return;
    }
    gfx::clear_scope(&mut commands, &scoped);
    cam.translation.x = W as f32 / 2.0;
    let h = if *screen == Screen::Play { playing.level.as_ref().map_or(canvas::H, |l| l.screen_h()) } else { canvas::H };
    gfx::set_screen_h(h, &gfx, &mut images, &mut cam, &mut hud, &mut outer);
    match *screen {
        Screen::Title => {
            for i in 0..9 {
                let x = 120.0 + i as f32 * 18.0;
                commands.spawn((rect(c("#eef0ff"), 4.0, 14.0), at(x, 70.0, 1.0), HUD, Scoped));
                commands.spawn((gfx::flame(&flames, x + 2.0, 70.0, 1.0, 1.1), HUD, Scoped));
            }
            commands.spawn((rect(c("#b7871a"), 160.0, 4.0), at(112.0, 84.0, 1.0), HUD, Scoped));
            commands.spawn((rect(c("#b7871a"), 8.0, 30.0), at(188.0, 88.0, 1.0), HUD, Scoped));
            for (s, y, col) in [("LATKA ADVENTURES", 30.0, "#f0c35a"), ("eight little lights", 46.0, "#c9cff0"), ("Bevy build (preview)", 200.0, "#8a7cf0")] {
                let img = gfx.text(&mut images, s, c(col));
                commands.spawn((sprite(img), at(W as f32 / 2.0 - text_w(s) / 2.0, y, 1.0), HUD, Scoped));
            }
            let s = "tap or press a key";
            let img = gfx.text(&mut images, s, c("#ecebf7"));
            commands.spawn((sprite(img), at(W as f32 / 2.0 - text_w(s) / 2.0, 150.0, 1.0), HUD, Scoped, Blink));
        }
        Screen::Select => menu.dirty = true,
        Screen::Play => {
            if let Some(l) = playing.level.as_ref().and_then(|l| l.as_any().downcast_ref::<shamash::ShamashLevel>()) {
                shamash_view::spawn(l, &mut commands, &mut images, &mut gfx, &flames);
            }
            if let Some(l) = playing.level.as_ref().and_then(|l| l.as_any().downcast_ref::<fire::FireLevel>()) {
                fire_view::spawn(l, &mut commands, &mut images, &mut gfx, &flames);
            }
            if let Some(l) = playing.level.as_ref().and_then(|l| l.as_any().downcast_ref::<donut::DonutLevel>()) {
                donut_view::spawn(l, &mut commands, &mut images, &mut gfx, &flames);
            }
            if let Some(l) = playing.level.as_ref().and_then(|l| l.as_any().downcast_ref::<bars::BarsLevel>()) {
                bars_view::spawn(l, &mut commands, &mut images, &mut gfx, &flames);
            }
            if let Some(l) = playing.level.as_ref().and_then(|l| l.as_any().downcast_ref::<cheese::CheeseLevel>()) {
                cheese_view::spawn(l, &mut commands, &mut images, &mut gfx, &flames);
            }
            if let Some(l) = playing.level.as_ref().and_then(|l| l.as_any().downcast_ref::<dreidel::DreidelLevel>()) {
                dreidel_view::spawn(l, &mut commands, &mut images, &mut gfx, &flames);
            }
            if let Some(l) = playing.level.as_ref().and_then(|l| l.as_any().downcast_ref::<temple::TempleLevel>()) {
                temple_view::spawn(l, &mut commands, &mut images, &mut gfx, &flames);
            }
            if let Some(l) = playing.level.as_ref().and_then(|l| l.as_any().downcast_ref::<elephant::ElephantLevel>()) {
                elephant_view::spawn(l, &mut commands, &mut images, &mut gfx);
            }
        }
    }
}

/// Blinks once a second (the title's prompt).
#[derive(Component)]
struct Blink;

/// One of the level select's entities.
#[derive(Component)]
struct SelectItem;

#[allow(clippy::too_many_arguments)]
fn menu_view(screen: Res<Screen>, mut menu: ResMut<Menu>, progress: Res<Progress>, clock: Res<Clock>, items: Query<Entity, With<SelectItem>>, mut blink: Query<&mut Visibility, With<Blink>>, mut commands: Commands, mut images: ResMut<Assets<Image>>, mut gfx: ResMut<Gfx>) {
    for mut v in &mut blink {
        *v = if (clock.0 * 2.0) as i32 % 2 == 0 { Visibility::Inherited } else { Visibility::Hidden };
    }
    if *screen != Screen::Select || !menu.dirty {
        return;
    }
    menu.dirty = false;
    for e in &items {
        commands.entity(e).despawn();
    }
    let mut put = |commands: &mut Commands, gfx: &mut Gfx, s: &str, x: f32, y: f32, col: &str| {
        let img = gfx.text(&mut images, s, c(col));
        commands.spawn((sprite(img), at(x, y, 2.0), HUD, Scoped, SelectItem));
    };
    let mid = |s: &str| W as f32 / 2.0 - text_w(s) / 2.0;
    put(&mut commands, &mut gfx, "PICK A LEVEL", mid("PICK A LEVEL"), 10.0, "#f0c35a");
    for (i, l) in LEVELS.iter().enumerate() {
        let y = 28.0 + i as f32 * 20.0;
        let open = levels::open(i, &progress, menu.all);
        if i == menu.sel {
            commands.spawn((rect(c("#f0c35a"), W as f32 - 48.0, 16.0), at(24.0, y - 3.0, 1.0), HUD, Scoped, SelectItem));
            commands.spawn((rect(c("#2e2650"), W as f32 - 50.0, 14.0), at(25.0, y - 2.0, 1.1), HUD, Scoped, SelectItem));
        }
        let col = if !open { "#5a5470" } else if l.ported { "#ecebf7" } else { "#a8a2c0" };
        put(&mut commands, &mut gfx, &format!("{}. {}", i + 1, l.name), 32.0, y + 1.0, col);
        if progress.cleared(l.id) {
            commands.spawn((rect(c("#5ad06a"), 8.0, 8.0), at(W as f32 - 44.0, y, 2.0), HUD, Scoped, SelectItem));
        }
        if !l.ported {
            put(&mut commands, &mut gfx, "JS", W as f32 - 64.0, y + 1.0, "#5a5470");
        }
    }
    let blurb = LEVELS[menu.sel].blurb;
    put(&mut commands, &mut gfx, blurb, mid(blurb), 194.0, "#c9cff0");
    if menu.note_t > 0.0 {
        let note = menu.note.clone();
        put(&mut commands, &mut gfx, &note, mid(&note), 208.0, "#ff9b8a");
    } else {
        put(&mut commands, &mut gfx, "up/down, then jump", mid("up/down, then jump"), 208.0, "#8a7cf0");
    }
}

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
pub mod menu;
pub mod save;
pub mod shamash;
pub mod shamash_view;
pub mod skills;
pub mod temple;
pub mod temple_view;

use adapt_engine::{StoryAssist, StoryEvent, reduce_story};
use bevy::prelude::*;

use audio::{Heard, Music};
use canvas::{Canvas, H, W};
use gfx::{Clock, Flames, Gfx, HUD, Scoped, WorldCam, at, sprite};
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
    pub left: bool,
    pub right: bool,
    /// Enter, Space or Z went down (play the picked level).
    pub go: bool,
    /// A tap or click, on the pixel screen.
    pub tap: Option<Vec2>,
    pub back: bool,
    pub restart: bool,
    pub mute: bool,
}

/// The title and level select's state.
#[derive(Resource)]
pub struct Menu {
    pub sel: usize,
    /// The first press on the title only starts the music (the title gets its song first).
    pub started: bool,
    /// MAZEL TOV! after a clear (seconds left), and the level it opened (NEW!).
    pub cheer: f32,
    pub just_opened: Option<usize>,
    /// The title and select's picture.
    pic: Option<(Canvas, Handle<Image>)>,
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
        .insert_resource(Menu { sel: levels::first_pick(), started: false, cheer: 0.0, just_opened: None, pic: None, all: all_open(), medley: false, dirty: true })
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

fn read_input(keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, touches: Res<Touches>, windows: Query<&Window>, outer: Query<(&Camera, &GlobalTransform), With<gfx::OuterCam>>, mut input: ResMut<Input>) {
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
    // where a tap or click landed on the pixel screen (centred on the outer camera)
    let at_window = touches.iter_just_pressed().next().map(|t| t.position()).or_else(|| if mouse.just_pressed(MouseButton::Left) { windows.iter().next().and_then(|w| w.cursor_position()) } else { None });
    let tap = at_window.and_then(|p| {
        let (cam, gt) = outer.iter().next()?;
        let w = cam.viewport_to_world_2d(gt, p).ok()?;
        Some(Vec2::new(w.x + W as f32 / 2.0, H as f32 / 2.0 - w.y))
    });
    *input = Input {
        pad,
        raw,
        pressed,
        latched: input.latched || pressed,
        up: hit(&[KeyCode::ArrowUp, KeyCode::KeyW]),
        down: hit(&[KeyCode::ArrowDown, KeyCode::KeyS]),
        left: hit(&[KeyCode::ArrowLeft, KeyCode::KeyA]),
        right: hit(&[KeyCode::ArrowRight, KeyCode::KeyD]),
        go: hit(&[KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space, KeyCode::KeyZ]),
        tap,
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
    menu.cheer = (menu.cheer - time.delta_secs() * 0.5).max(0.0);
    match *screen {
        Screen::Title => {
            if input.pressed {
                if menu.started {
                    *screen = Screen::Select;
                }
                menu.started = true;
            }
        }
        Screen::Select => {
            let n = LEVELS.len() as i32;
            let step = (input.right as i32 - input.left as i32) + (input.down as i32 - input.up as i32) * menu::COLS as i32;
            let to = menu.sel as i32 + step;
            if step != 0 && to >= 0 && to < n {
                menu.sel = to as usize;
            }
            let mut go = input.go;
            if let Some(p) = input.tap
                && let Some(i) = menu::card_under(p.x, p.y)
            {
                menu.sel = i;
                go = true;
            }
            if input.back {
                *screen = Screen::Title;
            }
            let i = menu.sel;
            if go && levels::open(i, &progress, menu.all)
                && let Some(mut l) = make_level(LEVELS[i].id)
            {
                l.start_music(&mut music);
                menu.medley = false;
                assist.0 = reduce_story(std::mem::take(&mut assist.0), StoryEvent::LevelStarted { expected_deaths_per_segment: 1 });
                *playing = Playing { level: Some(l), index: i, t: 0.0, cleared: false };
                *screen = Screen::Play;
            }
        }
        Screen::Play => {}
    }
}

/// Back, restart, and the tap that ends a won level.
fn play_control(input: Res<Input>, mut screen: ResMut<Screen>, mut playing: ResMut<Playing>, mut music: NonSendMut<Music>, mut assist: ResMut<Assist>, mut menu: ResMut<Menu>, progress: Res<Progress>) {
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
        // a win: back to the select with the next level picked (NEW! if this opened it)
        if playing.cleared {
            let i = playing.index;
            menu.cheer = 2.5;
            if i + 1 < LEVELS.len() {
                menu.sel = i + 1;
                if progress.clears.get(LEVELS[i].id).copied() == Some(1) && !progress.cleared(LEVELS[i + 1].id) {
                    menu.just_opened = Some(i + 1);
                }
            }
        }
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
    tell_page(&match (&*screen, playing.level.as_ref()) {
        (Screen::Play, Some(l)) => touch_layout(LEVELS[playing.index].id, l.controls()),
        _ => String::new(),
    });
    match *screen {
        Screen::Title | Screen::Select => {
            let cv = Canvas::new(W, canvas::H);
            let img = images.add(gfx::image_of(&cv));
            commands.spawn((sprite(img.clone()), at(0.0, 0.0, 1.0), HUD, Scoped));
            menu.pic = Some((cv, img));
            menu.dirty = true;
        }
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

/// The touch zones a level reads, for the page to draw over the game (`data-controls` on the
/// body): `simple`, or `five|<middle left>|<middle right>` with the middle buttons' names.
fn touch_layout(id: &str, controls: latke::Controls) -> String {
    match controls {
        latke::Controls::Simple => "simple".to_string(),
        latke::Controls::Five { .. } => {
            let [a, b] = match id {
                "cheese" => ["CHEESE", "WINE"],
                "dreidel" => ["SPIN", "IN"],
                "elephant" => ["EARS", "TRUNK"],
                "temple" => ["HAMMER", "HAMMER"],
                "bars" => ["HOLD", "HOLD"],
                _ => ["A", "B"],
            };
            format!("five|{a}|{b}")
        }
    }
}

/// Tell the page which touch zones to draw ("" on the menus).
fn tell_page(layout: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(body) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.body()) {
        let _ = body.set_attribute("data-controls", layout);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = layout;
}

/// The title and the level select: redrawn every frame, like the JS's canvas.
fn menu_view(screen: Res<Screen>, mut menu: ResMut<Menu>, progress: Res<Progress>, clock: Res<Clock>, music: NonSend<Music>, mut images: ResMut<Assets<Image>>) {
    if *screen == Screen::Play {
        return;
    }
    let menu = &mut *menu;
    let Some((cv, img)) = menu.pic.as_mut() else { return };
    let all = menu.all;
    let open = |i: usize| levels::open(i, &progress, all);
    let cleared = |i: usize| progress.cleared(LEVELS[i].id);
    let look = menu::Look { t: clock.0, sel: menu.sel, started: menu.started || music.playing(), cheer: menu.cheer, just_opened: menu.just_opened, open: &open, cleared: &cleared };
    if *screen == Screen::Title {
        menu::draw_title(cv, &look);
    } else {
        menu::draw_select(cv, &look);
    }
    if let Some(mut im) = images.get_mut(&*img) {
        im.data = Some(cv.px.clone());
    }
}

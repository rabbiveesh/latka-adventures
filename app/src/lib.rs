//! Latka Adventures as a Bevy app: the levels on Nat Han's body physics (`tilebody`) and
//! adaptive engine (`adapt_engine`), their bands from the `latka` crate through kira, each
//! level drawing into one 384x224 pixel canvas ([`canvas`]) shown nearest-filtered.
//! Progress is the JS game's save, same key, same shape ([`save`]).

pub mod audio;
pub mod canvas;
pub mod font;
pub mod latke;
pub mod level;
pub mod levels;
pub mod medley;
pub mod save;
pub mod shamash;
pub mod skills;

use adapt_engine::{StoryAssist, StoryEvent, reduce_story};
use bevy::asset::RenderAssetUsages;
use bevy::camera::ScalingMode;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use audio::{Heard, Music};
use canvas::{Canvas, H, W, c};
use latke::Pad;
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
    pub pressed: bool,
    pub up: bool,
    pub down: bool,
    pub back: bool,
    pub restart: bool,
    pub mute: bool,
}

#[derive(Resource)]
pub struct Screenful {
    pub canvas: Canvas,
    pub image: Handle<Image>,
    pub sel: usize,
    pub note: String,
    pub note_t: f32,
    pub t: f32,
    /// `?all=1` / `LATKA_ALL=1`: every level open.
    pub all: bool,
    /// The medley is playing (title and level select).
    pub medley: bool,
}

/// The silent assists (the story dial, saved across levels for the session).
#[derive(Resource, Default)]
pub struct Assist(pub StoryAssist);

pub fn plugin(app: &mut App) {
    app.insert_resource(Screen::Title)
        .insert_resource(Progress::load())
        .insert_non_send(Music::default())
        .init_resource::<Playing>()
        .init_resource::<Input>()
        .init_resource::<Assist>()
        .add_systems(Startup, setup)
        .add_systems(Update, (read_input, tick, present).chain());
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

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let image = images.add(Image::new_fill(
        Extent3d { width: W as u32, height: H as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    ));
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin { min_width: W as f32, min_height: H as f32 },
            ..OrthographicProjection::default_2d()
        }),
    ));
    commands.spawn(Sprite::from_image(image.clone()));
    commands.insert_resource(Screenful { canvas: Canvas::default(), image, sel: levels::first_pick(), note: String::new(), note_t: 0.0, t: 0.0, all: all_open(), medley: false });
}

fn read_input(keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, touches: Res<Touches>, windows: Query<&Window>, mut input: ResMut<Input>) {
    let any = |ks: &[KeyCode]| ks.iter().any(|k| keys.pressed(*k));
    let hit = |ks: &[KeyCode]| ks.iter().any(|k| keys.just_pressed(*k));
    let mut pad = Pad {
        l: any(&[KeyCode::ArrowLeft, KeyCode::KeyA]),
        r: any(&[KeyCode::ArrowRight, KeyCode::KeyD]),
        j: any(&[KeyCode::ArrowUp, KeyCode::KeyW, KeyCode::Space, KeyCode::KeyZ, KeyCode::KeyX]),
    };
    // Touch: the left 22% runs left, the next 22% right, the right half jumps (the JS layout).
    let width = windows.iter().next().map(|w| w.width()).unwrap_or(1.0).max(1.0);
    for t in touches.iter() {
        let f = t.position().x / width;
        if f < 0.22 {
            pad.l = true;
        } else if f < 0.44 {
            pad.r = true;
        } else if f > 0.5 {
            pad.j = true;
        }
    }
    let tapped = touches.any_just_pressed() || mouse.just_pressed(MouseButton::Left);
    *input = Input {
        pad,
        pressed: tapped || keys.get_just_pressed().next().is_some(),
        up: hit(&[KeyCode::ArrowUp, KeyCode::KeyW]),
        down: hit(&[KeyCode::ArrowDown, KeyCode::KeyS]),
        back: hit(&[KeyCode::Escape]),
        restart: hit(&[KeyCode::KeyR]),
        mute: hit(&[KeyCode::KeyM]),
    };
}

/// Make the level at `i` (the ported ones).
pub fn make_level(id: &str) -> Option<Box<dyn Level>> {
    match id {
        "shamash" => Some(Box::new(shamash::ShamashLevel::new())),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
fn tick(time: Res<Time>, input: Res<Input>, mut screen: ResMut<Screen>, mut sc: ResMut<Screenful>, mut playing: ResMut<Playing>, mut music: NonSendMut<Music>, mut progress: ResMut<Progress>, mut assist: ResMut<Assist>) {
    let dt = time.delta_secs().min(0.05);
    sc.t += dt;
    sc.note_t -= dt;
    if input.pressed {
        music.wake();
    }
    if input.mute {
        music.muted = !music.muted;
    }
    if *screen != Screen::Play && !sc.medley && music.playing() {
        sc.medley = true;
        medley::play(&mut music, LEVELS.iter().filter(|l| progress.cleared(l.id)).count() as u32);
    }
    match *screen {
        Screen::Title => {
            if input.pressed {
                *screen = Screen::Select;
            }
            draw_title(&mut sc);
        }
        Screen::Select => {
            let n = LEVELS.len();
            if input.up {
                sc.sel = (sc.sel + n - 1) % n;
            }
            if input.down {
                sc.sel = (sc.sel + 1) % n;
            }
            if input.back {
                *screen = Screen::Title;
            }
            let go = input.pressed && !input.up && !input.down && !input.back;
            if go {
                let i = sc.sel;
                if !levels::open(i, &progress, sc.all) {
                    sc.note = "Clear the levels before it first!".into();
                    sc.note_t = 2.5;
                } else if let Some(mut l) = make_level(LEVELS[i].id) {
                    l.start_music(&mut music);
                    sc.medley = false;
                    assist.0 = reduce_story(std::mem::take(&mut assist.0), StoryEvent::LevelStarted { expected_deaths_per_segment: 1 });
                    *playing = Playing { level: Some(l), index: i, t: 0.0, cleared: false };
                    *screen = Screen::Play;
                } else {
                    sc.note = "Not in the Bevy build yet!".into();
                    sc.note_t = 2.5;
                }
            }
            draw_select(&mut sc, &progress);
        }
        Screen::Play => {
            let Playing { level, index, t, cleared } = &mut *playing;
            let Some(level) = level.as_mut() else {
                *screen = Screen::Select;
                return;
            };
            if input.back {
                music.stop();
                *screen = Screen::Select;
                return;
            }
            if input.restart {
                level.restart();
                assist.0 = reduce_story(std::mem::take(&mut assist.0), StoryEvent::LevelRestarted);
            }
            if level.done() && input.pressed {
                music.stop();
                *screen = Screen::Select;
                return;
            }
            // Fixed little steps, as the JS did (1/120 s).
            let mut left = dt;
            let mut first = true;
            while left > 1e-6 {
                let s = left.min(1.0 / 120.0);
                left -= s;
                *t += s as f64;
                let heard = music.heard().unwrap_or_else(|| Heard::fake(*t, level.bpm()));
                let mut cx = Ctx { pad: input.pad, pressed: input.pressed && first, heard, music: &mut music, assists: assist.0.levers(), events: Vec::new() };
                level.update(&mut cx, s);
                first = false;
                for e in cx.events {
                    let ev = match e {
                        LevelEvent::Died => StoryEvent::Died,
                        LevelEvent::Checkpoint => StoryEvent::CheckpointReached,
                    };
                    assist.0 = reduce_story(std::mem::take(&mut assist.0), ev);
                }
            }
            if level.won() && !*cleared {
                *cleared = true;
                progress.clear(LEVELS[*index].id);
                assist.0 = reduce_story(std::mem::take(&mut assist.0), StoryEvent::LevelCompleted);
            }
            let heard = music.heard().unwrap_or_else(|| Heard::fake(*t, level.bpm()));
            level.draw(&mut sc.canvas, &heard);
        }
    }
}

fn present(sc: Res<Screenful>, mut images: ResMut<Assets<Image>>) {
    if let Some(mut img) = images.get_mut(&sc.image) {
        img.data = Some(sc.canvas.px.clone());
    }
}

fn draw_title(sc: &mut Screenful) {
    let t = sc.t;
    let g = &mut sc.canvas;
    g.ox = 0.0;
    g.oy = 0.0;
    g.clear(c("#1c1830"));
    for i in 0..9 {
        let x = 120.0 + i as f32 * 18.0;
        g.fill_rect(x, 70.0, 4.0, 14.0, c("#eef0ff"));
        level::flame(g, x + 2.0, 70.0, 1.0, t + i as f32);
    }
    g.fill_rect(112.0, 84.0, 160.0, 4.0, c("#b7871a"));
    g.fill_rect(188.0, 88.0, 8.0, 30.0, c("#b7871a"));
    g.text_mid("LATKA ADVENTURES", W as f32 / 2.0, 30.0, c("#f0c35a"));
    g.text_mid("eight little lights", W as f32 / 2.0, 46.0, c("#c9cff0"));
    if (t * 2.0) as i32 % 2 == 0 {
        g.text_mid("tap or press a key", W as f32 / 2.0, 150.0, c("#ecebf7"));
    }
    g.text_mid("Bevy build (preview)", W as f32 / 2.0, 200.0, c("#8a7cf0"));
}

fn draw_select(sc: &mut Screenful, progress: &Progress) {
    let (sel, all, note, note_t) = (sc.sel, sc.all, sc.note.clone(), sc.note_t);
    let g = &mut sc.canvas;
    g.ox = 0.0;
    g.oy = 0.0;
    g.clear(c("#1c1830"));
    g.text_mid("PICK A LEVEL", W as f32 / 2.0, 10.0, c("#f0c35a"));
    for (i, l) in LEVELS.iter().enumerate() {
        let y = 28.0 + i as f32 * 20.0;
        let open = levels::open(i, progress, all);
        if i == sel {
            g.fill_rect(24.0, y - 3.0, W as f32 - 48.0, 16.0, c("#2e2650"));
            g.stroke_rect(24.0, y - 3.0, W as f32 - 48.0, 16.0, c("#f0c35a"));
        }
        let col = if !open { c("#5a5470") } else if l.ported { c("#ecebf7") } else { c("#a8a2c0") };
        g.text(&format!("{}. {}", i + 1, l.name), 32.0, y + 1.0, col);
        if progress.cleared(l.id) {
            g.fill_rect(W as f32 - 44.0, y, 8.0, 8.0, c("#5ad06a"));
        }
        if !l.ported {
            g.text("JS", W as f32 - 64.0, y + 1.0, c("#5a5470"));
        }
    }
    let l = &LEVELS[sel];
    g.text_mid(l.blurb, W as f32 / 2.0, 194.0, c("#c9cff0"));
    if note_t > 0.0 {
        g.text_mid(&note, W as f32 / 2.0, 208.0, c("#ff9b8a"));
    } else {
        g.text_mid("up/down, then jump", W as f32 / 2.0, 208.0, c("#8a7cf0"));
    }
}

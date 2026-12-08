//! The levels, in story order (the JS game's `web/levels.js`): ids are the save's keys.

pub struct LevelInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub blurb: &'static str,
    /// Ported to Rust yet (the others still live in the JS game).
    pub ported: bool,
}

pub const LEVELS: [LevelInfo; 8] = [
    LevelInfo { id: "cheese", name: "Wine and Cheese", blurb: "Yehudis, a goat and a lot of cheese.", ported: false },
    LevelInfo { id: "dreidel", name: "Little Dreidel", blurb: "Hide the scrolls in the caves.", ported: false },
    LevelInfo { id: "elephant", name: "The Battle", blurb: "Ride Pilpel into battle.", ported: false },
    LevelInfo { id: "temple", name: "The Sealed Jug", blurb: "Clean up the Beis HaMikdash.", ported: false },
    LevelInfo { id: "shamash", name: "The Shamash", blurb: "Light the eight candles.", ported: true },
    LevelInfo { id: "bars", name: "Al HaNissim", blurb: "Find the bars, ride the scroll.", ported: false },
    LevelInfo { id: "donut", name: "The Donut Descent", blurb: "Every flavour, all the way down.", ported: false },
    LevelInfo { id: "fire", name: "Aish", blurb: "Hot pots and flames.", ported: false },
];

/// While the Bevy build is a preview, its ported levels are open from the start.
pub const PREVIEW: bool = true;

/// Where the level select's cursor starts.
pub fn first_pick() -> usize {
    if PREVIEW { LEVELS.iter().position(|l| l.ported).unwrap_or(0) } else { 0 }
}

/// Is level `i` open: the first, or every one before it cleared (`all`: everything, for tests).
pub fn open(i: usize, progress: &crate::save::Progress, all: bool) -> bool {
    all || (PREVIEW && LEVELS[i].ported) || i == 0 || LEVELS[..i].iter().all(|l| progress.cleared(l.id))
}

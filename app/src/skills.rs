//! Latka's skills for the adaptive engine. The levels are hand-made (story mode: the silent
//! assists and the band's mood); the skills name what a stretch of a level asks.

use adapt_engine::SkillSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Skill {
    /// Running and jumping: gaps, shelves, hot oil.
    Platforming,
    /// Timing: drafts, drips, beats, moving things.
    Timing,
    /// The level's buddy and its mechanic.
    Buddy,
}

impl SkillSet for Skill {
    fn all() -> &'static [Self] {
        &[Skill::Platforming, Skill::Timing, Skill::Buddy]
    }
    fn index(self) -> usize {
        self as usize
    }
    fn name(self) -> &'static str {
        match self {
            Skill::Platforming => "platforming",
            Skill::Timing => "timing",
            Skill::Buddy => "buddy",
        }
    }
    fn calibration() -> Self {
        Skill::Platforming
    }
}

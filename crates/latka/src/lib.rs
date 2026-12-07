//! The whole game's music in one wasm: each level's band on the bandstand engine, a module per
//! level, exported to JS as `<Level>Band` (`BarsBand`, `CheeseBand`, ...). The title screen plays
//! the medley on the Al HaNissim level's band (`BarsBand`: it swaps loops on a bar line).
pub mod bars;
pub mod cheese;
pub mod donut;
pub mod dreidel;
pub mod elephant;
pub mod fire;
pub mod shamash;
pub mod temple;

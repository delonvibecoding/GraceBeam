//! Core logic for GraceBeam, a two-screen worship presentation app.
//!
//! Everything here is GUI-free so it can be unit tested with `cargo test -p gracebeam-core`.

pub mod bible;
pub mod books;
pub mod db;
pub mod easyworship;
pub mod error;
pub mod fuzzy;
pub mod live;
pub mod media;
pub mod model;
pub mod openlyrics;
pub mod osis;
pub mod reference;
pub mod schedule;
pub mod songs;
pub mod theme;
pub mod zefania;

pub use db::Db;
pub use error::{Error, Result};

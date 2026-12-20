//! Core logic for Mimbar, a two-screen worship presentation app.
//!
//! Everything here is GUI-free so it can be unit tested with `cargo test -p mimbar-core`.

pub mod bible;
pub mod books;
pub mod db;
pub mod error;
pub mod live;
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

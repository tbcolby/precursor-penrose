//! Penrose P3 tilings with no Xous dependencies.
//!
//! * [`tiling`]: Robinson-triangle deflation, seeds, edge extraction.
//! * [`model`]: menu / viewer state machine driven by decoded keys.

pub mod model;
pub mod tiling;

pub use model::{Model, Outcome, Screen};

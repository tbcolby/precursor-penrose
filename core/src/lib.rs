//! Penrose tilings with no Xous dependencies.
//!
//! * [`plane`]: any part of the endless plane, and how to colour it.
//! * [`raster`]: a one-bit picture filled by parity.
//! * [`model`]: where one stands, what the keys do, how tiles are laid and turn.

pub mod calm;
pub mod model;
pub mod plane;
pub mod raster;

#[cfg(test)]
mod tests;

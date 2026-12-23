//! Shared deterministic diffing core and frozen domain contracts for Obelus.

pub mod contracts;
pub mod diff;
pub mod digest;
pub mod docx;
pub mod error;
pub mod heatmap;
pub mod radar;

#[cfg(feature = "wasm")]
pub mod wasm;

//! Larabud — shared daemon library.
//!
//! This crate contains all service-control logic consumed by both
//! the Tauri backend (`src-tauri`) and the standalone `larabud` binary.

pub mod constants;
pub mod distro;
pub mod php;
pub mod services;
pub mod ssl;
pub mod vhosts;
pub mod watcher;

pub use constants::*;
pub use distro::Distro;

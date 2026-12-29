//! Universal closed-loop fan engine & BIOS Auto fail-safe fallback controller.

pub mod engine;
pub mod noop;

pub use engine::{FanEngine, FanEngineConfig, FanEngineStatus};
pub use noop::ReadOnlyFanController;

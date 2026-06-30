//! Read-path helpers for Raphael memories.
//!
//! This crate owns memory injection, memory citation parsing, and telemetry
//! classification for read access to the memory folder. It intentionally does
//! not depend on the memory write pipeline.

pub mod citations;
mod metrics;
pub mod usage;

use raphael_utils_absolute_path::AbsolutePathBuf;

pub fn memory_root(raphael_home: &AbsolutePathBuf) -> AbsolutePathBuf {
    raphael_home.join("memories")
}

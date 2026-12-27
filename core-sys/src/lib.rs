//! low-level system telemetry and hardware access for LEZAT OS.

pub mod memory;

pub use memory::{read_memory_info, MemoryInfo};
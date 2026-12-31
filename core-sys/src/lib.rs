//! Low-level system telemetry and hardware access for LEZAT OS.

pub mod cpu;
pub mod memory;
pub mod system;

pub use cpu::{calculate_cpu_usage, read_cpu_times, read_cpu_usage, CpuTimes};
pub use memory::{read_memory_info, MemoryInfo};
pub use system::{format_uptime, read_system_info, SystemInfo};
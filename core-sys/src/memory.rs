use std::fs;
use std::io;

// Represents system memory telemetry in kilobytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryInfo {
    pub total_kb: u64,
    pub available_kb: u64,
}

impl MemoryInfo {
    // Returns currently used memory in kilobytes.
    pub fn used_kb(&self) -> u64 {
        self.total_kb.saturating_sub(self.available_kb)
    }

    // Returns total memory in megabytes.
    pub fn total_mb(&self) -> f64 {
        self.total_kb as f64 / 1024.0
    }

    // Returns use memory in megabytes.
    pub fn used_mb(&self) -> f64 {
        self.used_kb() as f64 / 1024.0
    }

    // Returns memory usage as a percentage of total memory.
    pub fn usage_percentage(&self) -> f64 {
        if self.total_kb == 0 {
            return 0.0;
        }
        (self.used_kb() as f64 / self.total_kb as f64) * 100.0
    }
}

// Reads live memory statistics from linux /proc/meminfo and returns a MemoryInfo struct.
pub fn read_memory_info() -> io::Result<MemoryInfo> {
    let content = fs::read_to_string("/proc/meminfo")?;
    parse_meminfo(&content)
}

/// Parses raw memory info from /proc/meminfo and returns a MemoryInfo struct.
fn parse_meminfo(content: &str) -> io::Result<MemoryInfo> {
    let mut total_kb: Option<u64> = None;
    let mut available_kb: Option<u64> = None;

    for line in content.lines(){
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total_kb = parse_kb_value(rest);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            available_kb = parse_kb_value(rest);
        }

        if total_kb.is_some() && available_kb.is_some() {
            break;
        }
    }

    match (total_kb, available_kb) {
        (Some(total), Some(available)) => Ok(MemoryInfo {
            total_kb: total,
            available_kb: available,
        }),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Failed to parse MemTotal or MemAvailable from /proc/meminfo",
        )),
    }
}

// Extracts the numeric kb value from a /proc/meminfo line suffix.
fn parse_kb_value(raw: &str) -> Option<u64> {
    raw.split_whitespace().next()?.parse::<u64>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_meminfo() {
        let sample = "\
            MemTotal:       8000000 kB\n\
            MemFree:        2000000 kB\n\
            MemAvailable:   6000000 kB\n\
        ";

        let info = parse_meminfo(sample).expect("Should parse sample meminfo");
        assert_eq!(info.total_kb, 8_000_000);
        assert_eq!(info.available_kb, 6_000_000);
        assert_eq!(info.used_kb(), 2_000_000);
        assert_eq!(info.usage_percentage(), 25.0);
    }
}
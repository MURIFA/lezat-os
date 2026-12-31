use std::fs;
use std::io;

/// Represents basic system identity and runtime telemetry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemInfo {
    pub hostname: String,
    pub kernel: String,
    pub uptime_secs: u64,
}

impl SystemInfo {
    /// Returns uptime formatted as a human-readable string (e.g. "1d 02h 15m 08s").
    pub fn uptime_formatted(&self) -> String {
        format_uptime(self.uptime_secs)
    }
}

/// Reads hostname, kernel release, and uptime directly from Linux `/proc`.
pub fn read_system_info() -> io::Result<SystemInfo> {
    let hostname = fs::read_to_string("/proc/sys/kernel/hostname")?
        .trim()
        .to_string();

    let kernel = fs::read_to_string("/proc/sys/kernel/osrelease")?
        .trim()
        .to_string();

    let uptime_raw = fs::read_to_string("/proc/uptime")?;
    let uptime_secs = parse_uptime(&uptime_raw)?;

    Ok(SystemInfo {
        hostname,
        kernel,
        uptime_secs,
    })
}

/// Parses the first numeric field (total uptime in seconds) from `/proc/uptime`.
fn parse_uptime(content: &str) -> io::Result<u64> {
    let first_token = content.split_whitespace().next().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "Empty /proc/uptime content",
        )
    })?;

    let secs_f64 = first_token.parse::<f64>().map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid uptime number in /proc/uptime",
        )
    })?;

    if secs_f64 < 0.0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Negative uptime value in /proc/uptime",
        ));
    }

    Ok(secs_f64 as u64)
}

/// Formats a duration in seconds into a compact string (`Xd XXh XXm XXs`).
pub fn format_uptime(total_secs: u64) -> String {
    let days = total_secs / 86_400;
    let hours = (total_secs % 86_400) / 3_600;
    let minutes = (total_secs % 3_600) / 60;
    let seconds = total_secs % 60;

    if days > 0 {
        format!("{}d {:02}h {:02}m {:02}s", days, hours, minutes, seconds)
    } else if hours > 0 {
        format!("{}h {:02}m {:02}s", hours, minutes, seconds)
    } else {
        format!("{}m {:02}s", minutes, seconds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_uptime() {
        let sample = "12345.67 45678.90\n";
        let secs = parse_uptime(sample).expect("should parse sample /proc/uptime");
        assert_eq!(secs, 12_345);
    }

    #[test]
    fn formats_uptime_correctly() {
        assert_eq!(format_uptime(125), "2m 05s");
        assert_eq!(format_uptime(3_665), "1h 01m 05s");
        assert_eq!(format_uptime(90_061), "1d 01h 01m 01s");
    }
}
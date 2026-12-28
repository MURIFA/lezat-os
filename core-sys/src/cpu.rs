use std::fs;
use std::io;
use std::thread;
use std::time::Duration;

/// Represents a raw snapshot of aggregate CPU ticks from `/proc/stat`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuTimes {
    pub user: u64,
    pub nice: u64,
    pub system: u64,
    pub idle: u64,
    pub iowait: u64,
    pub irq: u64,
    pub softirq: u64,
    pub steal: u64,
}

impl CpuTimes {
    /// Returns total idle ticks (`idle` + `iowait`).
    pub fn idle_total(&self) -> u64 {
        self.idle.saturating_add(self.iowait)
    }

    /// Returns total active (non-idle) ticks.
    pub fn active_total(&self) -> u64 {
        self.user
            .saturating_add(self.nice)
            .saturating_add(self.system)
            .saturating_add(self.irq)
            .saturating_add(self.softirq)
            .saturating_add(self.steal)
    }

    /// Returns total CPU ticks across all states.
    pub fn total(&self) -> u64 {
        self.idle_total().saturating_add(self.active_total())
    }
}

/// Calculates CPU usage percentage (0.0 - 100.0) between two snapshots.
pub fn calculate_cpu_usage(prev: CpuTimes, curr: CpuTimes) -> f64 {
    let total_delta = curr.total().saturating_sub(prev.total());
    if total_delta == 0 {
        return 0.0;
    }

    let idle_delta = curr.idle_total().saturating_sub(prev.idle_total());
    let active_delta = total_delta.saturating_sub(idle_delta);

    (active_delta as f64 / total_delta as f64) * 100.0
}

/// Reads a single aggregate CPU tick snapshot from Linux `/proc/stat`.
pub fn read_cpu_times() -> io::Result<CpuTimes> {
    let content = fs::read_to_string("/proc/stat")?;
    parse_proc_stat(&content)
}

/// Measures live CPU usage percentage over the given sampling duration.
pub fn read_cpu_usage(sample_duration: Duration) -> io::Result<f64> {
    let first = read_cpu_times()?;
    thread::sleep(sample_duration);
    let second = read_cpu_times()?;

    Ok(calculate_cpu_usage(first, second))
}

/// Parses the aggregate `cpu ` line from `/proc/stat` into a `CpuTimes` struct.
fn parse_proc_stat(content: &str) -> io::Result<CpuTimes> {
    let cpu_line = content
        .lines()
        .find(|line| line.starts_with("cpu "))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "Missing aggregate 'cpu ' line in /proc/stat",
            )
        })?;

    let values: Vec<u64> = cpu_line
        .split_whitespace()
        .skip(1) // Skip the "cpu" label
        .filter_map(|v| v.parse::<u64>().ok())
        .collect();

    if values.len() < 4 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Not enough CPU fields in /proc/stat",
        ));
    }

    Ok(CpuTimes {
        user: values[0],
        nice: values[1],
        system: values[2],
        idle: values[3],
        iowait: values.get(4).copied().unwrap_or(0),
        irq: values.get(5).copied().unwrap_or(0),
        softirq: values.get(6).copied().unwrap_or(0),
        steal: values.get(7).copied().unwrap_or(0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_proc_stat() {
        let sample = "\
cpu  100 20 30 400 50 10 5 0 0 0
cpu0 50 10 15 200 25 5 2 0 0 0
";
        let times = parse_proc_stat(sample).expect("should parse sample /proc/stat");
        assert_eq!(times.user, 100);
        assert_eq!(times.idle_total(), 450);
        assert_eq!(times.active_total(), 165);
        assert_eq!(times.total(), 615);
    }

    #[test]
    fn calculates_cpu_usage_delta() {
        let prev = CpuTimes {
            user: 100,
            nice: 0,
            system: 0,
            idle: 300,
            iowait: 0,
            irq: 0,
            softirq: 0,
            steal: 0,
        };
        let curr = CpuTimes {
            user: 125,
            nice: 0,
            system: 0,
            idle: 375,
            iowait: 0,
            irq: 0,
            softirq: 0,
            steal: 0,
        };

        assert_eq!(calculate_cpu_usage(prev, curr), 25.0);
    }
}
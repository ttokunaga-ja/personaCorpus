use anyhow::{Context, Result};
use std::{fs, path::Path};

const MIB: u64 = 1024 * 1024;

pub fn setting(root: &Path, name: &str) -> Result<Option<u64>> {
    let path = root.join("scratch/autopilot").join(name);
    match fs::read_to_string(&path) {
        Ok(value) => Ok(Some(
            value
                .trim()
                .parse()
                .with_context(|| path.display().to_string())?,
        )),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

fn memory() -> Option<(u64, u64)> {
    let info = fs::read_to_string("/proc/meminfo").ok()?;
    let kib = |name: &str| {
        info.lines().find_map(|line| {
            line.strip_prefix(name)?
                .split_whitespace()
                .next()?
                .parse::<u64>()
                .ok()
        })
    };
    let mut total = kib("MemTotal:")? * 1024;
    let mut available = kib("MemAvailable:")? * 1024;
    // A parent cgroup can be tighter than the process's own limit.
    let base = Path::new("/sys/fs/cgroup");
    let group = fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
    let relative = group
        .lines()
        .find_map(|s| s.strip_prefix("0::/"))
        .unwrap_or("");
    for dir in base
        .join(relative)
        .ancestors()
        .take_while(|p| p.starts_with(base))
    {
        let bytes = |name: &str| {
            fs::read_to_string(dir.join(name))
                .ok()?
                .trim()
                .parse::<u64>()
                .ok()
        };
        if let (Some(max), Some(used)) = (bytes("memory.max"), bytes("memory.current")) {
            total = total.min(max);
            available = available.min(max.saturating_sub(used));
        }
    }
    Some((total, available))
}

pub struct Memory {
    pub available: Option<u64>,
    pub reserve: u64,
}

impl Memory {
    pub fn read(root: &Path) -> Result<Self> {
        let sample = memory();
        let reserve = setting(root, "min-memory-mib")?
            .unwrap_or_else(|| sample.map_or(0, |(total, _)| total / 20 / MIB));
        Ok(Self {
            available: sample.map(|(_, free)| free / MIB),
            reserve,
        })
    }

    pub fn blocked(&self) -> bool {
        self.reserve > 0 && self.available.is_none_or(|free| free < self.reserve)
    }
}

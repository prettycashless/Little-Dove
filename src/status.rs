use std::time::Duration;

pub struct SystemStatus {
    pub uptime: String,
    pub load_1m: f64,
    pub load_5m: f64,
    pub load_15m: f64,
    pub memory: Option<MemoryStatus>,
    pub disk: Option<DiskStatus>,
}

pub struct MemoryStatus {
    pub used_mb: u64,
    pub total_mb: u64,
}

pub struct DiskStatus {
    pub used_gb: f64,
    pub total_gb: f64,
}

#[repr(C)]
struct StatVfs {
    f_bsize: u64,
    f_frsize: u64,
    f_blocks: u64,
    f_bfree: u64,
    f_bavail: u64,
    f_files: u64,
    f_ffree: u64,
    f_favail: u64,
    f_fsid: u64,
    f_flag: u64,
    f_namemax: u64,
    f_spare: [u32; 6],
}

#[repr(C)]
struct Timespec {
    tv_sec: i64,
    tv_nsec: i64,
}

extern "C" {
    fn statvfs(path: *const u8, buf: *mut StatVfs) -> i32;
    fn clock_gettime(clock_id: i32, ts: *mut Timespec) -> i32;
}

const CLOCK_BOOTTIME: i32 = 7;

impl SystemStatus {
    pub fn gather() -> Self {
        let (load_1m, load_5m, load_15m) = read_load();
        Self {
            uptime: read_uptime(),
            load_1m,
            load_5m,
            load_15m,
            memory: read_memory(),
            disk: read_disk(),
        }
    }
}

fn read_uptime() -> String {
    let mut ts = Timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: ts points to valid, writable memory.
    let ok = unsafe { clock_gettime(CLOCK_BOOTTIME, &mut ts) } == 0;
    if !ok || ts.tv_sec <= 0 {
        return "unknown".into();
    }
    let secs = ts.tv_sec as u64;

    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let minutes = (secs % 3_600) / 60;

    if days > 0 {
        format!("{days}d {hours}h {minutes}m")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else {
        format!("{minutes}m")
    }
}

fn read_load() -> (f64, f64, f64) {
    let Ok(raw) = std::fs::read_to_string("/proc/loadavg") else {
        return (0.0, 0.0, 0.0);
    };
    let mut parts = raw.split_whitespace();
    let parse = |value: Option<&str>| value.and_then(|v| v.parse().ok()).unwrap_or(0.0);
    (parse(parts.next()), parse(parts.next()), parse(parts.next()))
}

fn read_memory() -> Option<MemoryStatus> {
    let raw = std::fs::read_to_string("/proc/meminfo").ok()?;
    let mut total_kb = 0u64;
    let mut available_kb = 0u64;

    for line in raw.lines() {
        let mut parts = line.split_whitespace();
        match (parts.next(), parts.next()) {
            (Some("MemTotal:"), Some(value)) => total_kb = value.parse().unwrap_or(0),
            (Some("MemAvailable:"), Some(value)) => available_kb = value.parse().unwrap_or(0),
            _ => {}
        }
    }

    if total_kb == 0 {
        return None;
    }

    Some(MemoryStatus {
        used_mb: (total_kb.saturating_sub(available_kb)) / 1024,
        total_mb: total_kb / 1024,
    })
}

fn read_disk() -> Option<DiskStatus> {
    let mut buf = std::mem::MaybeUninit::<StatVfs>::zeroed();
    let path = b"/\0";
    // SAFETY: path is a valid null-terminated string and buf points to
    // enough writable memory for the kernel to fill in.
    let rc = unsafe { statvfs(path.as_ptr(), buf.as_mut_ptr()) };
    if rc != 0 {
        return None;
    }
    let stats = unsafe { buf.assume_init() };

    let block = if stats.f_frsize > 0 { stats.f_frsize } else { stats.f_bsize } as f64;
    let total = stats.f_blocks as f64 * block;
    let free = stats.f_bavail as f64 * block;

    Some(DiskStatus {
        used_gb: (total - free) / 1e9,
        total_gb: total / 1e9,
    })
}


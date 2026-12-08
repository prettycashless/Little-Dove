use std::{
    collections::HashMap,
    net::IpAddr,
    sync::Mutex,
    time::{Duration, Instant},
};

const MAX_FAILURES: u32 = 5;
const BLOCK_TIME: Duration = Duration::from_secs(5 * 60);
const FORGET_AFTER: Duration = Duration::from_secs(60 * 60);

struct Entry {
    failures: u32,
    blocked_until: Option<Instant>,
    last_seen: Instant,
}

/// Small per-address throttle for the login form, so the single account
/// is not open to endless guessing.
pub struct LoginLimiter {
    inner: Mutex<HashMap<IpAddr, Entry>>,
}

impl LoginLimiter {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(HashMap::new()),
        }
    }

    /// How much longer this address is blocked, if it is blocked at all.
    pub fn blocked_for(&self, ip: IpAddr) -> Option<Duration> {
        let mut entries = self.inner.lock().unwrap();
        entries.retain(|_, entry| entry.last_seen.elapsed() < FORGET_AFTER);

        let entry = entries.get_mut(&ip)?;
        entry.last_seen = Instant::now();

        match entry.blocked_until {
            Some(until) if until > Instant::now() => Some(until - Instant::now()),
            _ => None,
        }
    }

    pub fn record_failure(&self, ip: IpAddr) {
        let mut entries = self.inner.lock().unwrap();
        let entry = entries.entry(ip).or_insert_with(|| Entry {
            failures: 0,
            blocked_until: None,
            last_seen: Instant::now(),
        });

        entry.failures += 1;
        entry.last_seen = Instant::now();

        if entry.failures >= MAX_FAILURES {
            entry.failures = 0;
            entry.blocked_until = Some(Instant::now() + BLOCK_TIME);
        }
    }

    pub fn record_success(&self, ip: IpAddr) {
        self.inner.lock().unwrap().remove(&ip);
    }
}

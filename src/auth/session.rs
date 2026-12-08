use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use rand::{distributions::Alphanumeric, Rng};

pub const SESSION_COOKIE: &str = "ld_session";

/// In-memory session store. Sessions do not survive a restart, which is a
/// fine trade for a single-user server and keeps things simple.
pub struct SessionStore {
    inner: Mutex<HashMap<String, Instant>>,
    ttl: Duration,
}

impl SessionStore {
    pub fn new(ttl: Duration) -> Self {
        Self {
            inner: Mutex::new(HashMap::new()),
            ttl,
        }
    }

    pub fn create(&self) -> String {
        let token: String = rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(48)
            .map(char::from)
            .collect();

        let mut sessions = self.inner.lock().unwrap();
        prune(&mut sessions);
        sessions.insert(token.clone(), Instant::now() + self.ttl);
        token
    }

    pub fn is_valid(&self, token: &str) -> bool {
        let mut sessions = self.inner.lock().unwrap();
        prune(&mut sessions);
        sessions.contains_key(token)
    }

    pub fn remove(&self, token: &str) {
        self.inner.lock().unwrap().remove(token);
    }
}

fn prune(sessions: &mut HashMap<String, Instant>) {
    let now = Instant::now();
    sessions.retain(|_, expires| *expires > now);
}

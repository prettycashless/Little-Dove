use std::{env, path::PathBuf, time::Duration};

#[derive(Clone)]
pub struct Config {
    pub bind: String,
    pub master_name: String,
    pub password: String,
    pub static_dir: String,
    pub session_ttl: Duration,
    pub secure_cookies: bool,
    pub db_path: PathBuf,
}

fn var(key: &str, default: &str) -> String {
    env::var(key)
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default.to_string())
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            bind: var("LD_BIND", "0.0.0.0:8080"),
            master_name: var("LD_MASTER_NAME", "dovemelody"),
            password: var("LD_PASSWORD", "dvsboard"),
            static_dir: var("LD_STATIC_DIR", "static"),
            session_ttl: Duration::from_secs(
                var("LD_SESSION_TTL_HOURS", "12")
                    .parse::<u64>()
                    .unwrap_or(12)
                    * 3600,
            ),
            secure_cookies: var("LD_SECURE_COOKIES", "0") == "1",
            db_path: PathBuf::from(var("LD_DB_PATH", "data/little-dove.db")),
        }
    }
}

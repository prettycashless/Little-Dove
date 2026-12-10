use std::{sync::Arc, time::Instant};

use crate::{
    auth::{credentials::Credentials, rate_limit::LoginLimiter, session::SessionStore},
    config::Config,
    db::Db,
    templates::Templates,
};

pub struct AppState {
    pub config: Config,
    pub credentials: Credentials,
    pub sessions: SessionStore,
    pub limiter: LoginLimiter,
    pub templates: Templates,
    pub db: Db,
    pub started: Instant,
}

pub type SharedState = Arc<AppState>;

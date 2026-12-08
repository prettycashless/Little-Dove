use std::sync::Arc;

use crate::{
    auth::{credentials::Credentials, rate_limit::LoginLimiter, session::SessionStore},
    config::Config,
    templates::Templates,
};

pub struct AppState {
    pub config: Config,
    pub credentials: Credentials,
    pub sessions: SessionStore,
    pub limiter: LoginLimiter,
    pub templates: Templates,
}

pub type SharedState = Arc<AppState>;

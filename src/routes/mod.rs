use axum::{
    middleware as axum_middleware,
    routing::{get, post},
    Router,
};
use tower_http::services::ServeDir;

use crate::{
    middleware::require_auth,
    routes::{
        backup::download_backup,
        home::{home_page, quotes_page, status_page},
        login::{login_form, login_submit, logout},
        quotes::{add_quote, delete_quote},
    },
    state::SharedState,
};

pub mod backup;
pub mod home;
pub mod login;
pub mod quotes;

pub fn router(state: SharedState) -> Router {
    let static_dir = state.config.static_dir.clone();

    let protected = Router::new()
        .route("/", get(home_page))
        .route("/quotes", get(quotes_page).post(add_quote))
        .route("/quotes/{id}/delete", post(delete_quote))
        .route("/status", get(status_page))
        .route("/backup", get(download_backup))
        .route_layer(axum_middleware::from_fn_with_state(
            state.clone(),
            require_auth,
        ));

    Router::new()
        .merge(protected)
        .route("/login", get(login_form).post(login_submit))
        .route("/logout", post(logout))
        .route("/healthz", get(|| async { "ok" }))
        .nest_service("/static", ServeDir::new(static_dir))
        .fallback(|| async { (axum::http::StatusCode::NOT_FOUND, "Not here.") })
        .with_state(state)
}

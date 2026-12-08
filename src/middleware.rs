use axum::{
    extract::{Request, State},
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::cookie::CookieJar;

use crate::{auth::session::SESSION_COOKIE, state::SharedState};

/// Lets a request through only when it carries a live session cookie.
pub async fn require_auth(
    State(state): State<SharedState>,
    jar: CookieJar,
    request: Request,
    next: Next,
) -> Response {
    let signed_in = jar
        .get(SESSION_COOKIE)
        .map(|cookie| state.sessions.is_valid(cookie.value()))
        .unwrap_or(false);

    if signed_in {
        next.run(request).await
    } else {
        Redirect::to("/login").into_response()
    }
}

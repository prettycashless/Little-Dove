use axum::{
    extract::{ConnectInfo, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
    Form,
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use serde::Deserialize;

use crate::{auth::session::SESSION_COOKIE, state::SharedState};

#[derive(Deserialize)]
pub struct LoginForm {
    name: String,
    password: String,
}

pub async fn login_form(jar: CookieJar, State(state): State<SharedState>) -> Response {
    let already_in = jar
        .get(SESSION_COOKIE)
        .map(|cookie| state.sessions.is_valid(cookie.value()))
        .unwrap_or(false);

    if already_in {
        return Redirect::to("/").into_response();
    }

    Html(state.templates.render_login(None, "")).into_response()
}

pub async fn login_submit(
    State(state): State<SharedState>,
    ConnectInfo(addr): ConnectInfo<std::net::SocketAddr>,
    jar: CookieJar,
    Form(form): Form<LoginForm>,
) -> Response {
    let ip = addr.ip();

    if let Some(wait) = state.limiter.blocked_for(ip) {
        let minutes = wait.as_secs() / 60 + 1;
        let message = format!("Too many tries. Try again in about {minutes} minute(s).");
        return (
            StatusCode::TOO_MANY_REQUESTS,
            Html(state.templates.render_login(Some(&message), &form.name)),
        )
            .into_response();
    }

    if !state.credentials.verify(&form.name, &form.password) {
        state.limiter.record_failure(ip);
        return (
            StatusCode::UNAUTHORIZED,
            Html(
                state
                    .templates
                    .render_login(Some("That name and password don't match."), &form.name),
            ),
        )
            .into_response();
    }

    state.limiter.record_success(ip);
    let token = state.sessions.create();

    let mut cookie = Cookie::build((SESSION_COOKIE, token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .build();
    if state.config.secure_cookies {
        cookie.set_secure(true);
    }

    (jar.add(cookie), Redirect::to("/")).into_response()
}

pub async fn logout(State(state): State<SharedState>, jar: CookieJar) -> Response {
    if let Some(cookie) = jar.get(SESSION_COOKIE) {
        state.sessions.remove(cookie.value());
    }

    (jar.remove(Cookie::from(SESSION_COOKIE)), Redirect::to("/login")).into_response()
}

use axum::{
    extract::State,
    http::{header, HeaderValue},
    response::{IntoResponse, Response},
};
use axum_extra::extract::cookie::CookieJar;

use crate::{auth::session::SESSION_COOKIE, backup::backup_archive, state::SharedState};

/// Streams the whole site - database included - as dove-whisper.zip.
pub async fn download_backup(State(state): State<SharedState>, jar: CookieJar) -> Response {
    // Belt and braces: the route is already behind the auth middleware.
    let signed_in = jar
        .get(SESSION_COOKIE)
        .map(|cookie| state.sessions.is_valid(cookie.value()))
        .unwrap_or(false);
    if !signed_in {
        return axum::response::Redirect::to("/login").into_response();
    }

    let db_path = state.config.db_path.clone();
    let archive = match tokio::task::spawn_blocking(move || backup_archive(&db_path)).await {
        Ok(Ok(path)) => path,
        Ok(Err(err)) => {
            tracing::error!("backup failed: {err:#}");
            return (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Could not build the backup.").into_response();
        }
        Err(err) => {
            tracing::error!("backup task failed: {err}");
            return (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Could not build the backup.").into_response();
        }
    };

    let bytes = match tokio::fs::read(&archive).await {
        Ok(bytes) => bytes,
        Err(err) => {
            tracing::error!("could not read backup archive: {err}");
            return (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Could not build the backup.").into_response();
        }
    };
    let _ = tokio::fs::remove_file(&archive).await;

    let mut response = bytes.into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/zip"),
    );
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"dove-whisper.zip\""),
    );
    response
}

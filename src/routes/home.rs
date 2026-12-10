use axum::{extract::State, response::Html};

use crate::{
    state::SharedState,
    status::SystemStatus,
    templates::{Home, StatusCorner},
};

pub async fn home_page(State(state): State<SharedState>) -> Html<String> {
    let greeting = state.db.quote_of_the_day().ok().flatten();

    Html(state.templates.render_home(Home {
        greeting: greeting.as_ref().map(|q| q.text.clone()).unwrap_or_default(),
        greeting_source: greeting
            .as_ref()
            .map(|q| q.source.clone())
            .unwrap_or_default(),
    }))
}

pub async fn quotes_page(State(state): State<SharedState>) -> Html<String> {
    let quotes = state.db.all_quotes().unwrap_or_default();
    Html(state.templates.render_quotes(quotes))
}

pub async fn status_page(State(state): State<SharedState>) -> Html<String> {
    let status = SystemStatus::gather();

    Html(state.templates.render_status(StatusCorner {
        uptime: status.uptime,
        load_1m: format!("{:.2}", status.load_1m),
        load_5m: format!("{:.2}", status.load_5m),
        load_15m: format!("{:.2}", status.load_15m),
        memory: status
            .memory
            .as_ref()
            .map(|m| format!("{} / {} MB", m.used_mb, m.total_mb)),
        disk: status
            .disk
            .as_ref()
            .map(|d| format!("{:.1} / {:.1} GB", d.used_gb, d.total_gb)),
        server_age: format!("{}s", state.started.elapsed().as_secs()),
    }))
}

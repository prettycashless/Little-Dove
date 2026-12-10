use axum::{extract::State, response::Html};

use crate::{
    state::SharedState,
    status::SystemStatus,
    templates::{Dashboard, StatusCorner},
};

pub async fn home_page(State(state): State<SharedState>) -> Html<String> {
    let quotes = state.db.all_quotes().unwrap_or_default();
    let greeting = state.db.quote_of_the_day().ok().flatten();
    let status = SystemStatus::gather();

    let status_corner = StatusCorner {
        uptime: status.uptime.clone(),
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
    };

    Html(state.templates.render_dashboard(Dashboard {
        greeting: greeting
            .as_ref()
            .map(|q| q.text.clone())
            .unwrap_or_default(),
        greeting_source: greeting
            .as_ref()
            .map(|q| q.source.clone())
            .unwrap_or_default(),
        quotes,
        status: status_corner,
    }))
}

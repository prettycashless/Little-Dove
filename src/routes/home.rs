use axum::{extract::State, response::Html};

use crate::state::SharedState;

pub async fn home_page(State(state): State<SharedState>) -> Html<String> {
    Html(state.templates.render_dove())
}

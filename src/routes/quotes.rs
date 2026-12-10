use axum::{
    extract::{Path, State},
    response::Redirect,
    Form,
};
use anyhow::Result;
use rusqlite::params;
use serde::Deserialize;

use crate::{db::Db, state::SharedState};

#[derive(Deserialize)]
pub struct NewQuote {
    text: String,
    #[serde(default)]
    source: String,
}

pub async fn add_quote(State(state): State<SharedState>, Form(form): Form<NewQuote>) -> Redirect {
    let text = form.text.trim();
    if !text.is_empty() {
        if let Err(err) = state.db.add_quote(text, form.source.trim()) {
            tracing::error!("could not save quote: {err:#}");
        }
    }
    Redirect::to("/")
}

pub async fn delete_quote(State(state): State<SharedState>, Path(id): Path<i64>) -> Redirect {
    if let Err(err) = state.db.delete_quote(id) {
        tracing::error!("could not delete quote: {err:#}");
    }
    Redirect::to("/")
}

#[derive(Clone, serde::Serialize)]
pub struct Quote {
    pub id: i64,
    pub text: String,
    pub source: String,
}

impl Db {
    pub fn add_quote(&self, text: &str, source: &str) -> Result<()> {
        self.with(|conn| {
            conn.execute(
                "INSERT INTO quotes (text, source) VALUES (?1, ?2)",
                params![text, source],
            )?;
            Ok(())
        })
    }

    pub fn delete_quote(&self, id: i64) -> Result<()> {
        self.with(|conn| {
            conn.execute("DELETE FROM quotes WHERE id = ?1", params![id])?;
            Ok(())
        })
    }

    pub fn all_quotes(&self) -> Result<Vec<Quote>> {
        self.with(|conn| {
            let mut statement =
                conn.prepare("SELECT id, text, source FROM quotes ORDER BY id DESC")?;
            let rows = statement.query_map([], |row| {
                Ok(Quote {
                    id: row.get(0)?,
                    text: row.get(1)?,
                    source: row.get(2)?,
                })
            })?;
            Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
        })
    }

    /// The quote that greets you today. Picks by day number so it stays
    /// the same all day and rotates on its own.
    pub fn quote_of_the_day(&self) -> Result<Option<Quote>> {
        let quotes = self.all_quotes()?;
        if quotes.is_empty() {
            return Ok(None);
        }
        let day = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() / 86_400)
            .unwrap_or(0);
        let index = (day as usize) % quotes.len();
        Ok(Some(quotes[index].clone()))
    }
}

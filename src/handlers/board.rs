use axum::extract::State;
use axum::Json;
use sqlx::{query, PgPool};

use crate::models::boards::CreateBoard;

pub async fn create_board(
    State(pool): State<PgPool>,
    Json(payload): Json<CreateBoard>,
) -> &'static str {
    sqlx::query("INSERT INTO boards (slug, name) VALUES ($1, $2)")
        .bind(&payload.slug)
        .bind(&payload.name)
        .execute(&pool)
        .await
        .unwrap();
    "board created"
}

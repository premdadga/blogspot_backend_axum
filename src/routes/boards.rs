use crate::handlers::board::create_board;
use axum::{routing::post, Router};
use sqlx::PgPool;

pub fn router() -> Router<PgPool> {
    Router::new().route("/boards", post(create_board))
}

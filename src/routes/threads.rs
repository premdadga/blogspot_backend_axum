use crate::handlers::thread::*;
use axum::{
    routing::{get, post},
    Router,
};
use sqlx::PgPool;

pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/boards/{board_id}/threads", get(list_threads))
        .route("/threads/{thread_id}", get(get_thread))
        .route("/boards/{board_id}/threads", post(create_thread))
}

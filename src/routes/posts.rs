use crate::handlers::post::{create_post, get_replies};
use axum::{routing::post, Router};
use sqlx::PgPool;

pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/boards/{thread_id}/post", post(create_post))
        .route(
            "/boards/{thread_id}/replies",
            axum::routing::get(get_replies),
        )
}

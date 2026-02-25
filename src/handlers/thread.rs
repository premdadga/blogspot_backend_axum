use crate::models::{
    posts::Post,
    threads::{CreateThread, ThreadSummary},
};
use axum::{
    extract::{Path, State},
    Json,
};
use sqlx::{query_as, PgPool};

pub async fn list_threads(
    State(pool): State<PgPool>,
    Path(board_id): Path<i32>,
) -> Json<Vec<ThreadSummary>> {
    let threads = sqlx::query_as!(
        ThreadSummary,
        r#"
        SELECT
            t.id as thread_id,
            t.created_at,
            p.content as op_content,
            t.bumped_at
        FROM threads t
        JOIN posts p ON p.thread_id = t.id
        WHERE t.board_id = $1
          AND p.is_op = true
        ORDER BY t.bumped_at DESC
        "#,
        board_id
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    Json(threads)
}

pub async fn get_thread(State(pool): State<PgPool>, Path(thread_id): Path<i32>) -> Json<Vec<Post>> {
    let posts = sqlx::query_as!(
        Post,
        r#"
        SELECT
            id,
            thread_id,
            content,
            is_op,
            created_at
        FROM posts
        WHERE thread_id = $1
        ORDER BY created_at ASC
        "#,
        thread_id
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    Json(posts)
}

pub async fn create_thread(
    State(pool): State<PgPool>,
    Path(board_id): Path<i32>,
    Json(payload): Json<CreateThread>,
) -> &'static str {
    let thread = sqlx::query!(
        r#"
        INSERT INTO threads (board_id)
        VALUES ($1)
        RETURNING id
        "#,
        board_id
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    let thread_id = thread.id;

    sqlx::query("INSERT INTO posts (thread_id,content,is_op) VALUES ($1,$2, true)")
        .bind(thread_id)
        .bind(&payload.content)
        .execute(&pool)
        .await
        .unwrap();
    "post created"
}

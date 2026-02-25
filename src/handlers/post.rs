use axum::{
    extract::{Path, State},
    Json,
};
use sqlx::{PgPool, Postgres, Transaction};

use crate::models::posts::{CreatePost, Post};

pub async fn create_post(
    State(pool): State<PgPool>,
    Path(thread_id): Path<i32>,
    Json(payload): Json<CreatePost>,
) -> &'static str {
    let mut tx = pool.begin().await.unwrap();

    // Lock the thread row
    let thread = sqlx::query!(
        r#"
        SELECT bumped_at
        FROM threads
        WHERE id = $1
        FOR UPDATE
        "#,
        thread_id
    )
    .fetch_one(&mut *tx)
    .await
    .unwrap();

    sqlx::query!(
        r#"
        INSERT INTO posts (thread_id, content, is_op)
        VALUES ($1, $2, false)
        "#,
        thread_id,
        payload.content
    )
    .execute(&mut *tx)
    .await
    .unwrap();

    sqlx::query!(
        r#"
        UPDATE threads
        SET bumped_at = NOW()
        WHERE id = $1
        "#,
        thread_id
    )
    .execute(&mut *tx)
    .await
    .unwrap();

    tx.commit().await.unwrap();
    "ok"
}

pub async fn get_replies(
    State(pool): State<PgPool>,
    Path(thread_id): Path<i32>,
) -> Json<Vec<Post>> {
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

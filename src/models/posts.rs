use chrono::DateTime;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct Post {
    pub id: i32,
    pub thread_id: i32,
    pub content: String,
    pub is_op: bool,
    pub created_at: DateTime<chrono::Utc>,
}

#[derive(Deserialize)]
pub struct CreatePost {
    pub content: String,
}

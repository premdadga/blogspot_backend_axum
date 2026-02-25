use chrono::DateTime;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct CreateThread {
    pub content: String,
}

#[derive(Deserialize, Serialize)]
pub struct ThreadSummary {
    pub thread_id: i32,
    pub created_at: DateTime<chrono::Utc>,
    pub bumped_at: DateTime<chrono::Utc>,
    pub op_content: String,
}

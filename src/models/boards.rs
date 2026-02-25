use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct CreateBoard {
    pub slug: String,
    pub name: String,
}

// 在这里定义所有的数据库模型

use serde::{Deserialize, Serialize};
use sqlx::types::time::OffsetDateTime;
use utoipa::ToSchema;

#[derive(Debug, ToSchema, Serialize, Deserialize)]
pub struct MessageDBModel {
    pub id: i32,
    pub username: String,
    pub content: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

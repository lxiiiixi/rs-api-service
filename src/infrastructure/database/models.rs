// 在这里定义所有的数据库模型

use sqlx::types::time::OffsetDateTime;

pub struct Message {
    pub id: i32,
    pub username: String,
    pub content: String,
    pub created_at: OffsetDateTime,
}

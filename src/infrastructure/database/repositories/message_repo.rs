use sqlx::{Pool, Postgres};

use crate::infrastructure::database::Message;

pub struct MessageRepository;

impl MessageRepository {
    pub async fn find_all(pool: &Pool<Postgres>) -> sqlx::Result<Vec<Message>> {
        sqlx::query_as!(
            Message,
            "SELECT id, username, content, created_at FROM messages"
        )
        .fetch_all(pool)
        .await
    }

    pub async fn create(pool: &Pool<Postgres>, content: &str) -> sqlx::Result<Message> {
        sqlx::query_as!(
            Message,
            r#"
            INSERT INTO messages (content)
            VALUES ($1)
            RETURNING id, username, content, created_at
            "#,
            content
        )
        .fetch_one(pool)
        .await
    }
}

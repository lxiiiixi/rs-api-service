use sqlx::{Pool, Postgres};

use crate::infrastructure::database::MessageDBModel;

pub struct MessageRepository;

impl MessageRepository {
    pub async fn find_all(pool: &Pool<Postgres>) -> sqlx::Result<Vec<MessageDBModel>> {
        sqlx::query_as!(
            MessageDBModel,
            "SELECT id, username, content, created_at FROM messages"
        )
        .fetch_all(pool)
        .await
    }

    pub async fn create(
        pool: &Pool<Postgres>,
        username: &str,
        content: &str,
    ) -> sqlx::Result<MessageDBModel> {
        sqlx::query_as!(
            MessageDBModel,
            r#"
            INSERT INTO messages (username, content)
            VALUES ($1, $2)
            RETURNING id, username, content, created_at
            "#,
            username,
            content
        )
        .fetch_one(pool)
        .await
    }
}

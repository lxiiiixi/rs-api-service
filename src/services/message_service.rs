use crate::{
    app::{AppState, error::ErrorCode},
    infrastructure::database::{MessageDBModel, message_repo::MessageRepository},
};

pub struct MessageService;

impl MessageService {
    pub async fn list_messages(state: &AppState) -> Result<Vec<MessageDBModel>, ErrorCode> {
        let messages = MessageRepository::find_all(&state.db).await.map_err(|e| {
            tracing::error!("查询消息列表失败: {:?}", e);
            ErrorCode::DatabaseError
        })?;
        Ok(messages)
    }

    pub async fn create_message(
        state: &AppState,
        username: &str,
        content: &str,
    ) -> Result<MessageDBModel, ErrorCode> {
        let message = MessageRepository::create(&state.db, username, content)
            .await
            .map_err(|e| {
                tracing::error!("创建消息失败: {:?}", e);
                ErrorCode::DatabaseError
            })?;
        Ok(message)
    }
}

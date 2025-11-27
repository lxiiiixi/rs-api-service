use axum::{Json, extract::State};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{
    app::{ApiResponse, ApiResult, AppState},
    infrastructure::database::MessageDBModel,
    services::MessageService,
};

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateMessagePayload {
    #[schema(example = "John Doe")]
    pub username: String,
    #[schema(example = "Hello, world!")]
    pub content: String,
}

#[utoipa::path(
    get,
    path = "/messages/list",
    tags = ["Message"],
    responses(
        (status = 200, description = "Success", body = ApiResponse<Vec<MessageDBModel>>),
    ),
)]
pub async fn list_messages(State(state): State<AppState>) -> ApiResult<Vec<MessageDBModel>> {
    // let messages = MessageService::list_messages(state).await?;
    // // 对于 api 层来说，只有两种结果，要么成功返回数据，要么失败告诉一个错误信息
    // ApiResult::ok("success".to_string(), messages)
    match MessageService::list_messages(&state).await {
        Ok(messages) => ApiResult::ok("success".to_string(), messages),
        Err(error) => ApiResult::error(error, None),
    }
}

#[utoipa::path(
    post,
    path = "/messages/create",
    tags = ["Message"],
    responses(
        (status = 200, description = "Success", body = ApiResponse<MessageDBModel>),
    ),
)]
pub async fn create_message(
    State(state): State<AppState>,
    Json(payload): Json<CreateMessagePayload>,
) -> ApiResult<MessageDBModel> {
    match MessageService::create_message(&state, &payload.username, &payload.content).await {
        Ok(message) => ApiResult::ok("success".to_string(), message),
        Err(error) => ApiResult::error(error, None),
    }
}

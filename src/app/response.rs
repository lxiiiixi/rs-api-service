use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

use crate::app::error::ErrorCode;

// ===== ApiResponse 定义 =====
#[derive(Debug, Serialize, ToSchema)]
pub struct ApiResponse<T> {
    pub code: i32,
    pub message: String,
    pub data: Option<T>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(message: String, data: T) -> Self {
        Self {
            code: 200,
            message,
            data: Some(data),
        }
    }

    pub fn error(code: ErrorCode, data: Option<T>) -> Self {
        Self {
            code: code as i32,
            message: code.message().into(),
            data,
        }
    }
}

// ===== ApiResult 类型 =====
pub struct ApiResult<T>(ApiResponse<T>);

// ===== 为 ApiResult 实现 IntoResponse =====
impl<T: Serialize + Send + 'static> IntoResponse for ApiResult<T> {
    fn into_response(self) -> Response {
        // 所有响应都返回 200，错误通过 code 字段区分
        (StatusCode::OK, Json(self.0)).into_response()
    }
}

// ===== ApiResult 便捷方法 =====
impl<T: Serialize> ApiResult<T> {
    /// 返回 200 OK
    pub fn ok(message: String, data: T) -> ApiResult<T> {
        ApiResult(ApiResponse::success(message, data))
    }

    pub fn error(code: ErrorCode, data: Option<T>) -> ApiResult<T> {
        ApiResult(ApiResponse::error(code, data))
    }
}

// 定义所有的 HTTP 路由

use axum::{
    Router,
    routing::{get, post},
};

use crate::api;
use crate::app::AppState;

/// 创建应用的所有路由
pub fn create_routes() -> Router<AppState> {
    Router::new()
        .route("/health/check", get(api::health_check))
        .route("/health/error", get(api::check_error))
        .route("/messages/list", get(api::list_messages))
        .route("/messages/create", post(api::create_message))
}

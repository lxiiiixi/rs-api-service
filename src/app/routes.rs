// 定义所有的 HTTP 路由

use axum::{Router, routing::get};

use crate::api;
use crate::app::AppState;

/// 创建应用的所有路由
pub fn create_routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(api::health_check))
        .route("/error", get(api::health::check_error))
}

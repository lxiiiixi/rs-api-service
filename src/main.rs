mod api;
mod app;
mod config;
mod infrastructure;
mod prelude;
mod services;

use std::sync::Arc;

use tower_http::cors::CorsLayer;
use tracing_subscriber;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::api::HealthCheckResponse;
use crate::app::create_routes;
use crate::infrastructure::database::MessageDBModel;
use crate::infrastructure::{RedisConnection, init_db};
use crate::prelude::*;

#[tokio::main]
async fn main() {
    // 初始化日志
    tracing_subscriber::fmt::init();

    // 创建应用状态
    let app_state = AppState {
        db: Arc::new(init_db(&ENV_CONFIGS.database_url).await),
        redis: Arc::new(RedisConnection::new(&ENV_CONFIGS.redis_url).await),
    };

    // 创建路由
    let app = create_routes()
        .merge(SwaggerUi::new("/swagger-ui").url("/api-doc/openapi.json", ApiDoc::openapi()))
        .layer(CorsLayer::permissive())
        .with_state(app_state);

    // 启动服务器
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    tracing::info!("服务器启动成功: http://127.0.0.1:3000");
    tracing::info!("OpenAPI 文档: http://127.0.0.1:3000/api-doc/openapi.json");
    tracing::info!("Swagger 文档: http://127.0.0.1:3000/swagger-ui/");

    axum::serve(listener, app).await.unwrap();
}

#[derive(OpenApi)]
#[openapi(
    paths(crate::api::health::health_check, crate::api::health::check_error, crate::api::message::list_messages, crate::api::message::create_message),
    components(schemas(app::response::ApiResponse<HealthCheckResponse>, app::response::ApiResponse<MessageDBModel>)),
    tags(
        (name = "Health", description = "Health Check API"),
        (name = "Message", description = "Message API"),
    )
)]
struct ApiDoc;

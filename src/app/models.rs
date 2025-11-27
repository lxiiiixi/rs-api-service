use serde::Serialize;
use utoipa::ToSchema;

// ===== 响应结构体 =====
#[derive(Debug, Serialize, ToSchema)]
pub struct HealthCheckResponse {
    pub status: String,
    pub message: String,
}

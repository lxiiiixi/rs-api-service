use crate::app::{ApiResponse, ApiResult, error::ErrorCode, models::HealthCheckResponse};

#[utoipa::path(
    get,
    path = "/health",
    tags = ["Health"],
    responses(
        (status = 200, description = "服务器正常运行", body = ApiResponse<HealthCheckResponse>)
    )
)]
pub async fn health_check() -> ApiResult<HealthCheckResponse> {
    ApiResult::ok(
        "success".to_string(),
        HealthCheckResponse {
            status: "healthy".to_string(),
            message: "Server is running".to_string(),
        },
    )
}

// test error
#[utoipa::path(
    get,
    path = "/health/error",
    tags = ["Health"],
    responses(
        (status = 200, description = "测试错误", body = ApiResponse<HealthCheckResponse>)
    )
)]
pub async fn check_error() -> ApiResult<HealthCheckResponse> {
    ApiResult::error(
        ErrorCode::InvalidParam,
        HealthCheckResponse {
            status: "unhealthy".to_string(),
            message: "Server is not running".to_string(),
        },
    )
}

// 应用层：响应、错误、状态、路由、中间件等
pub mod error;
pub mod middleware;
pub mod models;
pub mod response;
pub mod routes;
pub mod state;

// 重新导出常用类型
pub use response::{ApiResponse, ApiResult};
pub use routes::create_routes;
pub use state::AppState;

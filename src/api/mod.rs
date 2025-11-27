// 控制器层，处理路由 handler，解析请求参数，调用服务层，返回响应

pub mod health;
pub mod message;

pub use health::*;
pub use message::*;

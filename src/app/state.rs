use std::sync::Arc;

use crate::infrastructure::{RedisConnection, database::DbPool};

// 定义全局状态
#[derive(Clone)]
pub struct AppState {
    pub db: Arc<DbPool>,
    pub redis: Arc<RedisConnection>,
}

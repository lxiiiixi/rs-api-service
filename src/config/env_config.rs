use std::sync::LazyLock;

use serde::Deserialize;

/// AppEnvConfig 用来承载从环境变量中读取到的配置
#[derive(Deserialize)]
pub struct AppEnvConfig {
    pub database_url: String,
    pub redis_url: String,
}

// LazyLock 默认第一次访问时自动初始化
pub static ENV_CONFIGS: LazyLock<AppEnvConfig> = LazyLock::new(|| {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let redis_url = std::env::var("REDIS_URL").expect("REDIS_URL must be set");

    tracing::info!(
        database_url = %database_url,
        redis_url = %redis_url,
        "加载环境变量成功"
    );

    AppEnvConfig {
        database_url,
        redis_url,
    }
});

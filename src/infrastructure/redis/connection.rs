use redis::{Client, aio::ConnectionManager};

pub struct RedisConnection {
    pub manager: ConnectionManager,
}

impl RedisConnection {
    pub async fn new(redis_url: &str) -> Self {
        let client = Client::open(redis_url).expect("Failed to create Redis client");
        let manager = ConnectionManager::new(client)
            .await
            .expect("Failed to create Redis connection manager");
        Self { manager }
    }
}

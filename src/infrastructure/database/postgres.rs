use sqlx::{Pool, Postgres};

pub type DbPool = Pool<Postgres>;

pub async fn init_db(database_url: &str) -> DbPool {
    // 创建连接池
    let pool = Pool::<Postgres>::connect(database_url)
        .await
        .expect("Failed to connect database");

    // 执行 migrations
    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("Failed to run database migrations");

    pool
}

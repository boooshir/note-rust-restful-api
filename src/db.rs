use sqlx::{PgPool, Pool, Postgres};

pub type DbPool = Pool<Postgres>;

pub async fn init_db(database_url: &str) -> Result<DbPool, sqlx::Error> {
    PgPool::connect(database_url).await
}

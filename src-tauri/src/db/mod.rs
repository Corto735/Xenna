pub mod context;
pub use context::ContextPaie;

use anyhow::Result;
use sqlx::SqlitePool;
use sqlx::sqlite::SqliteConnectOptions;
use std::path::Path;

pub async fn init_db(db_path: &Path) -> Result<SqlitePool> {
    let opts = SqliteConnectOptions::new()
        .filename(db_path)
        .create_if_missing(true)
        // Les octets supprimés sont écrasés, pas seulement marqués libres :
        // un coffre Aargo détruit ne survit pas dans les pages libres du fichier.
        .pragma("secure_delete", "ON");

    let pool = SqlitePool::connect_with(opts).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

use sqlx::SqlitePool;

pub async fn run_migrations(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS meliinda_sequences (
            id         TEXT PRIMARY KEY,
            label      TEXT,
            events     TEXT NOT NULL,   -- JSON blob : Vec<KeyEvent>
            created_at TEXT NOT NULL
        )
        "#,
    )
    .execute(pool)
    .await?;
    Ok(())
}

/// Durée de conservation d'une séquence, annoncée sur la page /confidentialite.
pub const CONSERVATION_JOURS: i64 = 90;

/// Efface les séquences enregistrées depuis plus de `CONSERVATION_JOURS`.
/// `julianday` lit l'horodatage RFC 3339 écrit par `record` (avec son décalage),
/// ce qu'une comparaison de chaînes ne ferait pas.
pub async fn purger(pool: &SqlitePool) -> Result<u64, sqlx::Error> {
    let r = sqlx::query(
        "DELETE FROM meliinda_sequences WHERE julianday(created_at) < julianday('now', ?)",
    )
    .bind(format!("-{CONSERVATION_JOURS} days"))
    .execute(pool)
    .await?;
    Ok(r.rows_affected())
}

pub mod routes;
pub use routes::quizz_router;

use sqlx::SqlitePool;

/// Durée de conservation des scores, suggestions et votes, annoncée sur la
/// page /confidentialite.
pub const CONSERVATION_JOURS: i64 = 90;

/// Efface ce que le quizz garde depuis plus de `CONSERVATION_JOURS` : scores
/// (le classement porte donc sur les 90 derniers jours), votes, suggestions non
/// retenues. Une suggestion approuvée par l'éditeur garde sa question, qui doit
/// encore être intégrée au quizz, mais perd le pseudonyme de son auteur.
pub async fn purger(pool: &SqlitePool) -> Result<u64, sqlx::Error> {
    let age = format!("-{CONSERVATION_JOURS} days");
    let mut tx = pool.begin().await?;
    let mut n = 0;
    for sql in [
        "DELETE FROM quizz_scores WHERE julianday(created_at) < julianday('now', ?1)",
        "DELETE FROM quizz_suggestion_votes WHERE julianday(created_at) < julianday('now', ?1)",
        "DELETE FROM quizz_suggestion_votes WHERE suggestion_id IN (
             SELECT id FROM quizz_suggestions
             WHERE admin_status <> 'approved' AND julianday(created_at) < julianday('now', ?1))",
        "DELETE FROM quizz_suggestions
             WHERE admin_status <> 'approved' AND julianday(created_at) < julianday('now', ?1)",
        "UPDATE quizz_suggestions SET pseudo = NULL
             WHERE admin_status = 'approved' AND pseudo IS NOT NULL
               AND julianday(created_at) < julianday('now', ?1)",
    ] {
        n += sqlx::query(sql).bind(&age).execute(&mut *tx).await?.rows_affected();
    }
    tx.commit().await?;
    Ok(n)
}

//! Purges à 90 jours annoncées sur /confidentialite : Meliinda et quizz.
//! Rejoue les vraies migrations sur une base jetable, insère des lignes de
//! 91 jours et d'un jour, vérifie que seules les premières disparaissent.

use std::path::PathBuf;
use sqlx::SqlitePool;
use xenna_paie_lib::db::init_db;

async fn base() -> (SqlitePool, PathBuf) {
    let path = std::env::temp_dir().join(format!("xenna_purge_{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let pool = init_db(&path).await.expect("migrations");
    meliinda::db::run_migrations(&pool).await.expect("meliinda");
    (pool, path)
}

async fn compte(pool: &SqlitePool, sql: &str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

#[tokio::test]
async fn purge_a_90_jours() {
    let (pool, path) = base().await;
    let vieux = "datetime('now', '-91 days')";
    let recent = "datetime('now', '-1 days')";

    // Meliinda écrit du RFC 3339 avec décalage (chrono::to_rfc3339).
    let rfc = |jours: i64| (chrono::Utc::now() - chrono::Duration::days(jours)).to_rfc3339();
    for (id, j) in [("a", 91), ("b", 1)] {
        sqlx::query("INSERT INTO meliinda_sequences (id, label, events, created_at) VALUES (?, NULL, '[]', ?)")
            .bind(id).bind(rfc(j)).execute(&pool).await.unwrap();
    }

    for (i, quand) in [(1, vieux), (2, recent)] {
        sqlx::query(&format!("INSERT INTO quizz_scores (id, pseudo, pays, score, total, created_at) VALUES ({i}, 'p', 'fr', 3, 5, {quand})"))
            .execute(&pool).await.unwrap();
    }
    // 1 : vieille, en attente → effacée avec son vote ; 2 : vieille, approuvée →
    // gardée sans pseudonyme ; 3 : récente → intacte.
    for (i, quand, statut) in [(1, vieux, "pending"), (2, vieux, "approved"), (3, recent, "pending")] {
        sqlx::query(&format!("INSERT INTO quizz_suggestions (id, pays, question, pseudo, admin_status, created_at) VALUES ({i}, 'fr', 'q', 'auteur', '{statut}', {quand})"))
            .execute(&pool).await.unwrap();
    }
    for (s, v, quand) in [(1, "x", recent), (2, "y", vieux), (3, "z", recent)] {
        sqlx::query(&format!("INSERT INTO quizz_suggestion_votes (suggestion_id, voter_id, created_at) VALUES ({s}, '{v}', {quand})"))
            .execute(&pool).await.unwrap();
    }

    meliinda::db::purger(&pool).await.unwrap();
    xenna_paie_lib::quizz::purger(&pool).await.unwrap();

    assert_eq!(compte(&pool, "SELECT COUNT(*) FROM meliinda_sequences WHERE id = 'b'").await, 1);
    assert_eq!(compte(&pool, "SELECT COUNT(*) FROM meliinda_sequences").await, 1);
    assert_eq!(compte(&pool, "SELECT COUNT(*) FROM quizz_scores WHERE id = 2").await, 1);
    assert_eq!(compte(&pool, "SELECT COUNT(*) FROM quizz_scores").await, 1);
    assert_eq!(compte(&pool, "SELECT COUNT(*) FROM quizz_suggestions WHERE id = 1").await, 0);
    assert_eq!(compte(&pool, "SELECT COUNT(*) FROM quizz_suggestions WHERE id = 2 AND pseudo IS NULL").await, 1);
    assert_eq!(compte(&pool, "SELECT COUNT(*) FROM quizz_suggestions WHERE id = 3 AND pseudo = 'auteur'").await, 1);
    assert_eq!(compte(&pool, "SELECT COUNT(*) FROM quizz_suggestion_votes").await, 1);
    assert_eq!(compte(&pool, "SELECT COUNT(*) FROM quizz_suggestion_votes WHERE voter_id = 'z'").await, 1);

    pool.close().await;
    let _ = std::fs::remove_file(path);
}

pub mod admin;
pub mod altcha;
pub mod membre;
pub mod calculs;
pub mod change;
pub mod ccn;
pub mod contrat;
pub mod pdf;
pub mod paie_pdf;
pub mod crypto;
pub mod db;
pub mod i18n;
pub mod forge;
pub mod quizz;
pub mod ratelimit;
pub mod models;
pub mod veille;
pub mod anecdotes;
pub mod potiidee;
pub mod pages;
pub mod conformite;
pub mod fin_contrat;
pub mod aargo;

#[cfg(feature = "desktop")]
pub mod commands;

#[cfg(feature = "desktop")]
use commands::{
    calculer_bulletin, classifications_ccn, taux_change, conventions_ccn, esat_minimum, plafond_ss, dossier_ccn, generer_bulletin_pdf, generer_contrat_pdf,
    journal_baremes, potiidee_bilan, generer_fin_contrat_pdf, simuler_annee, veille_baremes, veille_baremes_tous,
};
#[cfg(feature = "desktop")]
use sqlx::SqlitePool;
#[cfg(feature = "desktop")]
use tauri::Manager;

#[cfg(feature = "desktop")]
pub struct AppState {
    pub db: SqlitePool,
}

#[cfg(feature = "desktop")]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let app_data = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_data)?;

            let db_path = app_data.join("xenna.db");

            // IMPORTANT : ne pas utiliser block_on ici.
            // block_on crée un runtime tokio TEMPORAIRE pour exécuter init_db.
            // sqlx::SqlitePool spawne ses tâches internes de gestion de connexions
            // SUR ce runtime temporaire. Quand block_on retourne, le runtime est
            // détruit → les tâches du pool meurent. Toute requête sqlx ultérieure
            // (dans les commandes Tauri) tente de communiquer avec ces tâches
            // mortes → panic → Tauri renvoie "" au frontend (erreur muette).
            //
            // Solution : spawner init_db sur le runtime PRINCIPAL de Tauri via
            // tauri::async_runtime::spawn, puis attendre le résultat par canal.
            // Le pool est ainsi lié au bon runtime et reste valide pour toute la
            // durée de vie de l'app.
            let (tx, rx) = std::sync::mpsc::channel();
            tauri::async_runtime::spawn(async move {
                tx.send(db::init_db(&db_path).await).ok();
            });
            let pool = rx.recv()
                .map_err(|_| "Le thread d'initialisation DB a planté")?
                .map_err(|e| e.to_string())?;

            app.manage(AppState { db: pool });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            calculer_bulletin,
            esat_minimum,
            plafond_ss,
            taux_change,
            simuler_annee,
            generer_contrat_pdf,
            generer_bulletin_pdf,
            dossier_ccn,
            conventions_ccn,
            classifications_ccn,
            veille_baremes,
            veille_baremes_tous,
            journal_baremes,
            potiidee_bilan,
            generer_fin_contrat_pdf,
        ])
        .run(tauri::generate_context!())
        .expect("Tauri error");
}

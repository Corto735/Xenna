// Pages publiques : HTML complet servi par le serveur, lisible sans JavaScript.
//
// Le simulateur est une application d'une seule page : ses vues s'ouvrent par
// des boutons, sans adresse propre, et son contenu n'existe qu'après un calcul.
// Un moteur de recherche n'y voit qu'un formulaire ; la plupart des robots d'IA,
// qui n'exécutent pas le JavaScript, encore moins. Ces pages publient ce que le
// projet sait déjà — veille, taux datés, méthode — à partir des MÊMES sources
// que le moteur (`veille::JOURNAL`, tables de la base) : rien n'y est retapé.
//
// Web uniquement : l'application de bureau n'a pas à être référencée.
//
// Exception : `cv` sert une page NON listée (hors plan du site, `noindex`),
// le CV animé de Jean-Noël Favari.

pub mod cv;
pub mod cv_ats;
pub mod gabarit;
pub mod journal;
pub mod statiques;
pub mod taux;

use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::{header, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    routing::get,
    Router,
};
use sqlx::SqlitePool;

use crate::models::Pays;
use crate::veille;

type Db = Arc<SqlitePool>;

pub fn pages_router() -> Router<Db> {
    Router::new()
        .route("/taux", get(taux_courant))
        .route("/taux/{annee}", get(page_taux))
        .route("/veille", get(page_veille))
        .route("/veille.xml", get(flux_veille))
        .route("/methode", get(page_methode))
        .route("/mentions-legales", get(page_mentions))
        .route("/confidentialite", get(page_confidentialite))
        .route("/sitemap.xml", get(plan_du_site))
        .route(cv::CHEMIN, get(page_cv))
        .route(cv::PDF_ATS, get(pdf_cv))
}

/// Une page publique ne change qu'au déploiement (code, journal ou migration) :
/// une heure de cache épargne la base sans laisser traîner une page périmée.
fn reponse(type_mime: &'static str, corps: String) -> Response {
    (
        [
            (header::CONTENT_TYPE, HeaderValue::from_static(type_mime)),
            (header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=3600")),
        ],
        corps,
    )
        .into_response()
}

fn html(corps: String) -> Response {
    reponse("text/html; charset=utf-8", corps)
}

async fn taux_courant() -> Redirect {
    // Dernière année intégrée : celle dont la page publie des valeurs sûres.
    Redirect::temporary(&format!("/taux/{}", veille::veille(&Pays::France).integre_jusqu_a))
}

async fn page_taux(State(pool): State<Db>, Path(annee): Path<String>) -> Response {
    let annees = taux::annees();
    let Some(annee) = annee.parse::<i32>().ok().filter(|a| annees.contains(a)) else {
        return (StatusCode::NOT_FOUND, Html(introuvable(annees))).into_response();
    };
    match taux::page(&pool, annee).await {
        Ok(p) => html(p),
        Err(e) => {
            tracing::error!("page /taux/{annee} : {e:?}");
            (StatusCode::INTERNAL_SERVER_ERROR, "Erreur interne du serveur").into_response()
        }
    }
}

async fn page_veille() -> Response {
    html(journal::page(taux::annees()))
}

async fn flux_veille() -> Response {
    reponse("application/atom+xml; charset=utf-8", journal::flux_atom())
}

async fn page_methode(State(pool): State<Db>) -> Response {
    html(statiques::methode(&pool, taux::annees()).await)
}

async fn page_confidentialite() -> Response {
    html(statiques::confidentialite(taux::annees()))
}

async fn page_mentions() -> Response {
    html(statiques::mentions_legales(taux::annees()))
}

/// CV animé : non listé. La durée du poste en cours suit la date du jour.
async fn page_cv() -> Response {
    let coordonnees = cv_ats::Coordonnees::depuis_env();
    let mut r = html(cv::page(chrono::Local::now().date_naive(), &coordonnees));
    r.headers_mut().insert(
        "x-robots-tag",
        HeaderValue::from_static("noindex, nofollow, noarchive"),
    );
    r
}

/// Le CV au format ATS, en PDF. `inline` : il s'ouvre dans la visionneuse du
/// navigateur, d'où l'on télécharge — jamais de téléchargement imposé.
async fn pdf_cv() -> Response {
    let jour = chrono::Local::now().date_naive();
    match tokio::task::spawn_blocking(move || cv_ats::pdf_du_jour(jour)).await {
        Ok(Ok(octets)) => (
            [
                (header::CONTENT_TYPE, HeaderValue::from_static("application/pdf")),
                (
                    header::CONTENT_DISPOSITION,
                    HeaderValue::from_static("inline; filename=\"Jean-Noel_FAVARI_CV_ATS.pdf\""),
                ),
                (header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=3600")),
                (
                    header::HeaderName::from_static("x-robots-tag"),
                    HeaderValue::from_static("noindex, nofollow, noarchive"),
                ),
            ],
            octets,
        )
            .into_response(),
        Ok(Err(e)) => {
            tracing::error!("CV ATS : {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "Erreur interne du serveur").into_response()
        }
        Err(e) => {
            tracing::error!("CV ATS (tâche) : {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "Erreur interne du serveur").into_response()
        }
    }
}

async fn plan_du_site() -> Response {
    reponse("application/xml; charset=utf-8", statiques::sitemap())
}

fn introuvable(annees: Vec<i32>) -> String {
    let liens: String = annees.iter()
        .map(|a| format!(r#"<a href="/taux/{a}">{a}</a>"#))
        .collect::<Vec<_>>()
        .join(" · ");
    gabarit::rendre(&gabarit::Page {
        chemin: "/taux".into(),
        titre: format!("Année non publiée | {}", gabarit::NOM_SITE),
        description: "Cette année n'est pas publiée.".into(),
        h1: "Année non publiée".into(),
        ariane: vec![],
        corps: format!("<p>Les taux de cette année ne sont pas publiés. Années disponibles : {liens}.</p>"),
        json_ld: vec![],
        annees_taux: annees,
    })
}

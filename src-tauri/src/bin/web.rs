//! Serveur HTTP standalone — Railway / Docker.
//! Expose les mêmes commandes que Tauri via POST JSON sur /api/{commande}.

use std::{net::SocketAddr, path::PathBuf, sync::Arc, time::Duration};

use axum::{
    extract::{ConnectInfo, Request, State},
    http::{header, HeaderValue, Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::Deserialize;
use sqlx::SqlitePool;
use tower_http::{compression::CompressionLayer, cors::CorsLayer, services::ServeDir};

use xenna_paie_lib::{
    admin::admin_router,
    contrat::{pdf as contrat_pdf, ContratPdf, ReponsePdf},
    paie_pdf::{pdf as bulletin_pdf, BulletinPdf},
    altcha::{generate_challenge, verify_solution, AltchaChallenge},
    calculs::{generer_annee_mois, generer_bulletin, mois_constants},
    ccn::ccn_router,
    db::{init_db, ContextPaie},
    pages::pages_router,
    quizz::quizz_router,
    models::{AbsenceInput, Salarie, Statut},
};
use meliinda::meliinda_router;
use amphipoolis::{amphipoolis_router, Captcha, IpClient};

type Db = Arc<SqlitePool>;

#[derive(Deserialize, serde::Serialize)]
struct BulletinReq {
    salarie: Salarie,
    #[serde(rename = "datePaie")]
    date_paie: String,
    // Langue d'affichage des libellés/explications ("fr" par défaut).
    #[serde(default)]
    lang: Option<String>,
    // Absence maladie éventuelle (retenue + maintien + IJSS).
    #[serde(default)]
    absence: Option<AbsenceInput>,
    // Paye inversée : net souhaité AVANT impôt à la source. Si présent,
    // salaire_brut est ignoré et le brut est reconstitué par dichotomie.
    #[serde(default, rename = "netCible")]
    net_cible: Option<String>,
}

#[derive(Deserialize)]
struct AnneeReq {
    annee: i32,
    #[serde(rename = "salaireBrut")]
    salaire_brut: String,
    statut: Statut,
    #[serde(default = "default_etp_100")]
    etp: f64,
    // Nombre de salariés (réduction générale) ; absent : défaut du moteur.
    #[serde(default)]
    effectif: Option<String>,
    // Grille des 12 mois (lot E) ; absente : salaire constant + 13e mois.
    #[serde(default)]
    mois: Option<Vec<xenna_paie_lib::models::MoisAnnee>>,
    // Méthode de régularisation ; absente : progressive.
    #[serde(default)]
    regularisation: Option<xenna_paie_lib::models::MethodeRegularisation>,
}

fn default_etp_100() -> f64 { 100.0 }

struct ApiError(String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (StatusCode::BAD_REQUEST, self.0).into_response()
    }
}

// ── Vérification des secrets au démarrage ─────────────────────────────────────
// Chaque secret absent avait un repli de développement silencieux (JWT forgeable,
// emails chiffrés avec une clé nulle, captcha désactivé). En production on
// refuse de démarrer plutôt que de tourner vulnérable.
fn verifier_secrets_ou_quitter() {
    const REQUIS: [&str; 3] = ["ADMIN_JWT_SECRET", "ENCRYPTION_KEY", "ALTCHA_SECRET"];
    let manquants: Vec<&str> = REQUIS
        .iter()
        .copied()
        .filter(|v| std::env::var(v).map(|s| s.trim().is_empty()).unwrap_or(true))
        .collect();

    if manquants.is_empty() {
        // Valide aussi le format (base64, 32 octets) : panique ici plutôt qu'à
        // la première inscription.
        let _ = xenna_paie_lib::crypto::parse_encryption_key();
        return;
    }

    // Le repli de développement n'existe QUE dans un binaire de debug. Compilé
    // en release, `XENNA_DEV_MODE` ne veut plus rien dire : une variable
    // d'environnement égarée dans la config de prod ne peut plus faire démarrer
    // le serveur avec le secret JWT public de `admin/auth.rs` (forge de jeton
    // admin), une clé de chiffrement nulle et le captcha désactivé.
    #[cfg(debug_assertions)]
    if std::env::var("XENNA_DEV_MODE").is_ok() {
        tracing::warn!(
            "XENNA_DEV_MODE actif — secrets manquants tolérés (JAMAIS en production) : {manquants:?}"
        );
        return;
    }

    eprintln!(
        "ERREUR : variables d'environnement de sécurité manquantes : {manquants:?}\n\
         Générer chaque valeur avec : openssl rand -base64 32\n\
         (ENCRYPTION_KEY doit décoder exactement 32 octets)\n\
         XENNA_DEV_MODE=1 lève ce contrôle, mais uniquement dans un binaire de\n\
         debug (cargo run) — jamais dans une build release."
    );
    std::process::exit(1);
}

// ── Middleware : redirection HTTP → HTTPS (via X-Forwarded-Proto) ─────────────
// Le domaine nu (payetonbulletin.fr, enregistrements A vers Clever Cloud) part
// aussi vers www, en HTTP comme en HTTPS : une seule adresse canonique, celle
// des balises og:url.
async fn https_redirect(req: Request, next: Next) -> Response {
    let domaine_nu = req.headers().get("host").and_then(|v| v.to_str().ok())
        .map(|h| h.split(':').next().unwrap_or(h))
        == Some("payetonbulletin.fr");
    if domaine_nu {
        let path_query = req.uri().path_and_query().map(|pq| pq.as_str()).unwrap_or("/");
        return Redirect::permanent(&format!("https://www.payetonbulletin.fr{path_query}")).into_response();
    }
    if req.headers()
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        == Some("http")
    {
        // Hôte issu d'une allowlist : un en-tête Host arbitraire ne doit pas
        // transformer la redirection en open redirect.
        let host = req.headers()
            .get("host")
            .and_then(|v| v.to_str().ok())
            .filter(|h| {
                *h == "www.payetonbulletin.fr" || h.ends_with(".cleverapps.io")
            })
            .unwrap_or("www.payetonbulletin.fr");
        let path_query = req.uri().path_and_query()
            .map(|pq| pq.as_str())
            .unwrap_or("/");
        let location = format!("https://{host}{path_query}");
        return Redirect::permanent(&location).into_response();
    }
    next.run(req).await
}

// ── Middleware : quota par adresse IP ─────────────────────────────────────────
// Le compteur d'échecs de `ratelimit` est indexé par compte : changer
// d'identifiant à chaque essai le contournait entièrement, alors que chaque
// tentative coûte un Argon2id (~19 Mio). Ce quota-ci est indexé par IP et
// s'applique avant d'atteindre le handler.

/// Fenêtre et plafond selon la route. `None` = pas de quota.
fn quota_pour(chemin: &str) -> Option<(u32, Duration)> {
    // Authentification et inscription : coûteuses (Argon2id) et sensibles.
    let auth = chemin.ends_with("/login")
        || chemin == "/api/amphipoolis/creer"
        || chemin == "/api/amphipoolis/entrer";
    if auth {
        return Some((15, Duration::from_secs(15 * 60)));
    }
    // Écritures publiques sans authentification : bornées plus large.
    if chemin == "/api/meliinda/record"
        || chemin == "/api/amphipoolis/renommer"
        || chemin == "/api/amphipoolis/plus1"
        || chemin == "/quizz/score"
        || chemin == "/quizz/suggestion"
        || chemin == "/api/aargo/deposer"
        || chemin == "/api/aargo/ouvrir"
        || chemin.starts_with("/quizz/vote/")
    {
        return Some((30, Duration::from_secs(60)));
    }
    // Calculs : bon marché à l'unité, mais c'est le gros du trafic anonyme.
    if chemin.starts_with("/api/calculer_bulletin") || chemin.starts_with("/api/simuler_annee")
        || chemin == "/api/esat_minimum" || chemin == "/api/plafond_ss"
        || chemin == "/api/taux_change" || chemin == "/api/potiidee_bilan"
        || chemin == "/api/conformite_sceller" || chemin == "/api/conformite_verifier"
        || chemin == "/api/generer_fin_contrat_pdf"
    {
        return Some((120, Duration::from_secs(60)));
    }
    None
}

/// IP du client. Derrière le proxy Clever Cloud, `x-forwarded-for` porte
/// l'adresse réelle en première position ; en direct on retombe sur la socket.
/// Un en-tête absent ne doit pas faire partager un même compteur à tout le
/// monde : sans IP identifiable, on n'applique pas de quota.
fn ip_client(req: &Request) -> Option<String> {
    if let Some(xff) = req.headers().get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
        if let Some(premier) = xff.split(',').next().map(str::trim).filter(|s| !s.is_empty()) {
            return Some(premier.to_string());
        }
    }
    req.extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ci| ci.0.ip().to_string())
}

async fn limite_par_ip(mut req: Request, next: Next) -> Response {
    // Amphipoolis plafonne les créations de pseudonymes par adresse : il lit
    // l'IP dans les extensions, sans connaître le proxy.
    if req.uri().path() == "/api/amphipoolis/creer" {
        if let Some(ip) = ip_client(&req) {
            req.extensions_mut().insert(IpClient(ip));
        }
    }
    // Amphipoolis : les mêmes chemins servent la lecture (relue toutes les
    // quelques secondes par le front) et l'écriture. Seul le dépôt (POST d'un
    // sujet ou d'un message) est borné.
    let chemin = req.uri().path();
    let depot_amph = req.method() == Method::POST && chemin.starts_with("/api/amphipoolis/sujets");
    let quota = if depot_amph {
        Some((30, Duration::from_secs(60)))
    } else {
        quota_pour(chemin)
    };
    if let Some((max, fenetre)) = quota {
        if let Some(ip) = ip_client(&req) {
            let cle = format!("ip:{ip}:{}", req.uri().path());
            if !xenna_paie_lib::ratelimit::quota_autorise(&cle, max, fenetre) {
                tracing::warn!("Quota dépassé — {ip} sur {}", req.uri().path());
                return (
                    StatusCode::TOO_MANY_REQUESTS,
                    "Trop de requêtes. Réessayez dans quelques minutes.",
                )
                    .into_response();
            }
        }
    }
    next.run(req).await
}

// ── Middleware : en-têtes de sécurité ─────────────────────────────────────────
async fn security_headers(req: Request, next: Next) -> Response {
    let mut res = next.run(req).await;
    let h = res.headers_mut();
    h.insert("x-frame-options",        HeaderValue::from_static("DENY"));
    h.insert("x-content-type-options", HeaderValue::from_static("nosniff"));
    h.insert("referrer-policy",        HeaderValue::from_static("strict-origin-when-cross-origin"));
    h.insert("permissions-policy",     HeaderValue::from_static("geolocation=(), camera=(), microphone=()"));
    h.insert("strict-transport-security", HeaderValue::from_static("max-age=63072000; includeSubDomains"));
    h.insert(
        "content-security-policy",
        // worker-src 'self' blob: — requis par le widget Altcha (Web Worker)
        // 'wasm-unsafe-eval' — compiler le module WebAssembly d'Aargo (chiffrement
        // dans le navigateur) ; n'autorise PAS eval() sur du JavaScript.
        // frame-src 'self' blob: — l'aperçu des PDF (bulletin, contrat) : un
        // onglet about:blank hérite de cette politique et y encadre le PDF par
        // une adresse blob:, que seul un script de la même origine peut créer.
        HeaderValue::from_static(
            "default-src 'self'; \
             style-src 'self' 'unsafe-inline'; \
             font-src 'self'; \
             script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'; \
             worker-src 'self' blob:; \
             frame-src 'self' blob:; \
             connect-src 'self' https://api.mymemory.translated.net; \
             img-src 'self' data:; \
             frame-ancestors 'none'"
        ),
    );
    res
}

// ── Middleware : cache des fichiers statiques et indexation ──────────────────
// ServeDir ne pose aucun Cache-Control : chaque visite retéléchargeait les
// 600 Ko du bundle. Les fichiers de /assets/ portent une empreinte dans leur nom
// (Vite) : immuables. Les autres fichiers statiques gardent leur nom d'une
// version à l'autre : une semaine. La page d'accueil change à chaque
// déploiement : revalidée à chaque visite (ETag / Last-Modified de ServeDir).
// Une réponse qui a déjà son Cache-Control (pages publiques, API) est laissée.
//
// L'adresse *.cleverapps.io sert le même site que www : sans consigne, Google
// pourrait l'indexer en double. Elle n'est PAS redirigée — elle sert à vérifier
// un déploiement indépendamment du DNS (voir CLAUDE.md) — mais exclue de l'index.
async fn cache_et_indexation(req: Request, next: Next) -> Response {
    let chemin = req.uri().path().to_string();
    let alias = req.headers().get("host").and_then(|v| v.to_str().ok())
        .map(|h| h.split(':').next().unwrap_or(h).ends_with(".cleverapps.io"))
        .unwrap_or(false);
    let get = req.method() == Method::GET || req.method() == Method::HEAD;
    let mut res = next.run(req).await;

    if alias {
        res.headers_mut().insert("x-robots-tag", HeaderValue::from_static("noindex"));
    }
    let ok = res.status().is_success() || res.status() == StatusCode::NOT_MODIFIED;
    if get && ok && !res.headers().contains_key(header::CACHE_CONTROL) {
        let statique = [".woff2", ".jpg", ".jpeg", ".png", ".webp", ".svg", ".ico", ".js", ".txt"]
            .iter().any(|ext| chemin.ends_with(ext));
        let valeur = if chemin.starts_with("/assets/") {
            Some("public, max-age=31536000, immutable")
        } else if chemin == "/" || chemin.ends_with(".html") {
            Some("no-cache")
        } else if statique && !chemin.starts_with("/api/") {
            Some("public, max-age=604800")
        } else {
            None
        };
        if let Some(v) = valeur {
            res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static(v));
        }
    }
    res
}

// ── GET /altcha/challenge ──────────────────────────────────────────────────────
async fn altcha_challenge() -> Json<AltchaChallenge> {
    let secret = std::env::var("ALTCHA_SECRET").unwrap_or_else(|_| "dev_altcha_secret".into());
    Json(generate_challenge(&secret))
}

// ── Handlers ──────────────────────────────────────────────────────────────────

// ── POST /api/generer_contrat_pdf ─────────────────────────────────────────────
// Le contrat arrive rédigé : le back n'en compose que la mise en page. Rien n'est
// écrit sur disque ni en base, et le corps de la requête — qui porte le NIR,
// l'adresse et la rémunération — n'est jamais journalisé, y compris en cas
// d'échec : seule la cause technique l'est.
async fn handle_contrat_pdf(
    Json(req): Json<ContratReq>,
) -> Result<impl IntoResponse, ApiError> {
    let (pdf_base64, pages) = contrat_pdf::generer_base64(&req.contrat).map_err(|e| {
        tracing::error!("generer_contrat_pdf: {e}");
        ApiError("Le moteur PDF n'a pas pu composer le document".into())
    })?;
    Ok(Json(ReponsePdf { pdf_base64, pages }))
}

#[derive(Deserialize)]
struct ContratReq {
    contrat: ContratPdf,
}

// ── POST /api/generer_bulletin_pdf ────────────────────────────────────────────
// Même contrat que ci-dessus : le bulletin arrive composé — regroupement
// réglementaire, libellés et montants formatés —, le back n'en fait que la mise
// en page. Le corps de la requête porte un nom, une adresse et une rémunération :
// il n'est jamais journalisé, y compris en cas d'échec, où seule la cause
// technique l'est.
async fn handle_bulletin_pdf(
    Json(req): Json<BulletinPdfReq>,
) -> Result<impl IntoResponse, ApiError> {
    let (pdf_base64, pages) = bulletin_pdf::generer_base64(&req.bulletin).map_err(|e| {
        tracing::error!("generer_bulletin_pdf: {e}");
        ApiError("Le moteur PDF n'a pas pu composer le bulletin".into())
    })?;
    Ok(Json(ReponsePdf { pdf_base64, pages }))
}

#[derive(Deserialize)]
struct BulletinPdfReq {
    bulletin: BulletinPdf,
}
#[derive(Deserialize)]
struct VeilleReq {
    pays: xenna_paie_lib::models::Pays,
}

/// Fraîcheur déclarée des barèmes du pays (voir `veille.rs`) : statique, sans base.
async fn handle_veille(Json(req): Json<VeilleReq>) -> impl IntoResponse {
    Json(xenna_paie_lib::veille::veille(&req.pays))
}

/// Fraîcheur déclarée de tous les régimes : statique, sans base.
async fn handle_veille_tous() -> impl IntoResponse {
    Json(xenna_paie_lib::veille::veille_tous())
}

/// Journal daté des mises à jour de barèmes : statique, sans base.
async fn handle_journal() -> impl IntoResponse {
    Json(xenna_paie_lib::veille::journal())
}

#[derive(Deserialize)]
struct EsatMinReq {
    #[serde(rename = "datePaie")]
    date_paie: String,
    #[serde(default)]
    etp: Option<f64>,
}

/// Rémunération garantie minimale d'un travailleur d'ESAT (55,7 % du SMIC × ETP).
async fn handle_esat_minimum(
    State(pool): State<Db>,
    Json(req): Json<EsatMinReq>,
) -> Result<impl IntoResponse, ApiError> {
    let date = NaiveDate::parse_from_str(&req.date_paie, "%Y-%m-%d")
        .map_err(|_| ApiError(format!("Date invalide : '{}'", req.date_paie)))?;
    let ctx = ContextPaie::charger(&pool, date).await.map_err(|e| {
        tracing::error!("ContextPaie::charger error: {:?}", e);
        ApiError("Erreur interne du serveur".into())
    })?;
    Ok(Json(xenna_paie_lib::calculs::esat::remuneration_minimale(
        ctx.smic_mensuel, req.etp.unwrap_or(100.0), date,
    ).to_string()))
}

#[derive(Deserialize)]
struct PlafondReq {
    #[serde(rename = "datePaie")]
    date_paie: String,
}

/// Plafond mensuel de la Sécurité sociale à la date de paie (pied du bulletin PDF).
async fn handle_plafond_ss(
    State(pool): State<Db>,
    Json(req): Json<PlafondReq>,
) -> Result<impl IntoResponse, ApiError> {
    let date = NaiveDate::parse_from_str(&req.date_paie, "%Y-%m-%d")
        .map_err(|_| ApiError(format!("Date invalide : '{}'", req.date_paie)))?;
    let ctx = ContextPaie::charger(&pool, date).await.map_err(|e| {
        tracing::error!("ContextPaie::charger error: {:?}", e);
        ApiError("Erreur interne du serveur".into())
    })?;
    Ok(Json(ctx.pmss.to_string()))
}

/// Cours BCE du jour (base euro), mis en cache : conversion du montant saisi
/// au changement de pays.
async fn handle_taux_change() -> Result<impl IntoResponse, ApiError> {
    xenna_paie_lib::change::cours_du_jour().await.map(Json).map_err(|e| {
        tracing::warn!("taux_change : {e}");
        ApiError("Cours de change indisponible".into())
    })
}

#[derive(Deserialize)]
struct PotiideeReq {
    #[serde(rename = "datePaie")]
    date_paie: String,
    effectif: Vec<xenna_paie_lib::potiidee::Collegue>,
    dons: Vec<xenna_paie_lib::potiidee::Don>,
}

/// Potiidée (prototype) : jetons de gratitude validés et chiffrés par le moteur.
/// Documents de fin de contrat (voir `fin_contrat`) : sans état, rien n'est stocké.
async fn handle_fin_contrat(
    State(pool): State<Db>,
    Json(req): Json<xenna_paie_lib::fin_contrat::FinContratReq>,
) -> Result<impl IntoResponse, ApiError> {
    let date = NaiveDate::parse_from_str(&req.date_sortie, "%Y-%m-%d")
        .map_err(|_| ApiError(format!("Date invalide : '{}'", req.date_sortie)))?;
    let ctx = ContextPaie::charger(&pool, date).await.map_err(|e| {
        tracing::error!("ContextPaie::charger error: {:?}", e);
        ApiError("Erreur interne du serveur".into())
    })?;
    let (pdf_base64, pages) = xenna_paie_lib::fin_contrat::generer_base64(&req, &ctx).map_err(ApiError)?;
    Ok(Json(ReponsePdf { pdf_base64, pages }))
}

// ── Aargo : coffre-fort amnésique (voir src/aargo.rs) ─────────────────────────
fn refus_aargo(r: xenna_paie_lib::aargo::Refus) -> ApiError {
    use xenna_paie_lib::aargo::Refus;
    ApiError(match r {
        Refus::Invalide(m) => format!("Dépôt refusé : {m}."),
        Refus::Plein => "Le coffre est plein pour l'instant ; réessayez plus tard.".into(),
        Refus::Introuvable => "Aucun coffre ici : clé du coffre fausse, ou coffre déjà ouvert, détruit ou expiré.".into(),
        Refus::Faux(1) => "Phrase secrète fausse. Il reste 1 essai avant l'autodestruction.".into(),
        Refus::Faux(n) => format!("Phrase secrète fausse. Il reste {n} essais avant l'autodestruction."),
        Refus::Detruit => "Cinquième essai raté : le coffre s'est autodétruit.".into(),
        Refus::Interne => "Erreur interne du serveur".into(),
    })
}

async fn handle_aargo_deposer(
    State(pool): State<Db>,
    Json(d): Json<xenna_paie_lib::aargo::Depot>,
) -> Result<impl IntoResponse, ApiError> {
    let expire_le = xenna_paie_lib::aargo::deposer(&pool, &d).await.map_err(refus_aargo)?;
    Ok(Json(serde_json::json!({ "expire_le": expire_le })))
}

async fn handle_aargo_ouvrir(
    State(pool): State<Db>,
    Json(o): Json<xenna_paie_lib::aargo::Ouverture>,
) -> Result<impl IntoResponse, ApiError> {
    xenna_paie_lib::aargo::ouvrir(&pool, &o).await.map(Json).map_err(refus_aargo)
}

async fn handle_potiidee(
    State(pool): State<Db>,
    Json(req): Json<PotiideeReq>,
) -> Result<impl IntoResponse, ApiError> {
    let date = NaiveDate::parse_from_str(&req.date_paie, "%Y-%m-%d")
        .map_err(|_| ApiError(format!("Date invalide : '{}'", req.date_paie)))?;
    let ctx = ContextPaie::charger(&pool, date).await.map_err(|e| {
        tracing::error!("ContextPaie::charger error: {:?}", e);
        ApiError("Erreur interne du serveur".into())
    })?;
    xenna_paie_lib::potiidee::bilan(&req.effectif, &req.dons, &ctx)
        .map(Json)
        .map_err(ApiError)
}

async fn handle_bulletin(
    State(pool): State<Db>,
    Json(req): Json<BulletinReq>,
) -> Result<impl IntoResponse, ApiError> {
    Ok(Json(calculer(&pool, &req, None).await?))
}

/// Le calcul d'un bulletin, commun à /api/calculer_bulletin et au scellement
/// du code de conformité (qui recalcule lui-même, en français : `lang`).
async fn calculer(
    pool: &SqlitePool,
    req: &BulletinReq,
    lang: Option<&str>,
) -> Result<xenna_paie_lib::models::Bulletin, ApiError> {
    let date = NaiveDate::parse_from_str(&req.date_paie, "%Y-%m-%d")
        .map_err(|_| ApiError(format!("Date invalide : '{}'", req.date_paie)))?;

    let mut ctx = ContextPaie::charger(pool, date)
        .await
        .map_err(|e| {
            tracing::error!("ContextPaie::charger error: {:?}", e);
            ApiError("Erreur interne du serveur".into())
        })?;
    ctx.lang = lang.map(str::to_string)
        .or_else(|| req.lang.clone())
        .unwrap_or_else(|| "fr".into());

    match &req.net_cible {
        Some(n) => {
            let net: rust_decimal::Decimal = n
                .parse()
                .map_err(|_| ApiError(format!("Net cible invalide : '{n}'")))?;
            if net <= rust_decimal::Decimal::ZERO {
                return Err(ApiError("Net cible invalide — saisir un montant positif.".into()));
            }
            Ok(xenna_paie_lib::calculs::paye_inverse::resoudre_brut_pour_net(
                net, &req.salarie, &ctx, req.absence.as_ref(),
            ))
        }
        None => Ok(generer_bulletin(req.salarie.clone(), &ctx, req.absence.as_ref())),
    }
}

// ── Code de conformité (voir src/conformite.rs) ──────────────────────────────
// Le serveur recalcule le bulletin à partir de la saisie et scelle SON résultat :
// un bulletin envoyé tout fait par le navigateur pourrait être falsifié avant
// d'être scellé. Libellés en français, ceux du PDF.
async fn handle_conformite_sceller(
    State(pool): State<Db>,
    Json(req): Json<BulletinReq>,
) -> Result<impl IntoResponse, ApiError> {
    use xenna_paie_lib::{conformite, crypto, models::Pays};
    if !matches!(req.salarie.pays, Pays::France | Pays::FonctionPublique) {
        return Err(ApiError("Le code de conformité n'existe que pour les bulletins France et fonction publique.".into()));
    }
    let b = calculer(&pool, &req, Some("fr")).await?;
    let mut saisie = serde_json::to_value(&req).unwrap_or_default();
    if let Some(o) = saisie.as_object_mut() { o.remove("lang"); }
    let scelle = conformite::Scelle::depuis(&b, saisie, env!("CARGO_PKG_VERSION"));
    let code = conformite::sceller(&scelle, &crypto::parse_encryption_key()).map_err(|e| {
        tracing::error!("conformite::sceller : {e}");
        ApiError("Erreur interne du serveur".into())
    })?;
    Ok(Json(serde_json::json!({
        "code": code,
        "produit_le": scelle.produit_le,
        "version": scelle.version,
        // Combien de QR codes porteraient ce code, et de quelle taille.
        "qr": xenna_paie_lib::qr::plan(&code),
    })))
}

#[derive(Deserialize)]
struct VerifierReq {
    code: String,
}

async fn handle_conformite_verifier(Json(req): Json<VerifierReq>) -> Result<impl IntoResponse, ApiError> {
    use xenna_paie_lib::{conformite, crypto};
    conformite::ouvrir(&req.code, &crypto::parse_encryption_key())
        .map(Json)
        .map_err(ApiError)
}

async fn handle_annee(
    State(pool): State<Db>,
    Json(req): Json<AnneeReq>,
) -> Result<impl IntoResponse, ApiError> {
    let brut: Decimal = req
        .salaire_brut
        .parse()
        .map_err(|_| ApiError(format!("Salaire invalide : '{}'", req.salaire_brut)))?;

    if brut <= Decimal::ZERO || brut > dec!(1_000_000) {
        return Err(ApiError(
            "Salaire brut hors limites (0 < salaire ≤ 1 000 000 €)".into(),
        ));
    }

    let mois = req.mois.unwrap_or_else(|| mois_constants(brut));
    // Même borne que le brut saisi, mois par mois, primes comprises.
    let hors_limites = mois.iter().any(|m| {
        let brut_mois = m.salaire_base + m.elements.iter().map(|e| e.montant).sum::<Decimal>();
        m.salaire_base < Decimal::ZERO || brut_mois > dec!(1_000_000)
            || m.elements.iter().any(|e| e.montant < Decimal::ZERO)
            || !(0.0..=300.0).contains(&m.heures_supp_25) || !(0.0..=300.0).contains(&m.heures_supp_50)
    });
    if hors_limites {
        return Err(ApiError("Mois hors limites (brut du mois ≤ 1 000 000 €, heures ≤ 300)".into()));
    }
    let sim = generer_annee_mois(&pool, &mois, req.statut, req.annee, req.etp, req.effectif,
                                 req.regularisation.unwrap_or_default())
        .await
        .map_err(|e| {
            tracing::error!("generer_annee error: {:?}", e);
            ApiError("Erreur interne du serveur".into())
        })?;

    Ok(Json(sim))
}

// ── Main ──────────────────────────────────────────────────────────────────────
#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "xenna_paie=info,warn".parse().unwrap()),
        )
        .init();

    verifier_secrets_ou_quitter();

    let db_path: PathBuf = std::env::var("DATABASE_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("xenna.db"));

    let pool = Arc::new(
        init_db(&db_path)
            .await
            .expect("Impossible d'initialiser la base de données"),
    );

    // Aargo : table créée au démarrage, coffres expirés purgés toutes les 10 min.
    // Même boucle : séquences Meliinda et données du quizz de plus de 90 jours
    // (durées annoncées sur /confidentialite).
    xenna_paie_lib::aargo::init(&pool).await.expect("Impossible d'initialiser Aargo");
    // La table Meliinda doit exister avant la première purge (immédiate).
    meliinda::db::run_migrations(&pool).await.expect("Impossible d'initialiser Meliinda");
    {
        let pool = pool.clone();
        tokio::spawn(async move {
            let mut tic = tokio::time::interval(std::time::Duration::from_secs(600));
            loop {
                tic.tick().await;
                if let Err(e) = xenna_paie_lib::aargo::purger(&pool).await {
                    tracing::error!("aargo::purger : {e}");
                }
                if let Err(e) = meliinda::db::purger(&pool).await {
                    tracing::error!("meliinda::purger : {e}");
                }
                if let Err(e) = xenna_paie_lib::quizz::purger(&pool).await {
                    tracing::error!("quizz::purger : {e}");
                }
            }
        });
    }

    let dist = std::env::var("DIST_DIR").unwrap_or_else(|_| "../dist".to_string());

    // CORS : autorise seulement l'origine configurée (même serveur en prod)
    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([header::CONTENT_TYPE]);

    let meliinda = meliinda_router(pool.clone())
        .await
        .expect("Impossible d'initialiser Meliinda");

    // Amphipoolis : la preuve de travail ALTCHA se vérifie ici (secret et
    // anti-rejeu côté Xenna), même secret que /altcha/challenge.
    let captcha = Captcha(Arc::new(|payload: &str| {
        let secret = std::env::var("ALTCHA_SECRET").unwrap_or_else(|_| "dev_altcha_secret".into());
        verify_solution(payload, &secret)
    }));
    let amphipoolis = amphipoolis_router(pool.clone(), captcha)
        .await
        .expect("Impossible d'initialiser Amphipoolis");

    let app = Router::new()
        .route("/api/calculer_bulletin", post(handle_bulletin))
        .route("/api/esat_minimum", post(handle_esat_minimum))
        .route("/api/plafond_ss", post(handle_plafond_ss))
        .route("/api/taux_change", post(handle_taux_change))
        .route("/api/simuler_annee", post(handle_annee))
        .route("/api/veille_baremes", post(handle_veille))
        .route("/api/veille_baremes_tous", post(handle_veille_tous))
        .route("/api/journal_baremes", post(handle_journal))
        .route("/api/potiidee_bilan", post(handle_potiidee))
        .route("/api/generer_fin_contrat_pdf", post(handle_fin_contrat))
        .route("/api/aargo/deposer", post(handle_aargo_deposer))
        .route("/api/aargo/ouvrir", post(handle_aargo_ouvrir))
        .route("/api/generer_contrat_pdf", post(handle_contrat_pdf))
        .route("/api/generer_bulletin_pdf", post(handle_bulletin_pdf))
        .route("/api/conformite_sceller", post(handle_conformite_sceller))
        .route("/api/conformite_verifier", post(handle_conformite_verifier))
        .route("/altcha/challenge", get(altcha_challenge))
        .merge(quizz_router())
        .merge(ccn_router())
        .merge(admin_router())
        .merge(meliinda)
        .merge(amphipoolis)
        // Pages publiques lisibles sans JavaScript : taux, veille, méthode,
        // mentions légales, plan du site, flux Atom (src/pages/).
        .merge(pages_router())
        .fallback_service(ServeDir::new(&dist))
        .layer(middleware::from_fn(security_headers))
        .layer(middleware::from_fn(cache_et_indexation))
        .layer(cors)
        .layer(CompressionLayer::new())
        // Ordre : le quota est évalué avant tout le reste (couche la plus
        // externe après la redirection HTTPS), pour que les requêtes refusées
        // ne touchent jamais un handler ni la base.
        .layer(middleware::from_fn(limite_par_ip))
        .layer(middleware::from_fn(https_redirect))
        .with_state(pool);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("Xenna web → http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    // `with_connect_info` : sans lui, `limite_par_ip` n'a aucune IP de repli
    // quand `x-forwarded-for` est absent (accès direct, hors proxy).
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
}

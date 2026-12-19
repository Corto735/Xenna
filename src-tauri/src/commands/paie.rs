// Commandes Tauri exposées au frontend via window.__TAURI__.invoke().
//
// Convention de nommage Tauri : les paramètres Rust (snake_case) sont
// automatiquement attendus en camelCase côté JS.
//   date_paie   → JS envoie { datePaie: "2025-01-01" }
//   salaire_brut → JS envoie { salaireBrut: "3500.00" }
//
// Toutes les erreurs remontent en String pour que le frontend puisse les afficher.
// La chaîne d'erreur provient soit du parsing, soit d'anyhow via .to_string().

use chrono::NaiveDate;
use rust_decimal::Decimal;
use crate::{
    AppState,
    calculs::{esat, generer_bulletin, generer_annee_mois, mois_constants, paye_inverse},
    db::ContextPaie,
    models::{AbsenceInput, Bulletin, Pays, Salarie, SimulationAnnuelle, Statut},
    veille::{journal, veille, veille_tous, MiseAJour, Veille, VeillePays},
};

#[tauri::command]
pub async fn calculer_bulletin(
    state: tauri::State<'_, AppState>,
    salarie: Salarie,
    date_paie: String,
    // Langue d'affichage des libellés/explications ("fr" par défaut). Optionnel
    // pour compatibilité ascendante avec un front qui ne l'enverrait pas.
    lang: Option<String>,
    // Absence maladie éventuelle (retenue + maintien + IJSS).
    absence: Option<AbsenceInput>,
    // Paye inversée : net souhaité AVANT impôt à la source (JS : netCible).
    // Si présent, salaire_brut est ignoré et le brut est reconstitué par dichotomie.
    net_cible: Option<String>,
) -> Result<Bulletin, String> {
    // La date est validée ici pour renvoyer un message lisible plutôt que
    // laisser SQLx échouer avec une erreur opaque sur la requête.
    let date = NaiveDate::parse_from_str(&date_paie, "%Y-%m-%d")
        .map_err(|_| format!("Date invalide : '{date_paie}' (format attendu : YYYY-MM-DD)"))?;

    // Charge PMSS, SMIC et tous les taux valides à cette date depuis SQLite.
    // Échoue si la date est hors couverture de la base (avant 2015 ou table vide).
    let mut ctx = ContextPaie::charger(&state.db, date)
        .await
        .map_err(|e| e.to_string())?;
    ctx.lang = lang.unwrap_or_else(|| "fr".into());

    match net_cible {
        Some(n) => {
            let net: Decimal = n
                .parse()
                .map_err(|_| format!("Net cible invalide : '{n}'"))?;
            if net <= Decimal::ZERO {
                return Err("Net cible invalide — saisir un montant positif.".into());
            }
            Ok(paye_inverse::resoudre_brut_pour_net(net, &salarie, &ctx, absence.as_ref()))
        }
        None => Ok(generer_bulletin(salarie, &ctx, absence.as_ref())),
    }
}

/// Rémunération garantie minimale d'un travailleur d'ESAT à la date de paie
/// (55,7 % du SMIC × ETP) : le front la place dans le champ brut quand la case
/// ESAT est cochée.
#[tauri::command]
pub async fn esat_minimum(
    state: tauri::State<'_, AppState>,
    date_paie: String,
    etp: Option<f64>,
) -> Result<String, String> {
    let date = NaiveDate::parse_from_str(&date_paie, "%Y-%m-%d")
        .map_err(|_| format!("Date invalide : '{date_paie}' (format attendu : YYYY-MM-DD)"))?;
    let ctx = ContextPaie::charger(&state.db, date)
        .await
        .map_err(|e| e.to_string())?;
    Ok(esat::remuneration_minimale(ctx.smic_mensuel, etp.unwrap_or(100.0), date).to_string())
}

/// Plafond mensuel de la Sécurité sociale à la date de paie : le pied du
/// bulletin PDF l'imprime (colonne « Plafond S.S. »).
#[tauri::command]
pub async fn plafond_ss(
    state: tauri::State<'_, AppState>,
    date_paie: String,
) -> Result<String, String> {
    let date = NaiveDate::parse_from_str(&date_paie, "%Y-%m-%d")
        .map_err(|_| format!("Date invalide : '{date_paie}' (format attendu : YYYY-MM-DD)"))?;
    let ctx = ContextPaie::charger(&state.db, date)
        .await
        .map_err(|e| e.to_string())?;
    Ok(ctx.pmss.to_string())
}

/// Cours BCE du jour (base euro) : conversion du montant saisi au changement
/// de pays (src/change.rs).
#[tauri::command]
pub async fn taux_change() -> Result<crate::change::CoursChange, String> {
    crate::change::cours_du_jour().await
}

#[tauri::command]
pub async fn simuler_annee(
    state: tauri::State<'_, AppState>,
    annee: i32,
    salaire_brut: String,
    statut: Statut,
    etp: Option<f64>,
    effectif: Option<String>,
    mois: Option<Vec<crate::models::MoisAnnee>>,
    regularisation: Option<crate::models::MethodeRegularisation>,
) -> Result<SimulationAnnuelle, String> {
    // salaire_brut est transmis en String (pas f64) pour préserver la précision
    // exacte via rust_decimal — pas de perte d'arrondi flottant.
    let brut: Decimal = salaire_brut
        .parse()
        .map_err(|_| format!("Salaire invalide : '{salaire_brut}'"))?;

    // 12 bulletins mensuels régularisés sur les cumuls (lot E). Sans grille :
    // salaire constant et 13e mois en décembre. Peut échouer si l'année n'est
    // pas couverte en base pour certains mois.
    let mois = mois.unwrap_or_else(|| mois_constants(brut));
    generer_annee_mois(&state.db, &mois, statut, annee, etp.unwrap_or(100.0), effectif,
                       regularisation.unwrap_or_default())
        .await
        .map_err(|e| e.to_string())
}

/// Fraîcheur déclarée des barèmes du pays (voir `crate::veille`). Statique :
/// ni base ni état, le front la met en cache par pays.
#[tauri::command]
pub fn veille_baremes(pays: Pays) -> Veille {
    veille(&pays)
}

/// Fraîcheur déclarée de tous les régimes (tableau de la page « À propos »).
#[tauri::command]
pub fn veille_baremes_tous() -> Vec<VeillePays> {
    veille_tous()
}

/// Journal daté des mises à jour de barèmes (page « À propos »).
#[tauri::command]
pub fn journal_baremes() -> Vec<MiseAJour> {
    journal().to_vec()
}

/// Documents de fin de contrat (Gaabrielle, bouton « −1 ») : solde de tout
/// compte, certificat de travail, notice de portabilité (voir `crate::fin_contrat`).
#[tauri::command]
pub async fn generer_fin_contrat_pdf(
    state: tauri::State<'_, AppState>,
    salarie: crate::fin_contrat::SalarieGaab,
    motif: crate::fin_contrat::Motif,
    date_sortie: String,
    employeur: crate::fin_contrat::Employeur,
    preavis: Option<crate::fin_contrat::Preavis>,
    prorata: Option<crate::fin_contrat::Prorata>,
    indemnite_versee: Option<String>,
    treizieme: Option<String>,
    forfait_jours: Option<String>,
) -> Result<crate::contrat::ReponsePdf, String> {
    let date = NaiveDate::parse_from_str(&date_sortie, "%Y-%m-%d")
        .map_err(|_| format!("Date invalide : '{date_sortie}' (format attendu : YYYY-MM-DD)"))?;
    let ctx = ContextPaie::charger(&state.db, date)
        .await
        .map_err(|e| e.to_string())?;
    let req = crate::fin_contrat::FinContratReq {
        salarie, motif, date_sortie, employeur,
        preavis: preavis.unwrap_or_default(),
        prorata: prorata.unwrap_or_default(),
        indemnite_versee,
        treizieme,
        forfait_jours,
    };
    let (pdf_base64, pages) = crate::fin_contrat::generer_base64(&req, &ctx)?;
    Ok(crate::contrat::ReponsePdf { pdf_base64, pages })
}

/// Potiidée (prototype) : valide les jetons de gratitude donnés et chiffre leur
/// coût réel, bulletin avec prime moins bulletin sans (voir `crate::potiidee`).
#[tauri::command]
pub async fn potiidee_bilan(
    state: tauri::State<'_, AppState>,
    date_paie: String,
    effectif: Vec<crate::potiidee::Collegue>,
    dons: Vec<crate::potiidee::Don>,
) -> Result<crate::potiidee::Bilan, String> {
    let date = NaiveDate::parse_from_str(&date_paie, "%Y-%m-%d")
        .map_err(|_| format!("Date invalide : '{date_paie}' (format attendu : YYYY-MM-DD)"))?;
    let ctx = ContextPaie::charger(&state.db, date)
        .await
        .map_err(|e| e.to_string())?;
    crate::potiidee::bilan(&effectif, &dons, &ctx)
}

//! Lot H — sorties et ruptures, par le −1 de Gaabrielle (`fin_contrat`).
//!
//! 2026 : PMSS 4 005 €, PASS 48 060 € (service-public F987 : 96 120 € =
//! 2 PASS, 480 600 € = 10 PASS).

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::SqlitePool;

use xenna_paie_lib::calculs::generer_bulletin;
use xenna_paie_lib::db::{init_db, ContextPaie};
use xenna_paie_lib::fin_contrat::calcul::{calculer, Motif, Options, Preavis, Prorata, SalarieGaab, Solde};
use xenna_paie_lib::models::Salarie;

static COMPTEUR: AtomicU64 = AtomicU64::new(0);

async fn base_test() -> (SqlitePool, PathBuf) {
    let n = COMPTEUR.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("xenna_fin_contrat_{}_{}.db", std::process::id(), n));
    nettoyer(&path);
    let pool = init_db(&path).await.expect("les migrations doivent passer");
    (pool, path)
}

fn nettoyer(path: &PathBuf) {
    for suffixe in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{}", path.display(), suffixe));
    }
}

fn d(s: &str) -> Decimal { s.parse().unwrap() }

fn salarie(naissance: &str, embauche: &str, bh: &str) -> SalarieGaab {
    serde_json::from_value(serde_json::json!({
        "mat": "XN-T", "nom": "Test", "prenom": "Essai", "sexe": "H",
        "naissance": naissance, "embauche": embauche, "poste": "Poste",
        "bh": bh, "etp": 100.0, "cadre": false
    })).unwrap()
}

async fn solde(s: &SalarieGaab, motif: Motif, sortie: &str, opt: Options) -> Result<Solde, String> {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, NaiveDate::parse_from_str(sortie, "%Y-%m-%d").unwrap()).await.unwrap();
    let r = calculer(s, motif, sortie, &opt, &ctx);
    nettoyer(&path);
    r
}

/// Licenciement au minimum légal (6 673,48 € par mois, 10 ans et 8 mois) :
/// 18 166,70 €, exonérés de tout.
#[tokio::test]
async fn licenciement_minimum_legal_tout_exonere() {
    let s = salarie("1978-02-04", "2016-04-11", "44");
    let r = solde(&s, Motif::Licenciement, "2026-12-31", Options::default()).await.unwrap();
    let i = r.indemnite.as_ref().unwrap();
    assert_eq!(i.legal, d("18166.70"));
    assert_eq!((i.exoneree_impot, i.exoneree_cotisations, i.exoneree_csg), (i.montant, i.montant, i.montant));
    assert!(!r.preavis_compense);
    assert!(r.preavis.starts_with("2 mois"));
}

/// 120 000 € négociés : impôt exonéré en totalité (2 × 80 081,76 € par an),
/// cotisations jusqu'à 96 120 €, CSG sur tout sauf le montant légal.
#[tokio::test]
async fn licenciement_negocie_ventile() {
    let s = salarie("1978-02-04", "2016-04-11", "44");
    let opt = Options { indemnite_versee: Some(d("120000")), ..Default::default() };
    let r = solde(&s, Motif::Licenciement, "2026-12-31", opt).await.unwrap();
    let i = r.indemnite.as_ref().unwrap();
    assert_eq!(i.exoneree_impot, d("120000"));
    assert_eq!(i.exoneree_cotisations, d("96120.00"));
    assert_eq!(i.exoneree_csg, d("18166.70"));
    assert_eq!(i.csg_seule(), d("77953.30"));
    assert_eq!(i.soumise_cotisations(), d("23880.00"));
    // Le brut porte toute l'indemnité ; le net, la part exonérée de cotisations
    // moins la CSG/CRDS de la part qui n'en est exonérée que de cotisations.
    assert_eq!(r.brut_total, r.salaire_mois + r.conges.indemnite + d("120000"));
    let legal = solde(&s, Motif::Licenciement, "2026-12-31", Options::default()).await.unwrap();
    assert!(r.net_paye > legal.net_paye);
    assert!(r.retenues > legal.retenues);
    // Moins que le montant légal : refusé.
    let bas = Options { indemnite_versee: Some(d("1000")), ..Default::default() };
    assert!(solde(&s, Motif::Licenciement, "2026-12-31", bas).await.unwrap_err().contains("minimum légal"));
}

/// Rupture conventionnelle : contribution patronale de 40 % sur la part
/// exonérée de cotisations (F31539).
#[tokio::test]
async fn rupture_conventionnelle_contribution_patronale() {
    let s = salarie("1978-02-04", "2016-04-11", "44");
    let r = solde(&s, Motif::RuptureConventionnelle, "2026-12-31", Options::default()).await.unwrap();
    let i = r.indemnite.as_ref().unwrap();
    assert_eq!(i.contribution_patronale, Some((d("0.40"), d("7266.68"))));
    // Avant 2026, le taux n'a pas été relu : pas de contribution chiffrée.
    let r = solde(&s, Motif::RuptureConventionnelle, "2025-12-31", Options::default()).await.unwrap();
    assert_eq!(r.indemnite.unwrap().contribution_patronale, None);
}

/// Fin de CDD de 9 mois à 15 € de l'heure (2 275,05 € par mois) : précarité
/// de 10 % sur 20 475,45 €, et dans l'assiette du 1/10e des congés.
#[tokio::test]
async fn fin_de_cdd_precarite_dans_le_dixieme() {
    let s = salarie("1999-05-01", "2026-03-01", "15");
    let r = solde(&s, Motif::FinCdd, "2026-11-30", Options::default()).await.unwrap();
    assert_eq!(r.precarite, Some((d("2047.55"), d("20475.45"))));
    // Période du 1er juin au 30 novembre : 6 mois, 13 650,30 € + 1 365,03 €.
    assert_eq!(r.conges.jours, 15);
    assert_eq!(r.conges.dixieme, d("1501.53"));
    assert_eq!(r.conges.indemnite, d("1501.53"));
    assert!(r.indemnite.is_none());
    assert_eq!(r.portabilite_mois, Some(9));
    // Au-delà de 18 mois : refusé.
    let long = salarie("1999-05-01", "2024-03-01", "15");
    assert!(solde(&long, Motif::FinCdd, "2026-11-30", Options::default()).await.unwrap_err().contains("18 mois"));
}

/// Sortie le 15 décembre 2026 : trois prorata au choix.
#[tokio::test]
async fn prorata_du_dernier_mois_au_choix() {
    let s = salarie("1978-02-04", "2016-04-11", "44");
    let mut r = Vec::new();
    for p in [Prorata::Calendaires, Prorata::Ouvres, Prorata::Ouvrables] {
        let o = solde(&s, Motif::Demission, "2026-12-15", Options { prorata: p, ..Default::default() }).await.unwrap();
        r.push((o.jours_presence_mois, o.jours_mois, o.salaire_mois));
    }
    assert_eq!(r[0], (15, 31, d("3229.10")));
    assert_eq!(r[1], (11, 22, d("3336.74")));
    assert_eq!(r[2], (13, 26, d("3336.74")));
}

/// Préavis non effectué : indemnité compensatrice à la place du salaire ;
/// refusée quand sa durée n'est pas modélisée.
#[tokio::test]
async fn preavis_non_effectue() {
    let s = salarie("1978-02-04", "2016-04-11", "44");
    let opt = || Options { preavis: Preavis::NonEffectue, ..Default::default() };
    let r = solde(&s, Motif::Licenciement, "2026-12-31", opt()).await.unwrap();
    assert!(r.preavis_compense && r.preavis.contains("indemnité compensatrice"));
    let effectue = solde(&s, Motif::Licenciement, "2026-12-31", Options::default()).await.unwrap();
    assert_eq!(r.salaire_mois, effectue.salaire_mois);
    assert!(solde(&s, Motif::Demission, "2026-12-31", opt()).await.is_err());
    assert!(solde(&s, Motif::RuptureConventionnelle, "2026-12-31", opt()).await.is_err());
    let recent = salarie("1990-01-01", "2026-09-01", "20");
    assert!(solde(&recent, Motif::Licenciement, "2026-12-31", opt()).await.is_err());
}

/// Départ volontaire à 64 ans avec 12 ans d'ancienneté : 1/2 mois, tout soumis.
/// Mise à la retraite à 76 ans, 15 ans et 10 mois : 1/4 puis 1/3 de mois.
#[tokio::test]
async fn departs_a_la_retraite() {
    let druss = salarie("1962-07-22", "2014-08-30", "30");
    let r = solde(&druss, Motif::DepartRetraite, "2026-12-31", Options::default()).await.unwrap();
    let i = r.indemnite.as_ref().unwrap();
    assert!(i.soumise);
    assert_eq!(i.montant, d("2275.05"));
    assert_eq!(i.soumise_cotisations(), i.montant);
    assert_eq!(r.portabilite_mois, None);

    let bayaz = salarie("1950-03-01", "2011-03-01", "40");
    let r = solde(&bayaz, Motif::MiseRetraite, "2026-12-31", Options::default()).await.unwrap();
    let i = r.indemnite.as_ref().unwrap();
    // 6 066,80 € × (120/48 + 70/36) = 26 963,56 €.
    assert_eq!(i.legal, d("26963.56"));
    assert_eq!(i.exoneree_csg, i.montant);
    // Avant 67 ans : refusé ; départ volontaire avant 64 ans : refusé.
    let jeune = salarie("1965-05-18", "2013-11-18", "30");
    assert!(solde(&jeune, Motif::MiseRetraite, "2026-12-31", Options::default()).await.is_err());
    assert!(solde(&jeune, Motif::DepartRetraite, "2026-12-31", Options::default()).await.is_err());
}

/// Moteur : une part du brut soumise à la CSG sans abattement entre à 100 %
/// dans l'assiette.
#[tokio::test]
async fn csg_sans_abattement_dans_le_moteur() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, NaiveDate::from_ymd_opt(2026, 12, 31).unwrap()).await.unwrap();
    let mut s: Salarie = serde_json::from_value(serde_json::json!({
        "nom": "T", "prenom": "E", "salaire_brut": "5000", "statut": "non_cadre", "pays": "france"
    })).unwrap();
    s.csg_sans_abattement = d("2000");
    let b = generer_bulletin(s, &ctx, None);
    let csg = b.cotisations.iter().find(|c| c.code == "CSG_DEDUCTIBLE").unwrap();
    // 3 000 × 98,25 % + 2 000 = 4 947,50.
    assert_eq!(csg.base, d("4947.50"));
    nettoyer(&path);
}

/// 13e mois au prorata (choix de l'utilisateur, loi muette) : démission au
/// 30/04/2026, 13e de 1 995 € → 1 995 × 120 jours (1er janvier – 30 avril)
/// ÷ 365 = 655,89 €, ajouté au brut, hors du 1/10e. Embauche en cours
/// d'année : prorata depuis l'embauche. Fin de CDD : dans la précarité.
#[tokio::test]
async fn treizieme_mois_au_prorata() {
    let s = salarie("1985-03-01", "2020-01-06", "15");
    let sans = solde(&s, Motif::Demission, "2026-04-30", Options::default()).await.unwrap();
    let opt = || Options { treizieme: Some(d("1995")), ..Default::default() };
    let r = solde(&s, Motif::Demission, "2026-04-30", opt()).await.unwrap();
    let t = r.treizieme.unwrap();
    assert_eq!((t.jours, t.jours_annee, t.montant), (120, 365, d("655.89")));
    assert_eq!(r.brut_total - sans.brut_total, d("655.89"));
    assert_eq!(r.conges.dixieme, sans.conges.dixieme);
    assert!(r.hypotheses.iter().any(|h| h.contains("13e mois au prorata")));

    let s = salarie("1990-05-05", "2026-03-01", "15");
    let r = solde(&s, Motif::FinCdd, "2026-06-30", opt()).await.unwrap();
    let t = r.treizieme.unwrap();
    assert_eq!(t.jours, 122);
    let (prec, base) = r.precarite.unwrap();
    let sans = solde(&s, Motif::FinCdd, "2026-06-30", Options::default()).await.unwrap();
    assert_eq!(base - sans.precarite.unwrap().1, t.montant);
    assert!(prec > sans.precarite.unwrap().0);
}

/// Forfait jours dans le −1 : démission au 13 mars 2026, 12 jours ouvrés hors
/// contrat (16 au 31 mars) retenus au salaire × 12 ÷ 252.
#[tokio::test]
async fn forfait_jours_sortie() {
    let s = salarie("1980-01-01", "2020-01-06", "30");
    let opt = Options { forfait_jours: Some(218), ..Default::default() };
    let r = solde(&s, Motif::Demission, "2026-03-13", opt).await.unwrap();
    let f = r.forfait.unwrap();
    assert_eq!((f.hors_contrat, f.diviseur), (12, 252));
    let mensuel = r.brut_mensuel;
    let attendu = mensuel - (mensuel * Decimal::from(12) * Decimal::from(12) / Decimal::from(252)).round_dp(2);
    assert_eq!(r.salaire_mois, attendu);
    assert!(r.hypotheses.iter().any(|h| h.contains("Forfait annuel de 218 jours")));
    assert!(r.hypotheses.iter().any(|h| h.contains("§710 et §720")), "SMIC de la réduction générale corrigé");
    let trop = Options { forfait_jours: Some(230), ..Default::default() };
    assert!(solde(&s, Motif::Demission, "2026-03-13", trop).await.is_err());
}

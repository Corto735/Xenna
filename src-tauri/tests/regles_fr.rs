//! Règles France corrigées en décembre 2026 (dossier_regles_france.md, E1 à E6
//! et E8) — chaque cas est inventé et recalculé à la main sur les textes.
//!
//! Taux 2026 : ceux du golden France (bulletin réel 09/2026). SMIC de la
//! réduction générale 2026 : 1 823,03 € (gelé au 01/01, décret n° 2026-509),
//! soit 1 823,03 × 12 / 1 820 = 12,02 € de l'heure. PMSS 2026 : 4 005 €.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::SqlitePool;

use xenna_paie_lib::calculs::{generer_annee, generer_bulletin};
use xenna_paie_lib::db::{init_db, ContextPaie};
use xenna_paie_lib::models::{Bulletin, Pays, Salarie, Statut};

static COMPTEUR: AtomicU64 = AtomicU64::new(0);

async fn base_test() -> (SqlitePool, PathBuf) {
    let n = COMPTEUR.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("xenna_regles_fr_{}_{}.db", std::process::id(), n));
    nettoyer(&path);
    let pool = init_db(&path).await.expect("les migrations doivent passer");
    (pool, path)
}

fn nettoyer(path: &PathBuf) {
    for suffixe in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{}", path.display(), suffixe));
    }
}

fn date(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

fn d(s: &str) -> Decimal {
    s.parse().unwrap()
}

fn salarie(brut: &str, statut: Statut, effectif: &str) -> Salarie {
    Salarie {
        nom: "Règles".into(),
        prenom: "France".into(),
        salaire_brut: d(brut),
        statut,
        alsace_moselle: false,
        pays: Pays::France,
        canton: None, tarif_is: None, assujetti_is: false, regione: None,
        contratto_termine: false, province: None, steuerklasse: None,
        kinderlos: None, land: None, kirchenmitglied: None, region_be: None,
        etp: 100.0,
        entreprise_adaptee: false,
        esat: false,
        convention_idcc: None,
        indemnites_repas: None,
        avantages_nature: Vec::new(),
        tranche_age_ea: None,
        heures_supp_25: 0.0, heures_supp_50: 0.0,
        heures_comp_10: 0.0, heures_comp_25: 0.0,
        heures_struct_25: 0.0, heures_struct_50: 0.0,
        salaire_base: None,
        effectif: Some(effectif.into()),
        anciennete: None,
        taux_pas: None,
        pas_zone: None,
        contrat_court: false,
        ccn_branche: None, ccn_categorie: None, ccn_coefficient: None,
        us_state: None,
        inde_regime: None,
        emirati_national: None,
        taux_at: None, taux_vm: None, mutuelle: None, prevoyance: None, elements: Vec::new(), sans_complement_smic: false, csg_sans_abattement: rust_decimal::Decimal::ZERO, ratio_smic_rg: None, caisse_conges: false, cdd: None, fin_cdd: None, apres_net: None, releve_heures: None, feries_travailles: Vec::new(), forfait_jours: None, astreinte: None, amenagement: None, solidarite: None, commission_bareme: None,
    }
}

/// Ligne attendue : (code, base, taux sal., montant sal., taux pat., montant pat.).
type Attendu = (&'static str, &'static str, &'static str, &'static str, &'static str, &'static str);

/// Toutes les lignes, au centime, et le même ensemble de codes des deux côtés.
fn verifier_lignes(b: &Bulletin, attendues: &[Attendu], contexte: &str) {
    let mut erreurs = Vec::new();
    for (code, base, ts, ms, tp, mp) in attendues {
        let Some(l) = b.cotisations.iter().find(|l| l.code == *code) else {
            erreurs.push(format!("{code} : attendue, absente du bulletin"));
            continue;
        };
        for (nom, obtenu, attendu, tol) in [
            ("base", l.base, d(base), d("0.01")),
            ("taux sal.", l.taux_sal, d(ts), d("0.000001")),
            ("montant sal.", l.montant_sal, d(ms), d("0.01")),
            ("taux pat.", l.taux_pat, d(tp), d("0.000001")),
            ("montant pat.", l.montant_pat, d(mp), d("0.01")),
        ] {
            if (obtenu - attendu).abs() > tol {
                erreurs.push(format!("{code} : {nom} = {obtenu}, attendu {attendu}"));
            }
        }
    }
    for l in &b.cotisations {
        if !attendues.iter().any(|(code, ..)| *code == l.code) {
            erreurs.push(format!(
                "{} : ligne inattendue (base {}, sal. {} = {}, pat. {} = {})",
                l.code, l.base, l.taux_sal, l.montant_sal, l.taux_pat, l.montant_pat
            ));
        }
    }
    assert!(erreurs.is_empty(), "[{contexte}]\n  {}", erreurs.join("\n  "));
}

fn ligne<'a>(b: &'a Bulletin, code: &str) -> &'a xenna_paie_lib::models::LigneCotisation {
    b.cotisations.iter().find(|l| l.code == code)
        .unwrap_or_else(|| panic!("ligne {code} absente"))
}

/// E1, E2, E8 — non-cadre à 2 100 €, 10 heures supplémentaires à 25 %, 03/2026,
/// 10 salariés.
///
/// Taux horaire 2 100 / 151,67 = 13,8458 ; heures 10 × 13,8458 × 1,25 = 173,07 ;
/// brut 2 273,07.
///
/// Réduction générale (CSS art. D241-7) : SMIC 1 823,03 + 10 h × 12,02 =
/// 1 943,23 ; (3 × 1 943,23 / 2 273,07 − 1) / 2 = 0,782 454… ; puissance 1,75
/// = 0,650 943… ; 0,02 + 0,3781 × 0,650 943 = 0,2661 → 2 273,07 × 0,2661 =
/// 604,86. Sans les heures au SMIC, le coefficient tombait à 0,2241.
///
/// CSG/CRDS : assiette totale 2 273,07 × 98,25 % = 2 233,29 ; heures 173,07 ×
/// 98,25 % = 170,04 → lignes ordinaires sur 2 063,25, ligne des heures à 9,70 %
/// (6,80 + 2,40 + 0,50) sur 170,04 = 16,49.
///
/// Exonération d'impôt (CGI art. 81 quater) : cotisations déductibles du mois
/// 156,84 + 9,09 + 71,60 + 19,55 = 257,08 ; leur part sur les heures 173,07 ×
/// 257,08 / 2 273,07 = 19,57, effacée par la réduction salariale de 19,57
/// (173,07 × 11,31 %) → exonération 173,07.
#[tokio::test]
async fn heures_sup_smic_majore_et_csg_non_deductible() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-01")).await.unwrap();
    let mut s = salarie("2100", Statut::NonCadre, "10");
    s.heures_supp_25 = 10.0;
    let b = generer_bulletin(s, &ctx, None);

    verifier_lignes(&b, &[
        // code                   base       t. sal    m. sal    t. pat     m. pat
        ("SS_MALADIE",           "2273.07", "0",      "0",      "0.13",    "295.50"),
        ("SS_VIEILLESSE_PLAF",   "2273.07", "0.069",  "156.84", "0.0855",  "194.35"),
        ("SS_VIEILLESSE_DEPLAF", "2273.07", "0.004",  "9.09",   "0.0211",  "47.96"),
        ("FAMILLE",              "2273.07", "0",      "0",      "0.0525",  "119.34"),
        ("AT_MP",                "2273.07", "0",      "0",      "0.0235",  "53.42"),
        ("CHOMAGE",              "2273.07", "0",      "0",      "0.04",    "90.92"),
        ("AGS",                  "2273.07", "0",      "0",      "0.0025",  "5.68"),
        ("AGIRC_ARRCO_T1",       "2273.07", "0.0315", "71.60",  "0.0472",  "107.29"),
        ("AGIRC_ARRCO_CEG_T1",   "2273.07", "0.0086", "19.55",  "0.0129",  "29.32"),
        ("CSG_DEDUCTIBLE",       "2063.25", "0.068",  "140.30", "0",       "0"),
        ("CSG_NON_DEDUCTIBLE",   "2063.25", "0.024",  "49.52",  "0",       "0"),
        ("CRDS",                 "2063.25", "0.005",  "10.32",  "0",       "0"),
        ("CSG_CRDS_HS",          "170.04",  "0.097",  "16.49",  "0",       "0"),
        ("REDUCTION_FILLON",     "2273.07", "0",      "0",      "-0.2661", "-604.86"),
        ("REDUC_SAL_HS",         "173.07",  "0.1131", "-19.57", "0",       "0"),
        ("DFP_HS",               "173.07",  "0",      "0",      "0",       "-15.00"),
        // Contributions patronales, 10 salariés hors Alsace-Moselle.
        ("FNAL",                 "2273.07", "0",      "0",      "0.0010",  "2.27"),
        ("CSA",                  "2273.07", "0",      "0",      "0.0030",  "6.82"),
        ("DIALOGUE_SOCIAL",      "2273.07", "0",      "0",      "0.00016", "0.36"),
        ("FORMATION_PROF",       "2273.07", "0",      "0",      "0.0055",  "12.50"),
        ("TAXE_APPRENTISSAGE",   "2273.07", "0",      "0",      "0.0059",  "13.41"),
        ("TAXE_APPRENTISSAGE_SOLDE", "2273.07", "0",  "0",      "0.0009",  "2.05"),
    ], "heures sup. 03/2026");

    assert_eq!(b.net_a_payer, d("1818.93"));
    // 2 273,07 − 454,14 + 49,52 + 10,32 + 16,49 = 1 895,26, moins 173,07 exonérés.
    assert_eq!(b.net_imposable, d("1722.19"));
    assert_eq!(b.heures_sup.as_ref().unwrap().exo_fiscale, d("173.07"));

    // La DSN relit le SMIC de la réduction générale (heures comprises) sur
    // « retenu : … € ».
    let expl = &ligne(&b, "REDUCTION_FILLON").explication;
    assert!(expl.contains("retenu : 1 943,23 €") || expl.contains("retenu : 1\u{202f}943,23 €")
        || expl.contains("retenu : 1\u{a0}943,23 €"), "SMIC retenu : {expl}");
    nettoyer(&path);
}

/// Avant 2019, pas de régime d'exonération : pas de ligne CSG/CRDS des heures.
/// Le SMIC de la réduction générale suit quand même les heures (D241-7).
#[tokio::test]
async fn heures_sup_avant_2019_sans_ligne_csg_heures() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2018-06-01")).await.unwrap();
    let mut s = salarie("1800", Statut::NonCadre, "10");
    s.heures_supp_25 = 8.0;
    let b = generer_bulletin(s.clone(), &ctx, None);
    assert!(b.cotisations.iter().all(|l| l.code != "CSG_CRDS_HS"));

    // Même brut sans heures : coefficient plus faible, faute de SMIC augmenté.
    let mut sans = salarie("1800", Statut::NonCadre, "10");
    sans.salaire_brut = b.brut;
    let b_sans = generer_bulletin(sans, &ctx, None);
    let avec = ligne(&b, "REDUCTION_FILLON").taux_pat.abs();
    let sans = ligne(&b_sans, "REDUCTION_FILLON").taux_pat.abs();
    assert!(avec > sans, "SMIC augmenté des heures : {avec} > {sans}");
    nettoyer(&path);
}

/// E3 — cadre à 3 500 €, 03/2026. Prévoyance cadre 3 500 × 1,50 % = 52,50,
/// réintégrée sans abattement : 3 500 × 98,25 % + 52,50 = 3 491,25.
#[tokio::test]
async fn csg_cadre_avec_prevoyance() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-01")).await.unwrap();
    let b = generer_bulletin(salarie("3500", Statut::Cadre, "10"), &ctx, None);
    for (code, montant) in [("CSG_DEDUCTIBLE", "237.40"), ("CSG_NON_DEDUCTIBLE", "83.79"), ("CRDS", "17.46")] {
        let l = ligne(&b, code);
        assert_eq!(l.base, d("3491.25"), "{code}");
        assert_eq!(l.montant_sal, d(montant), "{code}");
    }
    assert_eq!(ligne(&b, "PREVOYANCE_CADRE_MIN").montant_pat, d("52.50"));
    nettoyer(&path);
}

/// E4 — cadre à 18 000 €, 03/2026. Abattement limité à 4 PMSS (16 020) :
/// 16 020 × 98,25 % + 1 980 + prévoyance (4 005 × 1,50 % = 60,08) = 17 779,73.
#[tokio::test]
async fn csg_abattement_limite_a_4_plafonds() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-01")).await.unwrap();
    let b = generer_bulletin(salarie("18000", Statut::Cadre, "10"), &ctx, None);
    for (code, montant) in [("CSG_DEDUCTIBLE", "1209.02"), ("CSG_NON_DEDUCTIBLE", "426.71"), ("CRDS", "88.90")] {
        let l = ligne(&b, code);
        assert_eq!(l.base, d("17779.73"), "{code}");
        assert_eq!(l.montant_sal, d(montant), "{code}");
    }
    nettoyer(&path);
}

/// E5 — non-cadre à 2 500 €, 03/2026. (3 × 1 823,03 / 2 500 − 1) / 2 =
/// 0,593 818 ; puissance 1,75 = 0,401 … ; à 60 salariés Tdelta 0,3821 →
/// 0,1735 (433,75 €) ; à 10 salariés Tdelta 0,3781 → 0,1719 (429,75 €).
/// L'ancienne tranche « 20_249 » reste sous le seuil de 50.
#[tokio::test]
async fn reduction_generale_selon_effectif() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-01")).await.unwrap();
    for (effectif, coeff, montant) in [
        ("60", "-0.1735", "-433.75"),
        ("50", "-0.1735", "-433.75"),
        ("49", "-0.1719", "-429.75"),
        ("10", "-0.1719", "-429.75"),
        ("20_249", "-0.1719", "-429.75"),
        ("250p", "-0.1735", "-433.75"),
    ] {
        let b = generer_bulletin(salarie("2500", Statut::NonCadre, effectif), &ctx, None);
        let l = ligne(&b, "REDUCTION_FILLON");
        assert_eq!(l.taux_pat, d(coeff), "effectif {effectif}");
        assert_eq!(l.montant_pat, d(montant), "effectif {effectif}");
    }
    nettoyer(&path);
}

/// Seuil daté : 20 salariés jusqu'en 2019, 50 depuis 2020 (loi PACTE).
#[tokio::test]
async fn seuil_fnal_date() {
    let (pool, path) = base_test().await;
    for (jour, majore) in [("2019-06-01", true), ("2021-06-01", false)] {
        let ctx = ContextPaie::charger(&pool, date(jour)).await.unwrap();
        let petit = generer_bulletin(salarie("2000", Statut::NonCadre, "10"), &ctx, None);
        let trente = generer_bulletin(salarie("2000", Statut::NonCadre, "30"), &ctx, None);
        let a = ligne(&petit, "REDUCTION_FILLON").taux_pat.abs();
        let b = ligne(&trente, "REDUCTION_FILLON").taux_pat.abs();
        assert_eq!(b > a, majore, "{jour} : 30 salariés {b}, 10 salariés {a}");
    }
    nettoyer(&path);
}

/// E6 — APEC et taxe d'apprentissage en base.
#[tokio::test]
async fn apec_et_taxe_apprentissage() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-01")).await.unwrap();
    assert_eq!(ctx.taux_sal("APEC"), d("0.00024"));
    assert_eq!(ctx.taux_pat("APEC"), d("0.00036"));
    assert_eq!(ctx.taux_pat("TAXE_APPRENTISSAGE"), d("0.0059"));
    assert_eq!(ctx.taux_pat("TAXE_APPRENTISSAGE_SOLDE"), d("0.0009"));

    let ctx = ContextPaie::charger(&pool, date("2017-03-01")).await.unwrap();
    assert_eq!(ctx.taux_sal("APEC"), d("0.00024"));
    nettoyer(&path);
}

/// FNAL de la fonction publique territoriale : lu sur l'effectif numérique.
#[tokio::test]
async fn fnal_fonction_publique_effectif() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-01")).await.unwrap();
    for (effectif, code) in [("60", "FPT_FNAL_50"), ("49", "FPT_FNAL"), ("20_249", "FPT_FNAL"), ("250p", "FPT_FNAL_50")] {
        let mut s = salarie("2800", Statut::NonCadre, effectif);
        s.pays = Pays::FonctionPublique;
        let b = generer_bulletin(s, &ctx, None);
        assert!(b.cotisations.iter().any(|l| l.code == code), "effectif {effectif} → {code}");
    }
    nettoyer(&path);
}

/// Retraite complémentaire complète — cadre à 5 000 €, 03/2026 (PMSS 4 005).
/// Chiffr'Agirc-Arrco 2026 : T1 3,15 / 4,72 ; T2 8,64 / 12,95 (17 % × 127 %,
/// 6,80 / 10,20 hors appel) ; CEG 0,86 / 1,29 (T1) et 1,08 / 1,62 (T2) ; CET
/// 0,14 / 0,21 sur T1 + T2, le salaire dépassant le plafond. APEC 0,024 /
/// 0,036 jusqu'à 4 PMSS. T1 = 4 005, T2 = 995.
#[tokio::test]
async fn retraite_complementaire_cadre_au_dessus_du_plafond() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-01")).await.unwrap();
    let b = generer_bulletin(salarie("5000", Statut::Cadre, "10"), &ctx, None);
    let attendues: [Attendu; 8] = [
        // code                   base       t. sal     m. sal    t. pat     m. pat
        ("AGIRC_ARRCO_T1",       "4005",    "0.0315",  "126.16", "0.0472",  "189.04"),
        ("AGIRC_ARRCO_T2",       "995",     "0.0864",  "85.97",  "0.1295",  "128.85"),
        ("AGIRC_ARRCO_CEG_T1",   "4005",    "0.0086",  "34.44",  "0.0129",  "51.66"),
        ("AGIRC_ARRCO_CEG_T2",   "995",     "0.0108",  "10.75",  "0.0162",  "16.12"),
        ("AGIRC_ARRCO_CET_T1",   "4005",    "0.0014",  "5.61",   "0.0021",  "8.41"),
        ("AGIRC_ARRCO_CET_T2",   "995",     "0.0014",  "1.39",   "0.0021",  "2.09"),
        ("APEC",                 "5000",    "0.00024", "1.20",   "0.00036", "1.80"),
        ("PREVOYANCE_CADRE_MIN", "4005",    "0",       "0",      "0.015",   "60.08"),
    ];
    for (code, base, ts, ms, tp, mp) in attendues {
        let l = ligne(&b, code);
        assert_eq!((l.base, l.taux_sal, l.montant_sal, l.taux_pat, l.montant_pat),
                   (d(base), d(ts), d(ms), d(tp), d(mp)), "{code}");
    }
    nettoyer(&path);
}

/// Non-cadre au-dessus du plafond : CEG T2 et CET, pas d'APEC. Au plafond
/// exactement : ni tranche 2 ni CET.
#[tokio::test]
async fn retraite_complementaire_non_cadre() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-01")).await.unwrap();
    let b = generer_bulletin(salarie("4500", Statut::NonCadre, "10"), &ctx, None);
    // T2 = 495 : CEG 5,35 / 8,02 ; CET T2 0,69 / 1,04.
    let l = ligne(&b, "AGIRC_ARRCO_CEG_T2");
    assert_eq!((l.base, l.montant_sal, l.montant_pat), (d("495"), d("5.35"), d("8.02")));
    let l = ligne(&b, "AGIRC_ARRCO_CET_T2");
    assert_eq!((l.montant_sal, l.montant_pat), (d("0.69"), d("1.04")));
    assert!(b.cotisations.iter().any(|l| l.code == "AGIRC_ARRCO_CET_T1"));
    assert!(b.cotisations.iter().all(|l| l.code != "APEC"));

    let b = generer_bulletin(salarie("4005", Statut::NonCadre, "10"), &ctx, None);
    for code in ["AGIRC_ARRCO_T2", "AGIRC_ARRCO_CEG_T2", "AGIRC_ARRCO_CET_T1", "AGIRC_ARRCO_CET_T2"] {
        assert!(b.cotisations.iter().all(|l| l.code != code), "{code} au plafond");
    }
    nettoyer(&path);
}

/// Avant la fusion de 2019 : ni CEG ni CET en base, donc aucune ligne (AGFF,
/// GMP et ancienne CET AGIRC ne sont pas modélisées). L'APEC existait.
#[tokio::test]
async fn retraite_complementaire_avant_2019() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2018-06-01")).await.unwrap();
    let b = generer_bulletin(salarie("6000", Statut::Cadre, "10"), &ctx, None);
    for code in ["AGIRC_ARRCO_CEG_T2", "AGIRC_ARRCO_CET_T1", "AGIRC_ARRCO_CET_T2"] {
        assert!(b.cotisations.iter().all(|l| l.code != code), "{code} en 2018");
    }
    assert!(b.cotisations.iter().any(|l| l.code == "APEC"));
    nettoyer(&path);
}

/// Projection annuelle : l'effectif pèse sur la réduction générale, au mois
/// comme dans la régularisation. 2 500 €, 2026, 60 salariés : janvier à
/// 2 500 × 0,1735 = 433,75 € (voir reduction_generale_selon_effectif).
#[tokio::test]
async fn projection_annuelle_selon_effectif() {
    let (pool, path) = base_test().await;
    let grand = generer_annee(&pool, d("2500"), Statut::NonCadre, 2026, 100.0, Some("60".into()))
        .await.unwrap();
    let petit = generer_annee(&pool, d("2500"), Statut::NonCadre, 2026, 100.0, Some("10".into()))
        .await.unwrap();
    assert_eq!(grand.lignes[0].fillon_simple, d("433.75"));
    assert_eq!(grand.lignes[0].fillon_regularise, d("433.75"));
    assert_eq!(petit.lignes[0].fillon_regularise, d("429.75"));
    assert!(grand.total_fillon > petit.total_fillon);
    nettoyer(&path);
}

/// Lot B — cadre à 3 500 €, 03/2026, 60 salariés, AT 1,50 % et versement
/// mobilité 2,95 % saisis. FNAL 0,50 % sur la totalité, formation 1 %, PEEC
/// 0,45 %, forfait social 8 % sur la prévoyance (3 500 × 1,50 % = 52,50).
#[tokio::test]
async fn contributions_patronales_entreprise_de_60() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-01")).await.unwrap();
    let mut s = salarie("3500", Statut::Cadre, "60");
    s.taux_at = Some("0.0150".into());
    s.taux_vm = Some("0.0295".into());
    let b = generer_bulletin(s, &ctx, None);
    for (code, base, taux, montant) in [
        ("AT_MP",                    "3500",  "0.0150",  "52.50"),
        ("FNAL_DEPLAFONNE",          "3500",  "0.0050",  "17.50"),
        ("CSA",                      "3500",  "0.0030",  "10.50"),
        ("DIALOGUE_SOCIAL",          "3500",  "0.00016", "0.56"),
        ("FORMATION_PROF",           "3500",  "0.0100",  "35.00"),
        ("TAXE_APPRENTISSAGE",       "3500",  "0.0059",  "20.65"),
        ("TAXE_APPRENTISSAGE_SOLDE", "3500",  "0.0009",  "3.15"),
        ("PEEC",                     "3500",  "0.0045",  "15.75"),
        ("FORFAIT_SOCIAL_PREV",      "52.50", "0.08",    "4.20"),
        ("VERSEMENT_MOBILITE",       "3500",  "0.0295",  "103.25"),
    ] {
        let l = ligne(&b, code);
        assert_eq!((l.base, l.taux_pat, l.montant_pat), (d(base), d(taux), d(montant)), "{code}");
    }
    assert!(b.cotisations.iter().all(|l| l.code != "FNAL"));
    nettoyer(&path);
}

/// Sous les seuils : ni PEEC, ni forfait social, ni versement mobilité même
/// saisi ; FNAL plafonné. Alsace-Moselle : taxe d'apprentissage à 0,44 % sans
/// solde. 2018, 30 salariés : seuils de 20 (FNAL et PEEC dus).
#[tokio::test]
async fn contributions_patronales_seuils() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-01")).await.unwrap();
    let mut s = salarie("5000", Statut::Cadre, "10");
    s.taux_vm = Some("0.0295".into());
    s.alsace_moselle = true;
    let b = generer_bulletin(s, &ctx, None);
    for code in ["PEEC", "FORFAIT_SOCIAL_PREV", "VERSEMENT_MOBILITE", "FNAL_DEPLAFONNE",
                 "TAXE_APPRENTISSAGE", "TAXE_APPRENTISSAGE_SOLDE"] {
        assert!(b.cotisations.iter().all(|l| l.code != code), "{code} sous les seuils");
    }
    let l = ligne(&b, "FNAL");
    // 4 005 × 0,10 % = 4,005 : arrondi au pair, comme tout le moteur.
    assert_eq!((l.base, l.montant_pat), (d("4005"), d("4.00")));
    assert_eq!(ligne(&b, "TAXE_APPRENTISSAGE_AM").montant_pat, d("22.00"));

    let ctx = ContextPaie::charger(&pool, date("2018-06-01")).await.unwrap();
    let b = generer_bulletin(salarie("2500", Statut::NonCadre, "30"), &ctx, None);
    assert!(b.cotisations.iter().any(|l| l.code == "PEEC"));
    assert!(b.cotisations.iter().any(|l| l.code == "FNAL_DEPLAFONNE"));
    assert_eq!(ligne(&b, "FORMATION_PROF").taux_pat, d("0.0100"));
    nettoyer(&path);
}

/// Lot A — non-cadre à 2 500 €, 03/2026, 20 salariés. Mutuelle au forfait
/// (30 € salarié, 45 € employeur), prévoyance 0,40 % / 0,60 % du brut.
/// Assiette CSG : 2 500 × 98,25 % + 45 + 15 = 2 516,25. Net imposable :
/// part patronale santé (45 €) réintégrée. Forfait social : 8 % × 60 = 4,80.
#[tokio::test]
async fn mutuelle_et_prevoyance() {
    use xenna_paie_lib::models::ContratCollectif;
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-01")).await.unwrap();
    let sans = generer_bulletin(salarie("2500", Statut::NonCadre, "20"), &ctx, None);
    let mut s = salarie("2500", Statut::NonCadre, "20");
    s.mutuelle = Some(ContratCollectif { assiette: "forfait".into(), sal: "30".into(), pat: "45".into(), ..Default::default() });
    s.prevoyance = Some(ContratCollectif { assiette: "brut".into(), sal: "0.0040".into(), pat: "0.0060".into(), ..Default::default() });
    let b = generer_bulletin(s, &ctx, None);
    let m = ligne(&b, "MUTUELLE");
    assert_eq!((m.montant_sal, m.montant_pat), (d("30"), d("45")));
    let p = ligne(&b, "PREVOYANCE_CONV");
    assert_eq!((p.base, p.montant_sal, p.montant_pat), (d("2500"), d("10.00"), d("15.00")));
    assert_eq!(ligne(&b, "CSG_DEDUCTIBLE").base, d("2516.25"));
    let f = ligne(&b, "FORFAIT_SOCIAL_PREV");
    assert_eq!((f.base, f.montant_pat), (d("60.00"), d("4.80")));
    // Net imposable : − 40 € de parts salariales, − 5,82 € de CSG/CRDS sur les
    // 60 € ajoutés à l'assiette, + 1,74 € de CSG non déductible et CRDS
    // réintégrées, + 45 € de part patronale santé = + 0,92 €.
    assert_eq!(b.net_imposable - sans.net_imposable, d("0.92"));
    nettoyer(&path);
}

/// Lot A — prévoyance à deux taux (2 % / 3 % sur T1 et T B, répartis 50/50 :
/// 1 % + 1 % puis 1,5 % + 1,5 %) et mutuelle sur la tranche 1. Cadre à 6 000 €,
/// 03/2026, 20 salariés : T1 = 4 005, T B = 1 995. Dispense : aucune ligne.
#[tokio::test]
async fn prevoyance_deux_taux_et_dispense() {
    use xenna_paie_lib::models::ContratCollectif;
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-01")).await.unwrap();
    let mut s = salarie("6000", Statut::Cadre, "20");
    s.mutuelle = Some(ContratCollectif { assiette: "t1".into(), sal: "0.0100".into(), pat: "0.0100".into(), ..Default::default() });
    s.prevoyance = Some(ContratCollectif { assiette: "t1_t2".into(), motif: String::new(), sal: "0.0100".into(), pat: "0.0100".into(),
        sal_t2: "0.0150".into(), pat_t2: "0.0150".into() });
    let b = generer_bulletin(s, &ctx, None);
    let m = ligne(&b, "MUTUELLE");
    assert_eq!((m.base, m.montant_pat), (d("4005"), d("40.05")));
    let t1 = ligne(&b, "PREVOYANCE_CONV");
    assert_eq!((t1.base, t1.montant_sal, t1.montant_pat), (d("4005"), d("40.05"), d("40.05")));
    let t2 = ligne(&b, "PREVOYANCE_CONV_T2");
    // 1 995 × 1,5 % = 29,925 : arrondi au pair, comme tout le moteur.
    assert_eq!((t2.base, t2.montant_sal, t2.montant_pat), (d("1995"), d("29.92"), d("29.92")));
    // Forfait social : mutuelle + deux tranches + prévoyance cadre 1,50 % T1 (60,08).
    let f = ligne(&b, "FORFAIT_SOCIAL_PREV");
    let cadre = ligne(&b, "PREVOYANCE_CADRE_MIN").montant_pat;
    assert_eq!(f.base, d("40.05") + d("40.05") + d("29.92") + cadre);

    let mut s = salarie("2500", Statut::NonCadre, "20");
    s.mutuelle = Some(ContratCollectif { assiette: "dispense".into(), ..Default::default() });
    let b = generer_bulletin(s, &ctx, None);
    assert!(b.cotisations.iter().all(|l| l.code != "MUTUELLE"));
    assert!(b.alertes.iter().any(|a| a.code == "mutuelle_dispense"));
    nettoyer(&path);
}

// ── Réduction générale dégressive unique (BOSS, rubrique en vigueur au
//    01/08/2026) ─────────────────────────────────────────────────────────────

/// §1160 : 20 salariés, 1,3 SMIC (valeur du 01/01/2026, 1 823,03 €) →
/// coefficient 0,1998 ; imputation 33,80 / 39,81 sur l'Urssaf, le reste sur
/// l'Agirc-Arrco. Le SMIC reste figé en décembre malgré la hausse du 01/12.
#[tokio::test]
async fn rgdu_exemple_imputation_1160() {
    let (pool, path) = base_test().await;
    for mois in ["2026-03-31", "2026-12-31"] {
        let ctx = ContextPaie::charger(&pool, date(mois)).await.unwrap();
        let brut = (d("1823.03") * d("1.3")).round_dp(2);
        let b = generer_bulletin(salarie(&brut.to_string(), Statut::NonCadre, "20"), &ctx, None);
        let l = ligne(&b, "REDUCTION_FILLON");
        assert_eq!(l.taux_pat, d("-0.1998"), "{mois}");
        assert!(l.explication.contains("× 0,338 ÷ 0,3981"), "{}", l.explication);
        let urssaf = (-l.montant_pat * d("0.338") / d("0.3981")).round_dp(2);
        assert!(l.explication.contains(&format!("{} €", urssaf.to_string().replace('.', ","))), "{}", l.explication);
    }
    nettoyer(&path);
}

/// §860 : forfait de 215 jours → SMIC × 215 ÷ 218 ; §710 : entrée en cours
/// de mois au forfait → SMIC corrigé du rapport salaire dû ÷ salaire du mois
/// entier, d'où le MÊME coefficient qu'un mois complet (brut et SMIC réduits
/// dans la même proportion).
#[tokio::test]
async fn rgdu_forfait_jours_860_et_entree_710() {
    use xenna_paie_lib::calculs::forfait_jours::ForfaitJours;
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-31")).await.unwrap();
    let fj = |jours: &str, entree: Option<&str>| ForfaitJours { jours: jours.into(), entree: entree.map(Into::into), ..Default::default() };
    let avec = |f: ForfaitJours| {
        let mut s = salarie("2600", Statut::Cadre, "20");
        s.salaire_base = Some("2600".into());
        s.forfait_jours = Some(f);
        generer_bulletin(s, &ctx, None)
    };
    // 215 jours : SMIC de référence 1 823,03 × 215 / 218 = 1 797,94.
    let b = avec(fj("215", None));
    let l = ligne(&b, "REDUCTION_FILLON");
    assert!(l.explication.contains("215 ÷ 218") && l.explication.contains("1\u{a0}797,94"), "{}", l.explication);
    // 218 jours, mois complet puis entrée le 16 mars.
    let plein = ligne(&avec(fj("218", None)), "REDUCTION_FILLON").taux_pat;
    let b = avec(fj("218", Some("2026-03-16")));
    assert!(b.brut < d("2600"));
    assert_eq!(ligne(&b, "REDUCTION_FILLON").taux_pat, plein);
    nettoyer(&path);
}

/// BOSS RGDU §420-430 : employeur affilié à une caisse de congés payés →
/// coefficient × 100/90 avant l'arrondi ; congé pris : retenue seule,
/// indemnité versée par la caisse, SMIC hors jours de congé.
#[tokio::test]
async fn rgdu_caisse_conges_payes() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-31")).await.unwrap();
    let brut = (d("1823.03") * d("1.3")).round_dp(2).to_string();
    let sans = generer_bulletin(salarie(&brut, Statut::NonCadre, "20"), &ctx, None);
    let mut s = salarie(&brut, Statut::NonCadre, "20");
    s.caisse_conges = true;
    let avec = generer_bulletin(s.clone(), &ctx, None);
    // 0,1998 sans caisse ; avec : coefficient non arrondi × 100/90, arrondi à 4 dp.
    assert_eq!(ligne(&sans, "REDUCTION_FILLON").taux_pat, d("-0.1998"));
    let c = -ligne(&avec, "REDUCTION_FILLON").taux_pat;
    assert!(c > d("0.2219") && c < d("0.2222"), "{c}");
    assert!(ligne(&avec, "REDUCTION_FILLON").explication.contains("100/90"));
    assert_eq!(avec.net_a_payer, sans.net_a_payer, "la majoration ne touche pas le net");

    // Congé pris du 9 au 13 mars (5 jours ouvrés) : retenue sans indemnité.
    let mut s2 = s.clone();
    s2.salaire_base = Some(brut.clone());
    let abs = xenna_paie_lib::models::AbsenceInput {
        type_arret: "conge".into(), date_debut: "2026-03-09".into(), date_fin: "2026-03-13".into(),
        methode: "moyens".into(), jours_type: "ouvres".into(), heures_mois: None,
        convention_idcc: None, compteurs: None, jours_forfait: None,
    };
    let b = generer_bulletin(s2, &ctx, Some(&abs));
    let cp = b.conges.as_ref().expect("congé");
    assert_eq!(cp.indemnite, Decimal::ZERO);
    assert_eq!(cp.methode_indemnite, "caisse");
    assert!(b.brut < avec.brut);
    assert!(b.alertes.iter().any(|a| a.code == "caisse_cp_conge"));
    // SMIC corrigé du rapport salaire versé ÷ salaire du mois : le coefficient
    // reste celui du mois complet (brut et SMIC réduits ensemble).
    let l = ligne(&b, "REDUCTION_FILLON");
    assert!(l.explication.contains("Absence"), "{}", l.explication);
    assert_eq!(-l.taux_pat, c);

    // Avant 2026 : pas de majoration, alerte.
    let ctx25 = ContextPaie::charger(&pool, date("2025-03-31")).await.unwrap();
    let b25 = generer_bulletin(s, &ctx25, None);
    assert!(b25.alertes.iter().any(|a| a.code == "caisse_cp_avant_2026"));
    assert!(!ligne(&b25, "REDUCTION_FILLON").explication.contains("100/90"));
    nettoyer(&path);
}

/// Mutuelle : motifs de dispense (CSS D911-2, R242-1-6), régime local
/// d'Alsace-Moselle (D911-2 3° d : AUTRE emploi seulement ; D911-1-1),
/// versement santé (L911-7-1, D911-8 ; forfaits 2026 22,27 € et 7,44 €).
#[tokio::test]
async fn mutuelle_dispenses_alsace_et_versement_sante() {
    use xenna_paie_lib::models::ContratCollectif;
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-31")).await.unwrap();
    let dispense = |motif: &str| Some(ContratCollectif { assiette: "dispense".into(), motif: motif.into(), ..Default::default() });
    let code = |b: &Bulletin, c: &str| b.alertes.iter().any(|a| a.code == c);

    // Régime local au titre de son propre emploi : pas une dispense.
    let mut s = salarie("2500", Statut::NonCadre, "20");
    s.alsace_moselle = true;
    s.mutuelle = dispense("regime_local");
    let b = generer_bulletin(s.clone(), &ctx, None);
    assert!(code(&b, "mutuelle_regime_local"));
    assert!(!code(&b, "mutuelle_dispense"));
    assert!(b.cotisations.iter().all(|c| c.code != "MUTUELLE"));

    // Autre emploi (ayant droit du conjoint) : dispense de droit.
    s.mutuelle = dispense("autre_emploi");
    assert!(code(&generer_bulletin(s.clone(), &ctx, None), "mutuelle_motif_autre_emploi"));

    // CDD court : versement santé 22,27 × 125 % = 27,84 € ; 7,44 × 125 % = 9,30 € en Alsace-Moselle.
    let mut c = salarie("2500", Statut::NonCadre, "20");
    let sans = generer_bulletin(c.clone(), &ctx, None);
    c.mutuelle = dispense("cdd_court");
    let b = generer_bulletin(c.clone(), &ctx, None);
    let vs = b.frais_professionnels.iter().find(|f| f.code == "VERSEMENT_SANTE").expect("versement santé");
    assert_eq!(vs.montant, d("27.84"));
    assert!(b.net_a_payer > sans.net_a_payer && b.net_a_payer < sans.net_a_payer + d("27.84"), "CSG/CRDS retenues");
    assert!(b.net_imposable > sans.net_imposable);
    assert!(b.cotisations.iter().any(|l| l.code == "FORFAIT_SOCIAL_PREV"), "forfait social dès 11 salariés");
    c.alsace_moselle = true;
    let b = generer_bulletin(c.clone(), &ctx, None);
    assert_eq!(b.frais_professionnels.iter().find(|f| f.code == "VERSEMENT_SANTE").unwrap().montant, d("9.30"));
    // Avant 2026 : forfait non versé en base, rien de calculé.
    let ctx25 = ContextPaie::charger(&pool, date("2025-03-31")).await.unwrap();
    assert!(generer_bulletin(c, &ctx25, None).frais_professionnels.iter().all(|f| f.code != "VERSEMENT_SANTE"));

    // Part employeur sous la moitié ; tarif régime local rappelé.
    let mut m = salarie("2500", Statut::NonCadre, "20");
    m.alsace_moselle = true;
    m.mutuelle = Some(ContratCollectif { assiette: "forfait".into(), sal: "40".into(), pat: "20".into(), ..Default::default() });
    let b = generer_bulletin(m, &ctx, None);
    assert!(code(&b, "mutuelle_part_employeur") && code(&b, "mutuelle_regime_local_tarif"));
    nettoyer(&path);
}

/// Chaque cotisation française porte son histoire (crate::anecdotes) : privé
/// avec un maximum d'options (cadre au-delà du plafond, 60 salariés, Alsace-
/// Moselle, mutuelle, prévoyance, versement mobilité, heures supp.) et FPT.
#[tokio::test]
async fn chaque_cotisation_francaise_a_son_anecdote() {
    use xenna_paie_lib::models::ContratCollectif;
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-31")).await.unwrap();
    let mut manquants = std::collections::BTreeSet::new();
    let mut verifier = |b: &Bulletin| for l in &b.cotisations {
        if !l.explication.contains('\u{2}') { manquants.insert(l.code.clone()); }
    };
    for (brut, statut, eff) in [("9000", Statut::Cadre, "60"), ("1900", Statut::NonCadre, "10"), ("2600", Statut::NonCadre, "250")] {
        let mut s = salarie(brut, statut, eff);
        s.alsace_moselle = true;
        s.taux_vm = Some("0.0200".into());
        s.taux_at = Some("0.0150".into());
        s.heures_supp_25 = 4.0;
        s.salaire_base = Some(brut.into());
        s.mutuelle = Some(ContratCollectif { assiette: "forfait".into(), sal: "30".into(), pat: "30".into(), ..Default::default() });
        s.prevoyance = Some(ContratCollectif { assiette: "t1_t2".into(), sal: "0.0050".into(), pat: "0.0050".into(),
            sal_t2: "0.0100".into(), pat_t2: "0.0100".into(), ..Default::default() });
        verifier(&generer_bulletin(s, &ctx, None));
    }
    let mut esat = salarie("1015", Statut::NonCadre, "10");
    esat.esat = true;
    verifier(&generer_bulletin(esat, &ctx, None));
    let mut hors_am = salarie("2600", Statut::NonCadre, "60");
    hors_am.alsace_moselle = false;
    hors_am.cdd = Some(Default::default());
    verifier(&generer_bulletin(hors_am, &ctx, None));
    let mut fpt = salarie("2800", Statut::NonCadre, "60");
    fpt.pays = Pays::FonctionPublique;
    verifier(&generer_bulletin(fpt, &ctx, None));
    assert!(manquants.is_empty(), "sans anecdote : {manquants:?}");
    nettoyer(&path);
}

/// CDD : contribution CPF-CDD de 1 % (L6331-6, depuis 2022) et indemnité de
/// fin de contrat de 10 % de la rémunération totale (L1243-8), comptée dans le
/// brut, donc cotisée et imposable ; cas où elle n'est pas due (L1243-10).
#[tokio::test]
async fn cdd_contribution_cpf_et_indemnite_de_fin() {
    use xenna_paie_lib::calculs::cdd::{Cdd, FinCdd};
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-31")).await.unwrap();
    let code = |b: &Bulletin, c: &str| b.alertes.iter().any(|a| a.code == c);
    let cdd = |motif: &str| Some(Cdd { motif: motif.into() });

    let mut s = salarie("2100", Statut::NonCadre, "20");
    s.salaire_base = Some("2100".into());
    let cdi = generer_bulletin(s.clone(), &ctx, None);
    assert!(cdi.cotisations.iter().all(|l| l.code != "CPF_CDD"));

    s.cdd = cdd("accroissement");
    let b = generer_bulletin(s.clone(), &ctx, None);
    let l = ligne(&b, "CPF_CDD");
    assert_eq!((l.base, l.taux_pat, l.montant_pat), (d("2100"), d("0.01"), d("21.00")));
    assert_eq!(b.brut, cdi.brut);

    // Saisonnier et alternance : pas de CPF-CDD ; usage : due.
    for (motif, due) in [("saisonnier", false), ("cui", false), ("professionnalisation", false), ("usage", true)] {
        s.cdd = cdd(motif);
        let b = generer_bulletin(s.clone(), &ctx, None);
        assert_eq!(b.cotisations.iter().any(|l| l.code == "CPF_CDD"), due, "{motif}");
    }
    // Avant 2022 : non recouvrée avec la paie.
    s.cdd = cdd("accroissement");
    let ctx21 = ContextPaie::charger(&pool, date("2021-06-30")).await.unwrap();
    let b21 = generer_bulletin(s.clone(), &ctx21, None);
    assert!(b21.cotisations.iter().all(|l| l.code != "CPF_CDD") && code(&b21, "cdd_cpf_avant_2022"));

    // Fin au terme : 10 % de (5 000 + 2 100) = 710 € dans le brut, puis
    // l'indemnité de congés : 1/10 de (7 100 + 710) = 781 € (F24661).
    s.fin_cdd = Some(FinCdd { remuneration_anterieure: Some(d("5000")), ..Default::default() });
    let b = generer_bulletin(s.clone(), &ctx, None);
    let r = b.salarie.fin_cdd.as_ref().unwrap().resultat.clone().unwrap();
    let p = r.precarite.clone().expect("indemnité due");
    assert_eq!((p.base, p.montant), (d("7100"), d("710.00")));
    let i = r.iccp.clone().expect("indemnité de congés due");
    assert_eq!((i.base, i.montant), (d("7810.00"), d("781.00")));
    assert_eq!(b.brut, d("3591.00"));
    assert_eq!(ligne(&b, "CPF_CDD").base, d("3591.00"));
    assert!(b.net_imposable > cdi.net_imposable + d("1200"));
    assert!(code(&b, "cdd_ifc") && code(&b, "cdd_iccp_dixieme") && !code(&b, "cdd_ifc_cumul"));

    // Jours saisis : 7,5 acquis, 2,5 pris → 5/7,5 du dixième (520,67 €)
    // contre le maintien 2 100 / 26 × 5 (403,85 €).
    let jours = |acq: &str, pris: &str| FinCdd { remuneration_anterieure: Some(d("5000")),
        conges_acquis: Some(d(acq)), conges_pris: Some(d(pris)), ..Default::default() };
    s.fin_cdd = Some(jours("7.5", "2.5"));
    let b = generer_bulletin(s.clone(), &ctx, None);
    let i = b.salarie.fin_cdd.as_ref().unwrap().resultat.as_ref().unwrap().iccp.clone().unwrap();
    assert_eq!((i.dixieme, i.maintien, i.montant), (d("520.67"), Some(d("403.85")), d("520.67")));
    assert_eq!(b.brut, d("3330.67"));
    assert!(code(&b, "cdd_iccp"));
    // Tous les jours pris : rien ; caisse de congés : versée par la caisse.
    s.fin_cdd = Some(jours("5", "5"));
    let b = generer_bulletin(s.clone(), &ctx, None);
    assert!(b.brut == d("2810.00") && code(&b, "cdd_iccp_solde"));
    s.fin_cdd = Some(FinCdd { remuneration_anterieure: Some(d("5000")), ..Default::default() });
    s.caisse_conges = true;
    let b = generer_bulletin(s.clone(), &ctx, None);
    assert!(b.brut == d("2810.00") && code(&b, "cdd_iccp_caisse"));
    s.caisse_conges = false;
    // Jours pris sans les jours acquis : non chiffrée, alerte.
    s.fin_cdd = Some(FinCdd { conges_pris: Some(d("2")), ..Default::default() });
    assert!(code(&generer_bulletin(s.clone(), &ctx, None), "cdd_iccp_acquis"));

    // Sans la rémunération antérieure : le seul mois, et une alerte.
    // 2 100 + 210 de précarité + 231 de congés.
    s.fin_cdd = Some(FinCdd::default());
    let b = generer_bulletin(s.clone(), &ctx, None);
    assert_eq!(b.brut, d("2541.00"));
    assert!(code(&b, "cdd_ifc_cumul"));

    // Précarité non due : poursuite en CDI (ni congés : L1242-16), contrat
    // d'usage (sauf accord), faute grave ; l'indemnité de congés reste due
    // hors CDI (L3141-28 : quelle que soit l'origine de la rupture).
    for (motif, issue, alerte, brut) in [("accroissement", "cdi", "cdd_iccp_cdi", "2100"),
                                         ("usage", "terme", "cdd_ifc_non_due", "2310.00"),
                                         ("remplacement", "faute_grave", "cdd_ifc_non_due", "2310.00")] {
        s.cdd = cdd(motif);
        s.fin_cdd = Some(FinCdd { issue: issue.into(), ..Default::default() });
        let b = generer_bulletin(s.clone(), &ctx, None);
        assert_eq!(b.brut, d(brut), "{motif} {issue}");
        assert!(code(&b, alerte), "{motif} {issue}");
    }
    s.fin_cdd = Some(FinCdd { issue: "terme".into(), due_par_accord: true, ..Default::default() });
    s.cdd = cdd("usage");
    assert_eq!(generer_bulletin(s.clone(), &ctx, None).brut, d("2541.00"));

    // Fin de CDD saisie sur un CDI : rien, et une alerte.
    s.cdd = None;
    let b = generer_bulletin(s, &ctx, None);
    assert_eq!(b.brut, d("2100"));
    assert!(code(&b, "cdd_fin_sans_cdd"));
    nettoyer(&path);
}

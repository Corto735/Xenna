//! Heures supplémentaires et complémentaires — saisies par taux de majoration.
//!
//! Chaque tranche saisie est payée au taux horaire de BASE (salaire de base /
//! heures contractuelles) multiplié par sa majoration, sans aucun découpage
//! automatique : 12 h saisies à +25 % restent 12 h à +25 %.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::SqlitePool;

use xenna_paie_lib::calculs::generer_bulletin;
use xenna_paie_lib::db::{init_db, ContextPaie};
use xenna_paie_lib::models::{Pays, Salarie, Statut};

static COMPTEUR: AtomicU64 = AtomicU64::new(0);

async fn base_test() -> (SqlitePool, PathBuf) {
    let n = COMPTEUR.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("xenna_hs_{}_{}.db", std::process::id(), n));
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

fn salarie(base: &str, etp: f64) -> Salarie {
    Salarie {
        nom: "Test".into(),
        prenom: "Heures".into(),
        salaire_brut: base.parse().unwrap(),
        statut: Statut::NonCadre,
        alsace_moselle: false,
        pays: Pays::France,
        canton: None,
        tarif_is: None,
        assujetti_is: false,
        regione: None,
        contratto_termine: false,
        province: None,
        steuerklasse: None,
        kinderlos: None,
        land: None,
        kirchenmitglied: None,
        region_be: None,
        etp,
        entreprise_adaptee: false,
        esat: false,
        convention_idcc: None,
        indemnites_repas: None,
        avantages_nature: Vec::new(),
        tranche_age_ea: None,
        heures_supp_25: 0.0,
        heures_supp_50: 0.0,
        heures_comp_10: 0.0,
        heures_comp_25: 0.0,
        heures_struct_25: 0.0,
        heures_struct_50: 0.0,
        salaire_base: Some(base.into()),
        effectif: Some("moins20".into()),
        anciennete: None,
        taux_pas: None,
        pas_zone: None,
        contrat_court: false,
        ccn_branche: None, ccn_categorie: None, ccn_coefficient: None,
        us_state: None,
        inde_regime: None,
        emirati_national: None,
        taux_at: None, taux_vm: None, mutuelle: None, prevoyance: None, elements: Vec::new(), sans_complement_smic: false, csg_sans_abattement: rust_decimal::Decimal::ZERO, apres_net: None, releve_heures: None, feries_travailles: Vec::new(),
    }
}

/// Taux horaire de base, arrondi comme le fait le moteur (4 décimales).
fn taux_horaire(base: Decimal, etp: Decimal) -> Decimal {
    (base / (dec!(151.67) * etp / dec!(100))).round_dp(4)
}

/// Temps plein : les tranches +25 % et +50 % sont prises telles quelles, chacune
/// arrondie au centime comme une ligne de bulletin.
#[tokio::test]
async fn heures_supp_par_taux() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-15")).await.unwrap();

    let mut s = salarie("3000.00", 100.0);
    s.heures_supp_25 = 12.0; // au-delà des 8 h : aucun basculement vers +50 %
    s.heures_supp_50 = 3.0;
    let b = generer_bulletin(s, &ctx, None);
    let hs = b.heures_sup.expect("des heures supp sont saisies");

    let th = taux_horaire(dec!(3000), dec!(100));
    let attendu = (dec!(12) * th * dec!(1.25)).round_dp(2) + (dec!(3) * th * dec!(1.50)).round_dp(2);
    assert_eq!(hs.taux_horaire, th);
    assert_eq!(hs.h_supp_25, 12.0);
    assert_eq!(hs.h_supp_50, 3.0);
    assert_eq!(hs.gain_hs, attendu);
    assert_eq!(hs.gain_hc, Decimal::ZERO);
    assert_eq!(b.brut, dec!(3000) + attendu, "la majoration s'ajoute au brut");
    // Déduction forfaitaire patronale : sur TOUTES les heures supp, quel que soit le taux.
    assert_eq!(hs.deduction_patronale, (dec!(15) * dec!(1.50)).round_dp(2));

    nettoyer(&path);
}

/// Temps partiel : les tranches +10 % et +25 % sont prises telles quelles, au
/// taux horaire de base proratisé par l'ETP.
#[tokio::test]
async fn heures_comp_par_taux() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-15")).await.unwrap();

    let mut s = salarie("2000.00", 80.0);
    s.heures_comp_10 = 20.0; // au-delà du dixième (12,13 h) : aucun basculement
    s.heures_comp_25 = 4.0;
    let b = generer_bulletin(s, &ctx, None);
    let hs = b.heures_sup.expect("des heures complémentaires sont saisies");

    let th = taux_horaire(dec!(2000), dec!(80));
    let attendu = (dec!(20) * th * dec!(1.10)).round_dp(2) + (dec!(4) * th * dec!(1.25)).round_dp(2);
    assert_eq!(hs.h_comp_10, 20.0);
    assert_eq!(hs.h_comp_25, 4.0);
    assert_eq!(hs.gain_hc, attendu);
    assert_eq!(hs.gain_hs, Decimal::ZERO);
    assert_eq!(b.brut, dec!(2000) + attendu);
    // Pas de déduction forfaitaire patronale sur les heures complémentaires.
    assert_eq!(hs.deduction_patronale, Decimal::ZERO);
    assert!(hs.reduction_salariale > Decimal::ZERO, "la réduction salariale vaut aussi pour les HC");

    nettoyer(&path);
}

/// Aucune heure saisie : pas de bloc heures sup dans le bulletin.
#[tokio::test]
async fn sans_heures() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-15")).await.unwrap();

    let b = generer_bulletin(salarie("3000.00", 100.0), &ctx, None);
    assert!(b.heures_sup.is_none());
    assert_eq!(b.brut, dec!(3000));

    nettoyer(&path);
}

/// Heures supp. structurelles (39 h → 17,33 h/mois à +25 %) : suivies à part des
/// heures ponctuelles, mais mêmes majorations et mêmes exonérations.
#[tokio::test]
async fn heures_structurelles_distinctes() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-15")).await.unwrap();

    let mut s = salarie("2000.00", 100.0);
    s.heures_struct_25 = 17.33;
    s.heures_supp_25 = 2.0;
    let b = generer_bulletin(s, &ctx, None);
    let hs = b.heures_sup.expect("des heures supp. sont saisies");

    let th = taux_horaire(dec!(2000), dec!(100));
    let struct_attendu = (dec!(17.33) * th * dec!(1.25)).round_dp(2);
    let ponct_attendu = (dec!(2) * th * dec!(1.25)).round_dp(2);
    assert_eq!(hs.h_struct_25, 17.33);
    assert_eq!(hs.h_supp_25, 2.0, "les heures ponctuelles ne sont pas mêlées aux structurelles");
    assert_eq!(hs.gain_hs_struct, struct_attendu);
    assert_eq!(hs.gain_hs, ponct_attendu);
    assert_eq!(b.brut, dec!(2000) + struct_attendu + ponct_attendu);
    // Exonérations : déduction patronale sur toutes les heures supp.
    assert_eq!(hs.deduction_patronale, (dec!(19.33) * dec!(1.50)).round_dp(2));
    assert!(hs.reduction_salariale > Decimal::ZERO);

    nettoyer(&path);
}

/// Lot F — un relevé hebdomadaire donne le même bulletin que les heures
/// saisies par taux qu'il produit, et remplace celles-ci.
#[tokio::test]
async fn releve_hebdomadaire_remplace_la_saisie_par_taux() {
    use xenna_paie_lib::calculs::temps_travail::ReleveHeures;
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-15")).await.unwrap();

    // 46 h (8 à +25 %, 3 à +50 %) + 38h30 (3,5 à +25 %) + 35 h + 40 h (5 à +25 %).
    let mut avec = salarie("3000.00", 100.0);
    avec.heures_supp_25 = 99.0; // ignorée : le relevé fait foi
    avec.releve_heures = Some(ReleveHeures {
        semaines: ["46", "38h30", "35", "40h"].iter().map(|s| s.to_string()).collect(),
    });
    let mut par_taux = salarie("3000.00", 100.0);
    par_taux.heures_supp_25 = 16.5;
    par_taux.heures_supp_50 = 3.0;

    let b1 = generer_bulletin(avec, &ctx, None);
    let b2 = generer_bulletin(par_taux, &ctx, None);
    let hs = b1.heures_sup.as_ref().expect("heures du relevé");
    assert_eq!(hs.h_supp_25, 16.5);
    assert_eq!(hs.h_supp_50, 3.0);
    assert_eq!(b1.brut, b2.brut);
    assert_eq!(b1.net_a_payer, b2.net_a_payer);
    let r = hs.releve.as_ref().expect("détail du relevé renvoyé");
    assert_eq!(r.semaines.len(), 4);
    assert!(r.temps_plein);

    // Temps partiel 80 % (28 h) : 32 h = 2,8 h à +10 % et 1,2 h à +25 %,
    // au-delà du dixième → alerte d'information.
    let mut tp = salarie("2000.00", 80.0);
    tp.releve_heures = Some(ReleveHeures { semaines: vec!["32".into()] });
    let b = generer_bulletin(tp, &ctx, None);
    let hs = b.heures_sup.as_ref().unwrap();
    assert_eq!(hs.h_comp_10, 2.8);
    assert!((hs.h_comp_25 - 1.2).abs() < 1e-9);
    assert!(b.alertes.iter().any(|a| a.code == "releve_dixieme"), "{:?}", b.alertes.iter().map(|a| &a.code).collect::<Vec<_>>());

    nettoyer(&path);
}

/// Lot F2 — 1er mai travaillé payé double (L3133-6) ; autre férié sans
/// majoration d'accord : rien d'ajouté, une alerte ; date non fériée : alerte.
#[tokio::test]
async fn feries_travailles() {
    use xenna_paie_lib::calculs::feries::FerieTravaille;
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-05-31")).await.unwrap();
    let th = taux_horaire(dec!(3000), dec!(100));

    let mut s = salarie("3000.00", 100.0);
    s.feries_travailles = vec![
        FerieTravaille { date: "2026-05-01".into(), heures: "7h".into(), majoration: None },
        FerieTravaille { date: "2026-05-14".into(), heures: "7".into(), majoration: None },
        FerieTravaille { date: "2026-05-15".into(), heures: "7".into(), majoration: Some("100".into()) },
    ];
    let b = generer_bulletin(s, &ctx, None);
    let indemnite = (dec!(7) * th).round_dp(2);
    assert_eq!(b.brut, dec!(3000) + indemnite);
    let el: Vec<_> = b.salarie.elements.iter().filter(|e| e.code.starts_with("FERIE_")).collect();
    assert_eq!(el.len(), 1);
    assert_eq!(el[0].code, "FERIE_2026-05-01");
    let codes: Vec<_> = b.alertes.iter().map(|a| a.code.as_str()).collect();
    assert!(codes.contains(&"ferie_sans_majoration"), "{codes:?}");
    assert!(codes.contains(&"ferie_date"), "{codes:?}");

    // Ascension avec majoration d'accord de 100 % : même montant que le 1er mai.
    let mut s = salarie("3000.00", 100.0);
    s.feries_travailles = vec![FerieTravaille { date: "2026-05-14".into(), heures: "7".into(), majoration: Some("100".into()) }];
    let b2 = generer_bulletin(s, &ctx, None);
    assert_eq!(b2.brut, b.brut);
    // Rejouer le bulletin sur son propre salarié ne double pas l'élément.
    let b3 = generer_bulletin(b2.salarie.clone(), &ctx, None);
    assert_eq!(b3.brut, b2.brut);

    nettoyer(&path);
}

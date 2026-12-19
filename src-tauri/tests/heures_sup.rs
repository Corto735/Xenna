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
        taux_at: None, taux_vm: None, mutuelle: None, prevoyance: None, elements: Vec::new(), sans_complement_smic: false, csg_sans_abattement: rust_decimal::Decimal::ZERO, ratio_smic_rg: None, caisse_conges: false, cdd: None, fin_cdd: None, apres_net: None, releve_heures: None, feries_travailles: Vec::new(), forfait_jours: None, astreinte: None, amenagement: None, solidarite: None, commission_bareme: None,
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

/// Lot F3 — forfait jours : heures supp. écartées (L3121-62), rachat de jours
/// de repos majoré (L3121-59, 10 % par défaut ; valeur du jour = base × 12 ÷
/// jours, choix d'usage), alertes 218 / 235 / majoration.
#[tokio::test]
async fn forfait_jours() {
    use xenna_paie_lib::calculs::forfait_jours::ForfaitJours;
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-06-30")).await.unwrap();
    let fj = |jours: &str, rach: &str, maj: Option<&str>| ForfaitJours {
        jours: jours.into(), rachetes: rach.into(), majoration: maj.map(Into::into),
        valeur_jour: None, heures_ecartees: false, ..Default::default()
    };

    // Heures saisies : écartées, une alerte le dit.
    let mut s = salarie("4360.00", 100.0);
    s.heures_supp_25 = 8.0;
    s.forfait_jours = Some(fj("218", "", None));
    let b = generer_bulletin(s, &ctx, None);
    assert_eq!(b.brut, dec!(4360));
    let codes: Vec<_> = b.alertes.iter().map(|a| a.code.as_str()).collect();
    assert!(codes.contains(&"forfait_heures"), "{codes:?}");

    // Rachat de 2 jours, majoration par défaut : 2 × 240 × 1,10 = 528.
    let mut s = salarie("4360.00", 100.0);
    s.forfait_jours = Some(fj("218", "2", None));
    let b = generer_bulletin(s, &ctx, None);
    assert_eq!(b.brut, dec!(4888));
    let codes: Vec<_> = b.alertes.iter().map(|a| a.code.as_str()).collect();
    assert!(codes.contains(&"forfait_majoration_defaut") && codes.contains(&"forfait_valeur_jour"), "{codes:?}");
    // Idempotent.
    let b2 = generer_bulletin(b.salarie.clone(), &ctx, None);
    assert_eq!(b2.brut, b.brut);

    // 225 jours, 15 rachetés à 5 % : trois alertes.
    let mut s = salarie("4360.00", 100.0);
    s.forfait_jours = Some(fj("225", "15", Some("5")));
    let b = generer_bulletin(s, &ctx, None);
    let codes: Vec<_> = b.alertes.iter().map(|a| a.code.as_str()).collect();
    for c in ["forfait_218", "forfait_235", "forfait_majoration"] {
        assert!(codes.contains(&c), "{c} manquant : {codes:?}");
    }

    nettoyer(&path);
}

/// Lot F3 — absence en forfait jours : jours ouvrés retenus au salaire
/// mensuel × 12 ÷ (jours du forfait + 25 CP + fériés en semaine). 2026 :
/// 9 fériés tombent du lundi au vendredi → 218 + 25 + 9 = 252.
#[tokio::test]
async fn forfait_jours_absence() {
    use xenna_paie_lib::calculs::absence::{feries_ouvres, jours_payes_forfait};
    use xenna_paie_lib::calculs::forfait_jours::ForfaitJours;
    use xenna_paie_lib::models::AbsenceInput;
    assert_eq!(feries_ouvres(2026, false), 9);
    assert_eq!(jours_payes_forfait(218, 2026, false), 252);

    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-06-30")).await.unwrap();
    let abs = |type_arret: &str| AbsenceInput {
        type_arret: type_arret.into(), date_debut: "2026-06-15".into(), date_fin: "2026-06-16".into(),
        methode: "calendaire".into(), jours_type: String::new(), heures_mois: None,
        convention_idcc: None, compteurs: None, jours_forfait: None,
    };
    let mut s = salarie("4360.00", 100.0);
    s.forfait_jours = Some(ForfaitJours { jours: "218".into(), ..Default::default() });
    let b = generer_bulletin(s.clone(), &ctx, Some(&abs("sans_solde")));
    let r = b.absence.as_ref().expect("absence calculée");
    // 4 360 × 12 × 2 ÷ 252 = 415,238… → 415,24 (méthode calendaire saisie ignorée).
    assert_eq!(r.retenue, dec!(415.24));
    assert_eq!(r.jours_absence, 2);
    assert!(b.alertes.iter().any(|a| a.code == "forfait_absence"));

    // Sans forfait : la méthode saisie (calendaire, ÷ 30) s'applique.
    let mut s2 = s.clone();
    s2.forfait_jours = None;
    let b2 = generer_bulletin(s2, &ctx, Some(&abs("sans_solde")));
    assert_eq!(b2.absence.as_ref().unwrap().retenue, (dec!(4360) * dec!(2) / dec!(30)).round_dp(2));
    nettoyer(&path);
}

/// Lot F4 — astreintes : contrepartie saisie ajoutée au brut ; interventions
/// = travail effectif (L3121-9), versées au relevé puis découpées.
#[tokio::test]
async fn astreintes() {
    use xenna_paie_lib::calculs::astreintes::Astreinte;
    use xenna_paie_lib::calculs::forfait_jours::ForfaitJours;
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-06-30")).await.unwrap();
    let ast = |comp: Option<&str>, inter: &[&str]| Astreinte {
        heures: "48h".into(), compensation: comp.map(Into::into), repos: None,
        interventions: inter.iter().map(|s| s.to_string()).collect(), ..Default::default()
    };

    // Temps plein, sans relevé : semaine 2 = 35 h + 4 h → 4 h à +25 %.
    let mut s = salarie("3000.00", 100.0);
    s.astreinte = Some(ast(Some("150"), &["", "4h"]));
    let b = generer_bulletin(s, &ctx, None);
    let hs = b.heures_sup.as_ref().expect("heures supp.");
    assert_eq!(hs.h_supp_25, 4.0);
    let th = taux_horaire(dec!(3000), dec!(100));
    assert_eq!(b.brut, dec!(3150) + (dec!(4) * th * dec!(1.25)).round_dp(2));
    let codes: Vec<_> = b.alertes.iter().map(|a| a.code.as_str()).collect();
    assert!(codes.contains(&"astreinte_sans_releve"), "{codes:?}");
    assert!(b.salarie.elements.iter().any(|e| e.code == "ASTREINTE" && e.libelle.contains("48 h")));
    // Rejouer ne double ni l'indemnité ni les interventions.
    let b2 = generer_bulletin(b.salarie.clone(), &ctx, None);
    assert_eq!(b2.brut, b.brut);

    // Avec relevé : l'intervention s'ajoute à la semaine saisie (36 + 3 = 39).
    let mut s = salarie("3000.00", 100.0);
    s.releve_heures = Some(xenna_paie_lib::calculs::temps_travail::ReleveHeures {
        semaines: vec!["36".into(), "35".into()] });
    s.astreinte = Some(ast(Some("100"), &["3"]));
    let b = generer_bulletin(s, &ctx, None);
    assert_eq!(b.heures_sup.as_ref().unwrap().h_supp_25, 4.0);

    // Sans contrepartie : alerte. Forfait jours : interventions écartées.
    let mut s = salarie("4360.00", 100.0);
    s.forfait_jours = Some(ForfaitJours { jours: "218".into(), ..Default::default() });
    s.astreinte = Some(ast(None, &["5h"]));
    let b = generer_bulletin(s, &ctx, None);
    assert_eq!(b.brut, dec!(4360));
    let codes: Vec<_> = b.alertes.iter().map(|a| a.code.as_str()).collect();
    assert!(codes.contains(&"astreinte_sans_contrepartie") && codes.contains(&"astreinte_forfait"), "{codes:?}");
    nettoyer(&path);
}

/// Lot F4 — heures saisies par taux et interventions sans relevé : les heures
/// saisies restent, les interventions ne sont pas payées, alerte.
#[tokio::test]
async fn astreinte_et_heures_par_taux() {
    use xenna_paie_lib::calculs::astreintes::Astreinte;
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-06-30")).await.unwrap();
    let mut s = salarie("3000.00", 100.0);
    s.heures_supp_25 = 6.0;
    s.astreinte = Some(Astreinte { heures: "24".into(), compensation: Some("80".into()),
        interventions: vec!["2h".into()], ..Default::default() });
    let b = generer_bulletin(s, &ctx, None);
    assert_eq!(b.heures_sup.as_ref().unwrap().h_supp_25, 6.0);
    assert!(b.alertes.iter().any(|a| a.code == "astreinte_non_placee"));
    nettoyer(&path);
}

/// Lot F5 — aménagement sur plusieurs semaines : heures supp. en fin de
/// période au-delà de 35 h de moyenne (L3121-41), limite hebdomadaire payée
/// dans le mois (L3121-44), interventions d'astreinte versées à la période.
#[tokio::test]
async fn amenagement_pluri_hebdomadaire() {
    use xenna_paie_lib::calculs::amenagement::Amenagement;
    use xenna_paie_lib::calculs::astreintes::Astreinte;
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-06-30")).await.unwrap();
    let th = taux_horaire(dec!(3000), dec!(100));
    let cycle = |fin: bool| Amenagement {
        mode: "semaines".into(), semaines: ["40", "30", "42", "36"].iter().map(|s| s.to_string()).collect(),
        fin_periode: fin, ..Default::default()
    };

    // Période close : 148 − 140 = 8 h à +25 %. Heures par taux remplacées.
    let mut s = salarie("3000.00", 100.0);
    s.heures_supp_25 = 10.0;
    s.amenagement = Some(cycle(true));
    let b = generer_bulletin(s, &ctx, None);
    let hs = b.heures_sup.as_ref().unwrap();
    assert_eq!((hs.h_supp_25, hs.h_supp_50), (8.0, 0.0));
    assert_eq!(b.brut, dec!(3000) + (dec!(8) * th * dec!(1.25)).round_dp(2));
    assert!(hs.amenagement.is_some());
    let codes: Vec<_> = b.alertes.iter().map(|a| a.code.as_str()).collect();
    assert!(codes.contains(&"amen_remplace") && codes.contains(&"amen_majoration"), "{codes:?}");

    // Période en cours : rien, alerte.
    let mut s = salarie("3000.00", 100.0);
    s.amenagement = Some(cycle(false));
    let b = generer_bulletin(s, &ctx, None);
    assert_eq!(b.brut, dec!(3000));
    assert!(b.alertes.iter().any(|a| a.code == "amen_en_cours"));

    // Intervention d'astreinte de 4 h en semaine 2 : 152 − 140 = 12 h.
    let mut s = salarie("3000.00", 100.0);
    s.amenagement = Some(cycle(true));
    s.astreinte = Some(Astreinte { heures: "24".into(), compensation: Some("50".into()),
        interventions: vec!["".into(), "4".into()], ..Default::default() });
    let b = generer_bulletin(s, &ctx, None);
    assert_eq!(b.heures_sup.as_ref().unwrap().h_supp_25, 12.0);
    let b2 = generer_bulletin(b.salarie.clone(), &ctx, None);
    assert_eq!(b2.brut, b.brut);

    // Temps partiel : non appliqué, alerte.
    let mut s = salarie("2000.00", 80.0);
    s.amenagement = Some(cycle(true));
    let b = generer_bulletin(s, &ctx, None);
    assert!(b.alertes.iter().any(|a| a.code == "amen_temps_partiel"));
    nettoyer(&path);
}

/// Lot F7 — journée de solidarité (L3133-8 à L3133-11) : heures non payées
/// retirées du relevé et de la majoration du férié, mention sans montant.
#[tokio::test]
async fn journee_de_solidarite() {
    use xenna_paie_lib::calculs::feries::FerieTravaille;
    use xenna_paie_lib::calculs::forfait_jours::ForfaitJours;
    use xenna_paie_lib::calculs::solidarite::Solidarite;
    use xenna_paie_lib::calculs::temps_travail::ReleveHeures;
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-05-31")).await.unwrap();
    let codes = |b: &xenna_paie_lib::models::Bulletin| b.alertes.iter().map(|a| a.code.clone()).collect::<Vec<_>>();
    // Lundi de Pentecôte 2026 = 25 mai, semaine 5 du mois (1er mai = vendredi).
    let jour = |heures: Option<&str>| Solidarite { date: "2026-05-25".into(), heures: heures.map(Into::into), ..Default::default() };
    let releve = || ReleveHeures { semaines: vec!["35".into(); 4].into_iter().chain(["43".to_string()]).collect() };

    // Temps plein : semaine 5 à 43 h dont 8 h ce jour → 7 h non payées, 1 h à +25 %.
    let mut s = salarie("3000.00", 100.0);
    s.releve_heures = Some(releve());
    s.solidarite = Some(jour(Some("8h")));
    let b = generer_bulletin(s, &ctx, None);
    let hs = b.heures_sup.as_ref().expect("heures supp.");
    assert_eq!(hs.h_supp_25, 1.0);
    let th = taux_horaire(dec!(3000), dec!(100));
    assert_eq!(b.brut, dec!(3000) + (th * dec!(1.25)).round_dp(2));
    let c = codes(&b);
    assert!(c.contains(&"solidarite_releve".into()) && c.contains(&"solidarite_au_dela".into()), "{c:?}");
    assert_eq!(b.salarie.solidarite.as_ref().unwrap().mention.as_deref(),
        Some("Journée de solidarité du 25/05/2026 : 7 h non rémunérées (C. trav. L3133-8)"));
    // Rejouer ne retire pas deux fois.
    let b2 = generer_bulletin(b.salarie.clone(), &ctx, None);
    assert_eq!(b2.brut, b.brut);

    // Temps partiel 80 % : limite 5,6 h ; relevé 28 h + 5,6 h → aucune heure compl.
    let mut s = salarie("2000.00", 80.0);
    s.releve_heures = Some(ReleveHeures { semaines: vec!["".into(), "".into(), "".into(), "".into(), "33,6".into()] });
    s.solidarite = Some(jour(None));
    let b = generer_bulletin(s, &ctx, None);
    assert_eq!(b.heures_sup.as_ref().map_or(0.0, |h| h.h_comp_10 + h.h_comp_25), 0.0);
    assert_eq!(b.brut, dec!(2000));

    // Sans relevé : brut inchangé, alerte. Férié saisi le même jour avec 100 % :
    // 7 h sur 8 retirées de la majoration.
    let mut s = salarie("3000.00", 100.0);
    s.feries_travailles = vec![FerieTravaille { date: "2026-05-25".into(), heures: "8h".into(), majoration: Some("100".into()) }];
    s.solidarite = Some(jour(Some("8h")));
    let b = generer_bulletin(s, &ctx, None);
    let th = taux_horaire(dec!(3000), dec!(100));
    assert_eq!(b.brut, dec!(3000) + th.round_dp(2));
    let c = codes(&b);
    assert!(c.contains(&"solidarite_sans_releve".into()) && c.contains(&"solidarite_ferie".into()), "{c:?}");

    // Déjà accomplie ailleurs (L3133-10) : rien n'est retiré.
    let mut s = salarie("3000.00", 100.0);
    s.releve_heures = Some(releve());
    s.solidarite = Some(Solidarite { deja_accomplie: true, ..jour(Some("8h")) });
    let b = generer_bulletin(s, &ctx, None);
    assert_eq!(b.heures_sup.as_ref().unwrap().h_supp_25, 8.0);
    assert!(codes(&b).contains(&"solidarite_deja".into()));
    assert!(b.salarie.solidarite.as_ref().unwrap().mention.is_none());

    // 1er mai : refusé (L3133-11). Forfait jours : mention d'un jour.
    let mut s = salarie("3000.00", 100.0);
    s.solidarite = Some(Solidarite { date: "2026-05-01".into(), ..Default::default() });
    assert!(codes(&generer_bulletin(s, &ctx, None)).contains(&"solidarite_1er_mai".into()));
    let mut s = salarie("4360.00", 100.0);
    s.forfait_jours = Some(ForfaitJours { jours: "218".into(), ..Default::default() });
    s.solidarite = Some(jour(None));
    let b = generer_bulletin(s, &ctx, None);
    assert_eq!(b.brut, dec!(4360));
    assert!(b.salarie.solidarite.as_ref().unwrap().mention.as_deref().unwrap().contains("1 jour"));
    nettoyer(&path);
}

/// Plus de 48 h dans une semaine (L3121-20) : payées, mais signalées.
#[tokio::test]
async fn releve_au_dela_de_48_heures() {
    use xenna_paie_lib::calculs::temps_travail::ReleveHeures;
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-15")).await.unwrap();
    let mut s = salarie("3000.00", 100.0);
    s.releve_heures = Some(ReleveHeures {
        semaines: ["48", "48h30", "35", "35"].iter().map(|s| s.to_string()).collect(),
    });
    let b = generer_bulletin(s, &ctx, None);
    let a = b.alertes.iter().find(|a| a.code == "releve_48h").expect("alerte 48 h");
    assert!(format!("{:?}", a.valeurs).contains("\"2\""), "{:?}", a.valeurs);
    nettoyer(&path);
}

/// Forfait jours, entrée le 16 mars 2026 : 10 jours ouvrés hors contrat
/// (2 au 13 mars) retenus à 4 360 × 12 ÷ 252 (218 + 25 + 9 fériés en
/// semaine) = 2 076,19 €. Choix de l'utilisateur, la loi renvoyant à l'accord.
#[tokio::test]
async fn forfait_jours_entree_en_cours_de_mois() {
    use xenna_paie_lib::calculs::forfait_jours::ForfaitJours;
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-31")).await.unwrap();
    let mut s = salarie("4360.00", 100.0);
    s.salaire_base = Some("4360".into());
    s.forfait_jours = Some(ForfaitJours { jours: "218".into(), entree: Some("2026-03-16".into()), ..Default::default() });
    let b = generer_bulletin(s, &ctx, None);
    assert_eq!(b.brut, dec!(2283.81));
    let e = b.salarie.elements.iter().find(|e| e.code == "FORFAIT_HORS_CONTRAT").expect("élément");
    assert_eq!(e.montant, dec!(-2076.19));
    assert!(e.libelle.contains("entrée le 16/03/2026") && e.libelle.contains("10 jours"), "{}", e.libelle);
    assert!(b.alertes.iter().any(|a| a.code == "forfait_hors_contrat"));
    // Rejouer ne retient pas deux fois.
    assert_eq!(generer_bulletin(b.salarie.clone(), &ctx, None).brut, dec!(2283.81));
    // Date hors du mois : ignorée, alerte.
    let mut s = salarie("4360.00", 100.0);
    s.forfait_jours = Some(ForfaitJours { jours: "218".into(), sortie: Some("2026-04-03".into()), ..Default::default() });
    let b = generer_bulletin(s, &ctx, None);
    assert_eq!(b.brut, dec!(4360));
    assert!(b.alertes.iter().any(|a| a.code == "forfait_dates"));
    nettoyer(&path);
}

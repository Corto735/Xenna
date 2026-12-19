//! Lot D — éléments de rémunération typés (calculs/elements.rs).
//!
//! Chaque cas est inventé et recalculé à la main. SMIC mensuel de juin 2026 :
//! 1 867,02 € (tests/alertes.rs, `smic_officiel_exact`). Règles : service-public
//! F2300 (SMIC), F33359 (dixième), Cass. soc. 22 juin 2017 (taux des heures
//! supp., attendu non relu — voir l'en-tête de calculs/elements.rs).

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::SqlitePool;

use xenna_paie_lib::calculs::generer_bulletin;
use xenna_paie_lib::calculs::paye_inverse::resoudre_brut_pour_net;
use xenna_paie_lib::db::{init_db, ContextPaie};
use xenna_paie_lib::models::{
    AbsenceInput, AvantageNatureInput, Bulletin, ElementRemuneration, NatureElement, Pays, Salarie, Statut,
};

static COMPTEUR: AtomicU64 = AtomicU64::new(0);

async fn base_test() -> (SqlitePool, PathBuf) {
    let n = COMPTEUR.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("xenna_elements_{}_{}.db", std::process::id(), n));
    nettoyer(&path);
    let pool = init_db(&path).await.expect("les migrations doivent passer");
    (pool, path)
}

fn nettoyer(path: &PathBuf) {
    for suffixe in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{}", path.display(), suffixe));
    }
}

fn d(s: &str) -> Decimal {
    s.parse().unwrap()
}

fn el(libelle: &str, montant: &str, nature: NatureElement) -> ElementRemuneration {
    ElementRemuneration { code: String::new(), libelle: libelle.into(), montant: d(montant), nature }
}

/// Salarié France temps plein : `base` + éléments ; le brut saisi est leur somme,
/// comme le front l'envoie.
fn salarie(base: &str, elements: Vec<ElementRemuneration>) -> Salarie {
    let brut = d(base) + elements.iter().map(|e| e.montant).sum::<Decimal>();
    Salarie {
        nom: "Lot".into(),
        prenom: "D".into(),
        salaire_brut: brut,
        statut: Statut::NonCadre,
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
        salaire_base: Some(base.into()),
        effectif: Some("10".into()),
        anciennete: None,
        taux_pas: None,
        pas_zone: None,
        contrat_court: false,
        ccn_branche: None, ccn_categorie: None, ccn_coefficient: None,
        us_state: None,
        inde_regime: None,
        emirati_national: None,
        taux_at: None, taux_vm: None, mutuelle: None, prevoyance: None,
        elements, sans_complement_smic: false, csg_sans_abattement: rust_decimal::Decimal::ZERO, ratio_smic_rg: None, caisse_conges: false, cdd: None, fin_cdd: None, apres_net: None, releve_heures: None, feries_travailles: Vec::new(), forfait_jours: None, astreinte: None, amenagement: None, solidarite: None, commission_bareme: None,
    }
}

async fn bulletin(s: Salarie, absence: Option<&AbsenceInput>) -> Bulletin {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, NaiveDate::from_ymd_opt(2026, 6, 30).unwrap()).await.unwrap();
    let b = generer_bulletin(s, &ctx, absence);
    nettoyer(&path);
    b
}

fn codes_alertes(b: &Bulletin) -> Vec<String> {
    b.alertes.iter().map(|a| a.code.clone()).collect()
}

/// Base 1 700 € + ancienneté 100 € : l'ancienneté n'entre pas dans la
/// comparaison (F2300). 1 867,02 − 1 700 = 167,02 € de complément, ajouté au
/// brut ; il compte ensuite pour le taux des heures supp. et le dixième.
#[tokio::test]
async fn complement_smic_ajoute_au_brut() {
    let b = bulletin(salarie("1700", vec![el("Prime d'ancienneté", "100", NatureElement::Anciennete)]), None).await;
    let a = b.assiettes.as_ref().expect("assiettes France");
    assert_eq!(a.smic_minimum, d("1867.02"));
    assert_eq!(a.smic, d("1867.02"), "base 1 700 + complément 167,02");
    assert_eq!(a.complement_smic, d("167.02"));
    assert_eq!(b.brut, d("1967.02"), "1 800 saisis + 167,02");
    assert_eq!(a.taux_hs, d("1867.02"), "base + complément, sans l'ancienneté");
    assert_eq!(a.dixieme, d("1967.02"), "l'ancienneté mensuelle entre au dixième");
    assert_eq!(b.salarie.salaire_brut, d("1800"), "la saisie est rendue telle quelle");
    assert!(codes_alertes(&b).contains(&"smic_complement".to_string()), "{:?}", codes_alertes(&b));
}

/// Une prime de rendement entre dans la comparaison : 1 700 + 200 ≥ SMIC,
/// pas de complément, mais l'alerte dit pourquoi le salaire de base suffit.
#[tokio::test]
async fn prime_de_productivite_evite_le_complement() {
    let b = bulletin(salarie("1700", vec![el("Prime de rendement", "200", NatureElement::Rendement)]), None).await;
    let a = b.assiettes.as_ref().unwrap();
    assert_eq!(a.complement_smic, Decimal::ZERO);
    assert_eq!(b.brut, d("1900"));
    assert_eq!(codes_alertes(&b), vec!["smic_primes".to_string()]);
}

/// Les avantages en nature entrent dans la comparaison (F2300).
#[tokio::test]
async fn avantages_en_nature_comptent_pour_le_smic() {
    let mut s = salarie("1800", vec![]);
    s.avantages_nature.push(AvantageNatureInput {
        nature: "autre".into(), montant: 100.0, ..Default::default()
    });
    let b = bulletin(s, None).await;
    let a = b.assiettes.as_ref().unwrap();
    assert_eq!(a.smic, d("1900"));
    assert_eq!(a.complement_smic, Decimal::ZERO);
}

/// Mi-temps : minimum = 1 867,02 × 0,5 = 933,51 € ; base 900 → 33,51 €.
#[tokio::test]
async fn complement_au_prorata_du_temps_de_travail() {
    let mut s = salarie("900", vec![]);
    s.etp = 50.0;
    let b = bulletin(s, None).await;
    let a = b.assiettes.as_ref().unwrap();
    assert_eq!(a.smic_minimum, d("933.51"));
    assert_eq!(a.complement_smic, d("33.51"));
    assert_eq!(b.brut, d("933.51"));
}

/// ESAT : pas de contrat de travail, ni SMIC ni complément.
#[tokio::test]
async fn esat_sans_complement() {
    let mut s = salarie("900", vec![]);
    s.esat = true;
    let b = bulletin(s, None).await;
    assert!(b.assiettes.is_none());
    assert_eq!(b.brut, d("900"));
}

/// Taux horaire des heures supp. : base 2 000 + rendement 200 (retenu) +
/// ancienneté 100 (écartée) → 2 200 ÷ 151,67 = 14,5052 € ; 10 h à 25 % =
/// 181,32 €. Une prime de conditions de travail est retenue (inhérente à la
/// nature du travail) : 2 100 ÷ 151,67 = 13,8458 €.
#[tokio::test]
async fn taux_horaire_des_heures_supp() {
    let mut s = salarie("2000", vec![
        el("Prime de rendement", "200", NatureElement::Rendement),
        el("Prime d'ancienneté", "100", NatureElement::Anciennete),
    ]);
    s.heures_supp_25 = 10.0;
    let b = bulletin(s, None).await;
    let h = b.heures_sup.as_ref().unwrap();
    assert_eq!(h.taux_horaire, d("14.5052"));
    assert_eq!(h.gain_hs, d("181.32"));
    assert_eq!(b.assiettes.as_ref().unwrap().taux_hs, d("2200"));

    let mut s = salarie("2000", vec![el("Prime de salissure", "100", NatureElement::Conditions)]);
    s.heures_supp_25 = 10.0;
    let b = bulletin(s, None).await;
    assert_eq!(b.heures_sup.as_ref().unwrap().taux_horaire, d("13.8458"));
}

/// Saisie d'avant le lot D (une « Prime » non typée dans le brut) : même taux
/// qu'avant, sur le seul salaire de base (2 000 ÷ 151,67 = 13,1865 €), et la
/// prime apparaît comme un élément de nature « autre ».
#[tokio::test]
async fn ancienne_saisie_inchangee() {
    let mut s = salarie("2000", vec![]);
    s.salaire_brut = d("2300");
    s.heures_supp_25 = 10.0;
    let b = bulletin(s, None).await;
    assert_eq!(b.heures_sup.as_ref().unwrap().taux_horaire, d("13.1865"));
    let a = b.assiettes.as_ref().unwrap();
    assert_eq!(a.complement_smic, Decimal::ZERO);
    let prime = a.lignes.iter().find(|l| l.nature == Some(NatureElement::Autre)).expect("prime non typée");
    assert_eq!(prime.montant, d("300"));
    assert!(!prime.smic.retenu && !prime.taux_hs.retenu && prime.dixieme.retenu);
}

fn conge() -> AbsenceInput {
    // Lun 15 → ven 19 juin 2026 : 5 jours ouvrés, aucun férié.
    AbsenceInput {
        type_arret: "conge".into(),
        date_debut: "2026-06-15".into(),
        date_fin: "2026-06-19".into(),
        methode: "moyens".into(),
        jours_type: "ouvres".into(),
        heures_mois: None,
        convention_idcc: None, compteurs: None, jours_forfait: None,
    }
}

/// Dixième : base 2 000 + ancienneté 100 (retenue) + 13e mois 2 000 versé ce
/// mois (exclu, F33359) → 12 × 2 100 = 25 200 ; 2 520 × 5 ÷ 25 = 504 €. Le 13e
/// mois n'est pas non plus réduit par l'absence : retenue sur 2 100 seulement,
/// 2 100 × 5 ÷ 21,67 = 484,54 €. Brut = 2 100 − 484,54 + 504 + 2 000.
#[tokio::test]
async fn dixieme_trie_les_elements() {
    let s = salarie("2000", vec![
        el("Prime d'ancienneté", "100", NatureElement::Anciennete),
        el("13e mois", "2000", NatureElement::Treizieme),
    ]);
    let b = bulletin(s, Some(&conge())).await;
    let c = b.conges.as_ref().unwrap();
    assert_eq!(c.mensuel_dixieme, d("2100"));
    assert_eq!(c.assiette_dixieme, d("25200"));
    assert_eq!(c.montant_dixieme, d("504.00"));
    assert_eq!(c.retenue, d("484.54"));
    assert_eq!(c.methode_indemnite, "dixieme");
    assert_eq!(b.brut, d("4119.46"));
}

/// Heures supp. structurelles au dixième : elles reviennent chaque mois.
/// 17,33 h × 13,1865 × 1,25 = 285,65 € ; 12 × 2 285,65 = 27 427,80.
#[tokio::test]
async fn dixieme_avec_heures_structurelles() {
    let mut s = salarie("2000", vec![]);
    s.heures_struct_25 = 17.33;
    let b = bulletin(s, Some(&conge())).await;
    let c = b.conges.as_ref().unwrap();
    assert_eq!(c.mensuel_dixieme, d("2285.65"));
    assert_eq!(c.assiette_dixieme, d("27427.80"));
}

/// Paye inversée sous le SMIC : la dichotomie cherche la base sans complément,
/// puis le bulletin final le pose. Le net dépasse la cible : plus bas serait
/// illégal. Brut = SMIC, net > 1 000.
#[tokio::test]
async fn paye_inverse_sous_le_smic() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, NaiveDate::from_ymd_opt(2026, 6, 30).unwrap()).await.unwrap();
    let mut s = salarie("1", vec![]);
    s.salaire_base = None;
    let b = resoudre_brut_pour_net(d("1000"), &s, &ctx, None);
    nettoyer(&path);
    let a = b.assiettes.as_ref().unwrap();
    assert!(a.complement_smic > Decimal::ZERO, "{a:?}");
    assert_eq!(b.brut, d("1867.02"));
    assert!(b.net_a_payer > d("1000"));
    let base: Decimal = b.salarie.salaire_base.as_deref().unwrap().parse().unwrap();
    assert!(base < d("1867.02"), "la base trouvée reste celle de la cible : {base}");
}

/// Lot D — commission à barème progressif : 19 000 € de chiffre d'affaires,
/// 2 % jusqu'à 10 000, 4 % jusqu'à 15 000, 6 % au-delà = 640 €, élément de
/// nature commission ajouté au brut, sous le SMIC complété. Rejouer ne double
/// rien ; une dernière borne fixée laisse le surplus hors barème (alerte).
#[tokio::test]
async fn commission_bareme_progressif() {
    use xenna_paie_lib::calculs::commission::{CommissionBareme, Tranche};
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, NaiveDate::from_ymd_opt(2026, 3, 31).unwrap()).await.unwrap();
    let t = |j: &str, x: &str| Tranche { jusqua: j.into(), taux: x.into() };
    let mut s = salarie("2000", vec![]);
    s.commission_bareme = Some(CommissionBareme { ca: "19000".into(),
        tranches: vec![t("10000", "2"), t("15000", "4"), t("", "6")], ..Default::default() });
    let b = generer_bulletin(s, &ctx, None);
    let e = b.salarie.elements.iter().find(|e| e.code == "COMMISSION_BAREME").expect("élément");
    assert_eq!(e.montant, d("640"));
    assert!(matches!(e.nature, NatureElement::Commission));
    assert_eq!(b.brut, d("2640"));
    assert_eq!(b.salarie.commission_bareme.as_ref().unwrap().detail.len(), 3);
    let b2 = generer_bulletin(b.salarie.clone(), &ctx, None);
    assert_eq!(b2.brut, b.brut);

    let mut s = salarie("2000", vec![]);
    s.commission_bareme = Some(CommissionBareme { ca: "20000".into(),
        tranches: vec![t("10000", "2"), t("15000", "4")], ..Default::default() });
    let b = generer_bulletin(s, &ctx, None);
    assert_eq!(b.brut, d("2400"));
    assert!(b.alertes.iter().any(|a| a.code == "commission_hors_bareme"));
    nettoyer(&path);
}

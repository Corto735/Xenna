//! Paye inversée — le brut reconstitué doit produire exactement le net demandé
//! (net AVANT impôt à la source : brut − cotisations sociales salariales),
//! l'impôt étant ensuite calculé normalement sur ce brut.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::SqlitePool;

use xenna_paie_lib::calculs::generer_bulletin;
use xenna_paie_lib::calculs::paye_inverse::{net_avant_impot, resoudre_brut_pour_net};
use xenna_paie_lib::db::{init_db, ContextPaie};
use xenna_paie_lib::models::{Pays, Salarie, Statut};

static COMPTEUR: AtomicU64 = AtomicU64::new(0);

async fn base_test() -> (SqlitePool, PathBuf) {
    let n = COMPTEUR.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("xenna_inv_{}_{}.db", std::process::id(), n));
    for suffixe in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{}", path.display(), suffixe));
    }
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

fn salarie_base(pays: Pays, brut: &str) -> Salarie {
    Salarie {
        nom: "Test".into(),
        prenom: "Inverse".into(),
        salaire_brut: brut.parse().unwrap(),
        statut: Statut::NonCadre,
        alsace_moselle: false,
        pays,
        canton: Some("GE".into()),
        tarif_is: None,
        assujetti_is: false,
        regione: Some("LO".into()),
        contratto_termine: false,
        province: Some("ON".into()),
        steuerklasse: Some(1),
        kinderlos: Some(false),
        land: Some("BY".into()),
        kirchenmitglied: Some(false),
        region_be: Some("bruxelles".into()),
        etp: 100.0,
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
        salaire_base: None,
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

const TOL: &str = "0.02";

fn proche(a: Decimal, b: Decimal) -> bool {
    (a - b).abs() <= TOL.parse().unwrap()
}

/// France : pas d'impôt modélisé → la cible coïncide avec net_a_payer.
#[tokio::test]
async fn france_net_atteint() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-15")).await.unwrap();

    let cible = dec!(2500);
    let b = resoudre_brut_pour_net(cible, &salarie_base(Pays::France, "1.00"), &ctx, None);

    assert!(proche(b.net_a_payer, cible), "net_a_payer = {} ≠ {cible}", b.net_a_payer);
    assert!(proche(net_avant_impot(&b), cible), "net avant impôt = {}", net_avant_impot(&b));
    assert!(b.brut > cible, "le brut reconstitué ({}) doit dépasser le net", b.brut);
    assert!(b.cotisations.len() >= 8, "bulletin France complet attendu");

    nettoyer(&path);
}

/// Aller-retour : net(bulletin(B)) → résoudre → brut ≈ B.
#[tokio::test]
async fn france_aller_retour() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-15")).await.unwrap();

    let direct = generer_bulletin(salarie_base(Pays::France, "3000.00"), &ctx, None);
    let inverse = resoudre_brut_pour_net(direct.net_a_payer, &salarie_base(Pays::France, "1.00"), &ctx, None);

    assert!(
        proche(inverse.brut, dec!(3000)),
        "aller-retour : brut reconstitué {} ≠ 3000", inverse.brut
    );

    nettoyer(&path);
}

/// Italie : la cible est le net AVANT IRPEF ; l'IRPEF, calculée sur le brut
/// reconstitué, rend le net à payer inférieur à la cible.
#[tokio::test]
async fn italie_net_avant_impot() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-15")).await.unwrap();

    let cible = dec!(2200);
    let b = resoudre_brut_pour_net(cible, &salarie_base(Pays::Italia, "1.00"), &ctx, None);

    assert!(proche(net_avant_impot(&b), cible), "net avant impôt = {}", net_avant_impot(&b));
    assert!(
        b.cotisations.iter().any(|c| c.code.starts_with("IT_IRPEF")),
        "la ligne IRPEF doit exister sur le brut reconstitué"
    );
    assert!(
        b.net_a_payer < cible,
        "net à payer ({}) doit être < cible ({cible}) une fois l'IRPEF retenue", b.net_a_payer
    );

    nettoyer(&path);
}

/// Allemagne : idem avec la Lohnsteuer.
#[tokio::test]
async fn allemagne_net_avant_impot() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-15")).await.unwrap();

    let cible = dec!(2800);
    let b = resoudre_brut_pour_net(cible, &salarie_base(Pays::Allemagne, "1.00"), &ctx, None);

    assert!(proche(net_avant_impot(&b), cible), "net avant impôt = {}", net_avant_impot(&b));
    assert!(b.net_a_payer < cible, "Lohnsteuer attendue en plus : net = {}", b.net_a_payer);

    nettoyer(&path);
}

/// France + heures supplémentaires : la cible fixe le salaire de base seul ; les
/// HS, majorées sur ce salaire de base, s'ajoutent au net visé.
#[tokio::test]
async fn france_heures_sup() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-15")).await.unwrap();

    let cible = dec!(2600);
    let sans_hs = resoudre_brut_pour_net(cible, &salarie_base(Pays::France, "1.00"), &ctx, None);
    let mut s = salarie_base(Pays::France, "1.00");
    s.heures_supp_25 = 8.0;
    s.heures_supp_50 = 2.0;
    let b = resoudre_brut_pour_net(cible, &s, &ctx, None);

    let hs = b.heures_sup.as_ref().expect("les HS doivent être calculées sur le brut reconstitué");
    assert!(proche(b.brut, sans_hs.brut + hs.gain_hs), "brut avec HS = {} ≠ base {} + HS {}", b.brut, sans_hs.brut, hs.gain_hs);
    assert!(b.net_a_payer > cible, "net avec HS = {} doit dépasser la cible {cible}", b.net_a_payer);

    nettoyer(&path);
}

/// Pays non couvert à la date demandée : net = brut → solution triviale exacte.
#[tokio::test]
async fn pays_non_couvert_trivial() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2020-03-15")).await.unwrap();

    let cible = dec!(2500);
    let b = resoudre_brut_pour_net(cible, &salarie_base(Pays::Autriche, "1.00"), &ctx, None);

    assert_eq!(b.brut, cible, "net = brut → brut reconstitué = cible exactement");
    assert_eq!(b.net_a_payer, cible);

    nettoyer(&path);
}

/// Paye inversée + absence : la cible est le net du salaire de base PLEIN.
/// L'absence s'applique ENSUITE et ne doit pas gonfler le brut reconstitué —
/// le salaire de base (brut_mensuel) reste identique avec ou sans absence.
#[tokio::test]
async fn france_absence_ne_change_pas_le_salaire_de_base() {
    use xenna_paie_lib::models::AbsenceInput;
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-15")).await.unwrap();

    let cible = dec!(2500);
    let s = salarie_base(Pays::France, "1.00");

    // Référence : brut reconstitué pour le mois plein (sans absence).
    let base_ref = resoudre_brut_pour_net(cible, &s, &ctx, None).brut;

    let abs = AbsenceInput {
        type_arret: "maladie".into(),
        date_debut: "2026-03-09".into(),
        date_fin: "2026-03-20".into(),
        methode: "moyens".into(),
        jours_type: "ouvres".into(),
        heures_mois: None,
        convention_idcc: Some("0016".into()), compteurs: None, jours_forfait: None,
    };
    let avec_abs = resoudre_brut_pour_net(cible, &s, &ctx, Some(&abs));
    let a = avec_abs.absence.as_ref().expect("bloc absence attendu");

    // Le salaire de base (brut mensuel plein) ne bouge pas d'un centime.
    assert!(
        proche(a.brut_mensuel, base_ref),
        "brut_mensuel avec absence = {} ≠ base plein {}", a.brut_mensuel, base_ref
    );
    // L'absence réduit bien le net du mois (retenue non nulle → net ≤ cible).
    assert!(a.retenue > dec!(0), "l'absence doit générer une retenue");
    assert!(
        avec_abs.net_a_payer <= cible,
        "avec absence, le net du mois ({}) doit être ≤ à la cible plein ({cible})", avec_abs.net_a_payer
    );

    nettoyer(&path);
}

/// Primes et heures supp. hors inversion : la cible fixe le seul salaire de base ;
/// les primes s'ajoutent telles quelles et les heures supp. sont majorées sur ce
/// salaire de base (taux horaire = base ÷ 151,67).
#[tokio::test]
async fn france_primes_et_heures_supp_hors_inversion() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, date("2026-03-15")).await.unwrap();

    let cible = dec!(1600);
    let base_ref = resoudre_brut_pour_net(cible, &salarie_base(Pays::France, "1.00"), &ctx, None).brut;

    // Ce qu'envoie le front en mode net : brut = net saisi + prime, base = net saisi.
    let mut s = salarie_base(Pays::France, "1700");
    s.salaire_base = Some("1600".into());
    s.heures_supp_25 = 17.33;
    let b = resoudre_brut_pour_net(cible, &s, &ctx, None);

    assert_eq!(b.salarie.salaire_base.as_deref(), Some(base_ref.to_string().as_str()),
        "le salaire de base ne dépend ni des primes ni des heures supp.");
    let hs = b.heures_sup.as_ref().expect("heures supp. attendues");
    assert_eq!(hs.taux_horaire, (base_ref / dec!(151.67)).round_dp(4));
    assert!(proche(b.brut, base_ref + dec!(100) + hs.gain_hs),
        "brut {} ≠ base {} + prime 100 + HS {}", b.brut, base_ref, hs.gain_hs);
    assert!(b.net_a_payer > cible, "primes et heures supp. s'ajoutent au net visé");

    nettoyer(&path);
}

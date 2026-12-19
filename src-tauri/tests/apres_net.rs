//! Lot I — après le net (calculs/apres_net.rs) : titres-restaurant, transport
//! public, saisie sur salaire, pension alimentaire, acompte.
//!
//! Cas inventés et recalculés à la main. Barème de saisie 2026 : C. trav.
//! R3252-2 et R3252-3 ; exemple chiffré de service-public F115 (1 500 €
//! saisissables, débiteur seul → 234,76 €). Titres : F21059 (7,32 € par titre
//! en 2026). Transport : R3261-1 et F19846 (exemple 73 € à 15 h → 31,29 €).

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::SqlitePool;

use xenna_paie_lib::calculs::apres_net::quotite;
use xenna_paie_lib::calculs::generer_bulletin;
use xenna_paie_lib::db::{init_db, ContextPaie};
use xenna_paie_lib::models::{ApresNetInput, Bulletin, ElementRemuneration, Pays, Salarie, Statut};

static COMPTEUR: AtomicU64 = AtomicU64::new(0);

async fn base_test() -> (SqlitePool, PathBuf) {
    let n = COMPTEUR.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("xenna_apres_net_{}_{}.db", std::process::id(), n));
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

fn salarie(base: &str, elements: Vec<ElementRemuneration>) -> Salarie {
    let brut = d(base) + elements.iter().map(|e| e.montant).sum::<Decimal>();
    Salarie {
        nom: "Lot".into(),
        prenom: "I".into(),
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

fn avec(base: &str, apres: ApresNetInput) -> Salarie {
    let mut s = salarie(base, Vec::new());
    s.apres_net = Some(apres);
    s
}

async fn bulletin_au(s: Salarie, date: (i32, u32, u32)) -> Bulletin {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, NaiveDate::from_ymd_opt(date.0, date.1, date.2).unwrap()).await.unwrap();
    let b = generer_bulletin(s, &ctx, None);
    nettoyer(&path);
    b
}

async fn bulletin(s: Salarie) -> Bulletin {
    bulletin_au(s, (2026, 6, 30)).await
}

fn ligne<'a>(b: &'a Bulletin, code: &str) -> &'a xenna_paie_lib::models::LigneApresNet {
    b.apres_net.iter().find(|l| l.code == code).unwrap_or_else(|| panic!("ligne {code} absente"))
}

fn pas(b: &Bulletin) -> Decimal {
    b.pas.as_ref().map(|p| p.montant).unwrap_or_default()
}

/// Barème mensuel de F115 : 1 500 € seul → 234,76 € (exemple de la fiche) ;
/// 2 150,83 € → 572,26 € (cumul de la 6e tranche, tableau de la fiche) ;
/// au-delà, tout est saisissable. Une personne à charge relève chaque seuil
/// de 1 740 / 12 = 145 € : 518,33 / 872,50 / 1 228,33 / 1 580,83 →
/// 25,92 + 35,42 + 71,17 + (1 500 − 1 228,33) / 4 = 200,42 €.
#[tokio::test]
async fn bareme_de_saisie_2026() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, NaiveDate::from_ymd_opt(2026, 6, 30).unwrap()).await.unwrap();
    let q = |base: &str, k: u32| quotite(d(base), k, &ctx).unwrap().0;
    assert_eq!(q("1500", 0), d("234.76"));
    assert_eq!(q("2150.83", 0), d("572.26"));
    assert_eq!(q("3000", 0), d("1421.43"));
    assert_eq!(q("1500", 1), d("200.42"));
    assert_eq!(quotite(d("1500"), 2, &ctx).unwrap().1, d("3480"));
    // 2027 : aucun barème en base, rien n'est prolongé.
    let ctx27 = ContextPaie::charger(&pool, NaiveDate::from_ymd_opt(2027, 1, 15).unwrap()).await.unwrap();
    assert!(quotite(d("1500"), 0, &ctx27).is_none());
    nettoyer(&path);
}

/// 20 titres de 10 € financés à 60 % : 6,00 € patronaux par titre, sous la
/// limite de 7,32 € ; 4,00 € salariaux retenus × 20 = 80 € sur le net avant
/// impôt ; 120 € au coût employeur, rien au brut ni au net imposable.
#[tokio::test]
async fn titres_restaurant_sous_la_limite() {
    let sans = bulletin(salarie("2500", Vec::new())).await;
    let avec_t = bulletin(avec("2500", ApresNetInput {
        titres_nombre: 20.0, titres_valeur: 10.0, titres_part_patronale: 60.0, ..Default::default()
    })).await;
    let l = ligne(&avec_t, "TITRES_RESTAURANT");
    assert_eq!(l.montant, d("80.00"));
    assert!(!l.apres_impot);
    assert_eq!(l.charge_employeur, Some(d("120.00")));
    assert_eq!(avec_t.brut, sans.brut);
    assert_eq!(avec_t.net_imposable, sans.net_imposable);
    assert_eq!(avec_t.net_a_payer, sans.net_a_payer - d("80"));
    assert_eq!(avec_t.cout_total_employeur, sans.cout_total_employeur + d("120"));
    assert!(avec_t.avantages_nature.is_empty());
}

/// 20 titres de 15 € à 60 % : 9,00 € patronaux par titre, 1,68 € au-delà de
/// 7,32 € → 33,60 € réintégrés au brut (ligne d'avantage) ; 6,00 € salariaux
/// × 20 = 120 € retenus ; 20 × 7,32 = 146,40 € exonérés au coût employeur.
#[tokio::test]
async fn titres_restaurant_au_dela_de_la_limite() {
    let sans = bulletin(salarie("2500", Vec::new())).await;
    let b = bulletin(avec("2500", ApresNetInput {
        titres_nombre: 20.0, titres_valeur: 15.0, titres_part_patronale: 60.0, ..Default::default()
    })).await;
    assert_eq!(ligne(&b, "TITRES_RESTAURANT").montant, d("120.00"));
    let ex = b.avantages_nature.iter().find(|a| a.code == "TITRES_RESTAURANT_EXCEDENT").unwrap();
    assert_eq!(ex.montant, d("33.60"));
    assert_eq!(b.brut, sans.brut + d("33.60"));
    let cot_sal: Decimal = b.cotisations.iter().map(|c| c.montant_sal).sum();
    assert_eq!(b.net_a_payer, (b.brut - cot_sal - d("33.60") - d("120")).round_dp(2));
    let cot_pat: Decimal = b.cotisations.iter().map(|c| c.montant_pat).sum();
    assert_eq!(b.cout_total_employeur, (b.brut + cot_pat + d("146.40")).round_dp(2));
}

/// Part patronale hors de 50-60 %, ou titres d'avant 2026 : ligne à 0,
/// expliquée, sans effet sur le bulletin.
#[tokio::test]
async fn titres_restaurant_refuses() {
    let sans = bulletin(salarie("2500", Vec::new())).await;
    let b = bulletin(avec("2500", ApresNetInput {
        titres_nombre: 20.0, titres_valeur: 10.0, titres_part_patronale: 70.0, ..Default::default()
    })).await;
    let l = ligne(&b, "TITRES_RESTAURANT");
    assert_eq!(l.montant, Decimal::ZERO);
    assert!(l.explication.contains("70 %"), "{}", l.explication);
    assert_eq!(b.net_a_payer, sans.net_a_payer);
    let b25 = bulletin_au(avec("2500", ApresNetInput {
        titres_nombre: 20.0, titres_valeur: 10.0, ..Default::default()
    }), (2025, 6, 30)).await;
    assert_eq!(ligne(&b25, "TITRES_RESTAURANT").montant, Decimal::ZERO);
}

/// Abonnement de 80 € : 40 € versés en net, hors brut et hors net imposable.
/// Exemple F19846 : 73 € pour 15 h sur 35 h → 73 × 50 % × 15/17,5 = 31,29 €.
#[tokio::test]
async fn transport_public() {
    let sans = bulletin(salarie("2500", Vec::new())).await;
    let b = bulletin(avec("2500", ApresNetInput { transport_abonnement: 80.0, ..Default::default() })).await;
    let f = b.frais_professionnels.iter().find(|f| f.code == "TRANSPORT_PUBLIC").unwrap();
    assert_eq!(f.montant, d("40.00"));
    assert_eq!(b.net_a_payer, sans.net_a_payer + d("40"));
    assert_eq!(b.net_imposable, sans.net_imposable);
    assert_eq!(b.cout_total_employeur, sans.cout_total_employeur + d("40"));

    let mut partiel = avec("1100", ApresNetInput { transport_abonnement: 73.0, ..Default::default() });
    partiel.etp = 15.0 / 35.0 * 100.0;
    let b = bulletin(partiel).await;
    let f = b.frais_professionnels.iter().find(|f| f.code == "TRANSPORT_PUBLIC").unwrap();
    assert_eq!(f.montant, d("31.29"));
}

/// Saisie : base = net après impôt, hors frais remboursés (le transport en
/// sort), part salariale des titres réintégrée ; retenue au barème, après
/// l'impôt. Le net à payer avant impôt n'en est pas changé.
#[tokio::test]
async fn saisie_sur_salaire() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, NaiveDate::from_ymd_opt(2026, 6, 30).unwrap()).await.unwrap();
    let apres = ApresNetInput {
        saisie: true, personnes_a_charge: 1, transport_abonnement: 80.0,
        titres_nombre: 20.0, titres_valeur: 10.0, titres_part_patronale: 60.0, ..Default::default()
    };
    let b = generer_bulletin(avec("2500", apres.clone()), &ctx, None);
    let base = b.net_a_payer - pas(&b) - d("40") + d("80");
    let attendu = quotite(base, 1, &ctx).unwrap().0;
    let l = ligne(&b, "SAISIE_SALAIRE");
    assert!(l.apres_impot);
    assert_eq!(l.montant, attendu);
    assert!(attendu > Decimal::ZERO);

    // Reste dû inférieur à la quotité : la retenue s'arrête au reste dû.
    let b = generer_bulletin(avec("2500", ApresNetInput { saisie_creance: 50.0, ..apres }), &ctx, None);
    assert_eq!(ligne(&b, "SAISIE_SALAIRE").montant, d("50.00"));
    nettoyer(&path);
}

/// Pension alimentaire démesurée sur un petit salaire : tout est pris sauf
/// le RSA d'une personne seule (651,69 €), et la saisie ordinaire n'a plus
/// rien. Pension modeste : prise sur la fraction insaisissable, la saisie
/// ordinaire garde sa quotité entière.
#[tokio::test]
async fn pension_alimentaire_et_rsa() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, NaiveDate::from_ymd_opt(2026, 6, 30).unwrap()).await.unwrap();
    let b = generer_bulletin(avec("1900", ApresNetInput {
        saisie: true, pension: 5000.0, ..Default::default()
    }), &ctx, None);
    let base = b.net_a_payer - pas(&b);
    assert_eq!(ligne(&b, "PENSION_ALIMENTAIRE").montant, base - d("651.69"));
    assert_eq!(ligne(&b, "SAISIE_SALAIRE").montant, Decimal::ZERO);
    assert!(ligne(&b, "PENSION_ALIMENTAIRE").explication.contains("non recouvrés"));

    let b = generer_bulletin(avec("2500", ApresNetInput {
        saisie: true, pension: 200.0, ..Default::default()
    }), &ctx, None);
    let base = b.net_a_payer - pas(&b);
    assert_eq!(ligne(&b, "PENSION_ALIMENTAIRE").montant, d("200.00"));
    assert_eq!(ligne(&b, "SAISIE_SALAIRE").montant, quotite(base, 0, &ctx).unwrap().0);
    nettoyer(&path);
}

/// RSA connu depuis le 01/04/2026 seulement : en mars, la saisie se refuse.
#[tokio::test]
async fn saisie_refusee_sans_rsa() {
    let b = bulletin_au(avec("2500", ApresNetInput { saisie: true, ..Default::default() }), (2026, 3, 15)).await;
    let l = ligne(&b, "SAISIE_SALAIRE");
    assert_eq!(l.montant, Decimal::ZERO);
    assert!(l.explication.contains("plutôt qu'inventé"));
}

/// Acompte : retenu après l'impôt ; au-delà de la moitié du net, l'explication
/// le signale (L3242-1, F2308).
#[tokio::test]
async fn acompte() {
    let b = bulletin(avec("2500", ApresNetInput { acompte: 500.0, ..Default::default() })).await;
    let l = ligne(&b, "ACOMPTE");
    assert_eq!(l.montant, d("500.00"));
    assert!(l.apres_impot);
    assert!(!l.explication.contains("moitié du net du mois"));
    let b = bulletin(avec("2500", ApresNetInput { acompte: 1500.0, ..Default::default() })).await;
    assert!(ligne(&b, "ACOMPTE").explication.contains("moitié du net du mois"));
}

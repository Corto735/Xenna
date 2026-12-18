//! Lot E — cumuls de l'année : régularisation de la réduction générale et des
//! tranches sur les cumuls depuis janvier (`calculs::annee`).
//!
//! Valeurs 2026 : SMIC de la réduction générale 1 823,03 € (gelé au 01/01),
//! PMSS 4 005 €, formule RGDU (service-public F24542, vérifiée le 15/06/2026).

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use rust_decimal::Decimal;
use sqlx::SqlitePool;

use xenna_paie_lib::calculs::{generer_annee_mois, mois_constants};
use xenna_paie_lib::db::init_db;
use xenna_paie_lib::models::{
    ElementRemuneration, MethodeRegularisation, MoisAnnee, NatureElement, SimulationAnnuelle, Statut,
};

static COMPTEUR: AtomicU64 = AtomicU64::new(0);

async fn base_test() -> (SqlitePool, PathBuf) {
    let n = COMPTEUR.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("xenna_cumuls_{}_{}.db", std::process::id(), n));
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

fn mois(base: &str) -> MoisAnnee {
    MoisAnnee { salaire_base: d(base), ..Default::default() }
}

fn prime(m: &mut MoisAnnee, montant: &str, nature: NatureElement) {
    m.elements.push(ElementRemuneration {
        code: "PRIME".into(), libelle: "Prime".into(), montant: d(montant), nature,
    });
}

async fn simuler(mois: &[MoisAnnee], statut: Statut, methode: MethodeRegularisation) -> SimulationAnnuelle {
    let (pool, path) = base_test().await;
    let sim = generer_annee_mois(&pool, mois, statut, 2026, 100.0, Some("60".into()), methode)
        .await.unwrap();
    nettoyer(&path);
    sim
}

fn ligne<'a>(s: &'a SimulationAnnuelle, mois: u32) -> &'a xenna_paie_lib::models::LigneMensuelle {
    &s.lignes[(mois - 1) as usize]
}

fn regul(s: &SimulationAnnuelle, mois: u32, code: &str) -> Option<Decimal> {
    ligne(s, mois).regularisations.iter().find(|r| r.code == code).map(|r| r.base)
}

/// Salaire constant de 2 500 € et 13e mois en décembre (non-cadre, 60
/// salariés) : 433,75 € par mois de janvier à novembre, mais sur l'année le
/// coefficient tombe à 0,1375 (32 500 € pour un SMIC cumulé de 21 876,36 €) :
/// 4 468,75 € dus, 4 771,25 € déjà appliqués, décembre reprend 302,50 €.
#[tokio::test]
async fn reduction_reprise_negative_en_decembre() {
    let s = simuler(&mois_constants(d("2500")), Statut::NonCadre, MethodeRegularisation::Progressive).await;
    assert_eq!(ligne(&s, 11).fillon_regularise, d("433.75"));
    assert_eq!(ligne(&s, 12).fillon_simple, d("109.00"));
    assert_eq!(ligne(&s, 12).fillon_regularise, d("-302.50"));
    assert_eq!(ligne(&s, 12).cumuls.smic_rg, d("21876.36"));
    assert_eq!(s.total_fillon, d("4468.75"));
    // La reprise renchérit décembre : coût = brut + charges + reprise.
    let dec = ligne(&s, 12);
    assert_eq!(dec.cout_employeur, dec.brut + dec.total_pat_brut + d("302.50"));
}

/// Prime de 3 000 € en mars sur 3 000 € par mois : la régularisation
/// progressive reprend en mars (−128,40 €) puis allège chaque mois suivant ;
/// l'annuelle laisse mars à zéro et rattrape tout en décembre. Même total.
#[tokio::test]
async fn progressive_et_annuelle_arrivent_au_meme_total() {
    let mut m = vec![mois("3000"); 12];
    prime(&mut m[2], "3000", NatureElement::Exceptionnelle);
    let prog = simuler(&m, Statut::NonCadre, MethodeRegularisation::Progressive).await;
    let ann = simuler(&m, Statut::NonCadre, MethodeRegularisation::Annuelle).await;

    assert_eq!(ligne(&prog, 3).fillon_regularise, d("-128.40"));
    assert_eq!(ligne(&prog, 4).fillon_regularise, d("258.60"));
    assert_eq!(ligne(&ann, 3).fillon_regularise, d("0"));
    assert_eq!(ligne(&ann, 4).fillon_regularise, d("302.40"));
    assert_eq!(ligne(&ann, 12).fillon_regularise, d("29.70"));
    assert_eq!(prog.total_fillon, d("3053.70"));
    assert_eq!(ann.total_fillon, prog.total_fillon);

    // Le mois de la prime dépasse le plafond (6 000 > 4 005), pas l'année :
    // la progressive rend la tranche 2 en mars, l'annuelle en décembre.
    assert_eq!(regul(&prog, 3, "AGIRC_ARRCO_T2"), Some(d("-1995.00")));
    assert_eq!(regul(&prog, 3, "AGIRC_ARRCO_T1"), Some(d("1995.00")));
    assert!(ligne(&ann, 3).regularisations.is_empty());
    assert_eq!(regul(&ann, 12, "AGIRC_ARRCO_T2"), Some(d("-1995.00")));
    for sim in [&prog, &ann] {
        assert_eq!(ligne(sim, 12).cumuls.tranche_1, d("39000.00"));
        assert_eq!(ligne(sim, 12).cumuls.tranche_2, d("0"));
    }
}

/// Cadre à 3 000 € et prime de 6 000 € en décembre : le mois dépasse le
/// plafond, l'année non (42 000 € pour 48 060 €). La tranche 1 récupère le
/// plafond inutilisé (+4 995 €), la tranche 2 du mois est rendue, et la CET,
/// due au mois (salaire > plafond), ne l'est plus sur l'année.
#[tokio::test]
async fn plafond_cumule_et_cet_sur_l_annee() {
    let mut m = vec![mois("3000"); 12];
    prime(&mut m[11], "6000", NatureElement::Exceptionnelle);
    let s = simuler(&m, Statut::Cadre, MethodeRegularisation::Progressive).await;
    assert_eq!(regul(&s, 12, "SS_VIEILLESSE_PLAF"), Some(d("4995.00")));
    assert_eq!(regul(&s, 12, "AGIRC_ARRCO_T1"), Some(d("4995.00")));
    assert_eq!(regul(&s, 12, "AGIRC_ARRCO_CEG_T1"), Some(d("4995.00")));
    assert_eq!(regul(&s, 12, "PREVOYANCE_CADRE_MIN"), Some(d("4995.00")));
    assert_eq!(regul(&s, 12, "AGIRC_ARRCO_T2"), Some(d("-4995.00")));
    assert_eq!(regul(&s, 12, "AGIRC_ARRCO_CEG_T2"), Some(d("-4995.00")));
    assert_eq!(regul(&s, 12, "AGIRC_ARRCO_CET_T1"), Some(d("-4005.00")));
    assert_eq!(regul(&s, 12, "AGIRC_ARRCO_CET_T2"), Some(d("-4995.00")));
    // Sous 4 plafonds : chômage, AGS et APEC n'ont rien à régulariser.
    for code in ["CHOMAGE", "AGS", "APEC"] {
        assert_eq!(regul(&s, 12, code), None, "{code}");
    }
    let dec = ligne(&s, 12);
    assert_eq!(dec.cumuls.tranche_1, d("42000.00"));
    assert_eq!(dec.cumuls.tranche_2, d("0.00"));
    assert_eq!(dec.cumuls.plafond, d("48060.00"));
    assert_eq!(dec.cumuls.reduction, d("2583.00"));
    assert_eq!(dec.fillon_regularise, d("-743.40"));
    // Les montants salariaux régularisés passent dans le net du mois.
    let regul_sal: Decimal = dec.regularisations.iter().map(|r| r.montant_sal).sum();
    assert!(regul_sal > Decimal::ZERO);
}

/// Au-dessus du plafond tous les mois, rien à régulariser : les cumuls
/// redonnent les assiettes du mois.
#[tokio::test]
async fn salaire_constant_rien_a_regulariser() {
    let s = simuler(&vec![mois("5000"); 12], Statut::Cadre, MethodeRegularisation::Progressive).await;
    assert!(s.lignes.iter().all(|l| l.regularisations.is_empty()));
    assert_eq!(ligne(&s, 12).cumuls.tranche_1, d("48060.00"));
    assert_eq!(ligne(&s, 12).cumuls.tranche_2, d("11940.00"));
}

/// Entrée en avril, sortie fin octobre, régularisation annuelle : les mois
/// hors contrat n'apportent ni plafond ni SMIC, et l'annuelle tombe au
/// dernier mois payé (octobre), pas en décembre.
#[tokio::test]
async fn mois_hors_contrat_et_regularisation_a_la_sortie() {
    let mut m = vec![mois("0"); 12];
    for x in m.iter_mut().take(10).skip(3) { *x = mois("2200"); }
    prime(&mut m[5], "2000", NatureElement::Exceptionnelle);
    let s = simuler(&m, Statut::NonCadre, MethodeRegularisation::Annuelle).await;
    assert!(ligne(&s, 1).hors_contrat && ligne(&s, 12).hors_contrat);
    assert_eq!(ligne(&s, 6).fillon_regularise, d("142.80"));
    assert_eq!(ligne(&s, 10).fillon_regularise, d("205.62"));
    assert_eq!(ligne(&s, 12).fillon_regularise, d("0"));
    assert_eq!(ligne(&s, 12).cumuls.plafond, d("28035.00"));
    assert_eq!(ligne(&s, 12).cumuls.smic_rg, d("12761.21"));
    assert_eq!(s.total_fillon, d("3067.62"));
}

/// Heures supplémentaires : le SMIC de référence du mois s'accroît des heures
/// rémunérées au SMIC horaire (12,02 € en 2026), dans les cumuls aussi.
#[tokio::test]
async fn heures_supp_dans_le_smic_cumule() {
    let mut m = vec![mois("2000"); 12];
    m[0].heures_supp_25 = 10.0;
    let s = simuler(&m, Statut::NonCadre, MethodeRegularisation::Progressive).await;
    assert_eq!(ligne(&s, 1).cumuls.smic_rg, d("1943.23"));
    assert_eq!(ligne(&s, 2).cumuls.smic_rg, d("3766.26"));
    assert_eq!(ligne(&s, 1).fillon_regularise, ligne(&s, 1).fillon_simple);
}

/// Relevé d'une année pour inspection :
/// `cargo test --test cumuls releve -- --ignored --nocapture`.
#[tokio::test]
#[ignore]
async fn releve() {
    let mut m = vec![mois("3000"); 12];
    prime(&mut m[11], "6000", NatureElement::Exceptionnelle);
    for methode in [MethodeRegularisation::Progressive, MethodeRegularisation::Annuelle] {
        let s = simuler(&m, Statut::Cadre, methode).await;
        println!("=== {methode:?}");
        for l in &s.lignes {
            println!("{:2} brut {:>9} rg_simple {:>8} rg {:>8} | cum brut {} plaf {} smic {} rg {} t1 {} t2 {}",
                l.mois, l.brut, l.fillon_simple, l.fillon_regularise,
                l.cumuls.brut, l.cumuls.plafond, l.cumuls.smic_rg, l.cumuls.reduction,
                l.cumuls.tranche_1, l.cumuls.tranche_2);
            for r in &l.regularisations {
                println!("     {:22} mois {:>8} écart {:>9} sal {:>8} pat {:>8}", r.code, r.base_mois, r.base, r.montant_sal, r.montant_pat);
            }
        }
    }
    let s = simuler(&mois_constants(d("2500")), Statut::NonCadre, MethodeRegularisation::Progressive).await;
    for l in &s.lignes { println!("{:2} brut {} simple {} rg {} cum {}", l.mois, l.brut, l.fillon_simple, l.fillon_regularise, l.cumuls.reduction); }
}

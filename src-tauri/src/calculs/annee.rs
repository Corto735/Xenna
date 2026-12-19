use std::collections::HashMap;

use anyhow::{anyhow, Result};
use chrono::NaiveDate;
use rust_decimal::prelude::FromPrimitive;
use rust_decimal::Decimal;
use sqlx::SqlitePool;

use crate::db::ContextPaie;
use crate::models::{
    CumulsAnnee, ElementRemuneration, LigneMensuelle, LigneRegularisation, MethodeRegularisation,
    MoisAnnee, NatureElement, Salarie, SimulationAnnuelle, Statut,
};
use super::bulletin::generer_bulletin;
use super::cotisations::{fillon_coeff, fillon_tmax, pmss_proratise, smic_reference_rg};

const MOIS_FR: [&str; 12] = [
    "Janvier", "Février", "Mars", "Avril", "Mai", "Juin",
    "Juillet", "Août", "Septembre", "Octobre", "Novembre", "Décembre",
];

/// Cotisations dont l'assiette est une tranche du plafond : (code, borne basse,
/// borne haute) en multiples du plafond du mois. Leur assiette se régularise
/// sur les cumuls (lot E). La CET n'est due que si la rémunération dépasse le
/// plafond : cette condition est appréciée sur les cumuls (à relire).
const TRANCHES: &[(&str, u32, u32)] = &[
    ("SS_VIEILLESSE_PLAF",   0, 1),
    ("FNAL",                 0, 1),
    ("CHOMAGE",              0, 4),
    ("AGS",                  0, 4),
    ("AGIRC_ARRCO_T1",       0, 1),
    ("AGIRC_ARRCO_CEG_T1",   0, 1),
    ("AGIRC_ARRCO_CET_T1",   0, 1),
    ("PREVOYANCE_CADRE_MIN", 0, 1),
    ("APEC",                 0, 4),
    ("AGIRC_ARRCO_T2",       1, 8),
    ("AGIRC_ARRCO_CEG_T2",   1, 8),
    ("AGIRC_ARRCO_CET_T2",   1, 8),
];

/// Assiette cumulée d'une tranche [bas ; haut] × plafond pour un brut cumulé.
fn tranche(brut: Decimal, plafond: Decimal, bas: u32, haut: u32) -> Decimal {
    let bas = plafond * Decimal::from(bas);
    let haut = plafond * Decimal::from(haut);
    (brut.min(haut) - bas).max(Decimal::ZERO)
}

/// Mois d'une projection à salaire constant : `brut` chaque mois, plus un 13e
/// mois du même montant en décembre (prime de nature « 13e mois », lot D).
pub fn mois_constants(brut: Decimal) -> Vec<MoisAnnee> {
    (1..=12).map(|m| MoisAnnee {
        salaire_base: brut,
        elements: if m == 12 {
            vec![ElementRemuneration {
                code: "TREIZIEME_MOIS".into(),
                libelle: "13e mois".into(),
                montant: brut,
                nature: NatureElement::Treizieme,
            }]
        } else {
            Vec::new()
        },
        heures_supp_25: 0.0,
        heures_supp_50: 0.0,
    }).collect()
}

/// Projection à salaire constant (13e mois en décembre), régularisation
/// progressive : l'ancienne interface de `simuler_annee`.
pub async fn generer_annee(
    pool: &SqlitePool,
    brut: Decimal,
    statut: Statut,
    annee: i32,
    etp: f64,
    effectif: Option<String>,
) -> Result<SimulationAnnuelle> {
    generer_annee_mois(pool, &mois_constants(brut), statut, annee, etp, effectif,
                       MethodeRegularisation::Progressive).await
}

/// Simule les 12 bulletins d'une année, mois par mois, et régularise sur les
/// cumuls depuis janvier :
///
/// - la réduction générale : coefficient sur le brut cumulé et le SMIC de
///   référence cumulé, moins la réduction déjà appliquée — la différence peut
///   être NÉGATIVE (reprise d'une réduction trop appliquée) ;
/// - l'assiette de chaque cotisation plafonnée (`TRANCHES`) : tranche du brut
///   cumulé dans le plafond cumulé, moins l'assiette déjà retenue. Un mois
///   faible récupère le plafond inutilisé des mois forts, et inversement : une
///   tranche 1 peut dépasser le brut du mois, une tranche 2 devenir négative.
///
/// `Progressive` régularise chaque mois ; `Annuelle` laisse chaque mois à son
/// calcul simple et régularise tout en décembre. Le bulletin de chaque mois est
/// celui du moteur (`generer_bulletin`), régularisations en sus : elles sont
/// rendues ligne à ligne pour être lues.
///
/// Sources à relire (BOSS et Agirc-Arrco inaccessibles depuis la machine le
/// 18/12/2026) : modalités de la régularisation progressive et annuelle,
/// reprise négative de la réduction générale, appréciation de la CET.
pub async fn generer_annee_mois(
    pool: &SqlitePool,
    mois_saisis: &[MoisAnnee],
    statut: Statut,
    annee: i32,
    etp: f64,
    effectif: Option<String>,
    methode: MethodeRegularisation,
) -> Result<SimulationAnnuelle> {
    if mois_saisis.len() != 12 {
        return Err(anyhow!("12 mois attendus, {} reçus", mois_saisis.len()));
    }
    let mut lignes = Vec::with_capacity(12);
    let mut cumuls = CumulsAnnee::default();
    // Assiette déjà retenue par code (mois + régularisations), et le dernier
    // taux connu de chaque code : une tranche absente du mois (tranche 2 d'un
    // mois sous le plafond) peut avoir à se régulariser.
    let mut retenu: HashMap<&'static str, Decimal> = HashMap::new();
    let mut taux: HashMap<&'static str, (String, Decimal, Decimal)> = HashMap::new();

    // Un mois sans rémunération est hors contrat : la régularisation annuelle
    // se fait au dernier mois payé (la sortie), pas en décembre.
    let paye = |m: &MoisAnnee| brut_saisi(m) > Decimal::ZERO;
    let dernier = mois_saisis.iter().rposition(paye)
        .ok_or_else(|| anyhow!("Aucun mois rémunéré dans l'année"))?;

    for (i, saisi) in mois_saisis.iter().enumerate() {
        let mois = (i + 1) as u32;
        let date = NaiveDate::from_ymd_opt(annee, mois, 1)
            .ok_or_else(|| anyhow!("Date invalide : {annee}-{mois:02}-01"))?;
        let ctx = ContextPaie::charger(pool, date).await?;

        if !paye(saisi) {
            lignes.push(ligne_hors_contrat(mois, &ctx, &cumuls));
            continue;
        }
        let salarie = salarie_du_mois(saisi, &statut, etp, &effectif);
        let bulletin = generer_bulletin(salarie, &ctx, None);
        let regulariser = methode == MethodeRegularisation::Progressive || i == dernier;

        let total_sal_mois: Decimal = bulletin.cotisations.iter().map(|c| c.montant_sal).sum();
        let total_pat_mois: Decimal = bulletin.cotisations.iter()
            .filter(|c| c.code != "REDUCTION_FILLON")
            .map(|c| c.montant_pat)
            .sum();
        let fillon_simple = bulletin.cotisations.iter()
            .find(|c| c.code == "REDUCTION_FILLON")
            .map(|c| -c.montant_pat)
            .unwrap_or(Decimal::ZERO);

        // ── Cumuls du mois ───────────────────────────────────────────────────
        let (plafond, _) = pmss_proratise(&ctx, etp);
        let heures = bulletin.heures_sup.as_ref().map(|h| {
            dec_h(h.h_supp_25 + h.h_supp_50 + h.h_comp_10 + h.h_comp_25 + h.h_struct_25 + h.h_struct_50)
        }).unwrap_or(Decimal::ZERO);
        let (_, _, smic_mois) = smic_reference_rg(&ctx, etp, Decimal::ONE, heures);
        cumuls.brut += bulletin.brut;
        cumuls.plafond += plafond;
        cumuls.smic_rg += smic_mois;

        // ── Réduction générale ───────────────────────────────────────────────
        let fillon_mois = if regulariser {
            let theorique = reduction_cumulee(cumuls.brut, cumuls.smic_rg, effectif.as_deref(), &ctx);
            theorique - cumuls.reduction
        } else {
            fillon_simple
        };
        cumuls.reduction += fillon_mois;

        // ── Tranches ─────────────────────────────────────────────────────────
        let mut regularisations = Vec::new();
        for &(code, bas, haut) in TRANCHES {
            let ligne = bulletin.cotisations.iter().find(|c| c.code == code);
            if let Some(l) = ligne {
                taux.insert(code, (l.libelle.clone(), l.taux_sal, l.taux_pat));
            }
            let base_mois = ligne.map(|l| l.base).unwrap_or(Decimal::ZERO);
            let deja = retenu.get(code).copied().unwrap_or(Decimal::ZERO);
            // Une cotisation qui n'a jamais figuré au bulletin ne concerne pas
            // ce salarié (APEC d'un non-cadre, tranche 2 jamais atteinte…).
            let Some((libelle, ts, tp)) = taux.get(code).cloned() else { continue };
            let mut ecart = Decimal::ZERO;
            if regulariser {
                let dues = if code.starts_with("AGIRC_ARRCO_CET") && cumuls.brut <= cumuls.plafond {
                    Decimal::ZERO
                } else {
                    tranche(cumuls.brut, cumuls.plafond, bas, haut)
                };
                ecart = (dues - deja - base_mois).round_dp(2);
            }
            retenu.insert(code, deja + base_mois + ecart);
            if ecart != Decimal::ZERO {
                regularisations.push(LigneRegularisation {
                    code: code.into(),
                    libelle,
                    base_mois,
                    base: ecart,
                    taux_sal: ts,
                    taux_pat: tp,
                    montant_sal: (ecart * ts).round_dp(2),
                    montant_pat: (ecart * tp).round_dp(2),
                });
            }
        }
        cumuls.tranche_1 = retenu.get("AGIRC_ARRCO_T1").copied()
            .or_else(|| retenu.get("SS_VIEILLESSE_PLAF").copied()).unwrap_or(Decimal::ZERO);
        cumuls.tranche_2 = retenu.get("AGIRC_ARRCO_T2").copied().unwrap_or(Decimal::ZERO);

        let regul_sal: Decimal = regularisations.iter().map(|r| r.montant_sal).sum();
        let regul_pat: Decimal = regularisations.iter().map(|r| r.montant_pat).sum();
        let total_sal = total_sal_mois + regul_sal;
        let total_pat_brut = total_pat_mois + regul_pat;

        lignes.push(LigneMensuelle {
            mois,
            mois_libelle:      MOIS_FR[(mois - 1) as usize].to_string(),
            brut:              bulletin.brut,
            smic:              ctx.smic_mensuel,
            smic_fillon:       ctx.smic_mensuel_fillon,
            pmss:              ctx.pmss,
            total_sal,
            total_pat_brut,
            fillon_simple,
            fillon_regularise: fillon_mois,
            // Les régularisations salariales se retiennent sur le net du mois.
            net_a_payer:       (bulletin.net_a_payer - regul_sal).round_dp(2),
            cout_employeur:    (bulletin.brut + total_pat_brut - fillon_mois).round_dp(2),
            hors_contrat:      false,
            plafond,
            cumuls:            cumuls.clone(),
            regularisations,
        });
    }

    Ok(SimulationAnnuelle {
        annee,
        regularisation: methode,
        total_brut:     lignes.iter().map(|l| l.brut).sum(),
        total_fillon:   lignes.iter().map(|l| l.fillon_regularise).sum(),
        total_net:      lignes.iter().map(|l| l.net_a_payer).sum(),
        total_cout:     lignes.iter().map(|l| l.cout_employeur).sum(),
        total_sal:      lignes.iter().map(|l| l.total_sal).sum(),
        total_pat_brut: lignes.iter().map(|l| l.total_pat_brut).sum(),
        lignes,
    })
}

/// Brut saisi d'un mois : salaire de base + primes (heures supp. à part).
fn brut_saisi(m: &MoisAnnee) -> Decimal {
    m.salaire_base.max(Decimal::ZERO)
        + m.elements.iter().map(|e| e.montant.max(Decimal::ZERO)).sum::<Decimal>()
}

/// Ligne d'un mois hors contrat : rien de versé, cumuls inchangés.
fn ligne_hors_contrat(mois: u32, ctx: &ContextPaie, cumuls: &CumulsAnnee) -> LigneMensuelle {
    LigneMensuelle {
        mois,
        mois_libelle:      MOIS_FR[(mois - 1) as usize].to_string(),
        brut:              Decimal::ZERO,
        smic:              ctx.smic_mensuel,
        smic_fillon:       ctx.smic_mensuel_fillon,
        pmss:              ctx.pmss,
        total_sal:         Decimal::ZERO,
        total_pat_brut:    Decimal::ZERO,
        fillon_simple:     Decimal::ZERO,
        fillon_regularise: Decimal::ZERO,
        net_a_payer:       Decimal::ZERO,
        cout_employeur:    Decimal::ZERO,
        hors_contrat:      true,
        plafond:           Decimal::ZERO,
        cumuls:            cumuls.clone(),
        regularisations:   Vec::new(),
    }
}

/// Heures (f64 saisies) en Decimal, à deux décimales.
fn dec_h(h: f64) -> Decimal {
    Decimal::from_f64(h.max(0.0)).unwrap_or(Decimal::ZERO).round_dp(2)
}

/// Le salarié France d'un mois de la grille.
fn salarie_du_mois(m: &MoisAnnee, statut: &Statut, etp: f64, effectif: &Option<String>) -> Salarie {
    let primes: Decimal = m.elements.iter().map(|e| e.montant.max(Decimal::ZERO)).sum();
    Salarie {
        nom: String::new(), prenom: String::new(),
        salaire_brut: m.salaire_base + primes,
        statut: statut.clone(),
        alsace_moselle: false,
        pays: crate::models::Pays::France,
        canton: None, tarif_is: None, assujetti_is: false, regione: None,
        contratto_termine: false, province: None, steuerklasse: None,
        kinderlos: None, land: None, kirchenmitglied: None, region_be: None,
        etp,
        entreprise_adaptee: false,
        esat: false,
        convention_idcc: None,
        indemnites_repas: None,
        avantages_nature: Vec::new(),
        tranche_age_ea: None,
        heures_supp_25: m.heures_supp_25.max(0.0),
        heures_supp_50: m.heures_supp_50.max(0.0),
        heures_comp_10: 0.0,
        heures_comp_25: 0.0,
        heures_struct_25: 0.0,
        heures_struct_50: 0.0,
        salaire_base: Some(m.salaire_base.to_string()),
        // Effectif de l'entreprise : coefficient de la réduction générale
        // (seuil FNAL), le même pour le mois et pour la régularisation.
        effectif: effectif.clone(),
        anciennete: None,
        taux_pas: None,
        pas_zone: None,
        contrat_court: false,
        ccn_branche: None, ccn_categorie: None, ccn_coefficient: None,
        us_state: None,
        inde_regime: None,
        emirati_national: None,
        taux_at: None, taux_vm: None, mutuelle: None, prevoyance: None,
        elements: m.elements.clone(), sans_complement_smic: false, csg_sans_abattement: rust_decimal::Decimal::ZERO, ratio_smic_rg: None, caisse_conges: false, cdd: None, fin_cdd: None, apres_net: None, releve_heures: None, feries_travailles: Vec::new(), forfait_jours: None, astreinte: None, amenagement: None, solidarite: None, commission_bareme: None,
    }
}

/// Réduction générale théorique sur les cumuls depuis janvier : brut cumulé ×
/// coefficient (SMIC cumulé / brut cumulé). Le ratio est invariant à l'échelle :
/// la formule mensuelle s'applique telle quelle aux cumuls.
fn reduction_cumulee(brut: Decimal, smic: Decimal, effectif: Option<&str>, ctx: &ContextPaie) -> Decimal {
    if brut <= Decimal::ZERO {
        return Decimal::ZERO;
    }
    let coeff = fillon_coeff(smic, brut, fillon_tmax(effectif, ctx).0, ctx);
    (brut * coeff).round_dp(2)
}


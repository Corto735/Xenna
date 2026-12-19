// Heures supplémentaires et complémentaires (France) — majoration + exonérations.
//
// Trois dispositifs, tous en vigueur depuis le 01/01/2019 (loi du 24/12/2018) :
//   0. Heures supp. STRUCTURELLES : horaire collectif ou contractuel au-delà de
//      35 h, mensualisé (heures hebdo au-delà de 35 × 52/12). Calculées par le
//      front depuis l'horaire des Paramètres, elles restent des heures supp. :
//      mêmes majorations, mêmes exonérations, mais suivies à part des heures
//      ponctuelles (lignes, gain et décompte distincts).
//   1. Majoration de la rémunération (Code du travail) : HS +25 % les 8 premières
//      de la semaine, +50 % au-delà ; HC +10 % dans la limite du dixième des heures
//      contractuelles, +25 % au-delà. Le seuil légal étant hebdomadaire, un bulletin
//      mensuel ne peut pas le reconstituer : les heures sont SAISIES par taux, le
//      simulateur ne découpe rien.
//   2. Réduction de cotisations salariales (CSS L241-17) : somme des taux salariaux
//      d'assurance vieillesse (base + complémentaire), plafonnée à 11,31 %.
//   3. Déduction forfaitaire patronale (CSS L241-18) : forfait €/heure supp selon
//      l'effectif (HS uniquement).
// L'exonération d'impôt sur le revenu (CGI 81 quater) est calculée par bulletin.rs
// après le net imposable (voir net_imposable_exo).
//
// Le taux horaire est dérivé du salaire de base : base / (151,67 × ETP/100).

use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;
use rust_decimal_macros::dec;
use chrono::NaiveDate;
use crate::db::ContextPaie;
use crate::models::{HeuresSupResult, LigneCotisation, Salarie};

/// Heures mensuelles pour un temps plein (35 h hebdo × 52/12).
const HEURES_TEMPS_PLEIN: Decimal = dec!(151.67);
/// Plafond légal de la réduction de cotisations salariales (CSS L241-17).
const REDUC_SAL_HS_CAP: Decimal = dec!(0.1131);

/// Conversion f64 → Decimal bornée et arrondie (évite les artefacts binaires).
fn dec_h(h: f64) -> Decimal {
    Decimal::from_f64(h.max(0.0)).unwrap_or(Decimal::ZERO).round_dp(4)
}

/// Détail HS/HC + lignes de cotisation associées, prêt à être branché au bulletin.
pub struct HeuresSup {
    pub result: HeuresSupResult,
    /// Réduction salariale et déduction patronale (le cas échéant).
    pub lignes: Vec<LigneCotisation>,
    /// Rémunération brute majorée totale (HS + HC) à ajouter au brut.
    pub gain_total: Decimal,
}

impl HeuresSup {
    /// Nombre d'heures supp. et compl. rémunérées (structurelles comprises),
    /// sans leurs majorations : ce que la réduction générale ajoute à la durée
    /// légale pour calculer son SMIC (CSS art. D241-7).
    pub fn heures_total(&self) -> Decimal {
        let r = &self.result;
        [r.h_supp_25, r.h_supp_50, r.h_struct_25, r.h_struct_50, r.h_comp_10, r.h_comp_25]
            .iter()
            .map(|h| dec_h(*h))
            .sum()
    }
}

/// Tarif de la déduction forfaitaire patronale selon l'effectif et la date.
/// None si aucun barème applicable (ex. ≥250 salariés avant 2026).
fn tarif_dfp(effectif: Option<&str>, ctx: &ContextPaie) -> Option<Decimal> {
    let code = match super::effectif::nombre(effectif) {
        n if n >= 250 => "DFP_HS_250P",
        n if n >= 20  => "DFP_HS_20_249",
        _             => "DFP_HS_MOINS20",
    };
    ctx.plafond(code)
}

/// Calcule les gains majorés et les exonérations sociales. Retourne None si aucune
/// heure n'est saisie (ni HS ni HC).
pub fn calculer(salarie: &Salarie, ctx: &ContextPaie) -> Option<HeuresSup> {
    let h_supp_25 = salarie.heures_supp_25.max(0.0);
    let h_supp_50 = salarie.heures_supp_50.max(0.0);
    let h_comp_10 = salarie.heures_comp_10.max(0.0);
    let h_comp_25 = salarie.heures_comp_25.max(0.0);
    let h_struct_25 = salarie.heures_struct_25.max(0.0);
    let h_struct_50 = salarie.heures_struct_50.max(0.0);
    // Toutes les heures supp. (structurelles comprises) pour la déduction patronale.
    let heures_supp = h_supp_25 + h_supp_50 + h_struct_25 + h_struct_50;
    let heures_comp = h_comp_10 + h_comp_25;
    if heures_supp <= 0.0 && heures_comp <= 0.0 {
        return None;
    }

    // Heures contractuelles du mois = 151,67 × ETP/100 ; taux horaire = base / heures.
    let etp_ratio: Decimal = Decimal::from_f64((salarie.etp / 100.0).clamp(0.0, 2.0))
        .unwrap_or(Decimal::ONE).round_dp(6);
    let heures_contractuelles = HEURES_TEMPS_PLEIN * etp_ratio;

    // Rémunération d'où se déduit le taux : salaire de base + éléments versés
    // en contrepartie directe du travail ou inhérents à sa nature (lot D,
    // calculs::elements ; Cass. soc. 22 juin 2017). Sans élément typé : le
    // salaire de base, comme avant.
    let remuneration = super::elements::assiette_taux_hs(salarie);
    let taux_horaire = if heures_contractuelles > Decimal::ZERO {
        (remuneration / heures_contractuelles).round_dp(4)
    } else {
        Decimal::ZERO
    };

    // ── Majoration : chaque tranche saisie × taux horaire de base × (1 + majoration) ──
    // Chaque tranche est une ligne du bulletin : arrondie au centime AVANT le total,
    // sinon la somme des lignes affichées ne retombe pas sur le brut.
    let ligne = |h: f64, maj: Decimal| (dec_h(h) * taux_horaire * maj).round_dp(2);
    let gain_hs = ligne(h_supp_25, dec!(1.25)) + ligne(h_supp_50, dec!(1.50));
    let gain_hc = ligne(h_comp_10, dec!(1.10)) + ligne(h_comp_25, dec!(1.25));
    let gain_hs_struct = ligne(h_struct_25, dec!(1.25)) + ligne(h_struct_50, dec!(1.50));

    let gain_total = gain_hs + gain_hs_struct + gain_hc;

    // Le régime d'exonération HS n'existe que depuis le 01/01/2019.
    let regime_actif = ctx.date_paie >= NaiveDate::from_ymd_opt(2019, 1, 1).unwrap();
    let exo_plafond = ctx.plafond("EXO_FISCALE_HS_ANNUEL").unwrap_or(Decimal::ZERO);

    let mut lignes = Vec::new();
    let mut reduction_salariale = Decimal::ZERO;
    let mut deduction_patronale = Decimal::ZERO;

    if regime_actif && gain_total > Decimal::ZERO {
        // ── Réduction de cotisations salariales (vieillesse base + compl., ≤ 11,31 %) ──
        let taux_vieillesse = ctx.taux_sal("SS_VIEILLESSE_PLAF")
            + ctx.taux_sal("SS_VIEILLESSE_DEPLAF")
            + ctx.taux_sal("AGIRC_ARRCO_T1")
            + ctx.taux_sal("AGIRC_ARRCO_CEG_T1");
        let taux_reduc = taux_vieillesse.min(REDUC_SAL_HS_CAP);
        reduction_salariale = (gain_total * taux_reduc).round_dp(2);

        if reduction_salariale > Decimal::ZERO {
            let detail = format!(
                "\u{1}{{\"gain_total\":\"{}\",\"taux_reduc\":\"{}\",\"plafond_taux\":\"{}\",\"reduction\":\"{}\"}}",
                gain_total, taux_reduc, REDUC_SAL_HS_CAP, reduction_salariale,
            );
            let expl = ctx.expl("REDUC_SAL_HS", "Réduction de cotisations salariales d'assurance \
                vieillesse (de base et complémentaire) sur la rémunération des heures supplémentaires \
                et complémentaires, dans la limite de 11,31 % (loi du 24/12/2018, CSS art. L241-17). \
                Elle vient en déduction des cotisations salariales : elle augmente le net à payer.");
            lignes.push(LigneCotisation {
                code:        "REDUC_SAL_HS".into(),
                libelle:     ctx.libelle("REDUC_SAL_HS", "Réduction salariale heures supp./compl."),
                base:        gain_total,
                taux_sal:    taux_reduc,
                montant_sal: -reduction_salariale, // négatif → diminue le total salarial, augmente le net
                taux_pat:    Decimal::ZERO,
                montant_pat: Decimal::ZERO,
                categorie:   "Heures supplémentaires".into(),
                explication: format!("{expl}{detail}"),
                loi_ref:     Some(ctx.loi_ref("CSS art. L241-17 — Loi n°2018-1213 du 24/12/2018")),
            });
        }

        // ── Déduction forfaitaire patronale (heures supplémentaires uniquement) ──
        if heures_supp > 0.0 {
            if let Some(tarif) = tarif_dfp(salarie.effectif.as_deref(), ctx) {
                deduction_patronale = (dec_h(heures_supp) * tarif).round_dp(2);
                if deduction_patronale > Decimal::ZERO {
                    let detail = format!(
                        "\u{1}{{\"heures_supp\":{:.2},\"tarif\":\"{}\",\"deduction\":\"{}\"}}",
                        heures_supp, tarif, deduction_patronale,
                    );
                    let expl = ctx.expl("DFP_HS", "Déduction forfaitaire de cotisations patronales \
                        par heure supplémentaire (CSS art. L241-18) : 1,50 € dans les entreprises de \
                        moins de 20 salariés, 0,50 € à partir de 20 salariés. Elle réduit le coût \
                        réel supporté par l'employeur, sans effet sur le net du salarié.");
                    lignes.push(LigneCotisation {
                        code:        "DFP_HS".into(),
                        libelle:     ctx.libelle("DFP_HS", "Déduction forfaitaire patronale (heures supp.)"),
                        base:        gain_hs + gain_hs_struct,
                        taux_sal:    Decimal::ZERO,
                        montant_sal: Decimal::ZERO,
                        taux_pat:    Decimal::ZERO,
                        montant_pat: -deduction_patronale, // négatif → réduit le coût employeur
                        categorie:   "Heures supplémentaires".into(),
                        explication: format!("{expl}{detail}"),
                        loi_ref:     Some(ctx.loi_ref("CSS art. L241-18")),
                    });
                }
            }
        }
    }

    let result = HeuresSupResult {
        taux_horaire,
        h_supp_25, h_supp_50, gain_hs,
        h_struct_25, h_struct_50, gain_hs_struct,
        h_comp_10, h_comp_25, gain_hc,
        reduction_salariale,
        deduction_patronale,
        exo_fiscale: Decimal::ZERO, // renseigné par bulletin.rs après le net imposable
        exo_plafond,
        releve: None,
        amenagement: None,
    };

    Some(HeuresSup { result, lignes, gain_total })
}

/// Net imposable exonéré au titre des HS/HC pour le mois, avant plafond annuel
/// (CGI art. 81 quater) : la rémunération des heures, nette des cotisations
/// salariales déductibles qu'elle supporte. Ces cotisations sont estimées au
/// taux salarial déductible moyen du bulletin, moins la réduction salariale
/// des heures (CSS art. L241-17), qui les efface le plus souvent. La CSG/CRDS
/// des heures n'est pas déductible (ligne CSG_CRDS_HS) : elle n'en sort pas.
/// Le régime n'existe que depuis 2019.
pub fn net_imposable_exo(
    gain_total: Decimal,
    cotisations: &[LigneCotisation],
    brut: Decimal,
    ctx: &ContextPaie,
) -> Decimal {
    if brut <= Decimal::ZERO || gain_total <= Decimal::ZERO {
        return Decimal::ZERO;
    }
    if ctx.date_paie < NaiveDate::from_ymd_opt(2019, 1, 1).unwrap() {
        return Decimal::ZERO;
    }
    let non_deductible = |code: &str| matches!(code,
        "CSG_DEDUCTIBLE" | "CSG_NON_DEDUCTIBLE" | "CRDS" | "CSG_CRDS_HS" | "REDUC_SAL_HS");
    let deductibles: Decimal = cotisations.iter()
        .filter(|c| !non_deductible(&c.code))
        .map(|c| c.montant_sal)
        .sum();
    let reduction: Decimal = cotisations.iter()
        .filter(|c| c.code == "REDUC_SAL_HS")
        .map(|c| -c.montant_sal)
        .sum();
    let cotisations_heures = (gain_total * deductibles / brut - reduction).max(Decimal::ZERO);
    (gain_total - cotisations_heures).max(Decimal::ZERO).round_dp(2)
}

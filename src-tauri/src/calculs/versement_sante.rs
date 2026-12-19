//! Versement santé (CSS L911-7-1, D911-7, D911-8) : somme versée chaque mois
//! au salarié en CDD ou en mission dispensé de la mutuelle parce que sa
//! couverture durerait moins de 3 mois (L911-7 III, D911-6), à condition
//! qu'il soit couvert par un contrat responsable.
//!
//! Montant = montant de référence × 125 % (CDD, mission). Le montant de
//! référence est la contribution patronale mensuelle de la catégorie ; il ne
//! peut être inférieur au forfait légal proratisé (heures du contrat ÷ durée
//! légale, 1 au plus). Le simulateur ne connaît pas la contribution de la
//! catégorie d'un salarié dispensé : il calcule ce minimum, et le dit.
//! Régime social (BOSS PSC §860) : exonéré de cotisations, CSG/CRDS sur la
//! totalité, forfait social à partir de 11 salariés.

use rust_decimal::prelude::FromPrimitive;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use crate::db::ContextPaie;
use crate::models::{LigneFrais, Salarie};

/// Le salarié a droit au versement santé de droit (motif « cdd_court »).
pub fn concerne(s: &Salarie) -> bool {
    s.mutuelle.as_ref().is_some_and(|m| m.assiette == "dispense" && m.motif == "cdd_court") && !s.esat
}

/// Montant du mois, ou None (non concerné, ou forfait légal absent de la base
/// pour la date : avant 2026).
pub fn montant(s: &Salarie, ctx: &ContextPaie) -> Option<Decimal> {
    if !concerne(s) { return None; }
    let (reference, _) = reference(s, ctx)?;
    Some((reference * quotite(s) * dec!(1.25)).round_dp(2))
}

fn reference(s: &Salarie, ctx: &ContextPaie) -> Option<(Decimal, bool)> {
    let am = s.alsace_moselle;
    ctx.plafond(if am { "VERSEMENT_SANTE_REF_AM" } else { "VERSEMENT_SANTE_REF" }).map(|r| (r, am))
}

fn quotite(s: &Salarie) -> Decimal {
    Decimal::from_f64(s.etp / 100.0).unwrap_or(Decimal::ONE).clamp(Decimal::ZERO, Decimal::ONE).round_dp(4)
}

/// Ligne versée en net (affichée avec les frais), ou None.
pub fn ligne(s: &Salarie, ctx: &ContextPaie) -> Option<LigneFrais> {
    let m = montant(s, ctx)?;
    let (reference, am) = reference(s, ctx)?;
    let q = quotite(s);
    let fr = |d: Decimal| d.to_string().replace('.', ",");
    let explication = ctx.expl("VERSEMENT_SANTE",
        "Versement santé du CDD ou de la mission dispensé de la mutuelle (couverture de moins de 3 mois) : \
        forfait légal {ref} €{am} × {quotite} (heures du contrat ÷ durée légale) × 125 % = {montant} €. \
        C'est le minimum : si la contribution patronale mensuelle de la catégorie est plus élevée, elle \
        remplace le forfait. Exonéré de cotisations (contrat responsable), soumis à la CSG/CRDS sans \
        abattement et au forfait social à partir de 11 salariés, ajouté au net imposable (lecture MSA, \
        non relue au BOFiP).")
        .replace("{ref}", &fr(reference))
        .replace("{am}", &if am { ctx.expl("VERSEMENT_SANTE_AM", " (régime local d'Alsace-Moselle)") } else { String::new() })
        .replace("{quotite}", &fr(q))
        .replace("{montant}", &fr(m));
    Some(LigneFrais {
        code: "VERSEMENT_SANTE".into(),
        libelle: ctx.libelle("VERSEMENT_SANTE", "Versement santé"),
        nombre: (q * dec!(1.25)).round_dp(4),
        montant_unitaire: Some(reference),
        montant: m,
        explication,
        loi_ref: Some("CSS art. L911-7-1 et D911-8 ; BOSS, protection sociale complémentaire §850-860".into()),
    })
}

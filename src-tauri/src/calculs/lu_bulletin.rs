use rust_decimal::Decimal;
use crate::db::ContextPaie;
use crate::models::{Bulletin, Salarie};
use super::lu_cotisations::*;

pub fn generer_bulletin_lu(salarie: Salarie, ctx: &ContextPaie) -> Bulletin {
    let brut = salarie.salaire_brut;
    if !super::lu_cotisations::plafonds_couverts(ctx) {
        return super::pays_non_couvert::bulletin_non_couvert(
            salarie, brut, "EUR", "LU", "Luxembourg : plafonds intégrés à partir de 2015.", ctx);
    }
    let mut cotisations = vec![
        lu_ap(brut, ctx),
        lu_am(brut, ctx),
        lu_ad(brut, ctx),
        lu_aa(brut, ctx),
        lu_me(brut, ctx),
    ];

    // Impôt : pension et maladie déductibles, dépendance non.
    let deductibles: Decimal = cotisations.iter()
        .filter(|c| c.code == "LU_AP" || c.code == "LU_AM")
        .map(|c| c.montant_sal).sum();
    let cotis_sal: Decimal = cotisations.iter().map(|c| c.montant_sal).sum();
    let net_imposable = (brut - cotis_sal).round_dp(2);
    if let Some(impot) = super::lu_impot::impot_lu(brut, deductibles, ctx) {
        cotisations.push(impot);
    }

    let total_sal: Decimal = cotisations.iter().map(|c| c.montant_sal).sum();
    let total_pat: Decimal = cotisations.iter().map(|c| c.montant_pat).sum();
    let net_a_payer = (brut - total_sal).round_dp(2);

    Bulletin {
        cotisations,
        brut,
        net_imposable,
        net_a_payer,
        cout_total_employeur: (brut + total_pat).round_dp(2),
        devise: "EUR".into(),
        absence: None,
        heures_sup: None, conges: None, frais_professionnels: Vec::new(), avantages_nature: Vec::new(), pas: None, droits: None, alertes: Vec::new(), evolutions: Vec::new(), apres_net: Vec::new(), assiettes: None,
        salarie,
    }
}

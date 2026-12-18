use rust_decimal::Decimal;
use crate::db::ContextPaie;
use crate::models::{Bulletin, Salarie};
use super::ca_cotisations::*;
use super::ca_impot::*;

pub fn generer_bulletin_ca(salarie: Salarie, ctx: &ContextPaie) -> Bulletin {
    let brut = salarie.salaire_brut;

    // Barèmes datés en base (migration 0152) depuis 2015.
    if !super::ca_impot::couvert(ctx) || !super::ca_cotisations::couvert(ctx) {
        return super::pays_non_couvert::bulletin_non_couvert(
            salarie, brut, "CAD", "CA", "Canada : barèmes intégrés à partir de 2015.", ctx);
    }
    let mut cotisations = Vec::new();

    // ── Retraite ─────────────────────────────────────────────
    cotisations.push(ca_rpc(brut, ctx));
    if let Some(rpc2) = ca_rpc2(brut, ctx) {
        cotisations.push(rpc2);
    }

    // ── Assurance-emploi ─────────────────────────────────────
    cotisations.push(ca_ae(brut, ctx));

    // ── Impôts à la source ───────────────────────────────────
    let province = salarie.province.as_deref().unwrap_or("ON");
    let r = retenues(&cotisations, ctx);
    cotisations.push(ca_impot_federal(brut, &r, ctx));
    cotisations.push(ca_impot_provincial(brut, province, &r, ctx));

    let total_sal: Decimal = cotisations.iter().map(|c| c.montant_sal).sum();
    let total_pat: Decimal = cotisations.iter().map(|c| c.montant_pat).sum();
    let net_a_payer = (brut - total_sal).round_dp(2);

    Bulletin {
        cotisations,
        brut,
        net_imposable: net_a_payer,
        net_a_payer,
        cout_total_employeur: (brut + total_pat).round_dp(2),
        devise: "CAD".into(),
        absence: None,
        heures_sup: None, conges: None, frais_professionnels: Vec::new(), avantages_nature: Vec::new(), pas: None, droits: None, alertes: Vec::new(), evolutions: Vec::new(), apres_net: Vec::new(), assiettes: None,
        salarie,
    }
}

/// Cotisations salariales du mois qui entrent dans la retenue d'impôt (T4127).
fn retenues(cotisations: &[crate::models::LigneCotisation], ctx: &ContextPaie) -> RetenuesCa {
    let sal = |code: &str| cotisations.iter().find(|c| c.code == code)
        .map(|c| c.montant_sal).unwrap_or(Decimal::ZERO);
    RetenuesCa {
        rpc: sal("CA_RPC"),
        taux_rpc: ctx.taux_sal("CA_RPC"),
        rpc2: sal("CA_RPC2"),
        ae: sal("CA_AE"),
        rqap: Decimal::ZERO,
    }
}

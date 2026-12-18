use rust_decimal::Decimal;
use crate::db::ContextPaie;
use crate::models::{Bulletin, Salarie};
use super::es_cotizaciones::*;

pub fn generer_bulletin_es(salarie: Salarie, ctx: &ContextPaie) -> Bulletin {
    let brut = salarie.salaire_brut;

    // Bases de cotisation datées en base (migration 0151) depuis 2015.
    if !super::es_cotizaciones::couvert(ctx) {
        return super::pays_non_couvert::bulletin_non_couvert(
            salarie, brut, "EUR", "ES", "Espagne : barèmes intégrés à partir de 2015.", ctx);
    }

    let mut cotisations = vec![
        contingencias_comunes(brut, ctx),
        desempleo(brut, ctx),
        fogasa(brut, ctx),
        formacion_profesional(brut, ctx),
    ];

    if let Some(mei_ligne) = mei(brut, ctx) {
        cotisations.push(mei_ligne);
    }
    if let Some(ligne) = solidaridad(brut, ctx) {
        cotisations.push(ligne);
    }

    // Retenue d'IRPF, sur le revenu diminué des cotisations salariales.
    let cotisations_sal: Decimal = cotisations.iter().map(|c| c.montant_sal).sum();
    let net_imposable = (brut - cotisations_sal).round_dp(2);
    if let Some(ligne) = super::es_irpf::irpf(brut, cotisations_sal, ctx) {
        cotisations.push(ligne);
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

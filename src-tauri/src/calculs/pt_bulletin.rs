use rust_decimal::Decimal;
use crate::db::ContextPaie;
use crate::models::{Bulletin, Salarie};
use super::pt_contribuicoes::*;
use super::pt_irs::irs_retencao;

pub fn generer_bulletin_pt(salarie: Salarie, ctx: &ContextPaie) -> Bulletin {
    let brut = salarie.salaire_brut;

    // Barèmes datés en base (migration 0152) depuis 2015.
    if !super::pt_irs::couvert(ctx) {
        return super::pays_non_couvert::bulletin_non_couvert(
            salarie, brut, "EUR", "PT", "Portugal : barèmes intégrés à partir de 2015.", ctx);
    }

    let mut cotisations = vec![
        seguranca_social(brut, ctx),
        acidentes_trabalho(brut, ctx),
    ];
    // FCT et FGCT : plus de contribution depuis le 01/05/2023 (taux absent en base).
    for ligne in [fct(brut, ctx), fgct(brut, ctx)] {
        if ligne.taux_pat > Decimal::ZERO {
            cotisations.push(ligne);
        }
    }
    cotisations.push(irs_retencao(brut, ctx));

    let total_sal: Decimal = cotisations.iter().map(|c| c.montant_sal).sum();
    let total_pat: Decimal = cotisations.iter().map(|c| c.montant_pat).sum();

    // Net imposable ≈ net à payer (l'IRS retenu est une avance, pas une charge définitive ;
    // pour la simulation on l'inclut dans le calcul du net mensuel perçu).
    let net_a_payer = (brut - total_sal).round_dp(2);

    Bulletin {
        cotisations,
        brut,
        net_imposable: net_a_payer,
        net_a_payer,
        cout_total_employeur: (brut + total_pat).round_dp(2),
        devise: "EUR".into(),
        absence: None,
        heures_sup: None, conges: None, frais_professionnels: Vec::new(), avantages_nature: Vec::new(), pas: None, droits: None, alertes: Vec::new(), evolutions: Vec::new(), apres_net: Vec::new(), assiettes: None,
        salarie,
    }
}

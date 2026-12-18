// ── Croatie — mirovinsko (retraite, salarié) + porez na dohodak ──────────────────
//
// 2025 :
//   • Mirovinsko osiguranje (retraite) salarié 20 % (1er pilier 15 % + 2ᵉ pilier 5 %).
//   • Zdravstveno osiguranje (santé) employeur 16,5 %.
//   • Porez na dohodak : barème 2025 (réforme 2024, suppression de la prirez/surtaxe
//     communale, taux fixés par commune). Représentatif : 20 % jusqu'à 5 000 €/mois,
//     30 % au-delà. Abattement personnel (osobni odbitak) 600 €/mois.
//   • Assiette de l'impôt = revenu après cotisation retraite et abattement.
//
// 2026 : cadre national inchangé (2 tranches 20 % / 30 %, seuil 5 000 €/mois,
// abattement personnel 600 €, cotisations 20 % / 16,5 %) → mêmes règles qu'en 2025.
// Simplification : taux communaux représentatifs (20 % / 30 %). Source : HZMO ;
// Porezna uprava (barème 2025-2026).

use chrono::Datelike;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use crate::db::ContextPaie;
use crate::models::{Bulletin, LigneCotisation, Salarie};

pub fn generer_bulletin_hr(salarie: Salarie, ctx: &ContextPaie) -> Bulletin {
    let brut  = salarie.salaire_brut;
    let annee = ctx.date_paie.year();

    if !(2025..=2026).contains(&annee) {
        return super::pays_non_couvert::bulletin_non_couvert(
            salarie, brut, "EUR", "HR",
            "Croatie : données disponibles pour 2025 et 2026.", ctx);
    }

    // Retraite salarié 20 % ; santé 16,5 % employeur.
    let ts = ctx.taux_sal("HR_MIROVINSKO");
    let retraite = (brut * ts).round_dp(2);
    let tp = ctx.taux_pat("HR_ZDRAVSTVENO");
    let mut cotisations = vec![
        LigneCotisation {
            code: "HR_MIROVINSKO".into(), libelle: ctx.libelle("HR_MIROVINSKO", "Mirovinsko osiguranje — Retraite"),
            base: brut, taux_sal: ts, montant_sal: retraite,
            taux_pat: Decimal::ZERO, montant_pat: Decimal::ZERO,
            categorie: "Sécurité sociale".into(),
            explication: ctx.expl("HR_MIROVINSKO",
                "Retraite — {ts} % salarié (1er pilier 15 % + 2ᵉ pilier 5 %). Salarié : {ms} €.")
                .replace("{ts}", &format!("{:.2}", ts * dec!(100)))
                .replace("{ms}", &format!("{:.2}", retraite)),
            loi_ref: Some(ctx.loi_ref("Zakon o mirovinskom osiguranju")),
        },
        LigneCotisation {
            code: "HR_ZDRAVSTVENO".into(), libelle: ctx.libelle("HR_ZDRAVSTVENO", "Zdravstveno osiguranje — Santé (employeur)"),
            base: brut, taux_sal: Decimal::ZERO, montant_sal: Decimal::ZERO,
            taux_pat: tp, montant_pat: (brut * tp).round_dp(2),
            categorie: "Sécurité sociale".into(),
            explication: ctx.expl("HR_ZDRAVSTVENO", "Assurance maladie — {tp} % à la charge de l'employeur.")
                .replace("{tp}", &format!("{:.2}", tp * dec!(100))),
            loi_ref: Some(ctx.loi_ref("Zakon o obveznom zdravstvenom osiguranju")),
        },
    ];

    // Porez na dohodak : base = brut − retraite − abattement 600 € ; 20 % / 30 %.
    let base = (brut - retraite - dec!(600)).max(Decimal::ZERO);
    let part_haute = (base - dec!(5000)).max(Decimal::ZERO);
    let part_basse = base - part_haute;
    let impot = (part_basse * dec!(0.20) + part_haute * dec!(0.30)).round_dp(2);
    let taux_imp = if brut > Decimal::ZERO { (impot / brut).round_dp(4) } else { Decimal::ZERO };
    cotisations.push(LigneCotisation {
        code: "HR_POREZ".into(),
        libelle: ctx.libelle("HR_POREZ", "Porez na dohodak — Impôt sur le revenu"),
        base: brut, taux_sal: taux_imp, montant_sal: impot,
        taux_pat: Decimal::ZERO, montant_pat: Decimal::ZERO,
        categorie: "Impôt sur le revenu".into(),
        explication: ctx.expl("HR_POREZ",
            "Impôt sur le revenu {annee}.\n\n\
            Base = brut − retraite − abattement 600 € = {b} €\n\
            20 % jusqu'à 5 000 €/mois, 30 % au-delà → {im} €/mois.\n\n\
            Note : taux communaux représentatifs. Source : Porezna uprava.")
            .replace("{annee}", &annee.to_string())
            .replace("{b}", &format!("{:.2}", base))
            .replace("{im}", &format!("{:.2}", impot)),
        loi_ref: Some(ctx.loi_ref("Zakon o porezu na dohodak")),
    });

    let total_sal: Decimal = cotisations.iter().map(|c| c.montant_sal).sum();
    let total_pat: Decimal = cotisations.iter().map(|c| c.montant_pat).sum();
    let net_a_payer = (brut - total_sal).round_dp(2);

    Bulletin {
        cotisations, brut,
        net_imposable: net_a_payer, net_a_payer,
        cout_total_employeur: (brut + total_pat).round_dp(2),
        devise: "EUR".into(), absence: None, heures_sup: None, conges: None, frais_professionnels: Vec::new(), avantages_nature: Vec::new(), pas: None, droits: None, alertes: Vec::new(), evolutions: Vec::new(), apres_net: Vec::new(), assiettes: None, salarie,
    }
}

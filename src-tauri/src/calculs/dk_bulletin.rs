// ── Danemark — AM-bidrag + ATP + impôt (bund/kommune/topskat) ────────────────
//
// Salarié secteur privé. Côté salarié :
//   • AM-bidrag 8 % (prélevé en premier) ;
//   • ATP (forfait mensuel) ;
//   • impôt = (bundskat 12,01 % + kommuneskat moyen 25,1 %) sur le revenu après
//     AM-bidrag, ATP et personfradrag, + topskat 15 % au-delà de 611 800 DKK.
//
// AM-bidrag lu en base ; ATP et impôt calculés ici. Devise DKK.
// Sources : Arbejdsmarkedsbidragsloven ; Personskatteloven ; ATP-loven (2025).

use chrono::Datelike;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use crate::db::ContextPaie;
use crate::models::{Bulletin, LigneCotisation, Salarie};

pub fn generer_bulletin_dk(salarie: Salarie, ctx: &ContextPaie) -> Bulletin {
    let brut  = salarie.salaire_brut;
    let annee = ctx.date_paie.year();

    // Paramètres en base (migration 0153), 2024 à 2026 : personfradrag, kommuneskat
    // moyen, bundskat, ATP temps plein (A-sats, ≥ 117 h/mois : 1/3 salarié, 2/3
    // employeur) et déductions liées à l'emploi, qui ne réduisent que l'assiette de
    // l'impôt communal (beskæftigelsesfradrag ; jobfradrag dès 2025). Impôt d'État
    // DK_ETAT en taux cumulés : topskat 15 % (≤ 2025) ; mellem-, top- et
    // toptopskat 7,5 / 7,5 / 5 % (2026), sur le revenu après AM-bidrag.
    let p = |c: &str| ctx.plafond(c);
    let (Some(personfradrag_an), Some(kommune), Some(bundskat), Some(atp_mensuel),
         Some(besk_taux), Some(besk_max), Some(etat)) = (
        p("DK_PERSONFRADRAG"), p("DK_KOMMUNESKAT"), p("DK_BUNDSKAT"), p("DK_ATP"),
        p("DK_BESK_TAUX"), p("DK_BESK_MAX"), ctx.bareme("DK_ETAT"),
    ) else {
        return super::pays_non_couvert::bulletin_non_couvert(
            salarie, brut, "DKK", "DK",
            "Danemark : données disponibles pour 2024-2026.", ctx);
    };
    let topskat_seuil_an = etat.first().and_then(|t| t.borne_sup).unwrap_or(Decimal::MAX);
    let personfradrag_m = personfradrag_an / dec!(12);
    let topskat_seuil_m = topskat_seuil_an / dec!(12);
    let job = match (p("DK_JOB_SEUIL"), p("DK_JOB_TAUX"), p("DK_JOB_MAX")) {
        (Some(s), Some(t), Some(m)) => Some((s, t, m)),
        _ => None,
    };
    let travail_an  = brut * dec!(12);
    let besk_an     = (travail_an * besk_taux).min(besk_max);
    let job_an      = job
        .map(|(s, t, m)| ((travail_an - s).max(Decimal::ZERO) * t).min(m))
        .unwrap_or(Decimal::ZERO);
    let fradrag_m   = ((besk_an + job_an) / dec!(12)).round_dp(2);

    let mut cotisations = Vec::new();

    // AM-bidrag (taux en base)
    let am_ts = ctx.taux_sal("DK_AM");
    let am = (brut * am_ts).round_dp(2);
    cotisations.push(LigneCotisation {
        code: "DK_AM".into(), libelle: ctx.libelle("DK_AM", "AM-bidrag — Contribution marché du travail"), base: brut,
        taux_sal: am_ts, montant_sal: am, taux_pat: Decimal::ZERO, montant_pat: Decimal::ZERO,
        categorie: "Sécurité sociale".into(),
        explication: ctx.expl("DK_AM",
            "AM-bidrag — 8 % du salaire brut, prélevé avant l'impôt.\n\
            Montant : {am} DKK.\n\nBase légale : Arbejdsmarkedsbidragsloven.")
            .replace("{am}", &format!("{:.2}", am)),
        loi_ref: Some(ctx.loi_ref("Arbejdsmarkedsbidragsloven")),
    });

    // ATP (forfait)
    cotisations.push(LigneCotisation {
        code: "DK_ATP".into(), libelle: ctx.libelle("DK_ATP", "ATP — Pension complémentaire"), base: brut,
        taux_sal: Decimal::ZERO, montant_sal: atp_mensuel, taux_pat: Decimal::ZERO,
        montant_pat: (atp_mensuel * dec!(2)),
        categorie: "Retraite".into(),
        explication: ctx.expl("DK_ATP",
            "ATP — pension complémentaire du marché du travail (forfait).\n\
            Temps plein {an} : {a} DKK/mois salarié (2/3 employeur).\n\n\
            Base légale : ATP-loven.")
            .replace("{a}", &format!("{:.2}", atp_mensuel))
            .replace("{an}", &annee.to_string()),
        loi_ref: Some(ctx.loi_ref("ATP-loven")),
    });

    // Impôt sur le revenu
    let apres_am = brut - am;                              // base des tranches d'État
    let taxable  = (apres_am - atp_mensuel - personfradrag_m).max(Decimal::ZERO);
    // Bundskat sur le revenu personnel ; kommuneskat sur le revenu imposable,
    // diminué en plus des déductions liées à l'emploi.
    let taxable_kommune = (taxable - fradrag_m).max(Decimal::ZERO);
    let impot_base = taxable * bundskat + taxable_kommune * kommune;
    // Tranches d'État : à chaque seuil, le supplément de taux s'applique à la part
    // du revenu mensuel qui le dépasse (seuil annuel ÷ 12).
    let topskat: Decimal = etat.windows(2)
        .filter_map(|w| w[0].borne_sup.map(|b| (apres_am - b / dec!(12)).max(Decimal::ZERO) * (w[1].taux - w[0].taux)))
        .sum();
    let impot = (impot_base + topskat).round_dp(2);
    let taux_imp = if brut > Decimal::ZERO { (impot / brut).round_dp(4) } else { Decimal::ZERO };
    cotisations.push(LigneCotisation {
        code: "DK_INDKOMSTSKAT".into(), libelle: ctx.libelle("DK_INDKOMSTSKAT", "Indkomstskat — Impôt sur le revenu"), base: brut,
        taux_sal: taux_imp, montant_sal: impot, taux_pat: Decimal::ZERO, montant_pat: Decimal::ZERO,
        categorie: "Impôt sur le revenu".into(),
        explication: ctx.expl("DK_INDKOMSTSKAT",
            "Impôt sur le revenu {annee} — bundskat 12,01 % sur le revenu après AM-bidrag, ATP \
            et personfradrag ({pf} DKK/mois) ; kommuneskat moyen {km} % sur ce même revenu diminué \
            des déductions liées à l'emploi ({fr} DKK/mois : beskæftigelsesfradrag et jobfradrag).\n\
            {tranches}\n\
            Base imposable : {tx} DKK → {ib} DKK ; tranches d'État {tk} DKK.\n\
            = {im} DKK/mois.\n\n\
            Base légale : Personskatteloven ; Ligningsloven § 9 J et § 9 K. Kommuneskat = moyenne nationale.")
            .replace("{annee}", &annee.to_string())
            .replace("{km}", &format!("{:.3}", kommune * dec!(100)))
            .replace("{pf}", &format!("{:.0}", personfradrag_m))
            .replace("{fr}", &format!("{:.2}", fradrag_m))
            .replace("{tranches}", &if etat.len() > 2 {
                "mellemskat 7,5 % > 641 200 · topskat 7,5 % > 845 543 · toptopskat 5 % > 2 592 700 DKK".to_string()
            } else {
                format!("topskat 15 % > {:.0} DKK", topskat_seuil_an)
            })
            .replace("{ts}", &format!("{:.0}", topskat_seuil_m))
            .replace("{tx}", &format!("{:.2}", taxable))
            .replace("{ib}", &format!("{:.2}", impot_base))
            .replace("{tk}", &format!("{:.2}", topskat))
            .replace("{im}", &format!("{:.2}", impot)),
        loi_ref: Some(ctx.loi_ref("Personskatteloven")),
    });

    let total_sal: Decimal = cotisations.iter().map(|c| c.montant_sal).sum();
    let total_pat: Decimal = cotisations.iter().map(|c| c.montant_pat).sum();
    let net_a_payer = (brut - total_sal).round_dp(2);

    Bulletin {
        cotisations, brut,
        net_imposable: net_a_payer, net_a_payer,
        cout_total_employeur: (brut + total_pat).round_dp(2),
        devise: "DKK".into(), absence: None, heures_sup: None, conges: None, frais_professionnels: Vec::new(), avantages_nature: Vec::new(), pas: None, droits: None, alertes: Vec::new(), evolutions: Vec::new(), apres_net: Vec::new(), assiettes: None, salarie,
    }
}

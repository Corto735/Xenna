//! Contributions patronales du secteur privé hors Sécurité sociale stricte :
//! FNAL, contribution solidarité autonomie, dialogue social, formation
//! professionnelle, taxe d'apprentissage, PEEC, forfait social sur la
//! prévoyance, versement mobilité.
//!
//! Taux en base (migrations 0004, 0007, 0156, 0158), seuils d'effectif datés
//! en `plafond_reference`. Une contribution absente de la base à la date ne
//! produit aucune ligne (rien n'est prolongé ni inventé avant 2015).
//!
//! Non modélisés : contribution supplémentaire à l'apprentissage (250 salariés
//! et plus, taux selon la part d'alternants), exonération de taxe
//! d'apprentissage des petites entreprises employant des apprentis, CPF-CDD.

use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use super::effectif;
use crate::db::ContextPaie;
use crate::models::{LigneCotisation, Salarie};

const CATEGORIE: &str = "Contributions employeur";

/// Taux saisi en fraction (« 0.0295 »), borné à [0 ; max] ; None si absent,
/// illisible ou hors bornes.
pub fn taux_saisi(v: Option<&str>, max: Decimal) -> Option<Decimal> {
    let t: Decimal = v?.trim().replace(',', ".").parse().ok()?;
    (t >= Decimal::ZERO && t <= max).then_some(t)
}

fn seuil(ctx: &ContextPaie, code: &str) -> Option<u32> {
    ctx.plafond(code).and_then(|v| v.trunc().to_string().parse().ok())
}

fn ligne(code: &str, libelle: String, base: Decimal, taux: Decimal, explication: String, loi: &str, ctx: &ContextPaie) -> LigneCotisation {
    LigneCotisation {
        code: code.into(),
        libelle,
        base,
        taux_sal: Decimal::ZERO,
        montant_sal: Decimal::ZERO,
        taux_pat: taux,
        montant_pat: (base * taux).round_dp(2),
        categorie: CATEGORIE.into(),
        explication,
        loi_ref: Some(ctx.loi_ref(loi)),
    }
}

/// Lignes des contributions patronales pour l'assiette du mois. `plafond` :
/// plafond mensuel du salarié (celui des tranches) ; `prevoyance_pat` :
/// contributions patronales de prévoyance du bulletin (forfait social).
pub fn contributions_patronales(
    brut: Decimal,
    salarie: &Salarie,
    prevoyance_pat: Decimal,
    plafond: Decimal,
    ctx: &ContextPaie,
) -> Vec<LigneCotisation> {
    let mut l = Vec::new();
    if brut <= Decimal::ZERO {
        return l;
    }
    let n = effectif::nombre(salarie.effectif.as_deref());
    let atteint = |code: &str| seuil(ctx, code).is_some_and(|s| n >= s);

    // FNAL : plafonné à 0,10 % sous le seuil, déplafonné à 0,50 % au-delà.
    let expl_fnal = ctx.expl("FNAL", "Contribution au Fonds national d'aide au logement, qui finance \
        les aides personnelles au logement : 0,10 % dans la limite du plafond sous 50 salariés (20 \
        avant 2020), 0,50 % sur tout le salaire au-delà. La réduction générale la couvre.");
    let (code, fr, base) = if atteint("FNAL_SEUIL_EFFECTIF") {
        ("FNAL_DEPLAFONNE", "FNAL (aide au logement, totalité du salaire)", brut)
    } else {
        ("FNAL", "FNAL (aide au logement)", brut.min(plafond))
    };
    let t = ctx.taux_pat(code);
    if t > Decimal::ZERO {
        l.push(ligne(code, ctx.libelle(code, fr), base, t, expl_fnal, "CCH art. L813-4 et L813-5", ctx));
    }

    let t = ctx.taux_pat("CSA");
    if t > Decimal::ZERO {
        l.push(ligne("CSA", ctx.libelle("CSA", "Contribution solidarité autonomie"), brut, t,
            ctx.expl("CSA", "Contribution solidarité autonomie, créée en 2004 après la canicule de 2003, en \
                contrepartie de la journée de solidarité : elle finance l'accompagnement de la perte \
                d'autonomie des personnes âgées et handicapées. La réduction générale la couvre."),
            "CSS art. L137-40", ctx));
    }

    let t = ctx.taux_pat("DIALOGUE_SOCIAL");
    if t > Decimal::ZERO {
        l.push(ligne("DIALOGUE_SOCIAL", ctx.libelle("DIALOGUE_SOCIAL", "Contribution au dialogue social"), brut, t,
            ctx.expl("DIALOGUE_SOCIAL", "Contribution au fonds paritaire qui finance les organisations \
                syndicales de salariés et les organisations professionnelles d'employeurs, créée en 2015."),
            "C. trav. art. L2135-10", ctx));
    }

    // Formation professionnelle : taux réduit sous le seuil d'effectif.
    let code_fp = if atteint("FORMATION_SEUIL_EFFECTIF") { "FORMATION_PROF" } else { "FORMATION_PROF_MOINS11" };
    let t = ctx.taux_pat(code_fp);
    if t > Decimal::ZERO {
        l.push(ligne("FORMATION_PROF", ctx.libelle("FORMATION_PROF", "Contribution à la formation professionnelle"), brut, t,
            ctx.expl("FORMATION_PROF", "Contribution à la formation professionnelle : 0,55 % sous 11 salariés \
                (10 avant 2020), 1 % au-delà. Elle finance la formation des salariés et des demandeurs \
                d'emploi."),
            "C. trav. art. L6131-2", ctx));
    }

    // Contribution CPF-CDD : 1 % du revenu d'activité d'un CDD (L6331-6),
    // hors saisonniers et contrats d'alternance (crate::calculs::cdd).
    if salarie.cdd.as_ref().is_some_and(super::cdd::cpf_cdd_due) {
        let t = ctx.taux_pat("CPF_CDD");
        if t > Decimal::ZERO {
            l.push(ligne("CPF_CDD", ctx.libelle("CPF_CDD", "Contribution CPF-CDD"), brut, t,
                ctx.expl("CPF_CDD", "Contribution CPF-CDD : 1 % de la rémunération soumise à cotisations des \
                    salariés en contrat à durée déterminée, versée à France compétences pour financer le compte \
                    personnel de formation. Les contrats saisonniers et les contrats de formation ou \
                    d'alternance (contrat d'accompagnement dans l'emploi, apprentissage, \
                    professionnalisation) en sont exclus."),
                "C. trav. art. L6331-6", ctx));
        }
    }

    // Taxe d'apprentissage : part principale et solde, ou taux local en Alsace-Moselle.
    let expl_ta = ctx.expl("TAXE_APPRENTISSAGE", "Taxe d'apprentissage : 0,68 % de la masse salariale, \
        dont une part principale (0,59 %) qui finance l'apprentissage et un solde (0,09 %) que \
        l'employeur affecte à des formations de son choix. En Alsace-Moselle : 0,44 %, sans solde.");
    let parts: &[(&str, &str)] = if salarie.alsace_moselle {
        &[("TAXE_APPRENTISSAGE_AM", "Taxe d'apprentissage (Alsace-Moselle)")]
    } else {
        &[("TAXE_APPRENTISSAGE", "Taxe d'apprentissage (part principale)"),
          ("TAXE_APPRENTISSAGE_SOLDE", "Taxe d'apprentissage (solde)")]
    };
    for (code, fr) in parts {
        let t = ctx.taux_pat(code);
        if t > Decimal::ZERO {
            l.push(ligne(code, ctx.libelle(code, fr), brut, t, expl_ta.clone(), "CGI art. 1599 ter A — C. trav. art. L6241-2", ctx));
        }
    }

    let t = ctx.taux_pat("PEEC");
    if t > Decimal::ZERO && atteint("PEEC_SEUIL_EFFECTIF") {
        l.push(ligne("PEEC", ctx.libelle("PEEC", "Participation à l'effort de construction"), brut, t,
            ctx.expl("PEEC", "Participation des employeurs à l'effort de construction (l'ancien « 1 % \
                logement », ramené à 0,45 %) : due à partir de 50 salariés (20 avant 2020), versée à \
                Action Logement."),
            "CCH art. L313-1", ctx));
    }

    let t = ctx.taux_pat("FORFAIT_SOCIAL_PREV");
    if prevoyance_pat > Decimal::ZERO && t > Decimal::ZERO && atteint("FORFAIT_SOCIAL_SEUIL_EFFECTIF") {
        l.push(ligne("FORFAIT_SOCIAL_PREV", ctx.libelle("FORFAIT_SOCIAL_PREV", "Forfait social sur la prévoyance"),
            prevoyance_pat, t,
            ctx.expl("FORFAIT_SOCIAL_PREV", "Forfait social de 8 % sur les contributions patronales de \
                prévoyance complémentaire, dû à partir de 11 salariés (10 avant 2020). Ces contributions \
                échappent aux cotisations de Sécurité sociale : le forfait social en est la contrepartie."),
            "CSS art. L137-15 et L137-16", ctx));
    }

    if let Some(t) = taux_saisi(salarie.taux_vm.as_deref(), dec!(0.05)).filter(|t| *t > Decimal::ZERO) {
        if atteint("VM_SEUIL_EFFECTIF") {
            l.push(ligne("VERSEMENT_MOBILITE", ctx.libelle("VERSEMENT_MOBILITE", "Versement mobilité"), brut, t,
                ctx.expl("VERSEMENT_MOBILITE", "Versement mobilité, au taux voté par l'autorité organisatrice \
                    des mobilités du lieu de travail (saisi dans les paramètres) : dû à partir de 11 \
                    salariés, il finance les transports en commun."),
                "CGCT art. L2333-64", ctx));
        }
    }

    l
}

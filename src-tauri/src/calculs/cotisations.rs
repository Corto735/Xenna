use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use std::ops::Mul;
use crate::db::ContextPaie;
use crate::models::{LigneCotisation, Statut};

// Abattement forfaitaire frais professionnels pour assiette CSG/CRDS — règle CSS art. L136-2
const ABATTEMENT_CSG: Decimal = dec!(0.9825);

pub fn ss_maladie(brut: Decimal, ctx: &ContextPaie) -> LigneCotisation {
    let ts = ctx.taux_sal("SS_MALADIE");
    let tp = ctx.taux_pat("SS_MALADIE");
    LigneCotisation {
        code:        "SS_MALADIE".into(),
        libelle:     ctx.libelle("SS_MALADIE", "Assurance maladie, maternité, invalidité, décès"),
        base:        brut,
        taux_sal:    ts,
        montant_sal: (brut * ts).round_dp(2),
        taux_pat:    tp,
        montant_pat: (brut * tp).round_dp(2),
        categorie:   "Sécurité Sociale".into(),
        explication: ctx.expl("SS_MALADIE", "La cotisation salariale maladie a été supprimée au 1er janvier 2018 \
            (LFSS 2018). En contrepartie, la CSG a été augmentée de 1,7 point. \
            Cette bascule visait à augmenter le salaire net sans accroître le coût employeur. \
            La part patronale finance la branche maladie de l'Assurance Maladie."),
        loi_ref: Some(ctx.loi_ref("Loi n°2017-1836 du 30/12/2017 (LFSS 2018), art. 8")),
    }
}

/// PMSS proratisé selon la quotité de travail (ETP), + note explicative (vide à temps plein).
/// PMSS_proraté = PMSS × ETP/100 (CSS art. L242-1 ; durée contractuelle / durée légale).
/// Même ratio que le SMIC proratisé du Fillon (§670 BOSS).
pub fn pmss_proratise(ctx: &ContextPaie, etp_pct: f64) -> (Decimal, String) {
    let ratio: Decimal = format!("{:.6}", (etp_pct / 100.0).clamp(0.0, 2.0))
        .parse()
        .unwrap_or(dec!(1));
    let pmss = (ctx.pmss * ratio).round_dp(2);
    let note = if (etp_pct - 100.0).abs() > 0.1 {
        ctx.expl("PMSS_ETP_NOTE",
            "\n⚠ Temps partiel {etp} % — PMSS proratisé : {pmss} € (plafond réduit, CSS art. L242-1)")
            .replace("{etp}", &format!("{:.0}", etp_pct))
            .replace("{pmss}", &pmss.to_string())
    } else {
        String::new()
    };
    (pmss, note)
}

pub fn ss_vieillesse_plafonnee(brut: Decimal, etp_pct: f64, ctx: &ContextPaie) -> LigneCotisation {
    let (pmss, note) = pmss_proratise(ctx, etp_pct);
    let base = brut.min(pmss);
    let ts = ctx.taux_sal("SS_VIEILLESSE_PLAF");
    let tp = ctx.taux_pat("SS_VIEILLESSE_PLAF");
    LigneCotisation {
        code:        "SS_VIEILLESSE_PLAF".into(),
        libelle:     ctx.libelle("SS_VIEILLESSE_PLAF", "Assurance vieillesse (plafonnée)"),
        base,
        taux_sal:    ts,
        montant_sal: (base * ts).round_dp(2),
        taux_pat:    tp,
        montant_pat: (base * tp).round_dp(2),
        categorie:   "Sécurité Sociale".into(),
        explication: ctx.expl("SS_VIEILLESSE_PLAF",
            "Cette cotisation retraite est limitée au Plafond Mensuel Sécurité Sociale \
            (PMSS = {pmss} € en {annee}). Au-delà, seule la cotisation déplafonnée s'applique. \
            Le système par répartition français, créé en 1945 par ordonnance du GPRF, \
            garantit une pension calculée sur les 25 meilleures années (salariés privés).{etp_info}")
            .replace("{etp_info}", &note)
            .replace("{pmss}", &pmss.to_string())
            .replace("{annee}", &ctx.date_paie.format("%Y").to_string()),
        loi_ref: Some(ctx.loi_ref("Ordonnance n°45-2250 du 4/10/1945 — réformé par loi 2023-270 (réforme retraites)")),
    }
}

pub fn ss_vieillesse_deplafonnee(brut: Decimal, ctx: &ContextPaie) -> LigneCotisation {
    let ts = ctx.taux_sal("SS_VIEILLESSE_DEPLAF");
    let tp = ctx.taux_pat("SS_VIEILLESSE_DEPLAF");
    LigneCotisation {
        code:        "SS_VIEILLESSE_DEPLAF".into(),
        libelle:     ctx.libelle("SS_VIEILLESSE_DEPLAF", "Assurance vieillesse (déplafonnée)"),
        base:        brut,
        taux_sal:    ts,
        montant_sal: (brut * ts).round_dp(2),
        taux_pat:    tp,
        montant_pat: (brut * tp).round_dp(2),
        categorie:   "Sécurité Sociale".into(),
        explication: ctx.expl("SS_VIEILLESSE_DEPLAF", "S'applique sur la totalité du brut, sans plafond. \
            Cotisation solidaire : les hauts salaires contribuent proportionnellement \
            plus pour financer un système dont les pensions sont plafonnées. \
            Principe d'universalité de la Sécurité Sociale (Préambule de 1946)."),
        loi_ref: Some(ctx.loi_ref("CSS art. L241-3")),
    }
}

pub fn famille(brut: Decimal, ctx: &ContextPaie) -> LigneCotisation {
    let tp = ctx.taux_pat("FAMILLE");
    LigneCotisation {
        code:        "FAMILLE".into(),
        libelle:     ctx.libelle("FAMILLE", "Allocations familiales"),
        base:        brut,
        taux_sal:    Decimal::ZERO,
        montant_sal: Decimal::ZERO,
        taux_pat:    tp,
        montant_pat: (brut * tp).round_dp(2),
        categorie:   "Sécurité Sociale".into(),
        explication: ctx.expl("FAMILLE", "Financement des prestations familiales (allocations, crèches, aide à \
            la garde d'enfants). Taux plein : 5,25 %. De 2015 à 2025, un taux réduit de 3,45 % \
            s'appliquait sous un seuil de rémunération (1,6 puis 3,5 puis 3,3 SMIC) ; il est \
            supprimé depuis 2026, l'allègement passant par la réduction générale. \
            Politique nataliste française datant de l'entre-deux-guerres, institutionnalisée en 1945."),
        loi_ref: Some(ctx.loi_ref("CSS art. L241-6 et D241-3-1")),
    }
}

/// Taux patronal réduit maladie (7 %) ou famille (3,45 %) quand la rémunération
/// ne dépasse pas le seuil en vigueur (employeurs éligibles à la réduction
/// générale, CSS art. L241-2-1 et L241-6-1). Seuil et taux viennent de
/// plafond_reference (TX_REDUIT_{MALADIE|FAMILLE}_{SEUIL|TAUX}) : absents à la
/// date (2026 et après, ou avant l'instauration) → la ligne reste au taux plein.
/// SMIC de référence : TX_REDUIT_SMIC_REF si présent (gel 2024), sinon le SMIC
/// en vigueur, proratisé selon la quotité comme pour la réduction générale.
/// Comparaison mensuelle : approximation de la règle annuelle.
fn appliquer_taux_reduit(
    mut ligne: LigneCotisation,
    prefixe: &str,
    article: &str,
    etp_pct: f64,
    ctx: &ContextPaie,
) -> LigneCotisation {
    let (Some(taux), Some(coef)) = (
        ctx.plafond(&format!("TX_REDUIT_{prefixe}_TAUX")),
        ctx.plafond(&format!("TX_REDUIT_{prefixe}_SEUIL")),
    ) else {
        return ligne;
    };
    let smic = ctx.plafond("TX_REDUIT_SMIC_REF").unwrap_or(ctx.smic_mensuel);
    let ratio: Decimal = format!("{:.6}", (etp_pct / 100.0).clamp(0.0, 2.0))
        .parse()
        .unwrap_or(dec!(1));
    let seuil = (coef * smic * ratio).round_dp(2);
    if ligne.base > seuil {
        return ligne;
    }
    ligne.taux_pat = taux;
    ligne.montant_pat = (ligne.base * taux).round_dp(2);
    ligne.explication.push_str(
        &ctx.expl("TX_REDUIT_NOTE",
            "\n⚠ Taux réduit {taux} % : rémunération ≤ {coef} SMIC ({seuil} €), {art}")
            .replace("{taux}", &(taux * dec!(100)).normalize().to_string())
            .replace("{coef}", &coef.normalize().to_string())
            .replace("{seuil}", &seuil.to_string())
            .replace("{art}", article),
    );
    ligne
}

/// Maladie patronale du secteur privé : taux plein, ou réduit sous le seuil.
pub fn ss_maladie_prive(brut: Decimal, etp_pct: f64, ctx: &ContextPaie) -> LigneCotisation {
    appliquer_taux_reduit(ss_maladie(brut, ctx), "MALADIE", "CSS art. L241-2-1", etp_pct, ctx)
}

/// Allocations familiales du secteur privé : taux plein, ou réduit sous le seuil.
pub fn famille_prive(brut: Decimal, etp_pct: f64, ctx: &ContextPaie) -> LigneCotisation {
    appliquer_taux_reduit(famille(brut, ctx), "FAMILLE", "CSS art. L241-6-1", etp_pct, ctx)
}

pub fn accident_travail(brut: Decimal, taux_saisi: Option<Decimal>, ctx: &ContextPaie) -> LigneCotisation {
    let tp = taux_saisi.unwrap_or_else(|| ctx.taux_pat("AT_MP"));
    let note = if taux_saisi.is_some() {
        ctx.expl("AT_MP_SAISI", " Taux saisi dans les paramètres : celui que la Carsat a notifié à l'établissement.")
    } else {
        String::new()
    };
    LigneCotisation {
        code:        "AT_MP".into(),
        libelle:     ctx.libelle("AT_MP", "Accidents du travail / Maladies professionnelles"),
        base:        brut,
        taux_sal:    Decimal::ZERO,
        montant_sal: Decimal::ZERO,
        taux_pat:    tp,
        montant_pat: (brut * tp).round_dp(2),
        categorie:   "Sécurité Sociale".into(),
        explication: ctx.expl("AT_MP", "Taux fixé par la CARSAT selon le code risque de l'entreprise \
            (secteur d'activité, sinistralité passée). Entièrement à la charge de \
            l'employeur : principe de responsabilité patronale instauré par la loi du \
            9 avril 1898, première loi sociale reconnaissant la responsabilité de \
            l'employeur sans faute prouvée.") + &note,
        loi_ref: Some(ctx.loi_ref("Loi du 9/04/1898 — CSS art. L241-5")),
    }
}

/// CSG déductible, CSG non déductible, CRDS, et la CSG/CRDS des heures supp.
///
/// Assiette (CSS art. L136-1-1) : le brut, abattu de 1,75 % pour frais
/// professionnels dans la limite de 4 plafonds (au-delà, sans abattement),
/// plus les contributions patronales de prévoyance complémentaire, sans
/// abattement. `plafond` est le plafond mensuel du salarié (celui des tranches).
///
/// Heures supp./compl. exonérées d'impôt (`hs_exoneree`, depuis 2019) : leur
/// CSG/CRDS est entièrement non déductible (CGI art. 154 quinquies), d'où une
/// ligne à part au taux cumulé, sur 98,25 % de leur rémunération ; elles
/// sortent de l'assiette des trois lignes ordinaires.
pub fn csg_contributions(
    brut: Decimal,
    hs_exoneree: Decimal,
    prevoyance_pat: Decimal,
    sans_abattement: Decimal,
    versement_sante: Decimal,
    plafond: Decimal,
    ctx: &ContextPaie,
) -> Vec<LigneCotisation> {
    let num = |d: Decimal| nombre_txt(d, Some(2), &ctx.lang);
    // Indemnité de rupture soumise : retenue à 100 %, hors abattement ; le
    // reste du brut suit la règle des salaires (abattement jusqu'à 4 plafonds).
    let sans_abattement = sans_abattement.max(Decimal::ZERO).min(brut.max(Decimal::ZERO));
    let salaire = brut - sans_abattement;
    let limite = (plafond * dec!(4)).round_dp(2);
    let au_dela = limite > Decimal::ZERO && salaire > limite;
    let assiette_brut = if au_dela {
        limite * ABATTEMENT_CSG + (salaire - limite)
    } else {
        salaire * ABATTEMENT_CSG
    } + sans_abattement;
    let prevoyance_pat = prevoyance_pat.max(Decimal::ZERO);
    // Versement santé : hors brut, CSG/CRDS sur la totalité (BOSS PSC §860).
    let versement_sante = versement_sante.max(Decimal::ZERO);
    let hs = hs_exoneree.max(Decimal::ZERO).min(brut.max(Decimal::ZERO));
    let assiette_hs = (hs * ABATTEMENT_CSG).round_dp(2);
    let assiette_totale = (assiette_brut + prevoyance_pat + versement_sante).round_dp(2);
    let assiette = (assiette_totale - assiette_hs).max(Decimal::ZERO);

    let ts_ded     = ctx.taux_sal("CSG_DEDUCTIBLE");
    let ts_non_ded = ctx.taux_sal("CSG_NON_DEDUCTIBLE");
    let ts_crds    = ctx.taux_sal("CRDS");

    // Composition de l'assiette, dite seulement quand elle n'est pas le simple
    // brut × 98,25 %.
    let note = if au_dela || prevoyance_pat > Decimal::ZERO || hs > Decimal::ZERO || sans_abattement > Decimal::ZERO
        || versement_sante > Decimal::ZERO {
        let mut detail = if au_dela {
            ctx.expl("CSG_ASSIETTE_4PASS",
                "{limite} € × 98,25 % + {exces} € au-delà de 4 plafonds (sans abattement)")
                .replace("{limite}", &num(limite))
                .replace("{exces}", &num(salaire - limite))
        } else {
            ctx.expl("CSG_ASSIETTE_BRUT", "{brut} € × 98,25 %").replace("{brut}", &num(salaire))
        };
        if sans_abattement > Decimal::ZERO {
            detail += &ctx.expl("CSG_ASSIETTE_RUPTURE",
                " + {indem} € d'indemnité de rupture soumise (sans abattement)")
                .replace("{indem}", &num(sans_abattement));
        }
        if prevoyance_pat > Decimal::ZERO {
            detail += &ctx.expl("CSG_ASSIETTE_PREV",
                " + {prev} € de prévoyance patronale (sans abattement)")
                .replace("{prev}", &num(prevoyance_pat));
        }
        if versement_sante > Decimal::ZERO {
            detail += &ctx.expl("CSG_ASSIETTE_VS", " + {vs} € de versement santé (sans abattement)")
                .replace("{vs}", &num(versement_sante));
        }
        if hs > Decimal::ZERO {
            detail += &ctx.expl("CSG_ASSIETTE_HS",
                " − {hs} € × 98,25 % d'heures supp./compl. (ligne à part)")
                .replace("{hs}", &num(hs));
        }
        ctx.expl("CSG_ASSIETTE_NOTE", "\n\nAssiette du mois : {detail} = {assiette} € (CSS art. L136-1-1).")
            .replace("{detail}", &detail)
            .replace("{assiette}", &num(assiette))
    } else {
        String::new()
    };

    let mut lignes = vec![
        LigneCotisation {
            code:        "CSG_DEDUCTIBLE".into(),
            libelle:     ctx.libelle("CSG_DEDUCTIBLE", "CSG déductible"),
            base:        assiette,
            taux_sal:    ts_ded,
            montant_sal: (assiette * ts_ded).round_dp(2),
            taux_pat:    Decimal::ZERO,
            montant_pat: Decimal::ZERO,
            categorie:   "CSG/CRDS".into(),
            explication: ctx.expl("CSG_DEDUCTIBLE", "La CSG (Contribution Sociale Généralisée) a été créée en 1991 \
                par Michel Rocard pour diversifier le financement de la Sécurité Sociale \
                au-delà du travail salarié (revenus du capital inclus). La part déductible \
                est soustraite du revenu imposable à l'IR. \
                L'assiette est 98,25% du brut (abattement de 1,75% pour frais professionnels).") + &note,
            loi_ref: Some(ctx.loi_ref("Loi n°90-1168 du 29/12/1990 — créée par Michel Rocard")),
        },
        LigneCotisation {
            code:        "CSG_NON_DEDUCTIBLE".into(),
            libelle:     ctx.libelle("CSG_NON_DEDUCTIBLE", "CSG non déductible"),
            base:        assiette,
            taux_sal:    ts_non_ded,
            montant_sal: (assiette * ts_non_ded).round_dp(2),
            taux_pat:    Decimal::ZERO,
            montant_pat: Decimal::ZERO,
            categorie:   "CSG/CRDS".into(),
            explication: ctx.expl("CSG_NON_DEDUCTIBLE", "Fraction de CSG non déductible du revenu imposable : constitue \
                un impôt sec sur le salaire. Augmentée de 1,7 point en 2018 (LFSS 2018) \
                en contrepartie de la suppression des cotisations salariales maladie et chômage."),
            loi_ref: Some(ctx.loi_ref("LFSS 2018 — Loi n°2017-1836")),
        },
        LigneCotisation {
            code:        "CRDS".into(),
            libelle:     ctx.libelle("CRDS", "CRDS"),
            base:        assiette,
            taux_sal:    ts_crds,
            montant_sal: (assiette * ts_crds).round_dp(2),
            taux_pat:    Decimal::ZERO,
            montant_pat: Decimal::ZERO,
            categorie:   "CSG/CRDS".into(),
            explication: ctx.expl("CRDS", "La CRDS (Contribution au Remboursement de la Dette Sociale, 0,5%) \
                a été créée en 1996 par Alain Juppé pour rembourser la dette de la Sécurité \
                Sociale via la CADES. Prévue pour durer 13 ans, elle existe toujours. \
                Non déductible de l'IR."),
            loi_ref: Some(ctx.loi_ref("Ordonnance n°96-50 du 24/01/1996 (plan Juppé)")),
        },
    ];

    if assiette_hs > Decimal::ZERO {
        let taux = ts_ded + ts_non_ded + ts_crds;
        let pct = |d: Decimal| nombre_txt((d * dec!(100)).normalize(), None, &ctx.lang);
        lignes.push(LigneCotisation {
            code:        "CSG_CRDS_HS".into(),
            libelle:     ctx.libelle("CSG_CRDS_HS", "CSG/CRDS sur heures supp./compl. (non déductible)"),
            base:        assiette_hs,
            taux_sal:    taux,
            montant_sal: (assiette_hs * taux).round_dp(2),
            taux_pat:    Decimal::ZERO,
            montant_pat: Decimal::ZERO,
            categorie:   "CSG/CRDS".into(),
            explication: ctx.expl("CSG_CRDS_HS", "La rémunération des heures supplémentaires et \
                complémentaires est exonérée d'impôt sur le revenu (CGI art. 81 quater). En \
                contrepartie, la CSG et la CRDS qui la frappent ne sont pas déductibles : {csg} % de \
                CSG et {crds} % de CRDS, soit {taux} %, sur 98,25 % de cette rémunération (CGI \
                art. 154 quinquies). Elles restent dans le net imposable.")
                .replace("{csg}", &pct(ts_ded + ts_non_ded))
                .replace("{crds}", &pct(ts_crds))
                .replace("{taux}", &pct(taux)),
            loi_ref: Some(ctx.loi_ref("CGI art. 81 quater et 154 quinquies — CSS art. L136-1-1")),
        });
    }

    lignes
}

pub fn chomage(brut: Decimal, etp_pct: f64, ctx: &ContextPaie) -> LigneCotisation {
    let (pmss, note) = pmss_proratise(ctx, etp_pct);
    let base = brut.min(pmss * dec!(4));
    let ts = ctx.taux_sal("CHOMAGE");
    let tp = ctx.taux_pat("CHOMAGE");
    LigneCotisation {
        code:        "CHOMAGE".into(),
        libelle:     ctx.libelle("CHOMAGE", "Assurance chômage"),
        base,
        taux_sal:    ts,
        montant_sal: (base * ts).round_dp(2),
        taux_pat:    tp,
        montant_pat: (base * tp).round_dp(2),
        categorie:   "Chômage".into(),
        explication: ctx.expl("CHOMAGE", "Depuis 2018, la cotisation salariale chômage a été supprimée \
            et compensée par la hausse de CSG. Seule la part patronale subsiste, \
            plafonnée à 4 PMSS. L'assurance chômage (UNEDIC) est gérée paritairement \
            depuis 1958.{etp_info}")
            .replace("{etp_info}", &note),
        loi_ref: Some(ctx.loi_ref("Convention UNEDIC — suppression cotisation sal. : LFSS 2018")),
    }
}

/// Cotisation AGS (garantie des salaires), patronale, plafonnée à 4 PMSS
/// comme l'assurance chômage. None si aucun taux en base à la date.
pub fn ags(brut: Decimal, etp_pct: f64, ctx: &ContextPaie) -> Option<LigneCotisation> {
    let tp = ctx.taux_pat("AGS");
    if tp == Decimal::ZERO {
        return None;
    }
    let (pmss, note) = pmss_proratise(ctx, etp_pct);
    let base = brut.min(pmss * dec!(4));
    Some(LigneCotisation {
        code:        "AGS".into(),
        libelle:     ctx.libelle("AGS", "AGS — garantie des salaires"),
        base,
        taux_sal:    Decimal::ZERO,
        montant_sal: Decimal::ZERO,
        taux_pat:    tp,
        montant_pat: (base * tp).round_dp(2),
        categorie:   "Chômage".into(),
        explication: ctx.expl("AGS", "L'AGS paie aux salariés les sommes que leur doit un \
            employeur en redressement ou en liquidation judiciaire (salaires, préavis, \
            indemnités). Cotisation uniquement patronale, plafonnée à 4 PMSS comme \
            l'assurance chômage ; son taux est fixé par le conseil d'administration de \
            l'AGS.{etp_info}")
            .replace("{etp_info}", &note),
        loi_ref: Some(ctx.loi_ref("Loi n°73-1194 du 27/12/1973 — C. trav. art. L3253-18")),
    })
}

/// Calcule le coefficient Fillon pour un ratio SMIC/brut donné.
///
/// Accepte des valeurs mensuelles ou cumulées annualisées indifféremment,
/// car le ratio `seuil × smic / brut` est invariant à l'échelle (les mois se simplifient).
///
/// Deux formules selon la période (détectée via `ctx.fillon_puissance`) :
///
///   2019+ (puissance, formule officielle URSSAF) :
///     inner = (1/2) × (seuil × SMIC / brut − 1)
///     C = Tmin + (Tdelta × inner^P)   ∈ [0 ; Tmax]   arrondi à 4 décimales
///
///   2015-2018 (linéaire) :
///     C = (Tmax / 0,6) × (seuil × SMIC / brut − 1)   ∈ [0 ; Tmax]
///
/// Retourne Decimal::ZERO si le brut dépasse le seuil (aucune réduction applicable).
pub fn fillon_coeff(smic: Decimal, brut: Decimal, tmax: Option<Decimal>, ctx: &ContextPaie) -> Decimal {
    fillon_coeff_majore(smic, brut, tmax, Decimal::ONE, ctx)
}

/// Facteur de majoration du coefficient pour un employeur affilié à une caisse
/// de congés payés : 100/90 (BOSS RGDU §420-430, rubrique en vigueur depuis le
/// 01/01/2026). Avant 2026 : aucun facteur, la rubrique antérieure n'a pas été
/// relue (alerte `caisse_cp_avant_2026`).
pub fn facteur_caisse_cp(caisse: bool, ctx: &ContextPaie) -> Decimal {
    if caisse && ctx.date_paie >= chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap() {
        dec!(100) / dec!(90)
    } else {
        Decimal::ONE
    }
}

/// Coefficient multiplié par `facteur` AVANT l'arrondi à quatre décimales :
/// la formule du BOSS porte le facteur dans le coefficient (§430, §380).
pub fn fillon_coeff_majore(smic: Decimal, brut: Decimal, tmax: Option<Decimal>, facteur: Decimal, ctx: &ContextPaie) -> Decimal {
    let tmax  = match tmax { Some(v) => v, None => return Decimal::ZERO };
    let seuil = ctx.fillon_seuil_smic.unwrap_or(dec!(1.6));

    if brut <= Decimal::ZERO || smic <= Decimal::ZERO {
        return Decimal::ZERO;
    }

    if let Some(p) = ctx.fillon_puissance {
        // ── Formule 2019+ (puissance) ────────────────────────────────────────
        let tmin   = ctx.fillon_tmin.unwrap_or(Decimal::ZERO);
        let tdelta = tmax - tmin;

        // inner = (1/2) × (seuil × SMIC / brut − 1)
        // Vaut 0 à brut = seuil × SMIC, vaut 1 à brut = SMIC (si seuil=3).
        let inner = (seuil * smic / brut - Decimal::ONE) / dec!(2);

        if inner <= Decimal::ZERO {
            return Decimal::ZERO; // brut ≥ seuil × SMIC → aucune réduction
        }

        // On borne inner à 1 (brut en dessous du SMIC → coefficient plafonné à Tmax)
        let inner_clamped = inner.min(Decimal::ONE);

        // L'élévation à la puissance nécessite f64 (rust_decimal n'a pas de powf).
        // L'erreur de représentation flottante est < 1e-14, absorbée par l'arrondi à 4dp.
        let inner_f64: f64 = inner_clamped.to_string().parse().unwrap_or(0.0);
        let p_f64:     f64 = p.to_string().parse().unwrap_or(1.75);
        let powered:   Decimal = format!("{:.10}", inner_f64.powf(p_f64))
            .parse()
            .unwrap_or(Decimal::ZERO);

        ((tmin + tdelta * powered).clamp(tmin, tmax) * facteur).round_dp(4)
    } else {
        // ── Formule 2015-2018 (linéaire) ─────────────────────────────────────
        let ratio = (seuil * smic / brut).round_dp(10);
        if ratio <= Decimal::ONE {
            return Decimal::ZERO;
        }
        ((tmax / dec!(0.6)) * (ratio - Decimal::ONE))
            .min(tmax)
            .max(Decimal::ZERO)
            .mul(facteur)
            .round_dp(4)
    }
}

/// Coefficient maximal de la réduction générale pour l'effectif de l'entreprise.
///
/// Le coefficient est la somme des taux patronaux couverts, FNAL compris
/// (CSS art. D241-7) : 0,10 % sous le seuil d'effectif, 0,50 % au-delà (CCH
/// art. L813-5, anciennement CSS art. L834-1). `allegement_param` porte le coefficient sous le seuil ; le
/// seuil (20 puis 50 salariés depuis 2020) et la majoration sont en base
/// (migration 0156). Rend aussi le seuil quand la majoration s'applique.
pub fn fillon_tmax(effectif: Option<&str>, ctx: &ContextPaie) -> (Option<Decimal>, Option<(u32, Decimal)>) {
    let Some(base) = ctx.fillon_coeff_max else { return (None, None) };
    let seuil = ctx.plafond("FNAL_SEUIL_EFFECTIF")
        .and_then(|v| v.trunc().to_string().parse::<u32>().ok());
    match (seuil, ctx.plafond("FILLON_MAJORATION_FNAL")) {
        (Some(seuil), Some(maj)) if super::effectif::au_moins(effectif, seuil) =>
            (Some(base + maj), Some((seuil, maj))),
        _ => (Some(base), None),
    }
}

/// Nombre écrit dans un texte d'explication, à la manière de la langue affichée :
/// « 1 867,10 » (espace insécable) en français, « 1,867.10 » en anglais, « 1.867,10 » ailleurs.
/// `dp` : décimales fixes (montants en euros) ; sinon les zéros inutiles sont ôtés.
fn nombre_txt(d: Decimal, dp: Option<u32>, lang: &str) -> String {
    let s = match dp {
        Some(n) => format!("{:.*}", n as usize, d.round_dp(n)),
        None    => d.normalize().to_string(),
    };
    let (ent, frac) = s.split_once('.').map_or((s.as_str(), None), |(e, f)| (e, Some(f)));
    let (signe, chiffres) = ent.strip_prefix('-').map_or(("", ent), |r| ("-", r));
    let (sep_mil, sep_dec) = match lang {
        "en" => (",", "."),
        "fr" => ("\u{a0}", ","),
        _    => (".", ","),
    };
    let mut groupes = Vec::new();
    let mut fin = chiffres.len();
    while fin > 3 {
        groupes.push(&chiffres[fin - 3..fin]);
        fin -= 3;
    }
    groupes.push(&chiffres[..fin]);
    groupes.reverse();
    let mut out = format!("{signe}{}", groupes.join(sep_mil));
    if let Some(f) = frac {
        out.push_str(sep_dec);
        out.push_str(f);
    }
    out
}

/// Réduction générale des cotisations patronales (loi Fillon, CSS art. L241-13).
/// Retourne None si le salaire dépasse le seuil ou si les paramètres Fillon
/// ne sont pas en base pour cette date.
/// SMIC de référence du mois pour la réduction générale : (SMIC mensuel ×
/// quotité × correction d'absence) + heures supp./compl. × SMIC horaire. Rend
/// (SMIC proratisé hors heures, SMIC horaire, SMIC de référence). Partagé par
/// le calcul du mois et par la régularisation sur les cumuls (calculs::annee).
///
/// - §670 BOSS (CSS art. L241-13) : SMIC proratisé selon la durée contractuelle ;
///   SMIC de référence gelé au 1er janvier (pas le SMIC courant).
/// - Absence (CSS art. D241-7 IV) : SMIC corrigé selon le rapport des revenus
///   d'activité dus / dus si présent tout le mois. `absence_ratio` (borné
///   [0;1], calculé en amont : (base − retenue + maintien)/base) porte cette
///   correction ; maintien intégral → 1, absence non rémunérée → SMIC réduit.
/// - Heures supp. et compl. (CSS art. D241-7) : SMIC calculé sur la durée légale
///   AUGMENTÉE des heures rémunérées, sans leurs majorations. SMIC horaire =
///   SMIC mensuel × 12 / 1 820, celui de la réduction générale.
pub fn smic_reference_rg(ctx: &ContextPaie, etp_pct: f64, absence_ratio: Decimal, heures_sup: Decimal)
    -> (Decimal, Decimal, Decimal) {
    let ratio: Decimal = format!("{:.6}", (etp_pct / 100.0).clamp(0.0, 2.0))
        .parse()
        .unwrap_or(dec!(1));
    let smic_base = (ctx.smic_mensuel_fillon * ratio * absence_ratio).round_dp(2);
    let smic_horaire = (ctx.smic_mensuel_fillon * dec!(12) / dec!(1820)).round_dp(2);
    let smic = (smic_base + heures_sup.max(Decimal::ZERO) * smic_horaire).round_dp(2);
    (smic_base, smic_horaire, smic)
}

pub fn reduction_fillon(
    brut: Decimal,
    etp_pct: f64,
    absence_ratio: Decimal,
    heures_sup: Decimal,
    forfait_jours: Option<u32>,
    effectif: Option<&str>,
    caisse_cp: bool,
    ctx: &ContextPaie,
) -> Option<LigneCotisation> {
    // Forfait annuel en jours (BOSS RGDU §860) : SMIC × jours du forfait ÷ 218,
    // 218 au plus ; appliqué comme une quotité.
    let forfait_ratio = forfait_jours.map(|j| f64::from(j.min(218)) / 218.0);
    let etp_saisi = etp_pct;
    let etp_pct = etp_pct * forfait_ratio.unwrap_or(1.0);
    // §670 BOSS (CSS art. L241-13) : le SMIC est proratisé selon la durée contractuelle.
    // SMIC_proraté = SMIC_mensuel × (ETP / 100)
    // On utilise le SMIC de référence Fillon (gelé au 1er janvier), pas le SMIC
    // courant : une revalorisation en cours d'année ne modifie pas ce calcul.
    let (smic_base, smic_horaire, smic) = smic_reference_rg(ctx, etp_pct, absence_ratio, heures_sup);
    let heures_sup = heures_sup.max(Decimal::ZERO);

    let (tmax_effectif, majoration) = fillon_tmax(effectif, ctx);
    let facteur = facteur_caisse_cp(caisse_cp, ctx);
    let coeff = fillon_coeff_majore(smic, brut, tmax_effectif, facteur, ctx);
    if coeff == Decimal::ZERO {
        return None;
    }

    let tmax      = tmax_effectif.unwrap_or(coeff);
    let seuil     = ctx.fillon_seuil_smic.unwrap_or(dec!(1.6));
    let tmin      = ctx.fillon_tmin.unwrap_or(Decimal::ZERO);
    let tdelta    = tmax - tmin;
    let montant   = (brut * coeff).round_dp(2);
    let seuil_eur = (seuil * smic).round_dp(2);

    // Nombres du texte à la manière de la langue affichée (pas le point décimal de Rust).
    let num = |d: Decimal| nombre_txt(d, None, &ctx.lang);
    let eur = |d: Decimal| nombre_txt(d, Some(2), &ctx.lang);

    let etp_info = if let Some(j) = forfait_jours {
        ctx.expl("REDUCTION_FILLON_FORFAIT", "\n⚠ Forfait de {jours} jours — SMIC × {jours} ÷ 218 : {smic} € (BOSS, réduction générale §860)")
            .replace("{jours}", &j.min(218).to_string())
            .replace("{smic}", &eur(smic_base))
    } else if (etp_saisi - 100.0).abs() > 0.1 {
        ctx.expl("REDUCTION_FILLON_ETP", "\n⚠ Temps partiel {etp} % — SMIC proratisé : {smic} € (§670 BOSS)")
            .replace("{etp}", &format!("{:.0}", etp_pct))
            .replace("{smic}", &eur(smic_base))
    } else {
        String::new()
    };

    // Correction d'absence (CSS art. D241-7 IV) : affichée seulement quand elle joue.
    let abs_info = if absence_ratio < Decimal::ONE {
        ctx.expl("REDUCTION_FILLON_ABSENCE",
            "\n⚠ Absence : SMIC corrigé au prorata de la rémunération (× {ratio}) → {smic} € (CSS art. D241-7 IV)")
            .replace("{ratio}", &num(absence_ratio.round_dp(4)))
            .replace("{smic}", &eur(smic_base))
    } else {
        String::new()
    };
    // Heures supp./compl. et effectif : notes accolées à la correction d'absence
    // (même placeholder {abs_info} dans toutes les langues). Pas le mot
    // « retenu » : dsn.js relit le SMIC de référence sur ce mot.
    let abs_info = if heures_sup > Decimal::ZERO {
        abs_info + &ctx.expl("REDUCTION_FILLON_HS",
            "\n⚠ Heures supp./compl. : SMIC augmenté de {heures} h × {smic_h} € → {smic} € (CSS art. D241-7)")
            .replace("{heures}", &num(heures_sup.round_dp(2)))
            .replace("{smic_h}", &eur(smic_horaire))
            .replace("{smic}", &eur(smic))
    } else {
        abs_info
    };
    // Imputation (BOSS RGDU §1160, rubrique en vigueur depuis le 01/01/2026) :
    // part Urssaf = montant × (taux éligibles payés à l'Urssaf ÷ coefficient
    // maximal) ; le reste sur l'Agirc-Arrco (part patronale T1 + CEG T1).
    let taux_aa = ctx.taux_pat("AGIRC_ARRCO_T1") + ctx.taux_pat("AGIRC_ARRCO_CEG_T1");
    let abs_info = if ctx.date_paie >= chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap()
        && tmax > taux_aa && taux_aa > Decimal::ZERO {
        let urssaf = (montant * (tmax - taux_aa) / tmax).round_dp(2);
        abs_info + &ctx.expl("REDUCTION_FILLON_IMPUTATION",
            "\nImputation : {urssaf} € sur les cotisations Urssaf (× {taux_u} ÷ {tmax}), {aa} € sur l'Agirc-Arrco (BOSS, réduction générale §1160)")
            .replace("{urssaf}", &eur(urssaf))
            .replace("{aa}", &eur(montant - urssaf))
            .replace("{taux_u}", &num(tmax - taux_aa))
            .replace("{tmax}", &num(tmax))
    } else {
        abs_info
    };
    // Caisse de congés payés (BOSS RGDU §420-430) : coefficient × 100/90. Le
    // plafond (cotisations éligibles) est majoré du même facteur (§330) et ne
    // mord donc pas plus qu'ailleurs avec les taux standard.
    let abs_info = if facteur != Decimal::ONE {
        abs_info + &ctx.expl("REDUCTION_FILLON_CAISSE_CP",
            "\n⚠ Employeur affilié à une caisse de congés payés : coefficient majoré de 100/90 → {coeff} (BOSS, réduction générale §420-430)")
            .replace("{coeff}", &num(coeff))
    } else {
        abs_info
    };
    let abs_info = match majoration {
        Some((seuil, maj)) => abs_info + &ctx.expl("REDUCTION_FILLON_EFFECTIF",
            "\n⚠ Entreprise d'au moins {seuil} salariés : FNAL au taux plein, coefficient maximal majoré de {maj} (CSS art. D241-7 ; CCH art. L813-5)")
            .replace("{seuil}", &seuil.to_string())
            .replace("{maj}", &num(maj)),
        None => abs_info,
    };

    // Précision réglementaire : le SMIC retenu pour la réduction générale est celui
    // en vigueur au 1er janvier de l'année (gelé), et non le SMIC courant. Le décret
    // n°2026-509 du 12/06/2026 a formalisé ce gel pour 2026 (neutralisation de la
    // revalorisation du SMIC au 1er juin) ; hors 2026 on ne cite que les articles.
    let annee = ctx.date_paie.format("%Y").to_string();
    // Hausses de 2026 neutralisées : le SMIC en vigueur du mois est cité à côté du
    // SMIC gelé, pour qu'on voie l'écart. Pas de « retenu » dans ces phrases :
    // dsn.js relit le SMIC de référence sur ce mot.
    let hausse_2026 = if ctx.date_paie >= chrono::NaiveDate::from_ymd_opt(2026, 12, 1).unwrap()
        && annee == "2026" {
        ctx.expl("REDUCTION_FILLON_HAUSSE_DEC_2026",
            "\nSMIC mensuel en vigueur ce mois : {smic_courant} € (hausse du 01/12/2026, décret n°2026-1082 du 25/11/2026). \
            Pas plus que celle du 01/06/2026, cette hausse n'est répercutée sur la réduction générale.")
    } else if ctx.date_paie >= chrono::NaiveDate::from_ymd_opt(2026, 6, 1).unwrap() && annee == "2026" {
        ctx.expl("REDUCTION_FILLON_HAUSSE_JUIN_2026",
            "\nSMIC mensuel en vigueur ce mois : {smic_courant} € (hausse du 01/06/2026), non répercuté sur la réduction générale.")
    } else {
        String::new()
    }.replace("{smic_courant}", &eur(ctx.smic_mensuel));
    let ref_smic = if annee == "2026" {
        hausse_2026 + &ctx.expl("REDUCTION_FILLON_REF_2026",
            "\n\nRéf. : décret n°2026-509 du 12/06/2026 (JO 14/06/2026)\nCSS art. L241-13 et D241-7.")
    } else {
        ctx.expl("REDUCTION_FILLON_REF", "\n\nRéf. : CSS art. L241-13 et D241-7.")
    };

    // Gabarit traduit (ou français natif), puis substitution des placeholders.
    // L'ordre des replace : les clés les plus longues d'abord pour éviter qu'une
    // clé courte ne morde sur une plus longue (ici aucune ne se chevauche, mais
    // on reste prudent : {seuil_eur} avant {seuil}, {inner_disp} avant {inner}).
    let explication = if ctx.fillon_puissance.is_some() {
        let inner = (seuil * smic / brut - Decimal::ONE) / dec!(2);
        // Arrondi à 4 dp pour l'affichage — évite les longues suites décimales
        let inner_disp = inner.min(Decimal::ONE).max(Decimal::ZERO).round_dp(4);
        let p = ctx.fillon_puissance.unwrap_or(dec!(1.75));
        ctx.expl("REDUCTION_FILLON_PUISSANCE",
            "[ Calcul mensuel — CSS art. L241-13 ]\n\
            \n\
            Formule : C = Tmin + (Tdelta × D^P)\n\
            D = (1/2) × (seuil × SMIC mensuel / Salaire brut − 1)\n\
            \n\
            Paramètres :\n  Tmin   = {tmin}\n  Tdelta = {tdelta}\n  Tmax   = {tmax}\n  P      = {p}\n  Seuil  = {seuil} × SMIC\n\
            \n\
            D = (1/2) × ({seuil} × {smic} / {brut} − 1)\n  = {inner_disp}\n\
            \n\
            C = {tmin} + ({tdelta} × {inner_disp}^{p})\n  = {coeff}\n\
            \n\
            ▸ Réduction mensuelle\n\
            Réduction = Salaire brut × C\n          = {brut} × {coeff}\n          = {montant} €\n\
            \n\
            S'annule à {seuil} × SMIC = {seuil_eur} €/mois.{etp_info}{abs_info}\n\
            \n\
            Smic au 01/01/{annee} retenu : {smic} €.\n\
            Valeur gelée toute l'année : la revalorisation du SMIC en cours d'année n'est pas répercutée sur la réduction générale.{ref_smic}\n\
            \n\
            Loi Fillon du 17/01/2003 : allègement des charges patronales sur les bas salaires.")
            .replace("{etp_info}", &etp_info)
            .replace("{abs_info}", &abs_info)
            .replace("{ref_smic}", &ref_smic)
            .replace("{annee}", &annee)
            .replace("{inner_disp}", &num(inner_disp))
            .replace("{seuil_eur}", &eur(seuil_eur))
            .replace("{tmin}", &num(tmin))
            .replace("{tdelta}", &num(tdelta))
            .replace("{tmax}", &num(tmax))
            .replace("{seuil}", &num(seuil))
            .replace("{smic}", &eur(smic))
            .replace("{brut}", &eur(brut))
            .replace("{coeff}", &num(coeff))
            .replace("{montant}", &eur(montant))
            .replace("{p}", &num(p))
    } else {
        ctx.expl("REDUCTION_FILLON_LINEAIRE",
            "[ Calcul mensuel — ancienne formule linéaire 2015-2018 ]\n\
            \n\
            Formule : C = (Tmax / 0,6) × (seuil × SMIC / brut − 1)\n            = ({tmax} / 0,6) × ({seuil} × {smic} / {brut} − 1)\n            = {coeff}\n\
            \n\
            ▸ Réduction mensuelle\n\
            Réduction = Salaire brut × C\n          = {brut} × {coeff}\n          = {montant} €\n\
            \n\
            S'annule à {seuil} × SMIC = {seuil_eur} €/mois.{etp_info}{abs_info}\n\
            \n\
            Smic au 01/01/{annee} retenu : {smic} €.\n\
            Valeur gelée toute l'année : la revalorisation du SMIC en cours d'année n'est pas répercutée sur la réduction générale.{ref_smic}")
            .replace("{etp_info}", &etp_info)
            .replace("{abs_info}", &abs_info)
            .replace("{ref_smic}", &ref_smic)
            .replace("{annee}", &annee)
            .replace("{seuil_eur}", &eur(seuil_eur))
            .replace("{tmax}", &num(tmax))
            .replace("{seuil}", &num(seuil))
            .replace("{smic}", &eur(smic))
            .replace("{brut}", &eur(brut))
            .replace("{coeff}", &num(coeff))
            .replace("{montant}", &eur(montant))
    };

    Some(LigneCotisation {
        code:        "REDUCTION_FILLON".into(),
        libelle:     ctx.libelle("REDUCTION_FILLON", "Réduction générale des cotisations patronales"),
        base:        brut,
        taux_sal:    Decimal::ZERO,
        montant_sal: Decimal::ZERO,
        taux_pat:    -coeff,
        montant_pat: -montant,
        categorie:   "Allègement".into(),
        explication,
        loi_ref: Some(ctx.loi_ref("Loi n°2003-47 du 17/01/2003 (Fillon) — CSS art. L241-13 et D241-7")),
    })
}

/// Cotisation maladie complémentaire du régime local d'Alsace-Moselle (droit local).
/// Uniquement salariale, assiette = salaire brut total.
/// Retourne None si le code n'est pas en base pour la date (avant 2015 ou absent).
pub fn maladie_alsace_moselle(brut: Decimal, ctx: &ContextPaie) -> Option<LigneCotisation> {
    let ts = ctx.taux_sal("ALSACE_MOSELLE_MALADIE");
    if ts == Decimal::ZERO {
        return None;
    }
    Some(LigneCotisation {
        code:        "ALSACE_MOSELLE_MALADIE".into(),
        libelle:     ctx.libelle("ALSACE_MOSELLE_MALADIE", "Maladie complémentaire Alsace-Moselle (régime local)"),
        base:        brut,
        taux_sal:    ts,
        montant_sal: (brut * ts).round_dp(2),
        taux_pat:    Decimal::ZERO,
        montant_pat: Decimal::ZERO,
        categorie:   "Sécurité Sociale".into(),
        explication: ctx.expl("ALSACE_MOSELLE_MALADIE", "Le régime local d'Alsace-Moselle (droit local) offre une couverture \
            maladie complémentaire obligatoire aux salariés des départements du Bas-Rhin (67), \
            Haut-Rhin (68) et Moselle (57). Cette cotisation, uniquement salariale, est prélevée \
            en sus du régime général. Elle finance un remboursement à 90 % (contre 70 % en régime \
            général) des frais de santé, sans ticket modérateur pour les hospitalisations. \
            Ce régime est issu du droit bismarckien applicable depuis 1871, maintenu lors du \
            retour de l'Alsace-Lorraine à la France en 1919 (loi du 1er juin 1924). \
            Taux fixé chaque année par le conseil d'administration du régime local : 1,50 % \
            du 01/01/2012 au 31/03/2022, 1,30 % depuis le 01/04/2022 (maintenu en 2026)."),
        loi_ref: Some(ctx.loi_ref("Loi locale du 1/06/1924 — CSS art. L325-1 et s.")),
    })
}

pub fn retraite_complementaire(brut: Decimal, statut: &Statut, etp_pct: f64, ctx: &ContextPaie) -> Vec<LigneCotisation> {
    let (pmss, note) = pmss_proratise(ctx, etp_pct);
    let t1_base = brut.min(pmss);
    let t2_base = if brut > pmss {
        (brut - pmss).min(pmss * dec!(7))
    } else {
        Decimal::ZERO
    };

    let mut lignes = vec![
        LigneCotisation {
            code:        "AGIRC_ARRCO_T1".into(),
            libelle:     ctx.libelle("AGIRC_ARRCO_T1", "AGIRC-ARRCO Tranche 1"),
            base:        t1_base,
            taux_sal:    ctx.taux_sal("AGIRC_ARRCO_T1"),
            montant_sal: (t1_base * ctx.taux_sal("AGIRC_ARRCO_T1")).round_dp(2),
            taux_pat:    ctx.taux_pat("AGIRC_ARRCO_T1"),
            montant_pat: (t1_base * ctx.taux_pat("AGIRC_ARRCO_T1")).round_dp(2),
            categorie:   "Retraite complémentaire".into(),
            explication: ctx.expl("AGIRC_ARRCO_T1",
                "AGIRC-ARRCO : fusion en 2019 des régimes cadres (AGIRC, 1947) et non-cadres \
                (ARRCO, 1961). Système par points. \
                Tranche 1 = salaire jusqu'au PMSS ({pmss} €).{etp_info}")
                .replace("{etp_info}", &note)
                .replace("{pmss}", &pmss.to_string()),
            loi_ref: Some(ctx.loi_ref("Accord national interprofessionnel du 17/11/2017")),
        },
    ];

    if t2_base > Decimal::ZERO {
        lignes.push(LigneCotisation {
            code:        "AGIRC_ARRCO_T2".into(),
            libelle:     ctx.libelle("AGIRC_ARRCO_T2", "AGIRC-ARRCO Tranche 2"),
            base:        t2_base,
            taux_sal:    ctx.taux_sal("AGIRC_ARRCO_T2"),
            montant_sal: (t2_base * ctx.taux_sal("AGIRC_ARRCO_T2")).round_dp(2),
            taux_pat:    ctx.taux_pat("AGIRC_ARRCO_T2"),
            montant_pat: (t2_base * ctx.taux_pat("AGIRC_ARRCO_T2")).round_dp(2),
            categorie:   "Retraite complémentaire".into(),
            explication: ctx.expl("AGIRC_ARRCO_T2", "Tranche 2 : fraction du salaire entre 1 et 8 PMSS. \
                Taux plus élevé car vise les salaires intermédiaires à élevés. \
                Géré paritairement (syndicats + patronat).{etp_info}")
                .replace("{etp_info}", &note),
            loi_ref: Some(ctx.loi_ref("Accord national interprofessionnel du 17/11/2017")),
        });
    }

    // Contributions d'équilibre (CEG)
    let ceg_t1_ts = ctx.taux_sal("AGIRC_ARRCO_CEG_T1");
    let ceg_t1_tp = ctx.taux_pat("AGIRC_ARRCO_CEG_T1");
    if ceg_t1_ts + ceg_t1_tp > Decimal::ZERO {
        lignes.push(LigneCotisation {
            code:        "AGIRC_ARRCO_CEG_T1".into(),
            libelle:     ctx.libelle("AGIRC_ARRCO_CEG_T1", "Contribution d'Équilibre Général T1"),
            base:        t1_base,
            taux_sal:    ceg_t1_ts,
            montant_sal: (t1_base * ceg_t1_ts).round_dp(2),
            taux_pat:    ceg_t1_tp,
            montant_pat: (t1_base * ceg_t1_tp).round_dp(2),
            categorie:   "Retraite complémentaire".into(),
            explication: ctx.expl("AGIRC_ARRCO_CEG_T1", "Contribution non génératrice de points, destinée à l'équilibre \
                financier du régime AGIRC-ARRCO. Créée lors de la fusion 2019."),
            loi_ref: Some(ctx.loi_ref("ANI 17/11/2017")),
        });
    }

    // CEG tranche 2 : même contribution que la CEG T1, sur la fraction entre 1
    // et 8 plafonds. En base depuis 2019 (fusion AGIRC-ARRCO) ; avant, aucune
    // ligne : AGFF et GMP ne sont pas modélisées.
    let ceg_t2_ts = ctx.taux_sal("AGIRC_ARRCO_CEG_T2");
    let ceg_t2_tp = ctx.taux_pat("AGIRC_ARRCO_CEG_T2");
    if t2_base > Decimal::ZERO && ceg_t2_ts + ceg_t2_tp > Decimal::ZERO {
        lignes.push(LigneCotisation {
            code:        "AGIRC_ARRCO_CEG_T2".into(),
            libelle:     ctx.libelle("AGIRC_ARRCO_CEG_T2", "Contribution d'Équilibre Général T2"),
            base:        t2_base,
            taux_sal:    ceg_t2_ts,
            montant_sal: (t2_base * ceg_t2_ts).round_dp(2),
            taux_pat:    ceg_t2_tp,
            montant_pat: (t2_base * ceg_t2_tp).round_dp(2),
            categorie:   "Retraite complémentaire".into(),
            explication: ctx.expl("AGIRC_ARRCO_CEG_T2", "Contribution d'équilibre général sur la tranche 2 \
                (fraction du salaire entre 1 et 8 PMSS). Comme la CEG T1, elle n'ouvre aucun point : elle \
                remplace depuis 2019 les anciennes cotisations AGFF et GMP, et finance les départs avant \
                67 ans et les droits acquis au titre de la GMP."),
            loi_ref: Some(ctx.loi_ref("ANI 17/11/2017")),
        });
    }

    // CET : due seulement si le salaire dépasse le plafond, sur les tranches 1
    // et 2. Une ligne par tranche, comme sur un bulletin réel (« CEG et CET
    // T1 », « CEG et CET T2 » du modèle de bulletin). Un mois isolé la juge sur
    // le salaire du mois ; l'Agirc-Arrco la régularise sur l'année.
    let cet_ts = ctx.taux_sal("AGIRC_ARRCO_CET");
    let cet_tp = ctx.taux_pat("AGIRC_ARRCO_CET");
    if brut > pmss && cet_ts + cet_tp > Decimal::ZERO {
        for (code, fr, base) in [
            ("AGIRC_ARRCO_CET_T1", "Contribution d'Équilibre Technique T1", t1_base),
            ("AGIRC_ARRCO_CET_T2", "Contribution d'Équilibre Technique T2", t2_base),
        ] {
            if base <= Decimal::ZERO {
                continue;
            }
            lignes.push(LigneCotisation {
                code:        code.into(),
                libelle:     ctx.libelle(code, fr),
                base,
                taux_sal:    cet_ts,
                montant_sal: (base * cet_ts).round_dp(2),
                taux_pat:    cet_tp,
                montant_pat: (base * cet_tp).round_dp(2),
                categorie:   "Retraite complémentaire".into(),
                explication: ctx.expl("AGIRC_ARRCO_CET", "Contribution d'équilibre technique, créée en 2019 : \
                    due seulement quand le salaire dépasse le plafond de la Sécurité sociale, elle porte alors \
                    sur les tranches 1 et 2 (jusqu'à 8 PMSS). Elle n'ouvre aucun point. Le simulateur la juge \
                    sur le salaire du mois ; l'Agirc-Arrco la régularise sur l'année.{etp_info}")
                    .replace("{etp_info}", &note),
                loi_ref: Some(ctx.loi_ref("ANI 17/11/2017")),
            });
        }
    }

    // APEC : cadres seulement, sur le salaire dans la limite de 4 plafonds.
    // Recouvrée par les caisses Agirc-Arrco avec la retraite complémentaire.
    if matches!(statut, Statut::Cadre) {
        let (ts, tp) = (ctx.taux_sal("APEC"), ctx.taux_pat("APEC"));
        let base = brut.min(pmss * dec!(4));
        if base > Decimal::ZERO && ts + tp > Decimal::ZERO {
            lignes.push(LigneCotisation {
                code:        "APEC".into(),
                libelle:     ctx.libelle("APEC", "Cotisation APEC (cadres)"),
                base,
                taux_sal:    ts,
                montant_sal: (base * ts).round_dp(2),
                taux_pat:    tp,
                montant_pat: (base * tp).round_dp(2),
                categorie:   "Retraite complémentaire".into(),
                explication: ctx.expl("APEC", "Cotisation à l'Association pour l'emploi des cadres (APEC), \
                    due pour les cadres sur le salaire dans la limite de 4 PMSS. Elle finance \
                    l'accompagnement des cadres et des jeunes diplômés dans leur parcours professionnel. \
                    Elle est recouvrée avec la retraite complémentaire."),
                loi_ref: Some(ctx.loi_ref("Accord national interprofessionnel du 12/07/2011 (APEC)")),
            });
        }
    }

    // Prévoyance cadre minimale (art. 7 CCN 1947)
    if matches!(statut, Statut::Cadre) {
        let tp = ctx.taux_pat("PREVOYANCE_CADRE_MIN");
        lignes.push(LigneCotisation {
            code:        "PREVOYANCE_CADRE_MIN".into(),
            libelle:     ctx.libelle("PREVOYANCE_CADRE_MIN", "Prévoyance cadre minimale (art. 7 CCN 1947)"),
            base:        t1_base,
            taux_sal:    Decimal::ZERO,
            montant_sal: Decimal::ZERO,
            taux_pat:    tp,
            montant_pat: (t1_base * tp).round_dp(2),
            categorie:   "Prévoyance".into(),
            explication: ctx.expl("PREVOYANCE_CADRE_MIN", "La Convention Collective Nationale des Cadres (14/03/1947) \
                impose aux employeurs une cotisation minimale de 1,5% sur la tranche A \
                pour financer la prévoyance décès des cadres. Obligation employeur unique \
                en Europe, résultat de la négociation d'après-guerre."),
            loi_ref: Some(ctx.loi_ref("Convention du 14/03/1947 — Article 7")),
        });
    }

    lignes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nombre_txt_suit_la_langue() {
        assert_eq!(nombre_txt(dec!(1867.1), Some(2), "fr"), "1\u{a0}867,10");
        assert_eq!(nombre_txt(dec!(1867.1), Some(2), "en"), "1,867.10");
        assert_eq!(nombre_txt(dec!(1867.1), Some(2), "de"), "1.867,10");
        assert_eq!(nombre_txt(dec!(0.31940), None, "fr"), "0,3194");
        assert_eq!(nombre_txt(dec!(1.6), None, "en"), "1.6");
        assert_eq!(nombre_txt(dec!(-1234567.5), Some(2), "fr"), "-1\u{a0}234\u{a0}567,50");
        assert_eq!(nombre_txt(dec!(999), Some(2), "fr"), "999,00");
    }
}

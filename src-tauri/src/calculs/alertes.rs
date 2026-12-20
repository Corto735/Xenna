// Alertes de cohérence (France, secteur privé).
//
// Un simulateur calcule ce qu'on lui donne, même un salaire illégal. Ces
// contrôles signalent ce qu'un gestionnaire vérifierait d'un coup d'œil, avec
// le texte qui fonde la règle. Ils n'empêchent rien et ne changent aucun
// montant — sauf le SMIC, dont le complément différentiel est posé par le
// bulletin (calculs::elements) : l'alerte l'explique. Seuils en base
// (SMIC_HORAIRE, TEMPS_PARTIEL_MIN_HEBDO, 0142).
//
// Minimum conventionnel : IDCC 0016 seulement, quand le salarié est classé
// (branche, catégorie, coefficient), sur la table ccn_minima (0146). Contrôle
// mensuel du taux ou du salaire garanti ; la garantie annuelle (GAR/RAG) se
// juge sur l'année et reste hors champ.
//
// Volontairement absent : le plafond annuel d'exonération des heures
// supplémentaires (il faudrait le cumul de l'année).

use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;
use rust_decimal_macros::dec;
use crate::db::ContextPaie;
use crate::models::{Alerte, AssiettesResult, LigneCotisation, Salarie};

const HEURES_TEMPS_PLEIN: Decimal = dec!(151.67);

/// Nombre à la française dans un texte : virgule décimale, zéros inutiles ôtés.
fn fr(d: Decimal) -> String {
    d.normalize().to_string().replace('.', ",")
}

/// Montant en euros : toujours deux décimales (« 1 867,10 », pas « 1867,1 »).
fn euros(d: Decimal) -> String {
    format!("{:.2}", d.round_dp(2)).replace('.', ",")
}
const HEBDO_TEMPS_PLEIN: Decimal = dec!(35);

pub fn controler(s: &Salarie, assiettes: Option<&AssiettesResult>, ctx: &ContextPaie) -> Vec<Alerte> {
    let mut alertes = Vec::new();
    let etp = Decimal::from_f64(s.etp / 100.0).unwrap_or(Decimal::ONE).round_dp(6);
    if etp <= Decimal::ZERO {
        return alertes;
    }

    // 1. SMIC : base + primes admises + avantages en nature, au prorata du
    // temps de travail (C. trav. D3231-6 ; service-public F2300). Le bulletin
    // a déjà ajouté le complément différentiel ; l'alerte dit pourquoi. Les
    // travailleurs d'ESAT n'ont pas de contrat de travail : pas d'assiettes.
    if let (false, Some(a), Some(smic_h)) = (s.esat, assiettes, ctx.plafond("SMIC_HORAIRE")) {
        let heures = HEURES_TEMPS_PLEIN * etp;
        let base = super::elements::base(s);
        let ecartes: Vec<&str> = a.lignes.iter()
            .filter(|l| !l.smic.retenu && l.montant > Decimal::ZERO)
            .map(|l| l.libelle.as_str())
            .collect();
        let ecartes = if ecartes.is_empty() { "—".to_string() } else { ecartes.join(", ") };
        let source = "Code du travail, art. L3231-2 et D3231-6 ; service-public.gouv.fr F2300".to_string();
        if a.complement_smic > Decimal::ZERO {
            let taux_h = (a.smic / heures).round_dp(4);
            let valeurs = [
                ("retenu", euros(a.smic)), ("taux_h", euros(taux_h)), ("heures", fr(heures.round_dp(2))),
                ("smic_h", euros(smic_h)), ("minimum", euros(a.smic_minimum)),
                ("complement", euros(a.complement_smic)), ("ecartes", ecartes.clone()),
            ].into_iter().map(|(k, v)| (k.to_string(), v)).collect();
            alertes.push(Alerte {
                code: "smic_complement".into(),
                valeurs,
                niveau: "alerte".into(),
                titre: "Complément différentiel SMIC ajouté".into(),
                texte: format!(
                    "La rémunération comparée au SMIC ({} €, soit {} € de l'heure pour {} heures) reste sous \
                     le minimum de {} € bruts pour ce temps de travail (SMIC horaire : {} €). Un complément \
                     différentiel de {} € est ajouté au brut. N'entrent pas dans la comparaison : {}. \
                     Seuls quelques cas échappent au SMIC (apprentis, jeunes de moins de 18 ans avec abattement), \
                     que le simulateur ne modélise pas.",
                    euros(a.smic), euros(taux_h), fr(heures.round_dp(2)), euros(a.smic_minimum),
                    euros(smic_h), euros(a.complement_smic), ecartes),
                source,
            });
        } else if base + dec!(0.005) < a.smic_minimum {
            let valeurs = [
                ("base", euros(base)), ("retenu", euros(a.smic)), ("minimum", euros(a.smic_minimum)),
            ].into_iter().map(|(k, v)| (k.to_string(), v)).collect();
            alertes.push(Alerte {
                code: "smic_primes".into(),
                valeurs,
                niveau: "info".into(),
                titre: "SMIC atteint grâce aux primes".into(),
                texte: format!(
                    "Le salaire de base ({} €) est sous le SMIC de ce temps de travail ({} €), mais les primes \
                     liées à la productivité et les avantages en nature entrent dans la comparaison : {} € au \
                     total, pas de complément.",
                    euros(base), euros(a.smic_minimum), euros(a.smic)),
                source,
            });
        }
    }

    // 2. Minimum conventionnel du coefficient, au prorata du temps de travail.
    if !s.esat {
        if let Some(a) = minimum_conventionnel(s, ctx, etp) {
            alertes.push(a);
        }
    }

    // 3. Temps partiel sous la durée minimale légale.
    if let Some(min_hebdo) = ctx.plafond("TEMPS_PARTIEL_MIN_HEBDO") {
        let hebdo = (HEBDO_TEMPS_PLEIN * etp).round_dp(2);
        if etp < Decimal::ONE && hebdo < min_hebdo {
            let valeurs = [("hebdo", fr(hebdo)), ("min_hebdo", fr(min_hebdo))]
                .into_iter().map(|(k, v)| (k.to_string(), v)).collect();
            alertes.push(Alerte {
                code: "temps_partiel".into(),
                valeurs,
                niveau: "info".into(),
                titre: "Temps partiel sous la durée minimale".into(),
                texte: format!(
                    "{} heures par semaine, sous la durée minimale de {} heures. C'est possible \
                     sur demande écrite et motivée du salarié, pour un étudiant de moins de 26 ans, ou si un \
                     accord de branche fixe une durée inférieure.", fr(hebdo), fr(min_hebdo)),
                source: "Code du travail, art. L3123-27 et L3123-7".into(),
            });
        }
    }

    // 4. Relevé d'heures (lot F) : ce que la loi limite, et ce qu'un relevé
    // ne retranche pas. Le bulletin paie les heures faites ; l'alerte dit.
    alertes.extend(releve(s));
    alertes.extend(feries(s));
    alertes.extend(forfait_jours(s));
    alertes.extend(astreinte(s));
    alertes.extend(amenagement(s));
    alertes.extend(solidarite(s));
    alertes.extend(mutuelle_dispense(s));
    alertes.extend(commission_bareme(s));
    alertes
}

/// Alertes de l'aménagement pluri-hebdomadaire (crate::calculs::amenagement).
fn amenagement(s: &Salarie) -> Vec<Alerte> {
    use super::amenagement::{calculer, SEUIL_ANNUEL};
    let Some(a) = s.amenagement.as_ref() else { return Vec::new() };
    let mut out = Vec::new();
    let mut pousser = |code: &str, niveau: &str, titre: &str, texte: String, source: &str, valeurs: Vec<(&str, String)>| {
        out.push(Alerte {
            code: code.into(),
            valeurs: valeurs.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
            niveau: niveau.into(), titre: titre.into(), texte, source: source.into(),
        });
    };
    if s.forfait_jours.is_some() {
        pousser("amen_forfait", "info", "Aménagement ignoré en forfait jours",
            "Un salarié en forfait jours n'a pas de décompte en heures : l'aménagement sur plusieurs \
             semaines ne s'applique pas.".into(), "Code du travail, art. L3121-62", vec![]);
        return out;
    }
    if s.etp < 100.0 {
        pousser("amen_temps_partiel", "info", "Aménagement non simulé à temps partiel",
            "Le simulateur ne décompte l'aménagement sur plusieurs semaines que pour un temps plein. \
             Pour un temps partiel, ses modalités relèvent de l'accord ; la saisie est ignorée.".into(),
            "Code du travail, art. L3121-44", vec![]);
        return out;
    }
    let r = calculer(a);
    if a.heures_remplacees {
        pousser("amen_remplace", "info", "Heures remplacées par l'aménagement",
            "Avec un aménagement sur plusieurs semaines, les heures supplémentaires se décomptent sur la \
             période : le relevé hebdomadaire et les heures saisies par taux ne sont pas pris en compte.".into(),
            "Code du travail, art. L3121-41", vec![]);
    }
    if !a.fin_periode {
        pousser("amen_en_cours", "info", "Période de référence en cours",
            "Les heures au-delà de la moyenne de 35 h (ou de la limite annuelle) se décomptent à l'issue de \
             la période : rien n'est payé à ce titre ce mois-ci. Seules les heures au-delà d'une limite \
             hebdomadaire de l'accord le sont.".into(),
            "Code du travail, art. L3121-41 et L3121-44", vec![]);
    }
    if r.fin_25 + r.fin_50 > Decimal::ZERO {
        pousser("amen_majoration", "info", "Majoration des heures de fin de période",
            format!("Les textes ne répartissent pas les heures de fin de période entre +25 % et +50 %. Le \
                     simulateur applique +25 % aux 8 premières heures par semaine de la période, +50 % \
                     au-delà (ici {} h à +25 %, {} h à +50 %), par analogie avec le décompte \
                     hebdomadaire. Un accord peut fixer d'autres taux.", fr(r.fin_25), fr(r.fin_50)),
            "Code du travail, art. L3121-36 et L3121-41",
            vec![("h25", fr(r.fin_25)), ("h50", fr(r.fin_50))]);
    }
    if let Some(l) = a.limite_hebdo() {
        if l <= dec!(35) {
            pousser("amen_limite_hebdo", "alerte", "Limite hebdomadaire sans effet",
                format!("La limite hebdomadaire de l'accord doit dépasser 35 h ; {} h est ignorée.", fr(l)),
                "Code du travail, art. L3121-44", vec![("limite", fr(l))]);
        }
    }
    if a.annuel() {
        let l = a.limite_annuelle();
        if l > SEUIL_ANNUEL {
            pousser("amen_limite_annuelle", "alerte", "Limite annuelle au-delà de 1 607 h",
                format!("L'accord peut seulement abaisser le seuil de 1 607 h ; {} h ne peut pas \
                         s'appliquer.", fr(l)),
                "Code du travail, art. L3121-41 et L3121-44", vec![("limite", fr(l))]);
        }
    } else {
        let n = r.nb_semaines as u32;
        let cinquante = super::effectif::au_moins(s.effectif.as_deref(), 50);
        let max_sans_accord = if cinquante { 4 } else { 9 };
        if n > max_sans_accord {
            pousser("amen_periode", "info", "Période plus longue que le régime sans accord",
                format!("Sans accord collectif, l'employeur ne peut aménager le temps de travail que sur \
                         {max_sans_accord} semaines au plus ({}). Une période de {n} semaines suppose un \
                         accord (un an au plus, trois si la branche l'autorise).",
                         if cinquante { "50 salariés et plus" } else { "moins de 50 salariés" }),
                "Code du travail, art. L3121-44 et L3121-45",
                vec![("max", max_sans_accord.to_string()), ("semaines", n.to_string())]);
        }
    }
    out
}

/// Lot D — commission à barème progressif (crate::calculs::commission).
fn commission_bareme(s: &Salarie) -> Vec<Alerte> {
    let Some(c) = s.commission_bareme.as_ref() else { return Vec::new() };
    let mut out = Vec::new();
    let a = |code: &str, niveau: &str, titre: &str, texte: String, valeurs: Vec<(&str, String)>| Alerte {
        code: code.into(), niveau: niveau.into(), titre: titre.into(), texte,
        valeurs: valeurs.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
        source: "Contrat de travail (barème saisi)".into(),
    };
    let saisi = c.tranches.iter().any(|t| !t.taux.trim().is_empty());
    if saisi && c.bareme().is_none() {
        out.push(a("commission_bareme_invalide", "alerte", "Barème de commission incohérent",
            "Les bornes des tranches doivent croître et les taux rester entre 0 et 100 % : aucune commission \
             n'est calculée.".into(), vec![]));
    }
    let h = c.hors_bareme();
    if h > Decimal::ZERO {
        out.push(a("commission_hors_bareme", "info", "Chiffre d'affaires au-delà du barème",
            format!("{} € de chiffre d'affaires dépassent la dernière borne du barème : ils ne sont pas \
                     commissionnés. Laissez la dernière borne vide pour une tranche sans limite.", fr(h)),
            vec![("montant", fr(h))]));
    }
    out
}

/// Lot A — dispense d'adhésion à la complémentaire santé : rien n'est cotisé ;
/// l'alerte rappelle les cas de dispense (service-public F20740, F33754, lus le
/// 19/12/2026). Le versement santé n'est pas calculé.
fn mutuelle_dispense(s: &Salarie) -> Vec<Alerte> {
    let Some(m) = s.mutuelle.as_ref() else { return Vec::new() };
    let al = |code: &str, niveau: &str, titre: &str, texte: &str, source: &str| Alerte {
        code: code.into(), valeurs: Default::default(), niveau: niveau.into(),
        titre: titre.into(), texte: texte.into(), source: source.into(),
    };
    if m.assiette != "dispense" {
        // Couverture cotisée : part employeur d'au moins la moitié (L911-7 II) ;
        // salarié du régime local : garanties et tarif réduits (D911-1-1).
        let mut v = Vec::new();
        let dec = |x: &str| x.trim().parse::<Decimal>().unwrap_or_default();
        let (sal, pat) = (dec(&m.sal) + dec(&m.sal_t2), dec(&m.pat) + dec(&m.pat_t2));
        if sal + pat > Decimal::ZERO && pat < sal {
            v.push(al("mutuelle_part_employeur", "alerte", "Part employeur de la mutuelle sous la moitié",
                "La part employeur saisie est inférieure à la part salarié : l'employeur doit financer au moins la \
                 moitié de la complémentaire santé collective obligatoire.",
                "CSS, art. L911-7 II ; BOSS, protection sociale complémentaire §750"));
        }
        if s.alsace_moselle && sal + pat > Decimal::ZERO {
            v.push(al("mutuelle_regime_local_tarif", "info", "Mutuelle d'un salarié du régime local",
                "Pour un salarié du régime local d'Alsace-Moselle, les garanties s'entendent après déduction de celles \
                 du régime local et la cotisation est réduite en proportion, l'employeur finançant au moins la moitié \
                 de ce différentiel : vérifiez que le tarif saisi est celui du régime local.",
                "CSS, art. L911-7 IV et D911-1-1"));
        }
        return v;
    }
    let (code, niveau, titre, texte, source) = match m.motif.as_str() {
        "regime_local" => ("mutuelle_regime_local", "alerte", "Le régime local n'est pas un motif de dispense",
            "Relever du régime local d'Alsace-Moselle au titre de son propre emploi ne permet pas de refuser la \
             mutuelle : seul le régime local servi au titre d'un AUTRE emploi, y compris comme ayant droit (emploi du \
             conjoint), ouvre la dispense. Le salarié adhère, à des garanties déduites de celles du régime local et à \
             une cotisation réduite d'autant, financée au moins à moitié par l'employeur. Aucune cotisation n'est \
             calculée ici : saisissez le tarif « régime local » du contrat.",
            "CSS, art. D911-2 3° d, L911-7 IV et D911-1-1 ; BOSS, protection sociale complémentaire §810"),
        "autre_emploi" => ("mutuelle_motif_autre_emploi", "info", "Dispense : couvert au titre d'un autre emploi",
            "Dispense de droit, à la demande du salarié : il bénéficie pour les mêmes risques, y compris comme ayant \
             droit, de prestations servies au titre d'un autre emploi (contrat collectif obligatoire, fonction publique, \
             contrat Madelin, régime local d'Alsace-Moselle, CAMIEG). Elle dure tant que cette couverture dure ; \
             demande à l'embauche, à la mise en place des garanties ou à la date d'effet de l'autre couverture. La \
             prévoyance reste due.",
            "CSS, art. D911-2 3° et D911-5 ; BOSS, protection sociale complémentaire §810"),
        "individuel" => ("mutuelle_motif_individuel", "info", "Dispense : contrat individuel",
            "Dispense de droit jusqu'à l'échéance du contrat individuel que le salarié avait déjà (elle prend fin à sa \
             reconduction tacite) ; demande à l'embauche ou à la mise en place des garanties.",
            "CSS, art. D911-2 2° ; BOSS, protection sociale complémentaire §810 et §830"),
        "c2s" => ("mutuelle_motif_c2s", "info", "Dispense : complémentaire santé solidaire",
            "Dispense de droit tant que le salarié bénéficie de la complémentaire santé solidaire.",
            "CSS, art. D911-2 1° ; BOSS, protection sociale complémentaire §810"),
        "evin" => ("mutuelle_motif_evin", "info", "Dispense : présent à la mise en place",
            "Dispense permanente du salarié présent lors de la mise en place du régime par décision unilatérale de \
             l'employeur, quand elle met une cotisation à sa charge.",
            "Loi n° 89-1009 du 31/12/1989, art. 11 ; BOSS, protection sociale complémentaire §810"),
        "cdd_court" => ("mutuelle_motif_cdd_court", "info", "Dispense : CDD ou mission courte",
            "Dispense de droit d'un CDD ou d'une mission dont la couverture durerait moins de 3 mois, s'il est couvert \
             par un contrat responsable ; elle ouvre droit au versement santé, versé en net à partir de 2026 (forfait \
             légal minimum, × 125 %).",
            "CSS, art. L911-7-1 et D911-6 ; BOSS, protection sociale complémentaire §810"),
        "acte" => ("mutuelle_motif_acte", "info", "Dispense prévue par l'acte",
            "Valable seulement si l'acte instituant le régime la prévoit : CDD ou apprenti de moins de 12 mois (de 12 \
             mois et plus s'il justifie d'une couverture individuelle), temps partiel ou apprenti dont la cotisation \
             atteindrait 10 % du brut, couverture collective à justifier chaque année.",
            "CSS, art. R242-1-6 et D911-4 ; BOSS, protection sociale complémentaire §870"),
        _ => ("mutuelle_dispense", "info", "Dispense d'adhésion à la complémentaire santé", "", "Service-public, fiches F20740 et F33754"),
    };
    let mut a = al(code, niveau, titre, texte, source);
    if code == "mutuelle_dispense" {
        a.texte = GENERIQUE.into();
    }
    vec![a]
}

const GENERIQUE: &str = "Aucune cotisation de complémentaire santé. Le salarié peut demander une dispense notamment \
                s'il est déjà couvert par un autre contrat collectif obligatoire (y compris comme ayant droit), \
                par un contrat individuel jusqu'à son échéance, par la complémentaire santé solidaire, s'il est \
                en CDD ou en mission courte ou à temps partiel de 15 h au plus par semaine (versement santé \
                possible), ou s'il était présent à la mise en place du régime par décision unilatérale avec \
                cotisation salariale (demande écrite). D'autres cas (CDD, apprentis) supposent que l'acte \
                fondateur le prévoie. La plupart de ces dispenses ne valent que pour la santé : la prévoyance \
                reste due. Le versement santé n'est pas calculé.";

/// Caisse de congés payés (BOSS RGDU §410-430 ; C. trav. L3141-32).
pub fn caisse_conges(s: &Salarie, conge_pris: bool, date_paie: chrono::NaiveDate) -> Vec<Alerte> {
    if !s.caisse_conges || s.esat { return Vec::new(); }
    let mut v = Vec::new();
    let mut pousser = |code: &str, niveau: &str, titre: &str, texte: &str, source: &str| v.push(Alerte {
        code: code.into(), valeurs: Default::default(), niveau: niveau.into(),
        titre: titre.into(), texte: texte.into(), source: source.into(),
    });
    if date_paie < chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap() {
        pousser("caisse_cp_avant_2026", "alerte", "Caisse de congés payés : majoration non appliquée",
            "La majoration de la réduction générale pour un employeur affilié à une caisse de congés payés n'a été \
             relue que dans la rubrique du BOSS en vigueur depuis 2026 (× 100/90). Pour une paie antérieure, \
             la réduction est calculée sans majoration.",
            "BOSS, réduction générale §420-430 (version du 01/08/2026)");
    }
    if conge_pris {
        pousser("caisse_cp_conge", "info", "Congés payés versés par la caisse",
            "L'employeur est affilié à une caisse de congés payés : les jours de congé sont retenus sur le \
             salaire, l'indemnité est versée au salarié par la caisse et n'apparaît pas sur ce bulletin. Le \
             SMIC de la réduction générale exclut ces jours (rapport salaire versé ÷ salaire du mois entier), \
             le coefficient est majoré de 100/90. Lecture du BOSS (« sans prendre en compte les périodes de \
             congés payés ») à confirmer.",
            "C. trav., art. L3141-32 ; BOSS, réduction générale §430");
    }
    v
}

/// Alertes du contrat à durée déterminée (crate::calculs::cdd).
pub fn cdd(s: &Salarie, date_paie: chrono::NaiveDate) -> Vec<Alerte> {
    let mut out = Vec::new();
    let mut pousser = |code: &str, niveau: &str, titre: &str, texte: String, source: &str, valeurs: Vec<(&str, String)>| {
        out.push(Alerte {
            code: code.into(),
            valeurs: valeurs.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
            niveau: niveau.into(), titre: titre.into(), texte, source: source.into(),
        });
    };
    if s.esat { return Vec::new(); }
    if let Some(c) = s.cdd.as_ref() {
        match c.motif.as_str() {
            "professionnalisation" => pousser("cdd_pro", "alerte", "Contrat de professionnalisation : règles propres non modélisées",
                "Le contrat de professionnalisation a sa propre rémunération minimale, en pourcentage du SMIC selon \
                 l'âge et la qualification : elle n'est pas contrôlée. Le bulletin applique les cotisations de droit \
                 commun, sans contribution CPF-CDD ni indemnité de fin de contrat.".into(),
                "C. trav., art. L1243-10 et L6331-6 ; service-public F40 et F22570", vec![]),
            "l1242_3" => pousser("cdd_cpf_l1242_3", "info", "Contribution CPF-CDD due par défaut",
                "Les CDD de formation ou d'alternance exclus de la contribution CPF-CDD sont listés par un décret qui \
                 n'a pas pu être relu ; service-public n'y cite que le contrat d'accompagnement dans l'emploi, \
                 l'apprentissage et la professionnalisation. La contribution est donc appliquée à ce contrat.".into(),
                "C. trav., art. L6331-6 ; service-public F22570", vec![]),
            _ => {}
        }
        if super::cdd::cpf_cdd_due(c) && date_paie < chrono::NaiveDate::from_ymd_opt(2022, 1, 1).unwrap() {
            pousser("cdd_cpf_avant_2022", "info", "Contribution CPF-CDD non calculée avant 2022",
                "La contribution CPF-CDD n'est recouvrée par l'Urssaf avec les cotisations du mois que depuis le \
                 1er janvier 2022. Elle n'apparaît pas sur un bulletin antérieur.".into(),
                "C. trav., art. L6331-6 (NOTA : ordonnance n° 2021-797)", vec![]);
        }
    }
    let Some(f) = s.fin_cdd.as_ref() else { return out };
    let Some(r) = f.resultat.as_ref() else { return out };
    if r.sans_cdd {
        pousser("cdd_fin_sans_cdd", "alerte", "Fin de CDD sans contrat à durée déterminée",
            "Une fin de CDD est saisie mais le contrat n'est pas un CDD : choisissez « CDD » dans les Paramètres. \
             Aucune indemnité de fin de contrat n'est calculée.".into(),
            "C. trav., art. L1243-8", vec![]);
        return out;
    }
    match r.non_due.as_deref() {
        Some("cdi") => pousser("cdd_ifc_cdi", "info", "Pas d'indemnité de fin de contrat : poursuite en CDI",
            "La relation de travail se poursuit par un contrat à durée indéterminée : l'indemnité de fin de contrat \
             n'est pas due.".into(),
            "C. trav., art. L1243-8", vec![]),
        Some(cas) => pousser("cdd_ifc_non_due", "info", "Pas d'indemnité de fin de contrat",
            format!("L'indemnité de fin de contrat n'est pas due dans le cas prévu au {cas} de l'article L1243-10 : \
                     1° contrat saisonnier, d'usage ou de la politique de l'emploi et de la formation, sauf accord plus \
                     favorable ; 2° jeune pendant ses vacances scolaires ou universitaires ; 3° refus d'un CDI \
                     équivalent ; 4° rupture anticipée à l'initiative du salarié, pour faute grave ou force majeure."),
            "C. trav., art. L1243-10", vec![("cas", cas.to_string())]),
        None => {}
    }
    if let Some(p) = r.precarite.as_ref() {
        let taux = fr((p.taux * Decimal::from(100)).normalize());
        pousser("cdd_ifc", "info", "Indemnité de fin de contrat",
            format!("{taux} % de la rémunération brute totale du contrat ({} €) = {} €. Complément de salaire, imprimé sur le \
                     dernier bulletin : elle est soumise aux cotisations et à l'impôt comme le salaire ; la rubrique \
                     du BOSS sur les indemnités de rupture n'a pas été relue.", euros(p.base), euros(p.montant)),
            "C. trav., art. L1243-8 et L1243-9", vec![("taux", taux), ("base", euros(p.base)), ("montant", euros(p.montant))]);
        if f.remuneration_anterieure.is_none() {
            pousser("cdd_ifc_cumul", "alerte", "Indemnité calculée sur le seul mois",
                "La rémunération des mois précédents du contrat n'est pas saisie : l'indemnité porte sur le salaire de \
                 ce mois seulement. Saisissez-la dans la ligne « Fin de CDD » si le contrat a commencé avant.".into(),
                "C. trav., art. L1243-8", vec![]);
        }
        if f.taux_reduit {
            pousser("cdd_ifc_taux_reduit", "info", "Indemnité de fin de contrat à 6 %",
                "Le taux de 6 % suppose un accord de branche étendu ou d'entreprise offrant des contreparties, \
                 notamment un accès privilégié à la formation professionnelle.".into(),
                "C. trav., art. L1243-9", vec![]);
        }
    }
    // Indemnité compensatrice de congés payés (L1242-16, L3141-28).
    let lc = "C. trav., art. L1242-16 et L3141-24 ; service-public F24661";
    match (r.iccp.as_ref(), r.iccp_absente.as_deref()) {
        (Some(i), _) => {
            let (dix, mnt, base) = (euros(i.dixieme), euros(i.montant), euros(i.base));
            match (i.jours_restants, i.maintien) {
                (Some(j), Some(m)) => pousser("cdd_iccp", "info", "Indemnité compensatrice de congés payés",
                    format!("{} jours non pris. Dixième : 1/10 de la rémunération du contrat, indemnité de fin de contrat \
                             comprise ({base} €), au prorata des jours restants = {dix} € ; maintien : salaire mensuel ÷ {} \
                             par jour = {} €. Le plus favorable est retenu : {mnt} €. Le salaire journalier du maintien est \
                             une convention du simulateur ; un 13e mois ou une prime annuelle versés les mois précédents ne \
                             doivent pas figurer dans la rémunération saisie.", fr(j), fr(i.diviseur), euros(m)),
                    lc, vec![("jours", fr(j)), ("base", base), ("dixieme", dix), ("diviseur", fr(i.diviseur)),
                             ("maintien", euros(m)), ("montant", mnt)]),
                _ => pousser("cdd_iccp_dixieme", "alerte", "Indemnité de congés : aucun congé supposé pris",
                    format!("Les jours de congés acquis ne sont pas saisis : aucun congé n'est supposé pris pendant le contrat. \
                             L'indemnité est le dixième de la rémunération du contrat, indemnité de fin de contrat comprise \
                             ({base} €) = {mnt} €, plancher de L1242-16, sans comparaison au maintien. Saisissez les jours \
                             acquis et pris dans la ligne « Fin de CDD »."),
                    lc, vec![("base", base), ("montant", mnt)]),
            }
            if r.arret {
                pousser("cdd_iccp_arret", "alerte", "Arrêt de travail : assiette des congés à reconstituer",
                    "Un arrêt de travail tombe ce mois-ci. Pour le dixième, la période d'arrêt compte comme rémunérée : \
                     à 100 % pour un accident du travail ou une maladie professionnelle, à 80 % pour une maladie \
                     ordinaire. Le simulateur retient le brut versé, sans cette reconstitution.".into(),
                    "C. trav., art. L3141-24 3° et 4° ; service-public F24661", vec![]);
            }
        }
        (None, Some("cdi")) => pousser("cdd_iccp_cdi", "info", "Pas d'indemnité de congés : poursuite en CDI",
            "Le CDD se poursuit par un contrat à durée indéterminée : l'indemnité compensatrice de congés payés n'est \
             pas versée, les congés acquis restent à prendre.".into(),
            "C. trav., art. L1242-16", vec![]),
        (None, Some("caisse")) => pousser("cdd_iccp_caisse", "info", "Indemnité de congés versée par la caisse",
            "L'employeur est affilié à une caisse de congés payés : c'est la caisse qui verse l'indemnité \
             compensatrice ; l'employeur remet au salarié un certificat de ses droits. Rien n'est ajouté au bulletin.".into(),
            "Service-public F24661", vec![]),
        (None, Some("solde")) => pousser("cdd_iccp_solde", "info", "Pas d'indemnité de congés : tous les jours pris",
            "Les jours de congés acquis pendant le contrat ont tous été pris : aucune indemnité compensatrice n'est due.".into(),
            "C. trav., art. L3141-28", vec![]),
        (None, Some(_)) => pousser("cdd_iccp_acquis", "alerte", "Indemnité de congés non calculée",
            "Des jours de congés pris sont saisis sans les jours acquis : la fraction non prise est inconnue. \
             Saisissez les jours acquis pendant le contrat (2,5 jours ouvrables par mois de travail effectif).".into(),
            "C. trav., art. L3141-3 et L3141-28", vec![]),
        (None, None) => {}
    }
    out
}

/// Alertes de la journée de solidarité (crate::calculs::solidarite).
fn solidarite(s: &Salarie) -> Vec<Alerte> {
    use super::solidarite::{limite, Traitement};
    let Some(j) = s.solidarite.as_ref() else { return Vec::new() };
    let mut out = Vec::new();
    let mut pousser = |code: &str, niveau: &str, titre: &str, texte: String, source: &str, valeurs: Vec<(&str, String)>| {
        out.push(Alerte {
            code: code.into(),
            valeurs: valeurs.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
            niveau: niveau.into(), titre: titre.into(), texte, source: source.into(),
        });
    };
    let h = fr(j.non_payees);
    match j.traitement {
        Traitement::Aucun => {}
        Traitement::DateInvalide => pousser("solidarite_date", "alerte", "Journée de solidarité sans date",
            "Saisissez la date de la journée de solidarité : rien n'est appliqué sans elle.".into(),
            "Code du travail, art. L3133-7", vec![]),
        Traitement::PremierMai => pousser("solidarite_1er_mai", "alerte", "Le 1er mai ne peut pas être la journée de solidarité",
            "Un jour férié précédemment chômé peut être retenu, sauf le 1er mai : rien n'est retiré, l'indemnité \
             du 1er mai travaillé reste due.".into(),
            "Code du travail, art. L3133-11 et L3133-6", vec![]),
        Traitement::Forfait => pousser("solidarite_forfait", "info", "Journée de solidarité en forfait jours",
            "En forfait jours, la journée de solidarité ne donne pas lieu à rémunération dans la limite de la valeur \
             d'une journée : le salaire mensuel ne bouge pas.".into(),
            "Code du travail, art. L3133-8", vec![]),
        Traitement::Deja => pousser("solidarite_deja", "info", "Journée de solidarité déjà accomplie cette année",
            "Le salarié a déjà accompli la journée de solidarité chez un autre employeur : les heures de ce jour sont \
             rémunérées en plus, s'imputent sur le contingent d'heures supplémentaires ou sur les heures \
             complémentaires et ouvrent une contrepartie en repos. Il peut refuser sans faute. Rien n'est retiré : \
             saisissez ces heures dans le relevé pour qu'elles soient payées.".into(),
            "Code du travail, art. L3133-10", vec![]),
        Traitement::Releve => pousser("solidarite_releve", "info", "Journée de solidarité retirée du relevé",
            format!("{h} h retirées de la semaine {} du relevé : elles ne sont pas payées, ne comptent ni en heures \
                     supplémentaires ou complémentaires ni sur le contingent, et n'ouvrent pas de repos compensateur \
                     (limite : {} h).", j.semaine_retenue, fr(limite(s.etp))),
            "Code du travail, art. L3133-8 et L3133-9",
            vec![("heures", h.clone()), ("semaine", j.semaine_retenue.to_string()), ("limite", fr(limite(s.etp)))]),
        Traitement::Amenagement => pousser("solidarite_amenagement", "info", "Journée de solidarité retirée de la période",
            format!("{h} h retirées de la semaine {} du mois dans l'aménagement : elles ne sont pas payées et ne \
                     comptent pas en heures supplémentaires.", j.semaine_retenue),
            "Code du travail, art. L3133-8 et L3133-9",
            vec![("heures", h.clone()), ("semaine", j.semaine_retenue.to_string())]),
        Traitement::SansReleve => pousser("solidarite_sans_releve", "info", "Journée de solidarité sans relevé",
            format!("Sans relevé d'heures, le salaire mensuel ne bouge pas : les {h} h ne sont pas payées. Des heures \
                     supplémentaires ou complémentaires saisies par taux ne doivent pas les inclure."),
            "Code du travail, art. L3133-8 et L3133-9", vec![("heures", h.clone())]),
        Traitement::SemaineInconnue => pousser("solidarite_semaine", "alerte", "Semaine de la journée de solidarité introuvable",
            "Le jour ne tombe dans aucune semaine saisie (semaine 1 = celle qui contient le 1er du mois de paie) : \
             indiquez la semaine. Rien n'est retiré.".into(),
            "Code du travail, art. L3133-8", vec![]),
    }
    if j.ferie_retire > Decimal::ZERO {
        let r = fr(j.ferie_retire);
        pousser("solidarite_ferie", "info", "Férié travaillé le jour de solidarité",
            format!("{r} h du férié travaillé ne sont pas majorées : ce sont les heures de la journée de solidarité, \
                     qui ne donnent pas lieu à rémunération. Le texte ne vise pas la majoration en propre : c'est la \
                     lecture retenue par le simulateur."),
            "Code du travail, art. L3133-8 et L3133-11", vec![("heures", r)]);
    }
    if j.au_dela > Decimal::ZERO {
        let a = fr(j.au_dela);
        pousser("solidarite_au_dela", "info", "Heures au-delà de la journée de solidarité",
            format!("Au-delà de {} h, les {a} h restantes de ce jour sont payées comme toute heure de la semaine.", fr(limite(s.etp))),
            "Code du travail, art. L3133-8", vec![("heures", a), ("limite", fr(limite(s.etp)))]);
    }
    out
}

/// Alertes des astreintes (crate::calculs::astreintes).
fn astreinte(s: &Salarie) -> Vec<Alerte> {
    let Some(a) = s.astreinte.as_ref() else { return Vec::new() };
    let mut out = Vec::new();
    let alerte = |code: &str, niveau: &str, titre: &str, texte: &str, source: &str| Alerte {
        code: code.into(), valeurs: Default::default(), niveau: niveau.into(),
        titre: titre.into(), texte: texte.into(), source: source.into(),
    };
    let periode = a.heures().is_some() || a.total_interventions() > Decimal::ZERO;
    if periode && a.compensation().is_none() && a.repos().is_none() {
        out.push(alerte("astreinte_sans_contrepartie", "alerte", "Astreinte sans contrepartie",
            "La période d'astreinte ouvre droit à une contrepartie, financière ou en repos, fixée par \
             l'accord collectif ou, à défaut, par l'employeur après avis du CSE. Saisissez-la.",
            "Code du travail, art. L3121-9, L3121-11 et L3121-12"));
    }
    if a.sans_releve {
        out.push(alerte("astreinte_sans_releve", "info", "Interventions sans relevé d'heures",
            "Les interventions sont du travail effectif, décompté dans leur semaine. Faute de relevé, \
             chaque semaine d'intervention est prise à l'horaire du contrat plus l'intervention ; \
             saisissez un relevé d'heures si la semaine a été différente.",
            "Code du travail, art. L3121-9"));
    }
    if a.interventions_non_placees {
        out.push(alerte("astreinte_non_placee", "alerte", "Interventions non payées",
            "Des heures supplémentaires sont saisies par taux, sans relevé : le simulateur ne sait pas dans \
             quelle semaine tombent les interventions, donc à quel taux les payer. Saisissez un relevé \
             d'heures (les interventions s'y ajoutent) ou ajoutez-les vous-même aux heures par taux.",
            "Code du travail, art. L3121-9"));
    }
    if a.interventions_ecartees {
        out.push(alerte("astreinte_forfait", "info", "Interventions en forfait jours",
            "En forfait jours, il n'y a pas d'heures supplémentaires : les interventions ne sont pas \
             payées en heures. Seule la contrepartie de l'astreinte s'ajoute au salaire.",
            "Code du travail, art. L3121-9 et L3121-62"));
    }
    out
}

/// Lot F3 — absence d'un salarié en forfait jours : la méthode du salaire
/// journalier, que la loi ne fixe pas, est dite avec son calcul.
pub fn forfait_absence(a: &crate::models::AbsenceInput, date_paie: chrono::NaiveDate, alsace_moselle: bool) -> Vec<Alerte> {
    use chrono::Datelike;
    use super::absence::{feries_ouvres, jours_payes_forfait, CP_OUVRES_FORFAIT};
    let (Some(j), Ok(debut)) = (a.jours_forfait, chrono::NaiveDate::parse_from_str(&a.date_debut, "%Y-%m-%d")) else {
        return Vec::new();
    };
    // Année du premier jour retenu ce mois-ci, comme compute_absence.
    let debut_mois = date_paie.with_day(1).unwrap_or(date_paie);
    let an = debut.max(debut_mois).year();
    let f = feries_ouvres(an, alsace_moselle);
    let total = jours_payes_forfait(j, an, alsace_moselle);
    vec![Alerte {
        code: "forfait_absence".into(),
        valeurs: [("jours", j.to_string()), ("cp", CP_OUVRES_FORFAIT.to_string()), ("feries", f.to_string()),
                  ("total", total.to_string()), ("annee", an.to_string())]
            .into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
        niveau: "info".into(),
        titre: "Absence en forfait jours : salaire journalier d'usage".into(),
        texte: format!("Chaque jour ouvré d'absence est retenu au salaire mensuel × 12 ÷ {total} jours payés \
                        ({j} jours du forfait + {CP_OUVRES_FORFAIT} jours de congés + {f} fériés tombant en semaine \
                        en {an}). La loi renvoie cette règle à l'accord collectif : la méthode est d'usage, \
                        celle de votre accord peut différer."),
        source: "Code du travail, art. L3121-64, I, 4°".into(),
    }]
}

/// Alertes du forfait jours (crate::calculs::forfait_jours).
fn forfait_jours(s: &Salarie) -> Vec<Alerte> {
    use super::forfait_jours::{JOURS_MAX, JOURS_MAX_RACHAT, MAJORATION_MIN};
    let Some(f) = s.forfait_jours.as_ref() else { return Vec::new() };
    let mut out = Vec::new();
    let mut pousser = |code: &str, niveau: &str, titre: &str, texte: String, source: &str, valeurs: Vec<(&str, String)>| {
        out.push(Alerte {
            code: code.into(),
            valeurs: valeurs.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
            niveau: niveau.into(),
            titre: titre.into(),
            texte,
            source: source.into(),
        });
    };
    if f.dates_invalides {
        pousser("forfait_dates", "alerte", "Dates d'entrée ou de sortie ignorées",
            "Les dates d'entrée et de sortie du forfait doivent tomber dans le mois de paie, l'entrée avant la \
             sortie : rien n'est retenu.".into(),
            "Saisie", vec![]);
    }
    if let Some(h) = f.hors_contrat.as_ref() {
        pousser("forfait_hors_contrat", "info", "Entrée ou sortie en cours de mois",
            format!("{} jour(s) ouvré(s) du mois hors contrat, retenus au salaire journalier du forfait : salaire × 12 ÷ {} \
                     (jours du forfait + 25 jours de congés + fériés tombant en semaine), soit {} €. La loi ne fixe pas ce \
                     décompte, l'accord collectif le fait (L3121-64) : méthode choisie à l'écran. SMIC de la réduction \
                     générale corrigé du même rapport (BOSS, §710) ; plafond de la sécurité sociale non proratisé (règle non relue).",
                h.jours, h.diviseur, fr(h.montant)),
            "Code du travail, art. L3121-64",
            vec![("jours", h.jours.to_string()), ("diviseur", h.diviseur.to_string()), ("montant", fr(h.montant))]);
    }
    let jours = f.jours();
    match jours {
        None => pousser("forfait_sans_jours", "alerte", "Forfait jours sans nombre de jours",
            "La convention de forfait doit fixer le nombre de jours travaillés dans l'année : \
             saisissez-le (218 au plus).".into(),
            "Code du travail, art. L3121-64, I, 3° et 5°", vec![]),
        Some(j) if j > JOURS_MAX => pousser("forfait_218", "alerte", "Forfait au-delà de 218 jours",
            format!("Le forfait compte {j} jours : la loi le limite à {JOURS_MAX} jours. Les jours \
                     au-delà ne se travaillent que par renonciation à des jours de repos, avec majoration."),
            "Code du travail, art. L3121-64, I, 3°",
            vec![("jours", j.to_string()), ("max", JOURS_MAX.to_string())]),
        _ => {}
    }
    let rachetes = f.rachetes();
    if rachetes > Decimal::ZERO {
        if let Some(j) = jours {
            let total = Decimal::from(j) + rachetes;
            if total > Decimal::from(JOURS_MAX_RACHAT) {
                pousser("forfait_235", "alerte", "Plus de 235 jours travaillés",
                    format!("Forfait de {j} jours et {} jour(s) racheté(s) ce mois : au moins {} jours \
                             travaillés dans l'année. À défaut d'accord collectif fixant un autre maximum, \
                             la limite est de {JOURS_MAX_RACHAT} jours.", fr(rachetes), fr(total)),
                    "Code du travail, art. L3121-64 (dernier alinéa) et L3121-66",
                    vec![("jours", j.to_string()), ("rachetes", fr(rachetes)), ("total", fr(total)),
                         ("max", JOURS_MAX_RACHAT.to_string())]);
            }
        }
        match f.majoration_saisie() {
            Some(m) if m < MAJORATION_MIN => pousser("forfait_majoration", "alerte",
                "Majoration du rachat sous 10 %",
                format!("Les jours de repos rachetés sont majorés de {} % : la loi impose au moins {} %. \
                         Le bulletin applique le taux saisi.", fr(m), fr(MAJORATION_MIN)),
                "Code du travail, art. L3121-59",
                vec![("taux", fr(m)), ("min", fr(MAJORATION_MIN))]),
            None => pousser("forfait_majoration_defaut", "info", "Rachat majoré au minimum légal",
                format!("Aucun taux saisi : le rachat est majoré de {} %, minimum légal. L'avenant \
                         écrit, valable pour l'année en cours, peut fixer davantage.", fr(MAJORATION_MIN)),
                "Code du travail, art. L3121-59", vec![("min", fr(MAJORATION_MIN))]),
            _ => {}
        }
        if f.valeur_saisie().is_none() {
            pousser("forfait_valeur_jour", "info", "Valeur de la journée : méthode d'usage",
                "La loi ne dit pas comment valoriser une journée rachetée. Le simulateur prend le \
                 salaire de base mensuel × 12 ÷ nombre de jours du forfait ; l'accord ou l'avenant \
                 peut en retenir une autre : saisissez alors la valeur.".into(),
                "Code du travail, art. L3121-59 (silence du texte)", vec![]);
        }
    }
    if f.heures_ecartees {
        pousser("forfait_heures", "info", "Heures écartées",
            "Un salarié en forfait jours n'est soumis ni à la durée légale hebdomadaire ni aux durées \
             maximales : les heures supplémentaires, complémentaires ou le relevé saisis ne sont pas payés."
                .into(),
            "Code du travail, art. L3121-62", vec![]);
    }
    if s.etp < 100.0 {
        pousser("forfait_temps_partiel", "info", "Forfait jours et temps partiel",
            "Le temps partiel ne s'applique pas au forfait jours : un forfait réduit se règle par le \
             nombre de jours de la convention. La quotité saisie reste prise en compte par le reste \
             du calcul (SMIC, plafond).".into(),
            "service-public.gouv.fr, fiche F19261", vec![]);
    }
    out
}

/// Alertes des fériés travaillés (crate::calculs::feries) : date qui n'est pas
/// fériée, férié autre que le 1er mai sans majoration d'accord.
fn feries(s: &Salarie) -> Vec<Alerte> {
    use super::feries::{est_premier_mai, ferie};
    let mut out = Vec::new();
    for f in &s.feries_travailles {
        let Ok(jour) = chrono::NaiveDate::parse_from_str(f.date.trim(), "%Y-%m-%d") else { continue };
        let date = jour.format("%d/%m/%Y").to_string();
        match ferie(jour, s.alsace_moselle) {
            None => out.push(Alerte {
                code: "ferie_date".into(),
                valeurs: [("date".to_string(), date.clone())].into_iter().collect(),
                niveau: "alerte".into(),
                titre: "Date non fériée".into(),
                texte: format!("Le {date} n'est pas un jour férié : rien n'est payé à ce titre."),
                source: "Code du travail, art. L3133-1 et L3134-13".into(),
            }),
            Some(nom) if !est_premier_mai(jour) => {
                let maj = f.majoration.as_deref()
                    .and_then(|m| m.trim().replace(',', ".").parse::<Decimal>().ok())
                    .unwrap_or(Decimal::ZERO);
                if maj <= Decimal::ZERO {
                    out.push(Alerte {
                        code: "ferie_sans_majoration".into(),
                        valeurs: [("nom".to_string(), nom.to_string())].into_iter().collect(),
                        niveau: "info".into(),
                        titre: "Férié travaillé sans majoration".into(),
                        texte: format!("Travailler le {nom} n'ouvre droit à aucune majoration légale : seul le 1er mai \
                                        est payé double. Un accord collectif peut en prévoir une ; saisissez son taux."),
                        source: "Code du travail, art. L3133-3-1 et L3133-6".into(),
                    });
                }
            }
            Some(_) => {}
        }
    }
    out
}

/// Alertes du relevé hebdomadaire (crate::calculs::temps_travail).
fn releve(s: &Salarie) -> Vec<Alerte> {
    let Some(rel) = s.releve_heures.as_ref().filter(|r| !r.semaines.is_empty()) else {
        return Vec::new();
    };
    let r = super::temps_travail::decouper(&rel.semaines, super::temps_travail::horaire_contrat(s));
    let rangs = |f: fn(&super::temps_travail::SemaineReleve) -> bool| -> String {
        r.semaines.iter().enumerate().filter(|(_, x)| f(x))
            .map(|(i, _)| (i + 1).to_string()).collect::<Vec<_>>().join(", ")
    };
    let horaire = fr(r.horaire_contrat);
    let dixieme = fr((r.horaire_contrat / dec!(10)).round_dp(2));
    let tiers = fr((r.horaire_contrat / dec!(3)).round_dp(2));
    let mut out = Vec::new();
    let mut pousser = |code: &str, niveau: &str, titre: &str, texte: String, source: &str, valeurs: Vec<(&str, String)>| {
        out.push(Alerte {
            code: code.into(),
            valeurs: valeurs.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
            niveau: niveau.into(),
            titre: titre.into(),
            texte,
            source: source.into(),
        });
    };

    let sem = rangs(|x| x.au_dela_tiers > Decimal::ZERO);
    if !sem.is_empty() {
        pousser("releve_tiers", "alerte", "Heures complémentaires au-delà du tiers",
            format!("Semaine(s) {sem} : heures complémentaires au-delà du tiers de l'horaire du contrat ({tiers} h). \
                     Aucun accord ne permet d'aller au-delà ; elles sont comptées à +25 %."),
            "Code du travail, art. L3123-20 et L3123-29",
            vec![("semaines", sem), ("tiers", tiers.clone())]);
    } else {
        let sem = rangs(|x| x.au_dela_dixieme > Decimal::ZERO);
        if !sem.is_empty() {
            pousser("releve_dixieme", "info", "Heures complémentaires au-delà du dixième",
                format!("Semaine(s) {sem} : heures complémentaires au-delà du dixième de l'horaire du contrat ({dixieme} h), \
                         payées à +25 %. Sans accord collectif qui le prévoit, le dixième est un plafond."),
                "Code du travail, art. L3123-28, L3123-20 et L3123-29",
                vec![("semaines", sem), ("dixieme", dixieme)]);
        }
    }
    let sem = rangs(|x| x.duree_legale_atteinte);
    if !sem.is_empty() {
        pousser("releve_duree_legale", "alerte", "Temps partiel porté à la durée légale",
            format!("Semaine(s) {sem} : les heures complémentaires portent la durée du travail à 35 heures ou plus. \
                     La loi l'interdit."),
            "Code du travail, art. L3123-9",
            vec![("semaines", sem)]);
    }
    let sem = rangs(|x| x.heures > dec!(48));
    if !sem.is_empty() {
        pousser("releve_48h", "alerte", "Durée maximale hebdomadaire dépassée",
            format!("Semaine(s) {sem} : plus de 48 heures de travail. C'est la durée maximale d'une même semaine ; \
                     les heures sont payées, mais leur accomplissement est illégal. La moyenne de 44 heures sur \
                     12 semaines consécutives ne se vérifie pas sur un seul mois."),
            "Code du travail, art. L3121-20 et L3121-22",
            vec![("semaines", sem)]);
    }
    let sem = rangs(|x| x.sous_horaire);
    if !sem.is_empty() {
        pousser("releve_sous_horaire", "info", "Semaine sous l'horaire du contrat",
            format!("Semaine(s) {sem} : moins que l'horaire du contrat ({horaire} h). Le relevé ne retranche rien : \
                     une heure non travaillée est une absence, à saisir comme telle."),
            "Code du travail, art. L3121-35",
            vec![("semaines", sem), ("horaire", horaire.clone())]);
    }
    out
}

fn minimum_conventionnel(s: &Salarie, ctx: &ContextPaie, etp: Decimal) -> Option<Alerte> {
    let idcc = s.convention_idcc.as_deref()?;
    let (Some(branche), Some(categorie), Some(coef)) =
        (s.ccn_branche.as_deref(), s.ccn_categorie.as_deref(), s.ccn_coefficient.as_deref())
    else { return None };
    let alerte = |code: &str, niveau: &str, titre: &str, texte: String, source: String, valeurs: Vec<(&str, String)>| Alerte {
        code: code.into(),
        valeurs: valeurs.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
        niveau: niveau.into(),
        titre: titre.into(),
        texte,
        source,
    };

    // Palier retenu : le plus élevé que l'ancienneté atteint (1 an par défaut,
    // comme le maintien de salaire).
    let anc_mois = s.anciennete.unwrap_or(1).max(0) * 12;
    let paliers: Vec<_> = ctx.ccn_minima.iter()
        .filter(|m| m.idcc == idcc && m.branche == branche && m.categorie == categorie && m.coefficient == coef)
        .collect();
    let Some(m) = paliers.iter().filter(|m| m.anciennete_mois <= anc_mois).max_by_key(|m| m.anciennete_mois) else {
        return Some(alerte("ccn_inconnu", "info", "Minimum conventionnel non contrôlé",
            format!("Aucune grille en base pour le coefficient {coef} à la date de paie (les grilles \
                     recopiées ne remontent qu'à leur dernier avenant) : pas de contrôle."),
            "Convention collective IDCC 0016".into(),
            vec![("coef", coef.to_string())]));
    };

    let (taux_h, plein) = if m.unite == "horaire" {
        (m.montant, m.montant * HEURES_TEMPS_PLEIN)
    } else {
        ((m.montant / m.heures_base).round_dp(4), m.montant)
    };
    let minimum = (plein * etp).round_dp(2);
    let smic = (ctx.smic_mensuel * etp).round_dp(2);
    let base = s.salaire_base.as_deref()
        .and_then(|v| v.parse::<Decimal>().ok())
        .filter(|v| *v > Decimal::ZERO)
        .unwrap_or(s.salaire_brut);
    let palier = fr(Decimal::from(m.anciennete_mois) / dec!(12));
    let mut source = m.source.clone();
    if categorie == "cadres" {
        source.push_str(" ; ancienneté appréciée dans le groupe (art. 5 CCNA 4), assimilée ici à l'ancienneté dans l'entreprise");
    }
    let valeurs = vec![
        ("coef", coef.to_string()), ("taux_h", euros(taux_h)), ("minimum", euros(minimum)),
        ("palier", palier.clone()), ("base", euros(base)), ("smic", euros(smic)),
        ("ecart", euros(minimum - base)),
    ];

    if minimum <= smic {
        return Some(alerte("ccn_sous_smic", "info", "Minimum conventionnel rattrapé par le SMIC",
            format!("Coefficient {coef} : le minimum conventionnel ({} € pour ce temps de travail) est \
                     inférieur au SMIC ({} €). C'est le SMIC qui s'applique : la grille de la branche n'a pas \
                     suivi la revalorisation du salaire minimum.", euros(minimum), euros(smic)),
            source, valeurs));
    }
    let texte_min = format!("Coefficient {coef} : minimum conventionnel de {} € de l'heure, soit {} € bruts \
                             par mois pour ce temps de travail (palier d'ancienneté : {palier} an(s)).",
                            euros(taux_h), euros(minimum));
    if base + dec!(0.005) < minimum {
        Some(alerte("ccn_sous_minimum", "alerte", "Salaire de base inférieur au minimum conventionnel",
            format!("{texte_min} Le salaire de base ({} €) est inférieur de {} €.", euros(base), euros(minimum - base)),
            source, valeurs))
    } else {
        Some(alerte("ccn_conforme", "info", "Minimum conventionnel respecté",
            format!("{texte_min} Le salaire de base ({} €) le respecte. La garantie annuelle de \
                     rémunération, elle, se vérifie sur l'année civile.", euros(base)),
            source, valeurs))
    }
}

/// Régimes étrangers : lignes qui portent un taux mais aucun montant à ce
/// salaire. Leur assiette y est nulle (seuil d'affiliation, comme les 88 000 ¥
/// de l'assurance maladie japonaise, plancher, exonération) ; sans cette note,
/// le bulletin semble avoir perdu ses cotisations. Rien n'est supposé sur la
/// règle en cause : l'explication de chaque ligne la donne.
pub fn lignes_sans_montant(cotisations: &[LigneCotisation]) -> Option<Alerte> {
    let lignes: Vec<&str> = cotisations.iter()
        .filter(|c| (c.taux_sal != Decimal::ZERO || c.taux_pat != Decimal::ZERO)
            && c.montant_sal == Decimal::ZERO && c.montant_pat == Decimal::ZERO)
        .map(|c| c.libelle.as_str())
        .collect();
    if lignes.is_empty() {
        return None;
    }
    let liste = lignes.join(" ; ");
    Some(Alerte {
        code: "sans_montant".into(),
        valeurs: [("lignes".to_string(), liste.clone())].into_iter().collect(),
        niveau: "info".into(),
        titre: "Cotisations sans montant à ce salaire".into(),
        texte: format!(
            "Ces lignes ont un taux mais leur assiette est nulle à ce salaire (seuil \
             d'affiliation, plancher ou exonération ; l'explication de chaque ligne en donne \
             la règle) : {liste}."),
        source: String::new(),
    })
}

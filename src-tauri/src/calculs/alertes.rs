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
    alertes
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

// Congés payés : retenue sur salaire + indemnité de congés payés.
//
// Art. L3141-24 C. trav. :
//   I   — méthode du dixième : 1/10 de la rémunération brute totale perçue sur
//         la période de référence, proratisé aux jours de congé pris ;
//   II  — maintien de salaire : rémunération qu'aurait perçue le salarié s'il
//         avait travaillé (= la retenue, elles se neutralisent) ;
//   III — on applique la règle la plus favorable au salarié.
//
// Lot G (18/12/2026) — compteurs N-1 et N, saisis dans le panneau « Congé
// payé » ou estimés. Les jours pris (ouvrés ou ouvrables) s'imputent d'abord
// sur N-1, puis sur N : aucun texte lu ne fixe cet ordre (code du travail,
// service-public F2258, F33359), c'est la pratique retenue par l'utilisateur
// et déclarée comme hypothèse. Chaque compteur garde son dixième : 1/10 de la
// rémunération de SA période de référence, proportionnellement aux jours
// pris sur les jours acquis (L3141-24 I, « proportionnellement à la durée du
// congé effectivement dû »). Période de référence au 1er juin (R3141-4) ;
// 2,5 jours ouvrables par mois (L3141-3), soit 25/12 ouvré. Les jours pris
// au-delà des droits ne sont pas des congés dus : retenus, sans indemnité.
// Jours fériés : comptés chômés (absence::jours_feries), donc non décomptés
// (fiche service-public F682).
//
// Hypothèse du simulateur (mono-mensuel) : salaire constant sur l'année →
// assiette du dixième = 12 × rémunération mensuelle ADMISE (lot D,
// calculs::elements) : salaire de base, primes d'ancienneté, d'assiduité,
// commissions, avantages en nature, heures supp. structurelles. Le 13e mois et
// les primes versées pour l'année, périodes de travail et de congés
// confondues, en sont exclus (Cass. soc. 8 juin 2011, n° 09-71056 ;
// service-public F33359). Jusqu'au 18/12/2026 : 13 × brut, 13e mois compris.

use chrono::{Datelike, NaiveDate};
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use crate::models::{AbsenceInput, CompteurConges, CompteursConges, CongesPayesResult};
use super::absence::{compter, diviseur, libelle_methode, periode_exploitable, type_jour, unites_absence, TypeJour};

/// Calcule retenue + indemnité (max maintien/dixième) pour des congés payés.
/// `base_brut` = brut mensuel plein (saisi ou reconstitué en paie inversée),
/// base de la retenue et du maintien ; `mensuel_dixieme` = rémunération
/// mensuelle admise au dixième (calculs::elements::assiette_dixieme).
/// Retourne None si les dates sont absentes/invalides ou si la période est vide.
pub fn compute_conges(base_brut: Decimal, mensuel_dixieme: Decimal, abs: &AbsenceInput) -> Option<CongesPayesResult> {
    let debut = NaiveDate::parse_from_str(&abs.date_debut, "%Y-%m-%d").ok()?;
    let fin   = NaiveDate::parse_from_str(&abs.date_fin,   "%Y-%m-%d").ok()?;
    if !periode_exploitable(debut, fin) { return None; }

    let methode    = if abs.methode.is_empty() { "moyens" } else { abs.methode.as_str() };
    let jours_type = if abs.jours_type.is_empty() { "ouvres" } else { abs.jours_type.as_str() };
    let heures_mois = abs.heures_mois.unwrap_or(151.67);
    let kind = type_jour(methode, jours_type);

    // ── Retenue : mêmes méthodes de valorisation que l'absence maladie ──
    let nb_jours = compter(debut, fin, kind);
    if nb_jours == 0 { return None; }
    let div = diviseur(methode, kind, debut, heures_mois);
    if div <= Decimal::ZERO { return None; }
    let retenue = (base_brut * unites_absence(methode, kind, nb_jours, div) / div).round_dp(2);

    // ── Maintien (L3141-24 II) = la retenue ──
    let montant_maintien = retenue;

    // ── Dixième (L3141-24 I) : le prorata se compte toujours en jours
    // ouvrés (25 acquis/an) ou ouvrables (30), jamais en calendaire. ──
    let kind10 = match kind {
        TypeJour::Calendaire if jours_type == "ouvrables" => TypeJour::Ouvrables,
        TypeJour::Calendaire => TypeJour::Ouvres,
        k => k,
    };
    let (jours_acquis, unite_dixieme) = match kind10 {
        TypeJour::Ouvrables => (30i64, "ouvrables"),
        _                   => (25i64, "ouvres"),
    };
    let jours10 = compter(debut, fin, kind10);
    let compteurs = imputer(debut, Decimal::from(jours10), jours_acquis, mensuel_dixieme, abs, unite_dixieme);
    let dixieme_total = (compteurs.n1.reference / dec!(10)).round_dp(2);
    let montant_dixieme = compteurs.n1.dixieme + compteurs.n.dixieme;

    // ── Maintien : les jours pris au-delà des droits ne sont pas des congés
    // dus ; ils restent retenus, sans indemnité. ──
    let montant_maintien = if compteurs.au_dela > Decimal::ZERO && jours10 > 0 {
        (retenue * (Decimal::from(jours10) - compteurs.au_dela) / Decimal::from(jours10)).round_dp(2)
    } else {
        montant_maintien
    };

    // ── Règle la plus favorable (L3141-24 III) ──
    let indemnite = montant_maintien.max(montant_dixieme);
    let methode_indemnite = if montant_dixieme > montant_maintien { "dixieme" } else { "maintien" };

    Some(CongesPayesResult {
        retenue,
        indemnite,
        methode_indemnite: methode_indemnite.into(),
        montant_maintien,
        montant_dixieme,
        brut_mensuel: base_brut.round_dp(2),
        mensuel_dixieme: mensuel_dixieme.round_dp(2),
        diviseur_retenue: div,
        jours_pris: nb_jours,
        assiette_dixieme: compteurs.n1.reference,
        dixieme_total,
        jours_pris_dixieme: jours10,
        jours_acquis: compteurs.n1.acquis.ceil().to_i64().unwrap_or(jours_acquis),
        unite_dixieme: unite_dixieme.into(),
        libelle: format!("congés payés · {}", libelle_methode(methode, kind)),
        compteurs: Some(compteurs),
    })
}

/// Jours ou euros saisis, bornés ; None = à estimer.
fn saisi(x: Option<f64>, max: f64) -> Option<Decimal> {
    let x = x?;
    x.is_finite().then(|| Decimal::from_f64(x.clamp(0.0, max)).unwrap_or_default().round_dp(2))
}

/// Début de la période de référence en cours : le 1er juin qui précède (R3141-4).
pub fn debut_periode(d: NaiveDate) -> NaiveDate {
    let annee = if d.month() >= 6 { d.year() } else { d.year() - 1 };
    NaiveDate::from_ymd_opt(annee, 6, 1).unwrap()
}

/// Mois de la période en cours jusqu'au mois du congé inclus (juin = 1).
fn mois_periode(d: NaiveDate) -> u32 {
    if d.month() >= 6 { d.month() - 5 } else { d.month() + 7 }
}

/// Impute `jours` sur N-1 puis N et rend le dixième de chaque compteur.
fn imputer(debut: NaiveDate, jours: Decimal, acquis_an: i64, mensuel_dixieme: Decimal,
           abs: &AbsenceInput, unite: &str) -> CompteursConges {
    let c = abs.compteurs.clone().unwrap_or_default();
    let acquis_an = Decimal::from(acquis_an);
    let mois = Decimal::from(mois_periode(debut));
    let compteur = |acquis: Option<Decimal>, pris: Option<Decimal>, reference: Option<Decimal>,
                    acquis_def: Decimal, reference_def: Decimal| {
        let estime = acquis.is_none() || reference.is_none();
        let acquis = acquis.unwrap_or(acquis_def);
        let pris = pris.unwrap_or_default();
        (acquis, pris, reference.unwrap_or(reference_def).round_dp(2), estime)
    };
    let (a1, p1, r1, e1) = compteur(saisi(c.n1_acquis, 100.0), saisi(c.n1_pris, 100.0),
        saisi(c.n1_reference, 10_000_000.0), acquis_an, mensuel_dixieme * dec!(12));
    let (a2, p2, r2, e2) = compteur(saisi(c.n_acquis, 100.0), saisi(c.n_pris, 100.0),
        saisi(c.n_reference, 10_000_000.0), (acquis_an / dec!(12) * mois).round_dp(2), mensuel_dixieme * mois);

    let j1 = jours.min((a1 - p1).max(Decimal::ZERO));
    let j2 = (jours - j1).min((a2 - p2).max(Decimal::ZERO));
    let au_dela = jours - j1 - j2;
    let dixieme = |reference: Decimal, j: Decimal, acquis: Decimal| if acquis > Decimal::ZERO {
        (reference / dec!(10) * j / acquis).round_dp(2)
    } else {
        Decimal::ZERO
    };
    let fiche = |acquis, pris, j, reference, estime| CompteurConges {
        acquis, pris_avant: pris, pris_mois: j, solde: acquis - pris - j, reference,
        dixieme: dixieme(reference, j, acquis), estime,
    };
    CompteursConges {
        unite: unite.into(),
        debut_periode_n: debut_periode(debut).format("%Y-%m-%d").to_string(),
        n1: fiche(a1, p1, j1, r1, e1),
        n: fiche(a2, p2, j2, r2, e2),
        au_dela,
    }
}

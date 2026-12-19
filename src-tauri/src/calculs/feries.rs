// Lot F2 — jours fériés (France privé).
//
// Calendrier : les onze fêtes légales (C. trav. L3133-1), plus, en
// Alsace-Moselle, le Vendredi saint (dans les communes ayant un temple
// protestant ou une église mixte) et le second jour de Noël (L3134-13). Les
// fêtes mobiles se déduisent de Pâques (comput grégorien).
//
// Ce que le moteur paie, quand l'utilisateur déclare un férié TRAVAILLÉ :
// - le 1er mai : en plus du salaire du travail accompli, une indemnité égale
//   au montant de ce salaire (L3133-6) — le salaire du mensualisé couvre déjà
//   les heures, l'indemnité s'y ajoute ;
// - un autre férié : aucune majoration légale. Seul un accord peut en prévoir
//   une : l'utilisateur en saisit le taux, sinon rien n'est ajouté et une
//   alerte le dit.
// Le montant devient un élément de rémunération (lot D) de nature « autre » :
// aucune source lue ne dit s'il entre dans l'assiette du SMIC ou dans le taux
// des heures supp. ; la nature « autre » ne l'y met pas.
//
// Ce que le moteur ne calcule pas, et dit : le férié CHÔMÉ ne fait perdre aucun
// salaire au salarié qui a au moins trois mois d'ancienneté (L3133-3), le
// 1er mai jamais (L3133-5) ; en deçà, la perte se saisit comme une absence non
// rémunérée. Aucune règle légale ne conditionne le paiement à la présence la
// veille et le lendemain : c'est affaire de convention collective.

use chrono::{Datelike, Duration, NaiveDate};
use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};

use crate::models::{ElementRemuneration, NatureElement, Salarie};

/// Heures mensuelles d'un temps plein (35 h × 52/12), comme heures_sup.rs.
const HEURES_TEMPS_PLEIN: Decimal = dec!(151.67);
/// Préfixe des codes d'élément posés ici : on les retire avant de recalculer.
pub const PREFIXE: &str = "FERIE_";

/// Un jour férié travaillé, saisi dans le menu « + ».
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FerieTravaille {
    /// Date AAAA-MM-JJ.
    pub date: String,
    /// Heures travaillées ce jour-là (« 7h », « 7:30 », « 7,5 »).
    #[serde(default)]
    pub heures: String,
    /// Majoration prévue par un accord, en pourcentage (« 100 »). Ignorée le
    /// 1er mai, dont l'indemnité est légale.
    #[serde(default)]
    pub majoration: Option<String>,
}

/// Dimanche de Pâques (algorithme anonyme grégorien, dit de Meeus/Jones/Butcher).
pub fn paques(annee: i32) -> NaiveDate {
    let a = annee % 19;
    let b = annee / 100;
    let c = annee % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let mois = (h + l - 7 * m + 114) / 31;
    let jour = (h + l - 7 * m + 114) % 31 + 1;
    NaiveDate::from_ymd_opt(annee, mois as u32, jour as u32).expect("date de Pâques valide")
}

/// Les jours fériés d'une année : (date, nom), dans l'ordre du calendrier.
pub fn calendrier(annee: i32, alsace_moselle: bool) -> Vec<(NaiveDate, &'static str)> {
    let d = |m, j| NaiveDate::from_ymd_opt(annee, m, j).unwrap();
    let p = paques(annee);
    let mut v = vec![
        (d(1, 1), "1er janvier"),
        (p + Duration::days(1), "lundi de Pâques"),
        (d(5, 1), "1er mai"),
        (d(5, 8), "8 mai"),
        (p + Duration::days(39), "Ascension"),
        (p + Duration::days(50), "lundi de Pentecôte"),
        (d(7, 14), "14 juillet"),
        (d(8, 15), "Assomption"),
        (d(11, 1), "Toussaint"),
        (d(11, 11), "11 novembre"),
        (d(12, 25), "Noël"),
    ];
    if alsace_moselle {
        v.push((p - Duration::days(2), "Vendredi saint (communes ayant un temple protestant ou une église mixte)"));
        v.push((d(12, 26), "second jour de Noël"));
    }
    v.sort_by_key(|(date, _)| *date);
    v
}

/// Nom du jour férié tombant à cette date, s'il y en a un.
pub fn ferie(date: NaiveDate, alsace_moselle: bool) -> Option<&'static str> {
    calendrier(date.year(), alsace_moselle).into_iter().find(|(d, _)| *d == date).map(|(_, n)| n)
}

/// Est-ce le 1er mai ?
pub fn est_premier_mai(date: NaiveDate) -> bool {
    date.month() == 5 && date.day() == 1
}

fn date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").ok()
}

/// Montant dû pour un férié travaillé, avec le libellé de la ligne. None si la
/// date n'est pas fériée, si aucune heure n'est saisie, ou si rien n'est dû
/// (férié autre que le 1er mai sans majoration d'accord).
pub fn montant(f: &FerieTravaille, taux_horaire: Decimal, alsace_moselle: bool) -> Option<(String, Decimal)> {
    let jour = date(&f.date)?;
    let nom = ferie(jour, alsace_moselle)?;
    let heures = super::temps_travail::duree(&f.heures)?;
    if heures <= Decimal::ZERO {
        return None;
    }
    let (libelle, taux) = if est_premier_mai(jour) {
        (format!("Indemnité du 1er mai travaillé ({} h)", fr(heures)), Decimal::ONE)
    } else {
        let maj = f.majoration.as_deref()
            .and_then(|m| m.trim().replace(',', ".").parse::<Decimal>().ok())
            .filter(|m| *m > Decimal::ZERO)?;
        (format!("Majoration jour férié travaillé, {nom} ({} h à {} %)", fr(heures), fr(maj)), maj / dec!(100))
    };
    Some((libelle, (heures * taux_horaire * taux).round_dp(2)))
}

fn fr(d: Decimal) -> String {
    d.normalize().to_string().replace('.', ",")
}

/// Taux horaire du salarié, comme pour les heures supp. : rémunération retenue
/// pour le taux des heures supp. (lot D) ÷ (151,67 × quotité).
fn taux_horaire(s: &Salarie) -> Decimal {
    let etp = Decimal::from_f64((s.etp / 100.0).clamp(0.0, 2.0)).unwrap_or(Decimal::ONE).round_dp(6);
    let heures = HEURES_TEMPS_PLEIN * etp;
    if heures <= Decimal::ZERO {
        return Decimal::ZERO;
    }
    (super::elements::assiette_taux_hs(s) / heures).round_dp(4)
}

/// Pose les éléments des fériés travaillés dans le brut du salarié.
/// Idempotent : les éléments déjà posés (code « FERIE_… ») sont d'abord retirés.
pub fn appliquer(s: &mut Salarie) {
    let anciens: Decimal = s.elements.iter()
        .filter(|e| e.code.starts_with(PREFIXE)).map(|e| e.montant).sum();
    s.elements.retain(|e| !e.code.starts_with(PREFIXE));
    s.salaire_brut -= anciens;
    if s.feries_travailles.is_empty() {
        return;
    }
    let th = taux_horaire(s);
    let nouveaux: Vec<ElementRemuneration> = s.feries_travailles.iter()
        .filter_map(|f| montant(f, th, s.alsace_moselle).map(|(libelle, m)| ElementRemuneration {
            code: format!("{PREFIXE}{}", f.date.trim()),
            libelle,
            montant: m,
            nature: NatureElement::Autre,
        }))
        .filter(|e| e.montant > Decimal::ZERO)
        .collect();
    for e in nouveaux {
        s.salaire_brut += e.montant;
        s.elements.push(e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn j(a: i32, m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(a, m, d).unwrap() }

    #[test]
    fn dates_de_paques() {
        // Dates publiées (service-public F2405 pour 2026 : lundi de Pâques le 6 avril).
        assert_eq!(paques(2024), j(2024, 3, 31));
        assert_eq!(paques(2025), j(2025, 4, 20));
        assert_eq!(paques(2026), j(2026, 4, 5));
        assert_eq!(paques(2027), j(2027, 3, 28));
    }

    #[test]
    fn calendrier_2026() {
        let c = calendrier(2026, false);
        assert_eq!(c.len(), 11);
        assert_eq!(ferie(j(2026, 4, 6), false), Some("lundi de Pâques"));
        assert_eq!(ferie(j(2026, 5, 14), false), Some("Ascension"));
        assert_eq!(ferie(j(2026, 5, 25), false), Some("lundi de Pentecôte"));
        assert_eq!(ferie(j(2026, 12, 26), false), None);
        // Alsace-Moselle : Vendredi saint (3 avril 2026) et 26 décembre.
        assert_eq!(calendrier(2026, true).len(), 13);
        assert!(ferie(j(2026, 4, 3), true).is_some());
        assert_eq!(ferie(j(2026, 12, 26), true), Some("second jour de Noël"));
    }

    #[test]
    fn premier_mai_paye_double_autres_fetes_selon_accord() {
        let th = dec!(15);
        let mai = FerieTravaille { date: "2026-05-01".into(), heures: "7h".into(), majoration: None };
        assert_eq!(montant(&mai, th, false).unwrap().1, dec!(105));
        let quatorze = FerieTravaille { date: "2026-07-14".into(), heures: "7".into(), majoration: None };
        assert!(montant(&quatorze, th, false).is_none(), "aucune majoration légale");
        let accord = FerieTravaille { majoration: Some("100".into()), ..quatorze };
        assert_eq!(montant(&accord, th, false).unwrap().1, dec!(105));
        let pas_ferie = FerieTravaille { date: "2026-07-15".into(), heures: "7".into(), majoration: Some("100".into()) };
        assert!(montant(&pas_ferie, th, false).is_none());
    }
}

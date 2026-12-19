// Lot F5 — aménagement du temps de travail sur une période supérieure à la
// semaine (cycle, modulation, annualisation), France privé, temps plein.
//
// Ce que la loi dit, et que le moteur applique :
// - les heures supplémentaires se décomptent À L'ISSUE de la période de
//   référence : au-delà de 1 607 h pour une période annuelle, au-delà d'une
//   moyenne de 35 h par semaine sur la période sinon (C. trav. L3121-41) ;
// - l'accord peut fixer une limite annuelle inférieure à 1 607 h, et une limite
//   hebdomadaire supérieure à 35 h : les heures au-delà de cette limite sont des
//   heures supp. payées avec le salaire du mois, et sortent du décompte de fin
//   de période (L3121-44) ;
// - période : un an au plus par accord (trois si la branche l'autorise),
//   L3121-44 ; sans accord, 9 semaines sous 50 salariés, 4 au-delà (L3121-45) ;
// - sans accord, le salaire mensuel est indépendant de l'horaire réel, calculé
//   sur 35 h (D3121-28) : le simulateur garde le salaire saisi, ce qui est déjà
//   un lissage ; les heures sous 35 h ne retranchent rien.
//
// Majoration des heures de fin de période : les textes lus ne la répartissent
// pas. Choix de l'utilisateur du simulateur (19/12/2026), par analogie avec
// L3121-36 : les 8 × (semaines de la période) premières à +25 %, le reste à
// +50 % ; en annuel, 8 × 52. Une alerte le dit.
//
// Non traité, et dit : temps partiel aménagé, absences, arrivées et départs en
// cours de période (renvoyés à l'accord, L3121-44 3°), taux d'accord.

use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};

use super::temps_travail::duree;
use crate::models::Salarie;

/// Semaines saisies au plus (le régime sans accord va jusqu'à 9).
pub const SEMAINES_MAX: usize = 12;
/// Seuil annuel légal (L3121-41).
pub const SEUIL_ANNUEL: Decimal = dec!(1607);
const DUREE_LEGALE: Decimal = dec!(35);
const RANGS_25: Decimal = dec!(8);

/// Saisie de la ligne « Aménagement sur plusieurs semaines ».
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Amenagement {
    /// "semaines" (cycle ≤ 12 semaines) ou "annuel".
    #[serde(default)]
    pub mode: String,
    /// "semaines" : toutes les semaines de la période ; "annuel" : les
    /// semaines du mois (pour la seule limite hebdomadaire).
    #[serde(default)]
    pub semaines: Vec<String>,
    /// "semaines" : rang (1 = première) de la première semaine tombant dans le
    /// mois de paie. Vide = 1.
    #[serde(default)]
    pub premiere_semaine_mois: Option<String>,
    /// La période de référence se termine dans ce mois.
    #[serde(default)]
    pub fin_periode: bool,
    /// Limite hebdomadaire de l'accord (> 35 h), facultative.
    #[serde(default)]
    pub limite_hebdo: Option<String>,
    /// "annuel" : heures réalisées sur la période.
    #[serde(default)]
    pub total_annuel: Option<String>,
    /// "annuel" : limite de l'accord (≤ 1 607 h). Vide = 1 607.
    #[serde(default)]
    pub limite_annuelle: Option<String>,
    /// "annuel" : heures déjà payées au titre de la limite hebdomadaire les
    /// mois précédents (sorties du décompte de fin de période).
    #[serde(default)]
    pub deja_payees: Option<String>,
    /// Posé par `appliquer` : heures saisies par taux ou relevé remplacés.
    #[serde(skip)]
    pub heures_remplacees: bool,
}

/// Résultat, joint aux heures supp. du bulletin pour l'affichage.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmenagementResult {
    pub mode: String,
    pub nb_semaines: usize,
    #[serde(with = "rust_decimal::serde::str")] pub total: Decimal,
    /// Seuil de fin de période : 35 × semaines, ou limite annuelle.
    #[serde(with = "rust_decimal::serde::str")] pub seuil: Decimal,
    /// Heures au-delà de la limite hebdomadaire payées ce mois.
    #[serde(with = "rust_decimal::serde::str")] pub hebdo_25: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub hebdo_50: Decimal,
    /// Heures au-delà de la limite hebdomadaire sur toute la période (sorties
    /// du décompte de fin).
    #[serde(with = "rust_decimal::serde::str")] pub hebdo_periode: Decimal,
    /// Heures supp. de fin de période (0 si la période ne finit pas ce mois).
    #[serde(with = "rust_decimal::serde::str")] pub fin_25: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub fin_50: Decimal,
    pub fin_periode: bool,
}

fn nombre(s: &Option<String>) -> Option<Decimal> {
    s.as_deref()
        .map(|v| v.trim().replace(',', ".").replace(' ', "").replace('\u{a0}', ""))
        .filter(|v| !v.is_empty())
        .and_then(|v| v.parse::<Decimal>().ok())
}

impl Amenagement {
    pub fn annuel(&self) -> bool { self.mode == "annuel" }
    /// Durées saisies, cases vides de fin retirées (une case vide au milieu = 0).
    pub fn semaines(&self) -> Vec<Decimal> {
        let mut v: Vec<Decimal> = self.semaines.iter().take(SEMAINES_MAX)
            .map(|w| duree(w).unwrap_or(Decimal::ZERO)).collect();
        while v.last() == Some(&Decimal::ZERO) { v.pop(); }
        v
    }
    pub fn limite_hebdo(&self) -> Option<Decimal> {
        self.limite_hebdo.as_deref().and_then(duree).filter(|l| *l > Decimal::ZERO)
    }
    pub fn limite_annuelle(&self) -> Decimal {
        nombre(&self.limite_annuelle).filter(|l| *l > Decimal::ZERO).unwrap_or(SEUIL_ANNUEL)
    }
    pub fn premiere_semaine(&self) -> usize {
        nombre(&self.premiere_semaine_mois)
            .and_then(|d| d.to_string().parse::<usize>().ok())
            .filter(|n| *n >= 1).unwrap_or(1)
    }
}

/// Heures au-delà de la limite hebdomadaire d'une semaine, réparties par rang
/// (L3121-36 : les heures de 35 h à 43 h sont les 8 premières supp.).
fn au_dela_limite(h: Decimal, limite: Decimal) -> (Decimal, Decimal) {
    if h <= limite { return (Decimal::ZERO, Decimal::ZERO); }
    let borne_25 = (DUREE_LEGALE + RANGS_25).max(limite);
    let n25 = (h.min(borne_25) - limite).max(Decimal::ZERO);
    let n50 = (h - borne_25).max(Decimal::ZERO);
    (n25, n50)
}

/// Découpe la saisie (sans toucher au salarié).
pub fn calculer(a: &Amenagement) -> AmenagementResult {
    let semaines = a.semaines();
    let limite = a.limite_hebdo().filter(|l| *l > DUREE_LEGALE);
    let premiere = if a.annuel() { 1 } else { a.premiere_semaine() };
    let (mut hebdo_25, mut hebdo_50, mut hebdo_periode) = (Decimal::ZERO, Decimal::ZERO, Decimal::ZERO);
    let mut hebdo_25_periode = Decimal::ZERO;
    if let Some(l) = limite {
        for (i, h) in semaines.iter().enumerate() {
            let (n25, n50) = au_dela_limite(*h, l);
            hebdo_periode += n25 + n50;
            hebdo_25_periode += n25;
            if i + 1 >= premiere {
                hebdo_25 += n25;
                hebdo_50 += n50;
            }
        }
    }
    let (total, seuil, deja, rangs) = if a.annuel() {
        let total = nombre(&a.total_annuel).filter(|t| *t > Decimal::ZERO).unwrap_or(Decimal::ZERO);
        let deja = nombre(&a.deja_payees).filter(|t| *t > Decimal::ZERO).unwrap_or(Decimal::ZERO);
        // En annuel, les semaines saisies sont celles du mois : leur part
        // au-delà de la limite est payée ce mois, donc sortie du décompte.
        (total, a.limite_annuelle(), deja + hebdo_periode, RANGS_25 * dec!(52))
    } else {
        let n = Decimal::from(semaines.len() as u64);
        (semaines.iter().copied().sum(), DUREE_LEGALE * n, hebdo_periode, RANGS_25 * n)
    };
    let (mut fin_25, mut fin_50) = (Decimal::ZERO, Decimal::ZERO);
    if a.fin_periode {
        let fin = (total - seuil - deja).max(Decimal::ZERO);
        let place_25 = (rangs - if a.annuel() { Decimal::ZERO } else { hebdo_25_periode }).max(Decimal::ZERO);
        fin_25 = fin.min(place_25);
        fin_50 = fin - fin_25;
    }
    AmenagementResult {
        mode: if a.annuel() { "annuel".into() } else { "semaines".into() },
        nb_semaines: semaines.len(),
        total: total.round_dp(2), seuil: seuil.round_dp(2),
        hebdo_25: hebdo_25.round_dp(2), hebdo_50: hebdo_50.round_dp(2),
        hebdo_periode: hebdo_periode.round_dp(2),
        fin_25: fin_25.round_dp(2), fin_50: fin_50.round_dp(2),
        fin_periode: a.fin_periode,
    }
}

/// Applique l'aménagement : REMPLACE heures supp. par taux et relevé par le
/// décompte de la période. Temps plein seulement ; None sinon.
pub fn appliquer(s: &mut Salarie) -> Option<AmenagementResult> {
    if s.forfait_jours.is_some() || s.etp < 100.0 { return None; }
    let mut a = s.amenagement.clone()?;
    let releve = s.releve_heures.as_ref().map_or(false, |r| r.semaines.iter().any(|w| !w.trim().is_empty()));
    a.heures_remplacees = releve || s.heures_supp_25 + s.heures_supp_50 > 0.0;
    let r = calculer(&a);
    let f = |d: Decimal| d.to_string().parse::<f64>().unwrap_or(0.0);
    s.heures_supp_25 = f(r.hebdo_25 + r.fin_25);
    s.heures_supp_50 = f(r.hebdo_50 + r.fin_50);
    s.releve_heures = None;
    s.amenagement = Some(a);
    Some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cycle(sem: &[&str], fin: bool, limite: Option<&str>, premiere: Option<&str>) -> Amenagement {
        Amenagement {
            mode: "semaines".into(), semaines: sem.iter().map(|s| s.to_string()).collect(),
            premiere_semaine_mois: premiere.map(Into::into), fin_periode: fin,
            limite_hebdo: limite.map(Into::into), ..Default::default()
        }
    }

    #[test]
    fn cycle_de_quatre_semaines() {
        // 40 + 30 + 42 + 36 = 148 ; seuil 140 → 8 h, toutes à 25 % (place 32).
        let r = calculer(&cycle(&["40", "30", "42", "36"], true, None, None));
        assert_eq!((r.total, r.seuil, r.fin_25, r.fin_50), (dec!(148), dec!(140), dec!(8), dec!(0)));
        // Période non close : rien.
        let r = calculer(&cycle(&["40", "30", "42", "36"], false, None, None));
        assert_eq!(r.fin_25 + r.fin_50, dec!(0));
    }

    #[test]
    fn limite_hebdomadaire() {
        // Limite 42 : semaine 3 à 46 → 1 h (42→43) à 25 %, 3 h à 50 %.
        // Semaines du mois : 3 et 4 (première = 3). Fin : 40+30+46+36 = 152,
        // − 140 − 4 = 8 h ; place 25 % = 32 − 1 = 31 → 8 h à 25 %.
        let r = calculer(&cycle(&["40", "30", "46", "36"], true, Some("42"), Some("3")));
        assert_eq!((r.hebdo_25, r.hebdo_50), (dec!(1), dec!(3)));
        assert_eq!((r.fin_25, r.fin_50), (dec!(8), dec!(0)));
        // Semaine 3 hors du mois : la part hebdomadaire n'est pas payée ici.
        let r = calculer(&cycle(&["40", "30", "46", "36"], true, Some("42"), Some("4")));
        assert_eq!(r.hebdo_25 + r.hebdo_50, dec!(0));
        assert_eq!(r.fin_25, dec!(8));
    }

    #[test]
    fn annuel() {
        let a = Amenagement { mode: "annuel".into(), fin_periode: true,
            total_annuel: Some("2100".into()), ..Default::default() };
        // 2 100 − 1 607 = 493 ; 416 à 25 %, 77 à 50 %.
        let r = calculer(&a);
        assert_eq!((r.fin_25, r.fin_50), (dec!(416), dec!(77)));
        let a = Amenagement { limite_annuelle: Some("1550".into()), deja_payees: Some("20".into()), ..a };
        let r = calculer(&a);
        assert_eq!(r.fin_25 + r.fin_50, dec!(530));
    }
}

// Lot F4 — astreintes (France privé).
//
// Ce que la loi dit, et que le moteur applique :
// - l'astreinte est une période où le salarié, hors du lieu de travail et sans
//   être à la disposition permanente et immédiate de l'employeur, doit pouvoir
//   intervenir ; la durée de l'INTERVENTION est du temps de travail effectif
//   (C. trav. L3121-9) ;
// - la période d'astreinte ouvre droit à une contrepartie, financière ou en
//   repos (L3121-9), fixée par l'accord collectif (L3121-11) ou, à défaut, par
//   l'employeur après avis du CSE (L3121-12) : le moteur ne l'invente pas,
//   l'utilisateur la saisit ;
// - en fin de mois, l'employeur remet un document récapitulant les heures
//   d'astreinte du mois et leur compensation (R3121-2) : le libellé de la ligne
//   les porte.
//
// Interventions : travail effectif, donc décomptées comme toute heure dans la
// semaine où elles tombent. Elles s'AJOUTENT aux semaines du relevé d'heures
// (lot F1), qui en fait des heures supp./compl. selon les règles déjà codées.
// Sans relevé, chaque semaine d'intervention est prise à l'horaire du contrat
// plus l'intervention — hypothèse dite par une alerte. En forfait jours, pas
// d'heures (L3121-62) : les interventions ne sont pas payées en heures.
//
// Non traité : le temps de trajet de l'intervention (texte non relu), le
// régime social propre de l'indemnité (aucune source lue ; nature « autre »).

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::temps_travail::{self, ReleveHeures, SEMAINES_MAX};
use crate::models::{ElementRemuneration, NatureElement, Salarie};

/// Code de l'élément posé pour la contrepartie financière.
pub const CODE: &str = "ASTREINTE";

/// Astreintes du mois, saisies dans le menu « + ».
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Astreinte {
    /// Heures d'astreinte du mois (périodes, hors interventions).
    #[serde(default)]
    pub heures: String,
    /// Contrepartie financière du mois, en euros (accord ou décision).
    #[serde(default)]
    pub compensation: Option<String>,
    /// Contrepartie en repos, en heures (n'ajoute rien au brut).
    #[serde(default)]
    pub repos: Option<String>,
    /// Durée des interventions, par semaine civile du mois (« 3h30 »).
    #[serde(default)]
    pub interventions: Vec<String>,
    /// Posé par `appliquer` : interventions déjà versées au relevé (évite de
    /// les ajouter deux fois si le bulletin est rejoué). Interne.
    #[serde(skip)]
    pub integre: bool,
    /// Posé par `appliquer` : semaines prises à l'horaire du contrat faute de
    /// relevé. Interne, pour l'alerte.
    #[serde(skip)]
    pub sans_releve: bool,
    /// Posé par `appliquer` : interventions écartées (forfait jours). Interne.
    #[serde(skip)]
    pub interventions_ecartees: bool,
    /// Posé par `appliquer` : interventions non payées, faute de relevé alors
    /// que des heures sont saisies par taux (un relevé créé les remplacerait).
    #[serde(skip)]
    pub interventions_non_placees: bool,
}

fn montant(s: &Option<String>) -> Option<Decimal> {
    s.as_deref()
        .map(|v| v.trim().replace(',', ".").replace(' ', "").replace('\u{a0}', ""))
        .filter(|v| !v.is_empty())
        .and_then(|v| v.parse::<Decimal>().ok())
}

fn fr(d: Decimal) -> String {
    d.normalize().to_string().replace('.', ",")
}

impl Astreinte {
    pub fn heures(&self) -> Option<Decimal> {
        temps_travail::duree(&self.heures).filter(|h| *h > Decimal::ZERO)
    }
    pub fn compensation(&self) -> Option<Decimal> {
        montant(&self.compensation).filter(|m| *m > Decimal::ZERO)
    }
    pub fn repos(&self) -> Option<Decimal> {
        self.repos.as_deref().and_then(temps_travail::duree).filter(|h| *h > Decimal::ZERO)
    }
    /// Interventions par semaine, en centièmes (0 pour une case vide).
    pub fn interventions(&self) -> Vec<Decimal> {
        let mut v: Vec<Decimal> = self.interventions.iter().take(SEMAINES_MAX)
            .map(|w| temps_travail::duree(w).unwrap_or(Decimal::ZERO))
            .collect();
        while v.last() == Some(&Decimal::ZERO) { v.pop(); }
        v
    }
    pub fn total_interventions(&self) -> Decimal {
        self.interventions().iter().copied().sum()
    }
}

/// Libellé de la ligne (R3121-2 : heures d'astreinte et compensation).
pub fn libelle(a: &Astreinte) -> String {
    let mut l = String::from("Indemnité d'astreinte");
    let mut p = Vec::new();
    if let Some(h) = a.heures() { p.push(format!("{} h d'astreinte", fr(h))); }
    let i = a.total_interventions();
    if i > Decimal::ZERO { p.push(format!("interventions {} h payées en heures", fr(i))); }
    if let Some(r) = a.repos() { p.push(format!("repos compensateur {} h", fr(r))); }
    if !p.is_empty() { l.push_str(&format!(" ({})", p.join(", "))); }
    l
}

/// Verse les interventions au relevé et pose l'indemnité. Idempotent pour
/// l'élément ; les interventions ne sont versées qu'une fois (`integre`).
pub fn appliquer(s: &mut Salarie) {
    let ancien: Decimal = s.elements.iter().filter(|e| e.code == CODE).map(|e| e.montant).sum();
    s.elements.retain(|e| e.code != CODE);
    s.salaire_brut -= ancien;
    let Some(mut a) = s.astreinte.clone() else { return };

    let interventions = a.interventions();
    if !interventions.is_empty() && !a.integre {
        let releve_vide = s.releve_heures.as_ref()
            .map_or(true, |r| r.semaines.iter().all(|w| w.trim().is_empty()));
        let heures_par_taux = s.heures_supp_25 + s.heures_supp_50 + s.heures_comp_10 + s.heures_comp_25 > 0.0;
        let amenagement = s.amenagement.as_mut().filter(|_| s.etp >= 100.0);
        if s.forfait_jours.is_some() {
            a.interventions_ecartees = true;
        } else if let Some(am) = amenagement {
            // Lot F5 — interventions ajoutées aux semaines de la période qui
            // tombent dans le mois (annuel : semaines du mois).
            let depart = if am.annuel() { 0 } else { am.premiere_semaine() - 1 };
            let n = (depart + interventions.len()).min(super::amenagement::SEMAINES_MAX);
            if am.semaines.len() < n { am.semaines.resize(n, String::new()); }
            for (i, inter) in interventions.iter().enumerate() {
                let Some(sem) = am.semaines.get_mut(depart + i) else { break };
                if inter.is_zero() { continue; }
                let base = temps_travail::duree(sem).unwrap_or(Decimal::ZERO);
                *sem = (base + inter).round_dp(2).normalize().to_string();
            }
        } else if releve_vide && heures_par_taux {
            a.interventions_non_placees = true;
        } else {
            let horaire = temps_travail::horaire_contrat(s);
            let releve = s.releve_heures.get_or_insert_with(|| ReleveHeures { semaines: Vec::new() });
            a.sans_releve = releve.semaines.iter().all(|w| w.trim().is_empty());
            let n = releve.semaines.len().max(interventions.len()).min(SEMAINES_MAX);
            releve.semaines.resize(n, String::new());
            for (i, sem) in releve.semaines.iter_mut().enumerate() {
                let inter = interventions.get(i).copied().unwrap_or(Decimal::ZERO);
                let base = if a.sans_releve {
                    horaire
                } else {
                    temps_travail::duree(sem).unwrap_or(Decimal::ZERO)
                };
                // Une semaine laissée vide au relevé reste vide sans intervention.
                if sem.trim().is_empty() && inter.is_zero() && !a.sans_releve { continue; }
                *sem = (base + inter).round_dp(2).normalize().to_string();
            }
        }
        a.integre = true;
    }

    if let Some(m) = a.compensation() {
        let m = m.round_dp(2);
        s.salaire_brut += m;
        s.elements.push(ElementRemuneration {
            code: CODE.into(),
            libelle: libelle(&a),
            montant: m,
            nature: NatureElement::Autre,
        });
    }
    s.astreinte = Some(a);
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn ast(h: &str, comp: Option<&str>, inter: &[&str]) -> Astreinte {
        Astreinte {
            heures: h.into(), compensation: comp.map(Into::into), repos: None,
            interventions: inter.iter().map(|s| s.to_string()).collect(), ..Default::default()
        }
    }

    #[test]
    fn lecture() {
        let a = ast("48h", Some("120,50"), &["", "3h30", "", ""]);
        assert_eq!(a.heures(), Some(dec!(48)));
        assert_eq!(a.compensation(), Some(dec!(120.50)));
        assert_eq!(a.interventions(), vec![dec!(0), dec!(3.5)]);
        assert_eq!(a.total_interventions(), dec!(3.5));
        assert_eq!(libelle(&a), "Indemnité d'astreinte (48 h d'astreinte, interventions 3,5 h payées en heures)");
    }
}

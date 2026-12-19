//! Contrat à durée déterminée (France privé) : contribution CPF-CDD et
//! indemnité de fin de contrat (« prime de précarité »).
//!
//! Textes relus le 19/12/2026 (code.travail.gouv.fr, version en vigueur) :
//! - L1242-2 et L1242-3 : cas de recours (remplacement, accroissement
//!   d'activité, saisonnier, usage ; contrats de la politique de l'emploi, de
//!   formation, de recherche, de reconversion) ;
//! - L1243-8 : indemnité de fin de contrat égale à 10 % de la rémunération
//!   totale brute versée, due quand la relation ne se poursuit pas en CDI,
//!   « à titre de complément de salaire », versée avec le dernier salaire et
//!   imprimée sur son bulletin ;
//! - L1243-9 : 6 % par accord collectif offrant des contreparties de formation ;
//! - L1243-10 : non due 1° pour un contrat saisonnier, d'usage ou de L1242-3
//!   (sauf disposition conventionnelle plus favorable), 2° pour un jeune
//!   pendant ses vacances scolaires ou universitaires, 3° quand le salarié
//!   refuse un CDI équivalent, 4° en cas de rupture anticipée à son
//!   initiative, pour faute grave ou force majeure ;
//! - L6331-6 : contribution CPF-CDD de 1 % du revenu d'activité retenu pour les
//!   cotisations, recouvrée par l'Urssaf depuis le 1er janvier 2022 (NOTA :
//!   ordonnance n° 2021-797) ; non due pour les CDD de formation ou
//!   d'alternance listés par décret et pour les emplois saisonniers du 3° de
//!   L1242-2.
//!
//! Service-public : F40 (vérifié le 22/01/2024) reprend ces cas, contrat aidé
//! (CUI-PEC), de professionnalisation et d'apprentissage compris ; F22570
//! (vérifié le 21/01/2026) liste les CDD exclus du CPF-CDD : contrat
//! d'accompagnement dans l'emploi, d'apprentissage, de professionnalisation,
//! saisonnier. Le décret lui-même n'a pas pu être relu.
//!
//! Non relus (rubrique « Indemnités de rupture » du BOSS) : régime social de
//! l'indemnité, traitée comme du salaire (« complément de salaire », L1243-8).

use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};

/// Le contrat est un CDD (Paramètres). `motif` : "remplacement",
/// "accroissement", "saisonnier", "usage", "cui" (contrat unique
/// d'insertion), "professionnalisation", "l1242_3" (autre cas de L1242-3 :
/// complément de formation, recherche, reconversion). Vide = non précisé,
/// traité comme un CDD de droit commun.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Cdd {
    #[serde(default)]
    pub motif: String,
}

/// Fin du CDD dans le mois (ligne du menu « + »).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FinCdd {
    /// Issue du contrat : "terme" (défaut), "commun_accord", "cdi" (la
    /// relation se poursuit en CDI), "refus_cdi", "initiative_salarie",
    /// "faute_grave", "force_majeure", "vacances" (jeune pendant ses vacances).
    #[serde(default)]
    pub issue: String,
    /// Rémunération brute versée les mois précédents du contrat ; None : le
    /// contrat a commencé ce mois-ci (ou l'utilisateur ne l'a pas saisie).
    #[serde(default, with = "rust_decimal::serde::str_option")]
    pub remuneration_anterieure: Option<Decimal>,
    /// Taux de 6 % prévu par un accord collectif (L1243-9).
    #[serde(default)]
    pub taux_reduit: bool,
    /// Une convention collective prévoit l'indemnité malgré le cas de recours
    /// (L1243-10 1° : « sauf dispositions conventionnelles plus favorables »).
    #[serde(default)]
    pub due_par_accord: bool,
    /// Rendu par le moteur.
    #[serde(default)]
    pub resultat: Option<ResultatFin>,
}

/// Ce que le moteur rend de la fin du CDD.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ResultatFin {
    pub precarite: Option<Precarite>,
    /// Pourquoi l'indemnité n'est pas due : "cdi", ou le cas de L1243-10
    /// ("1°" à "4°").
    pub non_due: Option<String>,
    /// La fin de CDD a été saisie sans que le contrat soit un CDD.
    pub sans_cdd: bool,
}

/// Indemnité de fin de contrat du mois.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Precarite {
    /// Rémunération brute des mois précédents (saisie).
    #[serde(with = "rust_decimal::serde::str")]
    pub anterieure: Decimal,
    /// Rémunération brute du mois, hors l'indemnité elle-même.
    #[serde(with = "rust_decimal::serde::str")]
    pub du_mois: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub base: Decimal,
    /// Fraction (0.10 ou 0.06).
    #[serde(with = "rust_decimal::serde::str")]
    pub taux: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub montant: Decimal,
}

/// Le motif relève-t-il de L1243-10 1° (saisonnier, usage, L1242-3, contrat
/// aidé, professionnalisation) ?
fn motif_sans_indemnite(motif: &str) -> bool {
    matches!(motif, "saisonnier" | "usage" | "cui" | "professionnalisation" | "l1242_3")
}

/// La contribution CPF-CDD est-elle due pour ce CDD (L6331-6, F22570) ?
pub fn cpf_cdd_due(c: &Cdd) -> bool {
    !matches!(c.motif.as_str(), "saisonnier" | "cui" | "professionnalisation")
}

/// Cas où l'indemnité n'est pas due, ou None si elle l'est.
pub fn non_due(c: &Cdd, f: &FinCdd) -> Option<&'static str> {
    match f.issue.as_str() {
        "cdi" => return Some("cdi"),
        "vacances" => return Some("2°"),
        "refus_cdi" => return Some("3°"),
        "initiative_salarie" | "faute_grave" | "force_majeure" => return Some("4°"),
        _ => {}
    }
    (motif_sans_indemnite(&c.motif) && !f.due_par_accord).then_some("1°")
}

/// Indemnité de fin de contrat : taux × (rémunération des mois précédents +
/// rémunération brute du mois). None si elle n'est pas due.
pub fn precarite(c: &Cdd, f: &FinCdd, brut_du_mois: Decimal) -> Option<Precarite> {
    if non_due(c, f).is_some() {
        return None;
    }
    let anterieure = f.remuneration_anterieure.unwrap_or(Decimal::ZERO).max(Decimal::ZERO);
    let du_mois = brut_du_mois.max(Decimal::ZERO).round_dp(2);
    let base = anterieure + du_mois;
    let taux = if f.taux_reduit { dec!(0.06) } else { dec!(0.10) };
    Some(Precarite { anterieure, du_mois, base, taux, montant: (base * taux).round_dp(2) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cdd(motif: &str) -> Cdd { Cdd { motif: motif.into() } }
    fn fin(issue: &str) -> FinCdd { FinCdd { issue: issue.into(), ..Default::default() } }

    #[test]
    fn dix_pour_cent_de_toute_la_remuneration() {
        let f = FinCdd { remuneration_anterieure: Some(dec!(5000)), ..fin("terme") };
        let p = precarite(&cdd("accroissement"), &f, dec!(2100)).unwrap();
        assert_eq!(p.base, dec!(7100));
        assert_eq!(p.montant, dec!(710.00));
        let f6 = FinCdd { taux_reduit: true, ..f };
        assert_eq!(precarite(&cdd("accroissement"), &f6, dec!(2100)).unwrap().montant, dec!(426.00));
    }

    #[test]
    fn cas_ou_elle_n_est_pas_due() {
        for (motif, issue, cas) in [
            ("accroissement", "cdi", "cdi"),
            ("remplacement", "vacances", "2°"),
            ("remplacement", "refus_cdi", "3°"),
            ("remplacement", "faute_grave", "4°"),
            ("remplacement", "initiative_salarie", "4°"),
            ("saisonnier", "terme", "1°"),
            ("usage", "terme", "1°"),
            ("cui", "terme", "1°"),
        ] {
            assert_eq!(non_due(&cdd(motif), &fin(issue)), Some(cas), "{motif} {issue}");
        }
        assert_eq!(non_due(&cdd("remplacement"), &fin("commun_accord")), None);
        let accord = FinCdd { due_par_accord: true, ..fin("terme") };
        assert_eq!(non_due(&cdd("usage"), &accord), None);
    }

    #[test]
    fn cpf_cdd_sauf_saisonnier_et_alternance() {
        assert!(cpf_cdd_due(&cdd("accroissement")));
        assert!(cpf_cdd_due(&cdd("usage")));
        assert!(cpf_cdd_due(&cdd("")));
        assert!(!cpf_cdd_due(&cdd("saisonnier")));
        assert!(!cpf_cdd_due(&cdd("cui")));
        assert!(!cpf_cdd_due(&cdd("professionnalisation")));
    }
}

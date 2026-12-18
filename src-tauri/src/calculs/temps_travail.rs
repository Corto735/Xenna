// Lot F — temps de travail réel : relevé d'heures hebdomadaire (France privé).
//
// Sans relevé, l'utilisateur saisit ses heures supp. et compl. par taux de
// majoration : un bulletin mensuel ne peut pas reconstituer un seuil qui est
// hebdomadaire. Avec un relevé (heures de travail effectif de chaque semaine
// civile payée ce mois-ci), le simulateur découpe à sa place :
//
// - Temps plein (horaire contractuel ≥ 35 h) : heures supp. au-delà de la durée
//   légale, +25 % pour chacune des huit premières, +50 % au-delà (C. trav.
//   L3121-36, à défaut d'accord ; un accord peut fixer un autre taux, jamais
//   sous 10 %, L3121-33). La semaine va du lundi 0 h au dimanche 24 h
//   (L3121-35). Les heures entre 35 h et l'horaire contractuel sont les heures
//   STRUCTURELLES, déjà mensualisées (heures_sup.rs) : elles occupent les
//   premiers rangs à +25 %, le relevé ne paie que ce qui dépasse l'horaire.
// - Temps partiel (horaire < 35 h) : heures complémentaires au-delà de
//   l'horaire du contrat, +10 % dans la limite du dixième de cet horaire, +25 %
//   entre le dixième et le tiers (L3123-29, à défaut de stipulation
//   conventionnelle). Sans accord, le dixième est un plafond (L3123-28) ; un
//   accord peut le porter au tiers (L3123-20) ; jamais les heures
//   complémentaires ne portent la durée du travail au niveau de la durée
//   légale (L3123-9). Ces trois limites sont des ALERTES : le simulateur paie
//   les heures faites, au taux de la loi, et dit ce qui ne va pas.
//
// Une semaine sous l'horaire ne retranche rien : une heure non travaillée est
// une absence, à saisir comme telle (panneau d'absence). Les durées se
// saisissent en heures et minutes et sont converties en centièmes (7 h 30 =
// 7,50), comme sur un bulletin.

use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};

use crate::models::Salarie;

/// Durée légale hebdomadaire (C. trav. L3121-27).
const DUREE_LEGALE: Decimal = dec!(35);
/// Rangs d'heures supp. majorées à 25 % dans la semaine (L3121-36).
const RANGS_25: Decimal = dec!(8);
/// Au plus six semaines civiles touchent un mois.
pub const SEMAINES_MAX: usize = 6;
/// Durée d'une semaine au-delà de laquelle la saisie est refusée (7 × 24 h).
const SEMAINE_MAX: Decimal = dec!(168);

/// Relevé saisi : une durée par semaine (« 38h30 », « 38:30 », « 38,5 »).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReleveHeures {
    #[serde(default)]
    pub semaines: Vec<String>,
}

/// Une semaine du relevé, découpée.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemaineReleve {
    /// Saisie telle que reçue.
    pub saisie: String,
    /// Durée en centièmes d'heure.
    #[serde(with = "rust_decimal::serde::str")] pub heures: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub h_supp_25: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub h_supp_50: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub h_comp_10: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub h_comp_25: Decimal,
    /// Heures complémentaires au-delà du dixième (accord nécessaire).
    #[serde(with = "rust_decimal::serde::str")] pub au_dela_dixieme: Decimal,
    /// Heures complémentaires au-delà du tiers (interdites même par accord).
    #[serde(with = "rust_decimal::serde::str")] pub au_dela_tiers: Decimal,
    /// Temps partiel porté à la durée légale ou au-delà (L3123-9).
    pub duree_legale_atteinte: bool,
    /// Semaine sous l'horaire du contrat.
    pub sous_horaire: bool,
}

/// Le relevé découpé : détail par semaine et totaux du mois.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleveResult {
    /// Horaire hebdomadaire du contrat (35 h × quotité).
    #[serde(with = "rust_decimal::serde::str")] pub horaire_contrat: Decimal,
    pub temps_plein: bool,
    pub semaines: Vec<SemaineReleve>,
    #[serde(with = "rust_decimal::serde::str")] pub h_supp_25: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub h_supp_50: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub h_comp_10: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub h_comp_25: Decimal,
}

/// Lit une durée saisie et la convertit en centièmes d'heure. Formes admises :
/// « 38h30 », « 38 h 30 », « 38h », « 38:30 », « 38,5 », « 38.5 », « 38 ».
/// Les minutes vont de 0 à 59. None si la saisie est illisible, négative ou
/// dépasse une semaine.
pub fn duree(saisie: &str) -> Option<Decimal> {
    let s: String = saisie.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_lowercase();
    if s.is_empty() {
        return Some(Decimal::ZERO);
    }
    let entier = |t: &str| -> Option<Decimal> {
        if t.is_empty() || !t.chars().all(|c| c.is_ascii_digit()) { return None; }
        t.parse::<u32>().ok().map(Decimal::from)
    };
    let heures = if let Some((h, m)) = s.split_once('h').or_else(|| s.split_once(':')) {
        let h = entier(h)?;
        let m = if m.is_empty() { Decimal::ZERO } else { entier(m.trim_end_matches("min"))? };
        if m >= dec!(60) { return None; }
        h + m / dec!(60)
    } else {
        let d: Decimal = s.replace(',', ".").parse().ok()?;
        if d < Decimal::ZERO { return None; }
        d
    };
    let c = heures.round_dp(2);
    (c <= SEMAINE_MAX).then_some(c)
}

/// Découpe un relevé selon l'horaire hebdomadaire du contrat. Les saisies
/// illisibles sont ignorées (comptées à zéro).
pub fn decouper(semaines: &[String], horaire_contrat: Decimal) -> ReleveResult {
    let temps_plein = horaire_contrat >= DUREE_LEGALE;
    let dixieme = (horaire_contrat / dec!(10)).round_dp(2);
    let tiers = (horaire_contrat / dec!(3)).round_dp(2);
    // Rangs à +25 % déjà pris par les heures structurelles.
    let rangs_libres = (RANGS_25 - (horaire_contrat - DUREE_LEGALE).max(Decimal::ZERO)).max(Decimal::ZERO);
    let z = Decimal::ZERO;

    let detail: Vec<SemaineReleve> = semaines.iter().take(SEMAINES_MAX).map(|saisie| {
        let heures = duree(saisie).unwrap_or(z);
        let au_dela = (heures - horaire_contrat).max(z);
        let mut sem = SemaineReleve {
            saisie: saisie.clone(), heures,
            h_supp_25: z, h_supp_50: z, h_comp_10: z, h_comp_25: z,
            au_dela_dixieme: z, au_dela_tiers: z,
            duree_legale_atteinte: false,
            sous_horaire: heures > z && heures < horaire_contrat,
        };
        if temps_plein {
            sem.h_supp_25 = au_dela.min(rangs_libres);
            sem.h_supp_50 = au_dela - sem.h_supp_25;
        } else {
            sem.h_comp_10 = au_dela.min(dixieme);
            sem.h_comp_25 = au_dela - sem.h_comp_10;
            sem.au_dela_dixieme = sem.h_comp_25;
            sem.au_dela_tiers = (au_dela - tiers).max(z);
            sem.duree_legale_atteinte = au_dela > z && heures >= DUREE_LEGALE;
        }
        sem
    }).collect();

    let somme = |f: fn(&SemaineReleve) -> Decimal| detail.iter().map(f).sum::<Decimal>();
    ReleveResult {
        horaire_contrat,
        temps_plein,
        h_supp_25: somme(|s| s.h_supp_25),
        h_supp_50: somme(|s| s.h_supp_50),
        h_comp_10: somme(|s| s.h_comp_10),
        h_comp_25: somme(|s| s.h_comp_25),
        semaines: detail,
    }
}

/// Horaire hebdomadaire du contrat : 35 h × quotité (ETP), comme les heures
/// structurelles du front (ETP > 100 % = horaire au-delà de 35 h).
pub fn horaire_contrat(s: &Salarie) -> Decimal {
    let etp = Decimal::from_f64(s.etp / 100.0).unwrap_or(Decimal::ONE);
    (DUREE_LEGALE * etp).round_dp(2)
}

/// Découpe le relevé du salarié, s'il en a un, et REMPLACE ses heures supp. et
/// compl. saisies par taux (les structurelles restent). Idempotent : la paie
/// inversée rappelle le bulletin plusieurs fois.
pub fn appliquer(s: &mut Salarie) -> Option<ReleveResult> {
    let releve = s.releve_heures.as_ref().filter(|r| !r.semaines.is_empty())?;
    let r = decouper(&releve.semaines, horaire_contrat(s));
    let f = |d: Decimal| d.to_string().parse::<f64>().unwrap_or(0.0);
    s.heures_supp_25 = f(r.h_supp_25);
    s.heures_supp_50 = f(r.h_supp_50);
    s.heures_comp_10 = f(r.h_comp_10);
    s.heures_comp_25 = f(r.h_comp_25);
    Some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sem(v: &[&str]) -> Vec<String> { v.iter().map(|s| s.to_string()).collect() }

    #[test]
    fn durees_en_centiemes() {
        assert_eq!(duree("38h30"), Some(dec!(38.50)));
        assert_eq!(duree("38 h 30"), Some(dec!(38.50)));
        assert_eq!(duree("7h20"), Some(dec!(7.33)));
        assert_eq!(duree("38:45"), Some(dec!(38.75)));
        assert_eq!(duree("38h"), Some(dec!(38)));
        assert_eq!(duree("38,5"), Some(dec!(38.5)));
        assert_eq!(duree("38.25"), Some(dec!(38.25)));
        assert_eq!(duree(""), Some(dec!(0)));
        assert_eq!(duree("38h75"), None);
        assert_eq!(duree("-3"), None);
        assert_eq!(duree("abc"), None);
        assert_eq!(duree("200"), None);
    }

    #[test]
    fn temps_plein_huit_premieres_a_25() {
        // 46 h : 11 heures supp. = 8 à +25 %, 3 à +50 %.
        let r = decouper(&sem(&["46", "38", "35", "30"]), dec!(35));
        assert_eq!(r.semaines[0].h_supp_25, dec!(8));
        assert_eq!(r.semaines[0].h_supp_50, dec!(3));
        assert_eq!(r.h_supp_25, dec!(11));
        assert_eq!(r.h_supp_50, dec!(3));
        assert!(r.semaines[3].sous_horaire);
    }

    #[test]
    fn horaire_39_structurelles_prennent_les_premiers_rangs() {
        // Contrat 39 h : 4 rangs à +25 % déjà mensualisés. 45 h : 6 heures de
        // plus, 4 à +25 % (40e à 43e), 2 à +50 %.
        let r = decouper(&sem(&["45"]), dec!(39));
        assert_eq!(r.h_supp_25, dec!(4));
        assert_eq!(r.h_supp_50, dec!(2));
    }

    #[test]
    fn temps_partiel_dixieme_et_tiers() {
        // Contrat 24 h : dixième 2,4 h, tiers 8 h.
        let r = decouper(&sem(&["26", "30", "33"]), dec!(24));
        assert_eq!(r.semaines[0].h_comp_10, dec!(2));
        assert_eq!(r.semaines[0].h_comp_25, dec!(0));
        assert_eq!(r.semaines[1].h_comp_10, dec!(2.4));
        assert_eq!(r.semaines[1].h_comp_25, dec!(3.6));
        assert_eq!(r.semaines[1].au_dela_dixieme, dec!(3.6));
        assert_eq!(r.semaines[1].au_dela_tiers, dec!(0));
        assert_eq!(r.semaines[2].au_dela_tiers, dec!(1));
        assert!(!r.semaines[2].duree_legale_atteinte);
        assert!(!r.temps_plein);
    }

    #[test]
    fn temps_partiel_porte_a_la_duree_legale() {
        // 32 h + 3 h = 35 h : interdit (L3123-9).
        let r = decouper(&sem(&["35"]), dec!(32));
        assert!(r.semaines[0].duree_legale_atteinte);
    }

    #[test]
    fn six_semaines_au_plus() {
        let r = decouper(&sem(&["36"; 8]), dec!(35));
        assert_eq!(r.semaines.len(), SEMAINES_MAX);
    }
}

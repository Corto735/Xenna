// Lot F3 — convention de forfait en jours sur l'année (France privé).
//
// Ce que la loi dit, et que le moteur applique :
// - le forfait compte au plus 218 jours (C. trav. L3121-64, I, 3°) ;
// - le salarié en forfait jours n'est soumis ni à la durée légale
//   hebdomadaire ni aux durées maximales (L3121-62) : pas d'heures supp.,
//   pas d'heures compl., pas de relevé hebdomadaire — le moteur les écarte ;
// - il peut, avec l'accord écrit de l'employeur, renoncer à des jours de
//   repos contre une majoration de salaire d'au moins 10 % fixée par avenant
//   (L3121-59) ; à défaut d'accord collectif, il ne travaille pas plus de
//   235 jours dans l'année (L3121-66) ;
// - le bulletin mentionne « la nature et le volume du forfait » (R3243-1, 5° a).
//
// Ce que la loi ne dit pas : la valeur d'une journée rachetée. Choix de
// l'utilisateur du simulateur (19/12/2026) : par défaut, salaire de base
// mensuel × 12 ÷ nombre de jours du forfait — méthode d'usage, signalée par
// une alerte ; une valeur saisie la remplace.
//
// Non traité, et dit : l'effet des absences et des entrées/sorties sur la
// rémunération (renvoyé à l'accord, L3121-64, I, 4°) ; le régime social et
// fiscal des jours rachetés (exonération « heures supp. ») ; le plafond de
// sécurité sociale d'un forfait réduit (lot F6).

use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};

use crate::models::{ElementRemuneration, NatureElement, Salarie};

/// Plafond légal du forfait (L3121-64, I, 3°).
pub const JOURS_MAX: u32 = 218;
/// Maximum annuel en cas de renonciation, à défaut d'accord (L3121-66).
pub const JOURS_MAX_RACHAT: u32 = 235;
/// Majoration minimale des jours rachetés, en % (L3121-59).
pub const MAJORATION_MIN: Decimal = dec!(10);
/// Code de l'élément posé pour le rachat.
pub const CODE_RACHAT: &str = "FORFAIT_RACHAT";

/// Convention de forfait jours, saisie dans le menu « + ».
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ForfaitJours {
    /// Nombre de jours du forfait annuel (« 218 »).
    #[serde(default)]
    pub jours: String,
    /// Jours de repos rachetés payés ce mois (avenant L3121-59).
    #[serde(default)]
    pub rachetes: String,
    /// Majoration de l'avenant, en % ; vide = 10 %, minimum légal.
    #[serde(default)]
    pub majoration: Option<String>,
    /// Valeur d'une journée en euros ; vide = base × 12 ÷ jours du forfait.
    #[serde(default)]
    pub valeur_jour: Option<String>,
    /// Posé par `appliquer` : des heures supp./compl. ou un relevé étaient
    /// saisis et ont été écartés. Interne.
    #[serde(skip)]
    pub heures_ecartees: bool,
}

fn nombre(s: &str) -> Option<Decimal> {
    let t = s.trim().replace(',', ".").replace(' ', "").replace('\u{a0}', "");
    if t.is_empty() { return None; }
    t.parse::<Decimal>().ok()
}

fn fr(d: Decimal) -> String {
    d.normalize().to_string().replace('.', ",")
}

impl ForfaitJours {
    /// Jours du forfait, entier positif.
    pub fn jours(&self) -> Option<u32> {
        nombre(&self.jours).filter(|d| *d > Decimal::ZERO && d.fract().is_zero())
            .and_then(|d| d.to_string().parse().ok())
    }
    /// Jours rachetés ce mois (demi-journées admises).
    pub fn rachetes(&self) -> Decimal {
        nombre(&self.rachetes).filter(|d| *d > Decimal::ZERO).unwrap_or(Decimal::ZERO)
    }
    /// Majoration saisie, ou None si vide.
    pub fn majoration_saisie(&self) -> Option<Decimal> {
        self.majoration.as_deref().and_then(nombre).filter(|d| *d >= Decimal::ZERO)
    }
    /// Majoration appliquée : la saisie, sinon le minimum légal.
    pub fn majoration(&self) -> Decimal {
        self.majoration_saisie().unwrap_or(MAJORATION_MIN)
    }
    /// Valeur saisie d'une journée.
    pub fn valeur_saisie(&self) -> Option<Decimal> {
        self.valeur_jour.as_deref().and_then(nombre).filter(|d| *d > Decimal::ZERO)
    }
}

/// Mention du bulletin (R3243-1, 5° a).
pub fn mention(f: &ForfaitJours) -> Option<String> {
    f.jours().map(|j| format!("Forfait annuel en jours : {j} jours"))
}

/// Valeur d'une journée : saisie, sinon base mensuelle × 12 ÷ jours.
pub fn valeur_jour(f: &ForfaitJours, base_mensuelle: Decimal) -> Option<Decimal> {
    if let Some(v) = f.valeur_saisie() {
        return Some(v.round_dp(2));
    }
    let j = Decimal::from(f.jours()?);
    Some((base_mensuelle * dec!(12) / j).round_dp(2))
}

/// Montant du rachat du mois et son libellé.
pub fn rachat(f: &ForfaitJours, base_mensuelle: Decimal) -> Option<(String, Decimal)> {
    let n = f.rachetes();
    if n <= Decimal::ZERO { return None; }
    let v = valeur_jour(f, base_mensuelle)?;
    let maj = f.majoration();
    let montant = (n * v * (Decimal::ONE + maj / dec!(100))).round_dp(2);
    let libelle = format!("Rachat de {} jour{} de repos (forfait jours, {} € majoré de {} %)",
        fr(n), if n > Decimal::ONE { "s" } else { "" }, fr(v), fr(maj));
    Some((libelle, montant))
}

/// Applique le forfait au salarié : écarte heures supp./compl. et relevé,
/// pose l'élément du rachat. Idempotent.
pub fn appliquer(s: &mut Salarie) {
    let ancien: Decimal = s.elements.iter().filter(|e| e.code == CODE_RACHAT).map(|e| e.montant).sum();
    s.elements.retain(|e| e.code != CODE_RACHAT);
    s.salaire_brut -= ancien;
    let Some(f) = s.forfait_jours.as_mut() else { return };
    let heures = s.heures_supp_25 + s.heures_supp_50 + s.heures_comp_10 + s.heures_comp_25
        + s.heures_struct_25 + s.heures_struct_50;
    let releve = s.releve_heures.as_ref().map_or(false, |r| r.semaines.iter().any(|w| !w.trim().is_empty()));
    f.heures_ecartees = heures > 0.0 || releve;
    s.heures_supp_25 = 0.0;
    s.heures_supp_50 = 0.0;
    s.heures_comp_10 = 0.0;
    s.heures_comp_25 = 0.0;
    s.heures_struct_25 = 0.0;
    s.heures_struct_50 = 0.0;
    s.releve_heures = None;
    let f = f.clone();
    let base = super::elements::base(s);
    if let Some((libelle, montant)) = rachat(&f, base).filter(|(_, m)| *m > Decimal::ZERO) {
        s.salaire_brut += montant;
        s.elements.push(ElementRemuneration {
            code: CODE_RACHAT.into(),
            libelle,
            montant,
            nature: NatureElement::Autre,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fj(jours: &str, rach: &str, maj: Option<&str>, val: Option<&str>) -> ForfaitJours {
        ForfaitJours {
            jours: jours.into(), rachetes: rach.into(),
            majoration: maj.map(Into::into), valeur_jour: val.map(Into::into),
            heures_ecartees: false,
        }
    }

    #[test]
    fn valeur_par_defaut_et_saisie() {
        // 4 360 × 12 / 218 = 240,00
        assert_eq!(valeur_jour(&fj("218", "", None, None), dec!(4360)), Some(dec!(240.00)));
        assert_eq!(valeur_jour(&fj("218", "", None, Some("250,50")), dec!(4360)), Some(dec!(250.50)));
        assert_eq!(valeur_jour(&fj("", "", None, None), dec!(4360)), None);
        assert_eq!(fj("218,5", "", None, None).jours(), None);
    }

    #[test]
    fn rachat_majore() {
        // 2 jours × 240 × 1,10 = 528 (minimum légal par défaut)
        let (lib, m) = rachat(&fj("218", "2", None, None), dec!(4360)).unwrap();
        assert_eq!(m, dec!(528.00));
        assert!(lib.contains("2 jours") && lib.contains("10 %"), "{lib}");
        // 1,5 jour à 25 %
        let (_, m) = rachat(&fj("218", "1,5", Some("25"), None), dec!(4360)).unwrap();
        assert_eq!(m, dec!(450.00));
        assert!(rachat(&fj("218", "0", None, None), dec!(4360)).is_none());
    }

    #[test]
    fn mention_bulletin() {
        assert_eq!(mention(&fj("214", "", None, None)).as_deref(), Some("Forfait annuel en jours : 214 jours"));
    }
}

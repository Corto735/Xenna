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

use chrono::{Datelike, NaiveDate};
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
    /// Premier jour du contrat s'il tombe dans le mois (ISO AAAA-MM-JJ).
    #[serde(default)]
    pub entree: Option<String>,
    /// Dernier jour du contrat s'il tombe dans le mois (ISO AAAA-MM-JJ).
    #[serde(default)]
    pub sortie: Option<String>,
    /// Rendu : retenue des jours hors contrat, posée par `appliquer`.
    #[serde(default, skip_deserializing)]
    pub hors_contrat: Option<HorsContrat>,
    /// Rendu : une date saisie est illisible, hors du mois ou incohérente.
    #[serde(default, skip_deserializing)]
    pub dates_invalides: bool,
}

/// Entrée ou sortie en cours de mois : jours ouvrés du mois hors du contrat,
/// retenus au salaire journalier du forfait — salaire × 12 ÷ (jours du forfait
/// + 25 jours de congés + fériés tombant en semaine), comme une absence
/// (crate::calculs::absence::jours_payes_forfait). Méthode choisie par
/// l'utilisateur : la loi renvoie le décompte à l'accord (L3121-64).
#[derive(Debug, Clone, Default, Serialize)]
pub struct HorsContrat {
    pub jours: i64,
    pub diviseur: i64,
    #[serde(with = "rust_decimal::serde::str")] pub base: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub montant: Decimal,
}

/// Code de l'élément (négatif) des jours hors contrat.
pub const CODE_HORS_CONTRAT: &str = "FORFAIT_HORS_CONTRAT";

fn date(v: Option<&str>) -> Option<Option<NaiveDate>> {
    match v.map(str::trim) {
        None | Some("") => Some(None),
        Some(t) => NaiveDate::parse_from_str(t, "%Y-%m-%d").ok().map(Some),
    }
}

/// Jours ouvrés du mois de `date_paie` hors de [entrée, sortie], et le
/// diviseur annuel. None si les dates sont illisibles, hors du mois ou
/// inversées ; Some((0, _)) si le contrat couvre tout le mois.
pub fn jours_hors_contrat(f: &ForfaitJours, date_paie: NaiveDate, alsace_moselle: bool) -> Option<(i64, i64)> {
    use super::absence::{compter, jours_payes_forfait, TypeJour};
    let j = f.jours()?;
    let premier = date_paie.with_day(1)?;
    let dernier = (premier + chrono::Months::new(1)).pred_opt()?;
    let entree = date(f.entree.as_deref())?;
    let sortie = date(f.sortie.as_deref())?;
    let dans = |d: NaiveDate| d >= premier && d <= dernier;
    if entree.is_some_and(|d| !dans(d)) || sortie.is_some_and(|d| !dans(d)) { return None; }
    let debut = entree.unwrap_or(premier);
    let fin = sortie.unwrap_or(dernier);
    if fin < debut { return None; }
    let avant = debut.pred_opt().map_or(0, |v| compter(premier, v, TypeJour::Ouvres));
    let apres = fin.succ_opt().map_or(0, |v| compter(v, dernier, TypeJour::Ouvres));
    Some((avant + apres, jours_payes_forfait(j, date_paie.year(), alsace_moselle)))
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

fn jj_mm(iso: &str) -> String {
    NaiveDate::parse_from_str(iso.trim(), "%Y-%m-%d").map_or(iso.to_string(), |d| d.format("%d/%m/%Y").to_string())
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
pub fn appliquer(s: &mut Salarie, date_paie: NaiveDate) {
    let ancien: Decimal = s.elements.iter().filter(|e| e.code == CODE_RACHAT || e.code == CODE_HORS_CONTRAT).map(|e| e.montant).sum();
    s.elements.retain(|e| e.code != CODE_RACHAT && e.code != CODE_HORS_CONTRAT);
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
    let alsace = s.alsace_moselle;
    let hors = f.jours().and(jours_hors_contrat(f, date_paie, alsace));
    f.dates_invalides = f.jours().is_some() && hors.is_none()
        && (f.entree.as_deref().is_some_and(|v| !v.trim().is_empty()) || f.sortie.as_deref().is_some_and(|v| !v.trim().is_empty()));
    f.hors_contrat = None;
    let f = f.clone();
    let base = super::elements::base(s);
    if let Some((n, div)) = hors.filter(|(n, d)| *n > 0 && *d > 0) {
        let montant = (base * dec!(12) * Decimal::from(n) / Decimal::from(div)).round_dp(2).min(base);
        // Base figée avant la retenue : le minimum (SMIC) et le rachat se
        // lisent sur le salaire du mois entier, comme pour une absence.
        if s.salaire_base.is_none() { s.salaire_base = Some(base.to_string()); }
        s.salaire_brut -= montant;
        let mut libelle = String::from("Jours hors contrat (");
        if let Some(e) = f.entree.as_deref().filter(|v| !v.trim().is_empty()) { libelle += &format!("entrée le {}", jj_mm(e)); }
        if let Some(e) = f.sortie.as_deref().filter(|v| !v.trim().is_empty()) {
            if !libelle.ends_with('(') { libelle += ", "; }
            libelle += &format!("sortie le {}", jj_mm(e));
        }
        libelle += &format!(") : {n} jour{} ouvré{} × {} € × 12 ÷ {div}", if n > 1 { "s" } else { "" }, if n > 1 { "s" } else { "" }, fr(base));
        s.elements.push(ElementRemuneration {
            code: CODE_HORS_CONTRAT.into(),
            libelle,
            montant: -montant,
            nature: NatureElement::Autre,
        });
        if let Some(g) = s.forfait_jours.as_mut() {
            g.hors_contrat = Some(HorsContrat { jours: n, diviseur: div, base, montant });
        }
    }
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
            heures_ecartees: false, ..Default::default()
        }
    }

    #[test]
    fn hors_contrat_entree_et_sortie() {
        let mut f = fj("218", "", None, None);
        let d = |s| NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
        // Mars 2026 : 22 jours ouvrés, aucun férié. 2026 : 218 + 25 + 9 fériés
        // en semaine (hors Alsace-Moselle) = 252.
        assert_eq!(jours_hors_contrat(&f, d("2026-03-31"), false), Some((0, 252)));
        f.entree = Some("2026-03-16".into());
        assert_eq!(jours_hors_contrat(&f, d("2026-03-31"), false), Some((10, 252)));
        f.sortie = Some("2026-03-20".into());
        assert_eq!(jours_hors_contrat(&f, d("2026-03-31"), false), Some((17, 252)));
        f.sortie = Some("2026-04-02".into());
        assert_eq!(jours_hors_contrat(&f, d("2026-03-31"), false), None);
        f.entree = Some("2026-03-25".into());
        f.sortie = Some("2026-03-20".into());
        assert_eq!(jours_hors_contrat(&f, d("2026-03-31"), false), None);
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

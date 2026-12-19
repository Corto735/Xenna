// Lot F7 — journée de solidarité (France privé).
//
// Ce que la loi dit (Code du travail, articles lus le 19/12/2026 sur
// code.travail.gouv.fr ; Légifrance refuse le robot) :
// - L3133-7 : une journée supplémentaire de travail NON RÉMUNÉRÉE pour les
//   salariés, et pour l'employeur la contribution de l'article L14-10-4 du
//   CASF (contribution solidarité autonomie, déjà calculée : contributions.rs) ;
// - L3133-8 : le travail accompli durant cette journée ne donne pas lieu à
//   rémunération, dans la limite de 7 h pour les mensualisés, de la valeur
//   d'une journée pour le forfait jours ; à temps partiel, la limite de 7 h est
//   réduite proportionnellement à la durée contractuelle ;
// - L3133-9 : ces heures (7 h ou prorata) ne s'imputent ni sur le contingent
//   d'heures supplémentaires ni sur les heures complémentaires du contrat, et
//   n'ouvrent pas de contrepartie obligatoire en repos ;
// - L3133-10 : le salarié qui a déjà accompli la journée dans l'année (chez un
//   précédent employeur) et en accomplit une autre : heures rémunérées en plus,
//   imputées sur le contingent ou les heures complémentaires, contrepartie en
//   repos ; il peut refuser sans faute ;
// - L3133-11 : modalités fixées par accord ; peut être retenu un jour férié
//   précédemment chômé AUTRE QUE LE 1er MAI. L3133-12 : à défaut d'accord,
//   l'employeur décide après consultation du CSE.
//
// Ce que fait le moteur :
// - heures non payées = min(heures faites ce jour, limite), limite = 7 h ×
//   quotité (plafonnée à 100 %) ;
// - relevé d'heures (F1) ou aménagement (F5) : ces heures sont RETIRÉES de la
//   semaine qui contient le jour, donc ni payées ni décomptées en heures supp.
//   ou compl. ; ce qui dépasse la limite reste dans la semaine, payé comme
//   toute heure. Semaine 1 = semaine civile (lundi-dimanche) contenant le 1er
//   du mois de paie, sauf semaine saisie ;
// - férié travaillé (F2) à la même date : ces heures sont retirées de la
//   majoration (choix de l'utilisateur, lecture de L3133-8 dite par alerte) ;
// - sans relevé : le salaire mensuel ne bouge pas ;
// - une mention sans montant est imprimée au bulletin (choix de l'utilisateur) ;
// - L3133-10 : rien n'est retiré, les heures se paient par le relevé.
//
// Non traité : l'absence le jour de solidarité (aucun texte lu), les salariés
// non mensualisés, la journée fractionnée en heures sur plusieurs jours.

use chrono::{Datelike, Duration, NaiveDate};
use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};

use super::temps_travail::{self, SEMAINES_MAX};
use crate::models::Salarie;

/// Heures non rémunérées d'un temps plein (L3133-8, 1°).
pub const LIMITE: Decimal = dec!(7);

/// Ce que le moteur a fait de la journée (pour les alertes). Interne.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Traitement {
    #[default]
    Aucun,
    DateInvalide,
    PremierMai,
    Forfait,
    Deja,
    Releve,
    Amenagement,
    SansReleve,
    SemaineInconnue,
}

/// Journée de solidarité saisie dans le menu « + ».
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Solidarite {
    /// Date du jour (AAAA-MM-JJ).
    #[serde(default)]
    pub date: String,
    /// Heures travaillées ce jour. Vide = la limite (7 h × quotité).
    #[serde(default)]
    pub heures: Option<String>,
    /// Rang de la semaine dans le relevé (1 = première). Vide = calculé.
    #[serde(default)]
    pub semaine: Option<String>,
    /// Journée déjà accomplie cette année chez un autre employeur (L3133-10).
    #[serde(default)]
    pub deja_accomplie: bool,
    /// Rendu : mention imprimée au bulletin, sans montant.
    #[serde(default, skip_deserializing)]
    pub mention: Option<String>,
    #[serde(skip)]
    pub traitement: Traitement,
    /// Heures non rémunérées retenues. Interne.
    #[serde(skip)]
    pub non_payees: Decimal,
    /// Rang (1 = première) de la semaine d'où les heures sont retirées. Interne.
    #[serde(skip)]
    pub semaine_retenue: usize,
    /// Heures retirées de la majoration du férié travaillé. Interne.
    #[serde(skip)]
    pub ferie_retire: Decimal,
    /// Heures faites au-delà de la limite (payées normalement). Interne.
    #[serde(skip)]
    pub au_dela: Decimal,
    /// Posé par `appliquer` : déjà appliquée (bulletin rejoué). Interne.
    #[serde(skip)]
    pub integre: bool,
}

fn fr(d: Decimal) -> String {
    d.normalize().to_string().replace('.', ",")
}

/// Limite des heures non rémunérées : 7 h, réduite au prorata de la quotité
/// pour un temps partiel (L3133-8).
pub fn limite(etp: f64) -> Decimal {
    let q = Decimal::from_f64((etp / 100.0).clamp(0.0, 1.0)).unwrap_or(Decimal::ONE);
    (LIMITE * q).round_dp(2)
}

impl Solidarite {
    pub fn jour(&self) -> Option<NaiveDate> {
        NaiveDate::parse_from_str(self.date.trim(), "%Y-%m-%d").ok()
    }
    pub fn heures(&self) -> Option<Decimal> {
        self.heures.as_deref().and_then(temps_travail::duree).filter(|h| *h >= Decimal::ZERO)
    }
    /// Rang (1 = première) de la semaine du jour : saisi, sinon la semaine
    /// civile contenant le 1er du mois de paie est la première.
    pub fn rang_semaine(&self, date_paie: NaiveDate) -> Option<usize> {
        if let Some(n) = self.semaine.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
            return n.parse::<usize>().ok().filter(|n| *n >= 1);
        }
        let jour = self.jour()?;
        let premier = date_paie.with_day(1)?;
        let lundi = premier - Duration::days(premier.weekday().num_days_from_monday() as i64);
        let ecart = (jour - lundi).num_days();
        if ecart < 0 { return None; }
        Some(ecart as usize / 7 + 1)
    }
}

/// Retire `h` heures d'une durée saisie ; renvoie ce qui a été retiré.
fn retirer(case: &mut String, h: Decimal) -> Decimal {
    let Some(v) = temps_travail::duree(case).filter(|v| *v > Decimal::ZERO) else { return Decimal::ZERO };
    let r = v.min(h);
    *case = (v - r).round_dp(2).normalize().to_string();
    r
}

/// Applique la journée : heures retirées du relevé (ou de l'aménagement) et de
/// la majoration du férié, mention du bulletin. À appeler avant les fériés, le
/// relevé et l'aménagement.
pub fn appliquer(s: &mut Salarie, date_paie: NaiveDate) {
    let Some(mut j) = s.solidarite.clone() else { return };
    if j.integre { return; }
    j.integre = true;
    j.traitement = traiter(s, &mut j, date_paie);
    s.solidarite = Some(j);
}

fn traiter(s: &mut Salarie, j: &mut Solidarite, date_paie: NaiveDate) -> Traitement {
    let Some(jour) = j.jour() else { return Traitement::DateInvalide };
    let date_fr = jour.format("%d/%m/%Y").to_string();
    if super::feries::est_premier_mai(jour) { return Traitement::PremierMai; }
    if s.forfait_jours.is_some() {
        j.mention = Some(format!("Journée de solidarité du {date_fr} : 1 jour non rémunéré (C. trav. L3133-8)"));
        return Traitement::Forfait;
    }
    if j.deja_accomplie { return Traitement::Deja; }

    let lim = limite(s.etp);
    let faites = j.heures().unwrap_or(lim);
    j.non_payees = faites.min(lim);
    j.au_dela = (faites - lim).max(Decimal::ZERO);
    j.mention = Some(format!("Journée de solidarité du {date_fr} : {} h non rémunérées (C. trav. L3133-8)", fr(j.non_payees)));

    // Lot F2 — férié travaillé le même jour : ces heures ne sont pas majorées.
    if let Some(f) = s.feries_travailles.iter_mut().find(|f| f.date.trim() == j.date.trim()) {
        j.ferie_retire = retirer(&mut f.heures, j.non_payees);
    }

    let rang = j.rang_semaine(date_paie);
    let amenagement = s.amenagement.as_mut().filter(|_| s.etp >= 100.0);
    if let Some(am) = amenagement {
        let Some(r) = rang else { return Traitement::SemaineInconnue };
        let i = if am.annuel() { r - 1 } else { am.premiere_semaine() - 1 + r - 1 };
        let Some(case) = am.semaines.get_mut(i) else { return Traitement::SemaineInconnue };
        if retirer(case, j.non_payees).is_zero() { return Traitement::SemaineInconnue; }
        j.semaine_retenue = r;
        return Traitement::Amenagement;
    }
    let releve_vide = s.releve_heures.as_ref()
        .map_or(true, |r| r.semaines.iter().all(|w| w.trim().is_empty()));
    if releve_vide { return Traitement::SansReleve; }
    let Some(r) = rang.filter(|r| *r <= SEMAINES_MAX) else { return Traitement::SemaineInconnue };
    let releve = s.releve_heures.as_mut().expect("relevé non vide");
    let Some(case) = releve.semaines.get_mut(r - 1) else { return Traitement::SemaineInconnue };
    if retirer(case, j.non_payees).is_zero() { return Traitement::SemaineInconnue; }
    j.semaine_retenue = r;
    Traitement::Releve
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(a: i32, m: u32, j: u32) -> NaiveDate { NaiveDate::from_ymd_opt(a, m, j).unwrap() }

    #[test]
    fn limite_au_prorata() {
        assert_eq!(limite(100.0), dec!(7));
        assert_eq!(limite(80.0), dec!(5.6));
        assert_eq!(limite(50.0), dec!(3.5));
        assert_eq!(limite(120.0), dec!(7));
    }

    #[test]
    fn rang_de_la_semaine() {
        // Mai 2026 : le 1er est un vendredi ; semaine 1 = 27/04 au 03/05.
        let j = Solidarite { date: "2026-05-25".into(), ..Default::default() };
        assert_eq!(j.rang_semaine(d(2026, 5, 31)), Some(5));
        let j = Solidarite { date: "2026-05-03".into(), ..Default::default() };
        assert_eq!(j.rang_semaine(d(2026, 5, 31)), Some(1));
        let j = Solidarite { date: "2026-05-25".into(), semaine: Some("2".into()), ..Default::default() };
        assert_eq!(j.rang_semaine(d(2026, 5, 31)), Some(2));
    }

    #[test]
    fn retrait_borne() {
        let mut c = String::from("42h");
        assert_eq!(retirer(&mut c, dec!(7)), dec!(7));
        assert_eq!(c, "35");
        let mut c = String::from("3,5");
        assert_eq!(retirer(&mut c, dec!(7)), dec!(3.5));
        assert_eq!(c, "0");
        let mut c = String::new();
        assert_eq!(retirer(&mut c, dec!(7)), Decimal::ZERO);
    }
}

//! Les sommes de la rupture : salaire du dernier mois (ou indemnité
//! compensatrice de préavis), congés non pris, indemnité de fin de contrat ou
//! de rupture et sa ventilation sociale et fiscale, puis le net par le moteur.
//!
//! Le simulateur ne connaît d'un salarié de Gaabrielle que son taux horaire, sa
//! quotité, ses dates d'embauche et de naissance. Tout ce qui en découle est
//! calculé ici ; tout ce qui n'en découle pas est une HYPOTHÈSE, écrite en
//! toutes lettres dans `hypotheses` et imprimée sur le reçu (salaire constant,
//! congés de la période précédente soldés, pas de convention collective). Les
//! cas que ces hypothèses ne couvrent pas honnêtement sont REFUSÉS plutôt que
//! chiffrés de travers.
//!
//! Textes (vérifiés sur code.travail.gouv.fr, version Légifrance affichée) :
//! - indemnité légale de licenciement : L1234-9 (8 mois d'ancienneté), R1234-1
//!   (année incomplète au prorata des mois complets), R1234-2 (1/4 de mois par
//!   année jusqu'à dix ans, 1/3 à partir de dix ans), R1234-4 (salaire de
//!   référence) ;
//! - préavis de licenciement : L1234-1 ;
//! - congés : L3141-24 (1/10e ou maintien), L3141-28 (indemnité compensatrice) ;
//! - jours fériés : L3133-1 (mis à jour le 10/08/2016) ;
//! - CDD : L1242-8-1 (18 mois au plus, renouvellements compris, hors accord de
//!   branche et cas à 9 ou 24 mois), L1243-8 (indemnité de fin de contrat :
//!   10 % de la rémunération totale brute, « complément de salaire »),
//!   L1243-10 (cas où elle n'est pas due) ;
//! - mise à la retraite : L1237-5 (interrogation écrite du salarié chaque
//!   année jusqu'à son 69e anniversaire) ; départ volontaire : L1237-9.
//!
//! Fiches service-public.gouv.fr (lues le 18/12/2026) :
//! - F987 (vérifiée le 20/11/2026) et F31539 (09/12/2026) : exonérations des
//!   indemnités de licenciement et de rupture conventionnelle — impôt :
//!   montant légal ou conventionnel en totalité, au-delà le plus élevé de deux
//!   fois la rémunération brute de l'année précédente et de la moitié de
//!   l'indemnité, dans la limite de 288 360 € en 2026 (6 PASS) ; cotisations :
//!   part exonérée d'impôt dans la limite de 96 120 € (2 PASS), tout soumis
//!   au-delà de 480 600 € (10 PASS) ; CSG/CRDS : exonérée dans la plus petite
//!   des deux limites (montant légal ou conventionnel, part exonérée de
//!   cotisations). Contribution patronale de 40 % sur la part de l'indemnité
//!   de rupture conventionnelle exonérée de cotisations (F31539) ;
//! - F19030 (07/12/2026) : salarié pouvant bénéficier d'une pension de
//!   retraite, indemnité de rupture conventionnelle imposable dès le 1er euro ;
//! - F13965 (01/01/2026) : départ volontaire (barème 1/2, 1, 1 1/2, 2 mois à
//!   10, 15, 20, 30 ans ; soumise à cotisations, CSG/CRDS et impôt) ; mise à la
//!   retraite (1/4 puis 1/3 de mois par année ; part au-delà de 96 120 €
//!   soumise à CSG/CRDS « sans abattement de 1,75 % » ; plafond d'impôt donné
//!   pour 2024 : 235 500 €) ; F13966 (17/11/2025) : préavis comme un
//!   licenciement, mise à la retraite d'office à 70 ans ;
//! - F24660 (09/09/2025) : indemnité compensatrice de préavis égale au salaire
//!   qu'aurait perçu le salarié, congés payés compris, soumise aux cotisations
//!   et à l'impôt comme le salaire ;
//! - F24661 (23/01/2026) : indemnité de précarité dans l'assiette du 1/10e.
//!
//! NON RELU (BOSS, Urssaf et Légifrance inaccessibles) : prorata du plafond de
//! la sécurité sociale pour une sortie en cours de mois, régime social de
//! l'indemnité de précarité, date d'effet du taux de 40 %, abattement de CSG
//! sur les indemnités de licenciement et de rupture conventionnelle.

use chrono::{Datelike, Months, NaiveDate};
use rust_decimal::{Decimal, RoundingStrategy};
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};

use crate::calculs::bulletin::generer_bulletin;
use crate::db::ContextPaie;
use crate::models::Salarie;

/// Durée mensuelle d'un temps plein : 35 h × 52 / 12.
const HEURES_MOIS: Decimal = dec!(151.67);
/// Valorisation forfaitaire d'un jour ouvrable de congé (méthode du maintien).
const JOURS_OUVRABLES_MOIS: Decimal = dec!(26);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Motif {
    /// Licenciement pour motif personnel, hors faute grave ou lourde.
    Licenciement,
    /// Rupture conventionnelle homologuée.
    RuptureConventionnelle,
    /// Démission, préavis effectué.
    Demission,
    /// Contrat à durée déterminée arrivé à son terme.
    FinCdd,
    /// Départ volontaire à la retraite.
    DepartRetraite,
    /// Mise à la retraite par l'employeur.
    MiseRetraite,
}

impl Motif {
    pub fn libelle(self) -> &'static str {
        match self {
            Motif::Licenciement => "Licenciement pour motif personnel (hors faute grave ou lourde)",
            Motif::RuptureConventionnelle => "Rupture conventionnelle homologuée",
            Motif::Demission => "Démission",
            Motif::FinCdd => "Fin de contrat à durée déterminée, à son terme",
            Motif::DepartRetraite => "Départ volontaire à la retraite",
            Motif::MiseRetraite => "Mise à la retraite par l'employeur",
        }
    }
    /// La rupture ouvre-t-elle, en principe, droit à l'assurance chômage, donc
    /// à la portabilité ? (service-public.gouv.fr F20744 : licenciement sauf
    /// faute lourde, rupture conventionnelle homologuée, fin de CDD, démission
    /// légitime.) Un départ à la retraite n'est pas dans la liste.
    pub fn ouvre_portabilite(self) -> bool {
        matches!(self, Motif::Licenciement | Motif::RuptureConventionnelle | Motif::FinCdd)
    }
    /// Le préavis est celui du licenciement (L1234-1) : licenciement, et
    /// départ ou mise à la retraite (service-public F13965, F13966).
    fn preavis_de_licenciement(self) -> bool {
        matches!(self, Motif::Licenciement | Motif::DepartRetraite | Motif::MiseRetraite)
    }
}

/// Le préavis a-t-il été exécuté ?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Preavis {
    #[default]
    Effectue,
    /// Dispense d'exécution à l'initiative de l'employeur : indemnité
    /// compensatrice (service-public F24660).
    NonEffectue,
}

/// Méthode de prorata d'un mois incomplet (entrée ou sortie en cours de mois),
/// au choix de l'écran : aucun texte lu ne l'impose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Prorata {
    /// Tous les jours du mois.
    #[default]
    Calendaires,
    /// Du lundi au vendredi, hors jours fériés (L3133-1).
    Ouvres,
    /// Du lundi au samedi, hors jours fériés (L3133-1).
    Ouvrables,
}

impl Prorata {
    pub fn nom(self) -> &'static str {
        match self {
            Prorata::Calendaires => "calendaires",
            Prorata::Ouvres => "ouvrés",
            Prorata::Ouvrables => "ouvrables",
        }
    }
}

/// Les choix de l'écran du −1, au-delà du motif et de la date.
#[derive(Debug, Clone, Default)]
pub struct Options {
    pub preavis: Preavis,
    pub prorata: Prorata,
    /// Indemnité de rupture effectivement versée, si elle dépasse le minimum
    /// légal (indemnité négociée ou conventionnelle).
    pub indemnite_versee: Option<Decimal>,
    /// Montant annuel du 13e mois, s'il est dû au prorata en cas de départ
    /// (convention, contrat ou usage : la loi ne le prévoit pas).
    pub treizieme: Option<Decimal>,
    /// Jours du forfait annuel si le salarié est au forfait jours : un mois
    /// incomplet perd alors ses jours ouvrés hors contrat au salaire
    /// journalier du forfait (choix de l'utilisateur, L3121-64).
    pub forfait_jours: Option<u32>,
}

/// Forfait jours du −1 : jours du forfait et retenue du dernier mois.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct ForfaitSortie {
    pub jours: u32,
    pub hors_contrat: i64,
    pub diviseur: i64,
}

/// 13e mois au prorata des jours calendaires de présence dans l'année civile
/// de la sortie (choix de l'utilisateur, la loi étant muette).
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Treizieme {
    pub annuel: Decimal,
    pub debut: NaiveDate,
    pub jours: u32,
    pub jours_annee: u32,
    pub montant: Decimal,
}

/// Le salarié tel que Gaabrielle le décrit (`GAAB_EMPLOYES`).
#[derive(Debug, Clone, Deserialize)]
pub struct SalarieGaab {
    pub mat: String,
    pub nom: String,
    pub prenom: String,
    /// "H" ou "F".
    pub sexe: String,
    pub naissance: String,
    pub embauche: String,
    pub poste: String,
    /// Taux horaire brut.
    #[serde(with = "rust_decimal::serde::str")]
    pub bh: Decimal,
    /// Quotité, en % (100 = temps plein).
    pub etp: f64,
    pub cadre: bool,
}

impl SalarieGaab {
    pub fn femme(&self) -> bool {
        self.sexe.eq_ignore_ascii_case("F")
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Conges {
    pub debut_periode: NaiveDate,
    /// Jours ouvrables acquis sur la période en cours, arrondis à l'entier supérieur.
    pub jours: u32,
    pub brut_periode: Decimal,
    pub dixieme: Decimal,
    pub maintien: Decimal,
    pub indemnite: Decimal,
}

#[derive(Debug, Clone, Serialize)]
pub struct Indemnite {
    pub libelle: String,
    /// Montant versé.
    pub montant: Decimal,
    /// Minimum légal.
    pub legal: Decimal,
    /// Formule du minimum légal, en clair.
    pub formule: String,
    /// Entièrement soumise : cotisations, CSG/CRDS sans abattement, impôt
    /// (départ volontaire à la retraite, rupture conventionnelle d'un salarié
    /// pouvant bénéficier d'une pension).
    pub soumise: bool,
    /// Part exonérée d'impôt sur le revenu.
    pub exoneree_impot: Decimal,
    /// Part exonérée de cotisations (incluse dans la précédente).
    pub exoneree_cotisations: Decimal,
    /// Part exonérée de CSG/CRDS (incluse dans la précédente).
    pub exoneree_csg: Decimal,
    /// Contribution patronale spécifique (rupture conventionnelle) : taux et montant.
    pub contribution_patronale: Option<(Decimal, Decimal)>,
}

impl Indemnite {
    /// Part soumise à cotisations, donc au brut du bulletin.
    pub fn soumise_cotisations(&self) -> Decimal {
        self.montant - self.exoneree_cotisations
    }
    /// Part exonérée de cotisations mais soumise à la CSG/CRDS.
    pub fn csg_seule(&self) -> Decimal {
        self.exoneree_cotisations - self.exoneree_csg
    }
    /// Part imposable.
    pub fn imposable(&self) -> Decimal {
        self.montant - self.exoneree_impot
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Solde {
    pub sortie: NaiveDate,
    pub embauche: NaiveDate,
    pub brut_mensuel: Decimal,
    /// Ancienneté à la date de sortie : mois complets, puis jours restants.
    pub anciennete_mois: u32,
    pub anciennete_jours: u32,
    /// Salaire du dernier mois, ou indemnité compensatrice de préavis si
    /// `preavis_compense`.
    pub salaire_mois: Decimal,
    pub preavis_compense: bool,
    /// Jours de présence et jours du mois, comptés selon `prorata`.
    pub jours_presence_mois: u32,
    pub jours_mois: u32,
    pub prorata: Prorata,
    /// Indemnité de fin de CDD (précarité) et la rémunération dont elle est le dixième.
    pub precarite: Option<(Decimal, Decimal)>,
    pub treizieme: Option<Treizieme>,
    pub forfait: Option<ForfaitSortie>,
    pub conges: Conges,
    pub indemnite: Option<Indemnite>,
    pub preavis: String,
    pub brut_total: Decimal,
    /// Cotisations et contributions salariales de la part soumise.
    pub retenues: Decimal,
    pub net_avant_impot: Decimal,
    /// Taux du prélèvement à la source tel que le moteur le rend, et montant.
    pub pas_taux: Decimal,
    pub pas_montant: Decimal,
    pub pas_personnalise: bool,
    pub net_paye: Decimal,
    /// Durée maximale de la portabilité, en mois (au plus 12) ; None si la
    /// rupture ne l'ouvre pas en principe.
    pub portabilite_mois: Option<u32>,
    pub hypotheses: Vec<String>,
}

fn arrondi(d: Decimal) -> Decimal {
    d.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

fn date(iso: &str, quoi: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(iso, "%Y-%m-%d").map_err(|_| format!("{quoi} invalide : « {iso} »."))
}

/// Mois complets de `debut` (inclus) à `fin` (exclue), puis jours restants.
pub fn duree(debut: NaiveDate, fin: NaiveDate) -> (u32, u32) {
    let mut m = 0u32;
    while debut.checked_add_months(Months::new(m + 1)).is_some_and(|d| d <= fin) {
        m += 1;
    }
    let reste = debut.checked_add_months(Months::new(m)).map_or(0, |d| (fin - d).num_days().max(0) as u32);
    (m, reste)
}

fn jours_du_mois(d: NaiveDate) -> u32 {
    let premier = d.with_day(1).expect("le 1er existe");
    let suivant = premier.checked_add_months(Months::new(1)).expect("mois suivant");
    (suivant - premier).num_days() as u32
}

fn age(naissance: NaiveDate, au: NaiveDate) -> i32 {
    let mut a = au.year() - naissance.year();
    if (au.month(), au.day()) < (naissance.month(), naissance.day()) {
        a -= 1;
    }
    a
}

/// Dimanche de Pâques (calendrier grégorien, algorithme de Meeus, Jones et
/// Butcher) : il fixe le lundi de Pâques, l'Ascension et le lundi de Pentecôte.
pub fn paques(an: i32) -> NaiveDate {
    let a = an % 19;
    let b = an / 100;
    let c = an % 100;
    let (d, e) = (b / 4, b % 4);
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let (i, k) = (c / 4, c % 4);
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let mois = (h + l - 7 * m + 114) / 31;
    let jour = (h + l - 7 * m + 114) % 31 + 1;
    NaiveDate::from_ymd_opt(an, mois as u32, jour as u32).expect("date de Pâques")
}

/// Fête légale de l'article L3133-1 du code du travail (onze jours ; les
/// deux jours propres à l'Alsace-Moselle ne sont pas modélisés).
pub fn ferie(d: NaiveDate) -> bool {
    let fixes = [(1, 1), (5, 1), (5, 8), (7, 14), (8, 15), (11, 1), (11, 11), (12, 25)];
    if fixes.contains(&(d.month(), d.day())) {
        return true;
    }
    let p = paques(d.year());
    [1, 39, 50].iter().any(|&n| p + chrono::Duration::days(n) == d)
}

/// Le jour compte-t-il dans la méthode de prorata ?
fn compte(d: NaiveDate, methode: Prorata) -> bool {
    use chrono::Weekday::{Sat, Sun};
    match methode {
        Prorata::Calendaires => true,
        Prorata::Ouvres => !matches!(d.weekday(), Sat | Sun) && !ferie(d),
        Prorata::Ouvrables => d.weekday() != Sun && !ferie(d),
    }
}

/// Jours de `debut` à `fin` inclus, comptés selon la méthode.
pub fn jours(debut: NaiveDate, fin: NaiveDate, methode: Prorata) -> u32 {
    debut.iter_days().take_while(|d| *d <= fin).filter(|d| compte(*d, methode)).count() as u32
}

/// Brut dû de `debut` à `fin` inclus, salaire mensuel constant ; un mois
/// incomplet au prorata des jours de présence sur les jours du mois, comptés
/// selon la méthode.
fn brut_sur(debut: NaiveDate, fin: NaiveDate, mensuel: Decimal, methode: Prorata) -> Decimal {
    let mut total = Decimal::ZERO;
    let mut cur = debut;
    while cur <= fin {
        let n = jours_du_mois(cur);
        let premier = cur.with_day(1).expect("1er");
        let fin_mois = cur.with_day(n).expect("dernier jour");
        let jusqu = fin_mois.min(fin);
        total += if cur == premier && jusqu == fin_mois {
            mensuel
        } else {
            let du_mois = jours(premier, fin_mois, methode);
            if du_mois == 0 { Decimal::ZERO } else {
                mensuel * Decimal::from(jours(cur, jusqu, methode)) / Decimal::from(du_mois)
            }
        };
        cur = jusqu.succ_opt().expect("lendemain");
    }
    total
}

/// Jours ouvrés du mois de `cur` hors de [cur, jusqu], et diviseur annuel du
/// forfait : (jours du forfait + 25 + fériés en semaine), comme l'absence du
/// bulletin mensuel (crate::calculs::absence::jours_payes_forfait).
fn hors_contrat_forfait(cur: NaiveDate, jusqu: NaiveDate, jours_forfait: u32) -> (i64, i64) {
    use crate::calculs::absence::{compter, jours_payes_forfait, TypeJour};
    let premier = cur.with_day(1).expect("1er");
    let fin_mois = cur.with_day(jours_du_mois(cur)).expect("dernier jour");
    let avant = cur.pred_opt().filter(|d| *d >= premier).map_or(0, |d| compter(premier, d, TypeJour::Ouvres));
    let apres = jusqu.succ_opt().filter(|d| *d <= fin_mois).map_or(0, |d| compter(d, fin_mois, TypeJour::Ouvres));
    (avant + apres, jours_payes_forfait(jours_forfait, cur.year(), false))
}

/// Brut de la période en forfait jours : mois entiers au salaire mensuel,
/// mois incomplets moins leurs jours ouvrés hors contrat × salaire × 12 ÷
/// diviseur du forfait.
fn brut_sur_forfait(debut: NaiveDate, fin: NaiveDate, mensuel: Decimal, jours_forfait: u32) -> Decimal {
    let mut total = Decimal::ZERO;
    let mut cur = debut;
    while cur <= fin {
        let fin_mois = cur.with_day(jours_du_mois(cur)).expect("dernier jour");
        let jusqu = fin_mois.min(fin);
        let (hors, div) = hors_contrat_forfait(cur, jusqu, jours_forfait);
        let retenue = if div > 0 { arrondi(mensuel * dec!(12) * Decimal::from(hors) / Decimal::from(div)) } else { Decimal::ZERO };
        total += (mensuel - retenue).max(Decimal::ZERO);
        cur = jusqu.succ_opt().expect("lendemain");
    }
    total
}

/// Durée du préavis de licenciement en mois (L1234-1), appréciée sur
/// l'ancienneté à la notification : la sortie moins la durée du préavis.
/// None sous six mois d'ancienneté (convention collective ou usages).
fn duree_preavis(embauche: NaiveDate, sortie: NaiveDate) -> Option<u32> {
    let lendemain = sortie.succ_opt().expect("lendemain");
    let anc_a = |mois_preavis: u32| {
        let notif = lendemain.checked_sub_months(Months::new(mois_preavis)).unwrap_or(embauche);
        duree(embauche, notif).0
    };
    if anc_a(2) >= 24 {
        Some(2)
    } else if anc_a(1) >= 6 {
        Some(1)
    } else {
        None
    }
}

fn texte_preavis(mois: Option<u32>, preavis: Preavis) -> String {
    let base = match mois {
        Some(2) => "2 mois (ancienneté d'au moins deux ans, art. L1234-1 du code du travail)",
        Some(_) => "1 mois (ancienneté de six mois à moins de deux ans, art. L1234-1 du code du travail)",
        None => "durée fixée par la convention collective ou les usages (ancienneté de moins de six mois, art. L1234-1) : non modélisée",
    };
    match (mois, preavis) {
        (Some(_), Preavis::NonEffectue) => format!("{base}, non effectué à la demande de l'employeur : indemnité compensatrice"),
        (Some(_), Preavis::Effectue) => format!("{base}, effectué"),
        (None, _) => base.into(),
    }
}

/// Exonérations d'une indemnité de rupture (F987, F31539, F13965) : rend les
/// parts exonérées d'impôt, de cotisations et de CSG/CRDS, emboîtées.
/// `plafond_impot` : multiple du PASS qui borne l'exonération d'impôt au-delà
/// du montant légal (6 pour le licenciement et la rupture conventionnelle).
pub fn ventiler(montant: Decimal, legal: Decimal, annuelle: Decimal, pass: Decimal, plafond_impot: u32)
    -> (Decimal, Decimal, Decimal) {
    let au_dela = (annuelle * dec!(2)).max(montant / dec!(2)).min(pass * Decimal::from(plafond_impot));
    let impot = arrondi(legal.max(au_dela).min(montant));
    if montant > pass * dec!(10) {
        return (impot, Decimal::ZERO, Decimal::ZERO);
    }
    let cotisations = impot.min(pass * dec!(2));
    let csg = legal.min(cotisations);
    (impot, cotisations, csg)
}

/// « 1 an et 3 mois » à partir d'un nombre de mois.
fn annees(m: u32) -> String {
    let (a, r) = (m / 12, m % 12);
    match (a, r) {
        (0, r) => format!("{r} mois"),
        (a, 0) => format!("{a} an{}", if a > 1 { "s" } else { "" }),
        (a, r) => format!("{a} an{} et {r} mois", if a > 1 { "s" } else { "" }),
    }
}

pub fn calculer(s: &SalarieGaab, motif: Motif, sortie_iso: &str, opt: &Options, ctx: &ContextPaie)
    -> Result<Solde, String> {
    let sortie = date(sortie_iso, "Date de sortie")?;
    let embauche = date(&s.embauche, "Date d'embauche")?;
    let naissance = date(&s.naissance, "Date de naissance")?;
    if sortie < embauche {
        return Err("La date de sortie précède la date d'embauche.".into());
    }
    if s.bh <= Decimal::ZERO || s.bh > dec!(10000) {
        return Err("Taux horaire hors limites.".into());
    }
    if !(1.0..=100.0).contains(&s.etp) {
        return Err("Quotité hors limites.".into());
    }
    let methode = opt.prorata;
    if let Some(j) = opt.forfait_jours {
        if !(1..=crate::calculs::forfait_jours::JOURS_MAX).contains(&j) {
            return Err("Forfait jours : de 1 à 218 jours par an (art. L3121-64).".into());
        }
    }
    let brut_periode_de = |debut: NaiveDate, fin: NaiveDate, mensuel: Decimal| match opt.forfait_jours {
        Some(j) => brut_sur_forfait(debut, fin, mensuel, j),
        None => brut_sur(debut, fin, mensuel, methode),
    };

    let etp = Decimal::try_from(s.etp).map_err(|_| "Quotité invalide.")?;
    let mensuel = arrondi(s.bh * HEURES_MOIS * etp / dec!(100));
    let lendemain = sortie.succ_opt().expect("lendemain");
    let (anc_mois, anc_jours) = duree(embauche, lendemain);
    let age_sortie = age(naissance, sortie);
    let pass = ctx.pmss * dec!(12);

    let mut hypotheses = vec![
        format!(
            "Salaire constant : {} € brut par mois (taux horaire × 151,67 h × quotité), sans prime ni heure supplémentaire ; c'est aussi le salaire de référence des indemnités et la rémunération de l'année précédente (12 mois).",
            super::document::euros(mensuel)
        ),
        "Aucune convention collective : seules les règles légales s'appliquent.".into(),
        "Congés de la période de référence précédente réputés soldés ; aucun congé pris sur la période en cours.".into(),
        "Complémentaire santé et prévoyance non modélisées : aucune retenue à ce titre.".into(),
    ];

    // ── Préavis ─────────────────────────────────────────────────────────────
    let mois_preavis = duree_preavis(embauche, sortie);
    let preavis = match motif {
        m if m.preavis_de_licenciement() => {
            if opt.preavis == Preavis::NonEffectue && mois_preavis.is_none() {
                return Err("Préavis non effectué : sous six mois d'ancienneté, sa durée relève de la convention collective ou des usages (art. L1234-1), non modélisée.".into());
            }
            texte_preavis(mois_preavis, opt.preavis)
        }
        Motif::Demission => {
            if opt.preavis == Preavis::NonEffectue {
                return Err("Préavis de démission non effectué : sa durée relève de la loi, de la convention collective ou des usages (art. L1237-1), non modélisée.".into());
            }
            "durée fixée par la loi, la convention collective ou les usages (art. L1237-1), effectué".into()
        }
        Motif::RuptureConventionnelle | Motif::FinCdd => {
            if opt.preavis == Preavis::NonEffectue {
                return Err("Préavis : sans objet pour une rupture conventionnelle ou une fin de CDD.".into());
            }
            if motif == Motif::FinCdd { "sans objet (contrat arrivé à son terme)".into() } else { "sans objet (rupture conventionnelle)".into() }
        }
        _ => unreachable!(),
    };
    let preavis_compense = opt.preavis == Preavis::NonEffectue;
    if preavis_compense {
        hypotheses.push("Dispense de préavis à l'initiative de l'employeur : le dernier mois est payé en indemnité compensatrice, égale au salaire qu'aurait perçu le salarié, congés payés compris, soumise aux cotisations et à l'impôt comme le salaire (service-public F24660). Les mois de préavis antérieurs, versés à leur échéance, ne figurent pas sur ce reçu.".into());
    }

    // ── Salaire du dernier mois ─────────────────────────────────────────────
    let debut_mois = sortie.with_day(1).expect("1er").max(embauche);
    let fin_mois = sortie.with_day(jours_du_mois(sortie)).expect("dernier jour");
    let jours_mois = jours(sortie.with_day(1).expect("1er"), fin_mois, methode);
    let jours_presence_mois = jours(debut_mois, sortie, methode);
    let salaire_mois = arrondi(brut_periode_de(debut_mois, sortie, mensuel));
    let forfait = opt.forfait_jours.map(|j| {
        let (hors_contrat, diviseur) = hors_contrat_forfait(debut_mois, sortie, j);
        ForfaitSortie { jours: j, hors_contrat, diviseur }
    });
    if let Some(f) = forfait {
        hypotheses.push(format!(
            "Forfait annuel de {} jours. Mois incomplet : les jours ouvrés du mois hors contrat sont retenus au salaire journalier du forfait, salaire × 12 ÷ {} (jours du forfait + 25 jours de congés + fériés tombant en semaine) ; même règle pour les mois incomplets des périodes de référence. La loi ne fixe pas ce décompte, l'accord collectif le fait (art. L3121-64) : méthode choisie à l'écran. Pas de régularisation sur les jours réellement travaillés dans l'année.",
            f.jours, f.diviseur
        ));
        if debut_mois != sortie.with_day(1).expect("1er") || sortie != fin_mois {
            hypotheses.push("Plafond de la sécurité sociale du dernier mois NON réduit pour la sortie en cours de mois : la règle de prorata (BOSS) n'a pas pu être relue.".into());
        }
    } else if debut_mois != sortie.with_day(1).expect("1er") || sortie != fin_mois {
        hypotheses.push(format!(
            "Mois incomplet payé au prorata des jours {} de présence sur ceux du mois{} : méthode choisie à l'écran, aucune n'est imposée par un texte lu.",
            methode.nom(),
            match methode {
                Prorata::Calendaires => "",
                Prorata::Ouvres => " (lundi au vendredi, hors fêtes légales de l'article L3133-1)",
                Prorata::Ouvrables => " (lundi au samedi, hors fêtes légales de l'article L3133-1)",
            }
        ));
        hypotheses.push("Plafond de la sécurité sociale du dernier mois NON réduit pour la sortie en cours de mois : la règle de prorata (BOSS) n'a pas pu être relue.".into());
    }
    if debut_mois != sortie.with_day(1).expect("1er") || sortie != fin_mois {
        hypotheses.push(format!(
            "Réduction générale du dernier mois : SMIC de référence multiplié par le salaire dû au titre du mois sur celui du mois entier, indemnités de rupture, congés payés, précarité et 13e mois exclus de ce rapport (BOSS, réduction générale dégressive unique, §710 et §720){}.",
            if preavis_compense { " ; l'indemnité compensatrice de préavis y est traitée comme le salaire du mois, le BOSS ne la citant pas parmi les indemnités exclues" } else { "" }
        ));
    }

    // ── 13e mois au prorata ─────────────────────────────────────────────────
    // Aucune règle légale : le prorata et sa méthode relèvent de la
    // convention, du contrat ou de l'usage. Méthode choisie par l'utilisateur :
    // jours calendaires de présence dans l'année civile ÷ jours de l'année.
    let treizieme = opt.treizieme.filter(|a| *a > Decimal::ZERO).map(|annuel| {
        let debut = NaiveDate::from_ymd_opt(sortie.year(), 1, 1).expect("1er janvier").max(embauche);
        let jours = (sortie - debut).num_days() as u32 + 1;
        let jours_annee = if NaiveDate::from_ymd_opt(sortie.year(), 2, 29).is_some() { 366 } else { 365 };
        let montant = arrondi(annuel * Decimal::from(jours) / Decimal::from(jours_annee));
        Treizieme { annuel, debut, jours, jours_annee, montant }
    });
    if treizieme.is_some() {
        hypotheses.push("13e mois au prorata des jours calendaires de présence dans l'année civile de la sortie, sur les jours de l'année : la loi ne prévoit rien, le droit au prorata et sa méthode relèvent de la convention collective, du contrat ou de l'usage (méthode choisie à l'écran). 13e mois réputé couvrir l'année civile et non encore versé ; soumis comme du salaire ; exclu de l'assiette du 1/10e des congés, comme dans le bulletin du mois.".into());
    }
    let treizieme_montant = treizieme.map_or(Decimal::ZERO, |t| t.montant);

    // ── Indemnité de fin de CDD (précarité) ─────────────────────────────────
    let precarite = if motif == Motif::FinCdd {
        let (m, j) = duree(embauche, lendemain);
        if m > 18 || (m == 18 && j > 0) {
            return Err("Fin de CDD : la durée totale d'un CDD ne peut excéder 18 mois, renouvellements compris, hors accord de branche et cas à 9 ou 24 mois (art. L1242-8-1). Choisissez un salarié embauché depuis moins de 18 mois (+1).".into());
        }
        let remuneration = arrondi(brut_periode_de(embauche, sortie, mensuel)) + treizieme_montant;
        if treizieme.is_some() {
            hypotheses.push("Assiette de la précarité : le 13e mois proratisé y entre (rémunération brute totale, art. L1243-8) ; un 13e mois versé une année précédente du contrat n'y est pas compté.".into());
        }
        hypotheses.push("Indemnité de fin de contrat au taux légal de 10 % (art. L1243-8) : aucun des cas de l'article L1243-10 où elle n'est pas due, pas de convention collective qui la limite à 6 % (service-public F40). Complément de salaire figurant sur le bulletin (L1243-8), elle est traitée comme du salaire ; son régime social et fiscal n'a pas pu être relu.".into());
        Some((arrondi(remuneration / dec!(10)), remuneration))
    } else {
        None
    };

    // ── Congés payés de la période en cours (1er juin → sortie) ────────────
    let annee_debut = if sortie.month() >= 6 { sortie.year() } else { sortie.year() - 1 };
    let debut_periode = NaiveDate::from_ymd_opt(annee_debut, 6, 1).expect("1er juin").max(embauche);
    let (mois_cp, reste_cp) = duree(debut_periode, lendemain);
    // 2,5 jours ouvrables par mois ; un reste de quatre semaines vaut un mois ;
    // fraction portée à l'entier supérieur ; 30 jours au plus.
    let mois_retenus = mois_cp + u32::from(reste_cp >= 28);
    let jours_cp = ((Decimal::from(mois_retenus) * dec!(2.5)).ceil().to_string().parse::<u32>().unwrap_or(0)).min(30);
    let brut_periode = arrondi(brut_periode_de(debut_periode, sortie, mensuel));
    // Précarité dans l'assiette du 1/10e (F24661) : la part afférente à la
    // période, soit le dixième de son brut.
    let precarite_periode = if precarite.is_some() { arrondi(brut_periode / dec!(10)) } else { Decimal::ZERO };
    let dixieme = arrondi((brut_periode + precarite_periode) / dec!(10));
    let maintien = arrondi(mensuel / JOURS_OUVRABLES_MOIS * Decimal::from(jours_cp));
    let conges = Conges {
        debut_periode,
        jours: jours_cp,
        brut_periode: brut_periode + precarite_periode,
        dixieme,
        maintien,
        indemnite: dixieme.max(maintien),
    };
    hypotheses.push(
        "Maintien de salaire des congés valorisé au forfait de 1/26e du salaire mensuel par jour ouvrable ; le plus favorable du 1/10e et du maintien est retenu (art. L3141-24).".into(),
    );
    if precarite.is_some() {
        hypotheses.push("Assiette du 1/10e : brut de la période augmenté de l'indemnité de précarité qui s'y rapporte (service-public F24661).".into());
    }

    // ── Indemnité de rupture ────────────────────────────────────────────────
    // Barème légal du licenciement (R1234-2), repris par la rupture
    // conventionnelle (F19030) et la mise à la retraite (F13965).
    let quart_tiers = || {
        let jusqu_a_dix = anc_mois.min(120);
        let au_dela = anc_mois.saturating_sub(120);
        let montant = arrondi(mensuel * (Decimal::from(jusqu_a_dix) / dec!(48) + Decimal::from(au_dela) / dec!(36)));
        let mut f = format!("{} € × 1/4 × {}", super::document::euros(mensuel), annees(jusqu_a_dix));
        if au_dela > 0 {
            f.push_str(&format!(" + {} € × 1/3 × {}", super::document::euros(mensuel), annees(au_dela)));
        }
        f.push_str(&format!(" (ancienneté de {} à la sortie, en mois complets : art. R1234-1 et R1234-2)", annees(anc_mois)));
        (montant, f)
    };
    // Départ volontaire (F13965) : 1/2, 1, 1 1/2 ou 2 mois selon l'ancienneté.
    let depart_volontaire = || {
        let ans = anc_mois / 12;
        let (mois, fraction, palier) = match ans {
            0..=9 => (Decimal::ZERO, "0", "moins de 10 ans d'ancienneté : pas d'indemnité légale"),
            10..=14 => (dec!(0.5), "1/2", "1/2 mois de 10 à moins de 15 ans d'ancienneté"),
            15..=19 => (Decimal::ONE, "1", "1 mois de 15 à moins de 20 ans d'ancienneté"),
            20..=29 => (dec!(1.5), "1 1/2", "1 mois et demi de 20 à moins de 30 ans d'ancienneté"),
            _ => (dec!(2), "2", "2 mois à partir de 30 ans d'ancienneté"),
        };
        (arrondi(mensuel * mois), format!("{} € × {fraction} ({palier}, service-public F13965)", super::document::euros(mensuel)))
    };

    let versee = opt.indemnite_versee;
    if versee.is_some() && matches!(motif, Motif::Demission | Motif::FinCdd) {
        return Err("Indemnité de rupture : sans objet pour une démission ou une fin de CDD.".into());
    }
    if motif == Motif::MiseRetraite && age_sortie < 67 {
        return Err("Mise à la retraite avant 67 ans : impossible sans l'accord du salarié (service-public F13966), cas non modélisé.".into());
    }
    if motif == Motif::DepartRetraite && age_sortie < 64 {
        return Err("Départ volontaire à la retraite avant 64 ans : l'âge légal dépend de la génération (carrières longues non modélisées), cas non modélisé.".into());
    }

    let annuelle = mensuel * dec!(12);
    let indemnite = match motif {
        Motif::Demission | Motif::FinCdd => None,
        Motif::Licenciement => {
            let (legal, formule) = if anc_mois < 8 {
                hypotheses.push("Ancienneté inférieure à 8 mois : pas d'indemnité légale de licenciement (art. L1234-9).".into());
                (Decimal::ZERO, "moins de 8 mois d'ancienneté : pas d'indemnité légale (art. L1234-9)".to_string())
            } else {
                quart_tiers()
            };
            let montant = versee.unwrap_or(legal);
            (montant > Decimal::ZERO).then(|| {
                let (i, c, g) = ventiler(montant, legal, annuelle, pass, 6);
                Indemnite { libelle: "Indemnité de licenciement".into(), montant, legal, formule, soumise: false,
                    exoneree_impot: i, exoneree_cotisations: c, exoneree_csg: g, contribution_patronale: None }
            })
        }
        Motif::RuptureConventionnelle => {
            if anc_mois < 8 {
                return Err("Rupture conventionnelle avec moins de 8 mois d'ancienneté : cas non modélisé.".into());
            }
            // Salarié pouvant bénéficier d'une pension de retraite : à 64 ans,
            // l'âge légal est atteint quelle que soit la génération ; avant 62
            // ans, jamais (carrières longues non modélisées) ; entre les deux,
            // il dépend de la génération : on ne tranche pas.
            if (62..64).contains(&age_sortie) {
                return Err("Rupture conventionnelle entre 62 et 64 ans : l'âge légal de départ dépend de la génération, cas non modélisé.".into());
            }
            let soumise = age_sortie >= 64;
            let (legal, formule) = quart_tiers();
            let montant = versee.unwrap_or(legal);
            let (i, c, g) = if soumise { (Decimal::ZERO, Decimal::ZERO, Decimal::ZERO) } else { ventiler(montant, legal, annuelle, pass, 6) };
            if soumise {
                hypotheses.push(format!(
                    "Salarié de {age_sortie} ans, réputé pouvoir bénéficier d'une pension de retraite : l'indemnité de rupture conventionnelle est imposable dès le 1er euro (service-public F19030) ; elle est aussi traitée comme soumise aux cotisations et à la CSG/CRDS sans abattement (régime social non relu)."
                ));
            } else {
                hypotheses.push("Salarié réputé ne pas pouvoir bénéficier d'une pension de retraite (carrières longues non modélisées).".into());
            }
            // Contribution patronale de 40 % sur la part exonérée de
            // cotisations (F31539, lue le 18/12/2026 sans date d'effet) :
            // appliquée aux seules sorties de 2026 et après.
            let contribution = if c > Decimal::ZERO && sortie.year() >= 2026 {
                hypotheses.push("Contribution patronale spécifique de 40 % sur la part de l'indemnité exonérée de cotisations (service-public F31539) : taux lu en décembre 2026, sa date d'effet n'a pas pu être relue.".into());
                Some((dec!(0.40), arrondi(c * dec!(0.40))))
            } else {
                if c > Decimal::ZERO {
                    hypotheses.push("Contribution patronale spécifique non calculée : son taux avant 2026 n'a pas été relu.".into());
                }
                None
            };
            Some(Indemnite {
                libelle: "Indemnité spécifique de rupture conventionnelle".into(),
                montant, legal, formule, soumise,
                exoneree_impot: i, exoneree_cotisations: c, exoneree_csg: g,
                contribution_patronale: contribution,
            })
        }
        Motif::DepartRetraite => {
            let (legal, formule) = depart_volontaire();
            let montant = versee.unwrap_or(legal);
            hypotheses.push(format!(
                "Salarié de {age_sortie} ans, réputé pouvoir liquider sa pension. Indemnité de départ volontaire soumise à cotisations, à la CSG/CRDS et à l'impôt (service-public F13965), traitée sans abattement de CSG comme les autres indemnités de rupture (à relire)."
            ));
            (montant > Decimal::ZERO).then(|| Indemnite {
                libelle: "Indemnité de départ volontaire à la retraite".into(),
                montant, legal, formule, soumise: true,
                exoneree_impot: Decimal::ZERO, exoneree_cotisations: Decimal::ZERO, exoneree_csg: Decimal::ZERO,
                contribution_patronale: None,
            })
        }
        Motif::MiseRetraite => {
            let (legal, formule) = quart_tiers();
            let montant = versee.unwrap_or(legal);
            if age_sortie < 70 {
                hypotheses.push("Salarié de 67 à 69 ans : interrogé par écrit, il n'a pas manifesté l'intention de rester (art. L1237-5).".into());
            }
            hypotheses.push("Exonération d'impôt de la mise à la retraite bornée à 5 PASS au-delà du montant légal : service-public F13965 donne 235 500 €, valeur de 2024 qui vaut 5 PASS de 2025 (à relire). Contribution patronale sur l'indemnité de mise à la retraite non calculée : taux non relu.".into());
            let (i, c, g) = ventiler(montant, legal, annuelle, pass, 5);
            (montant > Decimal::ZERO).then(|| Indemnite {
                libelle: "Indemnité de mise à la retraite".into(),
                montant, legal, formule, soumise: false,
                exoneree_impot: i, exoneree_cotisations: c, exoneree_csg: g,
                contribution_patronale: None,
            })
        }
    };
    if let (Some(v), Some(i)) = (versee, &indemnite) {
        if v < i.legal {
            return Err(format!("Indemnité versée inférieure au minimum légal de {} €.", super::document::euros(i.legal)));
        }
    }
    if versee.is_some() && indemnite.as_ref().is_some_and(|i| i.montant > i.legal) {
        hypotheses.push("Indemnité négociée au-delà du minimum légal : la part légale est exonérée d'impôt en totalité, le reste dans les limites de la loi (service-public F987, F31539) ; rémunération de l'année précédente = 12 fois le salaire mensuel.".into());
    }

    // ── Du brut au net, par le moteur ───────────────────────────────────────
    let indem_cot = indemnite.as_ref().map_or(Decimal::ZERO, |i| i.soumise_cotisations());
    let indem_exo = indemnite.as_ref().map_or(Decimal::ZERO, |i| i.exoneree_cotisations);
    let csg_seule = indemnite.as_ref().map_or(Decimal::ZERO, |i| i.csg_seule());
    // Part soumise à cotisations mais exonérée d'impôt (indemnité exonérée
    // d'impôt au-delà de 2 PASS) : à retirer de la base du prélèvement.
    let non_imposable = indemnite.as_ref().map_or(Decimal::ZERO, |i| (i.exoneree_impot - i.exoneree_cotisations).max(Decimal::ZERO));
    let precarite_montant = precarite.map_or(Decimal::ZERO, |p| p.0);
    let brut_soumis = salaire_mois + conges.indemnite + precarite_montant + treizieme_montant + indem_cot;
    let mut salarie: Salarie = serde_json::from_value(serde_json::json!({
        "nom": s.nom,
        "prenom": s.prenom,
        "salaire_brut": brut_soumis.to_string(),
        "salaire_base": mensuel.to_string(),
        "statut": if s.cadre { "cadre" } else { "non_cadre" },
        "pays": "france",
        "etp": s.etp,
        "anciennete": (anc_mois / 12).min(100),
    }))
    .map_err(|e| format!("Salarié invalide : {e}"))?;
    // Indemnité de rupture soumise : CSG/CRDS sans abattement (F13965).
    salarie.csg_sans_abattement = indem_cot;
    // Réduction générale du dernier mois : SMIC de référence × salaire dû au
    // titre du mois ÷ salaire du mois entier ; indemnités de rupture, congés
    // payés, précarité et 13e mois hors de ce rapport (BOSS RGDU §710, §720).
    if mensuel > Decimal::ZERO {
        salarie.ratio_smic_rg = Some((salaire_mois / mensuel).min(Decimal::ONE));
    }
    // Forfait en jours : SMIC × jours ÷ 218 (BOSS RGDU §860).
    if let Some(j) = opt.forfait_jours {
        salarie.forfait_jours = Some(crate::calculs::forfait_jours::ForfaitJours { jours: j.to_string(), ..Default::default() });
    }
    let b = generer_bulletin(salarie.clone(), ctx, None);
    // CSG/CRDS de la part exonérée de cotisations mais non de CSG : à 100 %,
    // sans abattement, entièrement non déductible (revenu exonéré d'impôt,
    // CGI art. 154 quinquies).
    let taux_csg = ctx.taux_sal("CSG_DEDUCTIBLE") + ctx.taux_sal("CSG_NON_DEDUCTIBLE") + ctx.taux_sal("CRDS");
    let csg_seule_retenue = arrondi(csg_seule * taux_csg);
    if csg_seule > Decimal::ZERO {
        hypotheses.push("Part de l'indemnité exonérée de cotisations mais soumise à la CSG/CRDS : assiette à 100 %, sans abattement, CSG non déductible (revenu exonéré d'impôt).".into());
    }
    let retenues = b.brut - b.net_a_payer + csg_seule_retenue;
    let pas = if non_imposable > Decimal::ZERO {
        b.pas.as_ref().and_then(|p| crate::calculs::pas::calculer(&salarie, (p.base - non_imposable).max(Decimal::ZERO), ctx))
    } else {
        b.pas.clone()
    };
    let (pas_taux, pas_montant, pas_personnalise) = pas
        .as_ref()
        .map_or((Decimal::ZERO, Decimal::ZERO, false), |p| (p.taux, p.montant, p.origine == "personnalise"));
    hypotheses.push("Prélèvement à la source au taux par défaut de la grille (art. 204 H du code général des impôts), appliqué à la seule part imposable.".into());

    let net_avant_impot = b.net_a_payer + indem_exo - csg_seule_retenue;
    let portabilite_mois = motif.ouvre_portabilite().then(|| {
        let (m, j) = duree(embauche, lendemain);
        (m + u32::from(j > 0)).min(12)
    });

    Ok(Solde {
        sortie,
        embauche,
        brut_mensuel: mensuel,
        anciennete_mois: anc_mois,
        anciennete_jours: anc_jours,
        salaire_mois,
        preavis_compense,
        jours_presence_mois,
        jours_mois,
        prorata: methode,
        precarite,
        treizieme,
        forfait,
        conges,
        brut_total: brut_soumis + indem_exo,
        indemnite,
        preavis,
        retenues,
        net_avant_impot,
        pas_taux,
        pas_montant,
        pas_personnalise,
        net_paye: net_avant_impot - pas_montant,
        portabilite_mois,
        hypotheses,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn duree_en_mois_complets() {
        assert_eq!(duree(d("2016-04-11"), d("2027-01-01")), (128, 21));
        assert_eq!(duree(d("2026-06-01"), d("2027-01-01")), (7, 0));
        assert_eq!(duree(d("2026-12-05"), d("2027-01-01")), (0, 27));
    }

    #[test]
    fn brut_au_prorata() {
        let c = Prorata::Calendaires;
        assert_eq!(brut_sur(d("2026-06-01"), d("2026-12-31"), dec!(3000), c), dec!(21000));
        assert_eq!(arrondi(brut_sur(d("2026-12-17"), d("2026-12-31"), dec!(3100), c)), dec!(1500));
        // Décembre 2026 : 22 jours ouvrés (Noël un vendredi), 26 ouvrables.
        assert_eq!(jours(d("2026-12-01"), d("2026-12-31"), Prorata::Ouvres), 22);
        assert_eq!(jours(d("2026-12-01"), d("2026-12-31"), Prorata::Ouvrables), 26);
        // Sortie le 15 : 11 jours ouvrés sur 22, 13 ouvrables sur 26.
        assert_eq!(arrondi(brut_sur(d("2026-12-01"), d("2026-12-15"), dec!(2200), Prorata::Ouvres)), dec!(1100));
        assert_eq!(arrondi(brut_sur(d("2026-12-01"), d("2026-12-15"), dec!(2600), Prorata::Ouvrables)), dec!(1300));
    }

    #[test]
    fn fetes_legales() {
        assert_eq!(paques(2026), d("2026-04-05"));
        assert_eq!(paques(2027), d("2027-03-28"));
        assert_eq!(paques(2024), d("2024-03-31"));
        for f in ["2026-01-01", "2026-04-06", "2026-05-01", "2026-05-08", "2026-05-14", "2026-05-25",
                  "2026-07-14", "2026-08-15", "2026-11-01", "2026-11-11", "2026-12-25"] {
            assert!(ferie(d(f)), "{f}");
        }
        assert!(!ferie(d("2026-04-05")) && !ferie(d("2026-12-26")));
    }

    #[test]
    fn preavis_selon_anciennete() {
        assert_eq!(duree_preavis(d("2016-04-11"), d("2026-12-31")), Some(2));
        assert_eq!(duree_preavis(d("2025-10-01"), d("2026-12-31")), Some(1));
        assert_eq!(duree_preavis(d("2026-09-01"), d("2026-12-31")), None);
    }

    /// PASS 2026 : 48 060 € (F987 : 96 120 € = 2 PASS, 288 360 € = 6 PASS,
    /// 480 600 € = 10 PASS).
    #[test]
    fn exonerations_emboitees() {
        let pass = dec!(48060);
        // Montant légal seul : tout exonéré.
        assert_eq!(ventiler(dec!(18000), dec!(18000), dec!(40000), pass, 6), (dec!(18000), dec!(18000), dec!(18000)));
        // 60 000 € pour 18 000 € légaux, 40 000 € par an : impôt exonéré
        // jusqu'à max(80 000 ; 30 000) → tout ; cotisations jusqu'à 2 PASS →
        // tout ; CSG sur le seul montant légal.
        assert_eq!(ventiler(dec!(60000), dec!(18000), dec!(40000), pass, 6), (dec!(60000), dec!(60000), dec!(18000)));
        // 150 000 € : impôt exonéré à 80 000 € (2 × 40 000) ; cotisations à
        // 96 120 € → 80 000 € ; CSG : 18 000 €.
        assert_eq!(ventiler(dec!(150000), dec!(18000), dec!(40000), pass, 6), (dec!(80000), dec!(80000), dec!(18000)));
        // 250 000 € : la moitié (125 000 €) l'emporte ; cotisations bornées à 96 120 €.
        assert_eq!(ventiler(dec!(250000), dec!(18000), dec!(40000), pass, 6), (dec!(125000), dec!(96120), dec!(18000)));
        // Au-delà de 10 PASS : plus rien d'exonéré de cotisations ni de CSG.
        assert_eq!(ventiler(dec!(500000), dec!(18000), dec!(40000), pass, 6), (dec!(250000), dec!(0), dec!(0)));
        // Plafond d'impôt de 6 PASS : 288 360 €.
        assert_eq!(ventiler(dec!(480000), dec!(18000), dec!(40000), pass, 6).0, dec!(240000));
        assert_eq!(ventiler(dec!(480000), dec!(18000), dec!(200000), pass, 6).0, dec!(288360));
    }
}

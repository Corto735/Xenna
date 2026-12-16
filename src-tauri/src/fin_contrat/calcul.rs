//! Les sommes de la rupture : salaire du dernier mois, congés non pris,
//! indemnité de rupture, puis le net par le moteur de paie.
//!
//! Le simulateur ne connaît d'un salarié de Gaabrielle que son taux horaire, sa
//! quotité, ses dates d'embauche et de naissance. Tout ce qui en découle est
//! calculé ici ; tout ce qui n'en découle pas est une HYPOTHÈSE, écrite en
//! toutes lettres dans `hypotheses` et imprimée sur le reçu (salaire constant,
//! congés de la période précédente soldés, préavis effectué, pas de convention
//! collective). Les cas que ces hypothèses ne couvrent pas honnêtement sont
//! REFUSÉS plutôt que chiffrés de travers.
//!
//! Textes (vérifiés sur code.travail.gouv.fr, version Légifrance affichée) :
//! - indemnité légale de licenciement : L1234-9 (8 mois d'ancienneté), R1234-1
//!   (année incomplète au prorata des mois complets), R1234-2 (1/4 de mois par
//!   année jusqu'à dix ans, 1/3 à partir de dix ans), R1234-4 (salaire de
//!   référence) ;
//! - préavis de licenciement : L1234-1 ;
//! - congés : L3141-24 (1/10e ou maintien), L3141-28 (indemnité compensatrice).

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
    /// Licenciement pour motif personnel, hors faute grave ou lourde, préavis effectué.
    Licenciement,
    /// Rupture conventionnelle homologuée.
    RuptureConventionnelle,
    /// Démission, préavis effectué.
    Demission,
}

impl Motif {
    pub fn libelle(self) -> &'static str {
        match self {
            Motif::Licenciement => "Licenciement pour motif personnel (hors faute grave ou lourde), préavis effectué",
            Motif::RuptureConventionnelle => "Rupture conventionnelle homologuée",
            Motif::Demission => "Démission, préavis effectué",
        }
    }
    /// La rupture ouvre-t-elle, en principe, droit à l'assurance chômage, donc
    /// à la portabilité ? (service-public.gouv.fr F20744 : licenciement sauf
    /// faute lourde, rupture conventionnelle homologuée, démission légitime.)
    pub fn ouvre_portabilite(self) -> bool {
        !matches!(self, Motif::Demission)
    }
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
    pub montant: Decimal,
    /// Formule, en clair.
    pub formule: String,
    /// Soumise à cotisations, CSG/CRDS et impôt (rupture conventionnelle d'un
    /// salarié en droit de liquider sa retraite) ; sinon exonérée.
    pub soumise: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Solde {
    pub sortie: NaiveDate,
    pub embauche: NaiveDate,
    pub brut_mensuel: Decimal,
    /// Ancienneté à la date de sortie : mois complets, puis jours restants.
    pub anciennete_mois: u32,
    pub anciennete_jours: u32,
    pub salaire_mois: Decimal,
    pub jours_presence_mois: u32,
    pub jours_mois: u32,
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

/// Brut dû de `debut` à `fin` inclus, salaire mensuel constant, au prorata des
/// jours calendaires de chaque mois.
fn brut_sur(debut: NaiveDate, fin: NaiveDate, mensuel: Decimal) -> Decimal {
    let mut total = Decimal::ZERO;
    let mut cur = debut;
    while cur <= fin {
        let n = jours_du_mois(cur);
        let fin_mois = cur.with_day(n).expect("dernier jour");
        let jusqu = fin_mois.min(fin);
        let presents = (jusqu - cur).num_days() as u32 + 1;
        total += if presents == n { mensuel } else { mensuel * Decimal::from(presents) / Decimal::from(n) };
        cur = jusqu.succ_opt().expect("lendemain");
    }
    total
}

/// Préavis de licenciement (L1234-1), apprécié sur l'ancienneté à la
/// notification : la sortie moins la durée du préavis, puisqu'il est effectué.
fn preavis_licenciement(embauche: NaiveDate, sortie: NaiveDate) -> String {
    let lendemain = sortie.succ_opt().expect("lendemain");
    let anc_a = |mois_preavis: u32| {
        let notif = lendemain.checked_sub_months(Months::new(mois_preavis)).unwrap_or(embauche);
        duree(embauche, notif).0
    };
    if anc_a(2) >= 24 {
        "2 mois (ancienneté d'au moins deux ans, art. L1234-1 du code du travail), effectué".into()
    } else if anc_a(1) >= 6 {
        "1 mois (ancienneté de six mois à moins de deux ans, art. L1234-1 du code du travail), effectué".into()
    } else {
        "durée fixée par la convention collective ou les usages (ancienneté de moins de six mois, art. L1234-1) : non modélisée".into()
    }
}

pub fn calculer(s: &SalarieGaab, motif: Motif, sortie_iso: &str, ctx: &ContextPaie) -> Result<Solde, String> {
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

    let etp = Decimal::try_from(s.etp).map_err(|_| "Quotité invalide.")?;
    let mensuel = arrondi(s.bh * HEURES_MOIS * etp / dec!(100));
    let lendemain = sortie.succ_opt().expect("lendemain");
    let (anc_mois, anc_jours) = duree(embauche, lendemain);
    let age_sortie = age(naissance, sortie);

    let mut hypotheses = vec![
        format!(
            "Salaire constant : {} € brut par mois (taux horaire × 151,67 h × quotité), sans prime ni heure supplémentaire ; c'est aussi le salaire de référence.",
            super::document::euros(mensuel)
        ),
        "Aucune convention collective : seules les règles légales s'appliquent.".into(),
        "Congés de la période de référence précédente réputés soldés ; aucun congé pris sur la période en cours.".into(),
        "Complémentaire santé et prévoyance non modélisées : aucune retenue à ce titre.".into(),
    ];

    // ── Salaire du dernier mois ─────────────────────────────────────────────
    let jours_mois = jours_du_mois(sortie);
    let debut_mois = sortie.with_day(1).expect("1er").max(embauche);
    let jours_presence_mois = (sortie - debut_mois).num_days() as u32 + 1;
    let salaire_mois = arrondi(brut_sur(debut_mois, sortie, mensuel));

    // ── Congés payés de la période en cours (1er juin → sortie) ────────────
    let annee_debut = if sortie.month() >= 6 { sortie.year() } else { sortie.year() - 1 };
    let debut_periode = NaiveDate::from_ymd_opt(annee_debut, 6, 1).expect("1er juin").max(embauche);
    let (mois_cp, reste_cp) = duree(debut_periode, lendemain);
    // 2,5 jours ouvrables par mois ; un reste de quatre semaines vaut un mois ;
    // fraction portée à l'entier supérieur ; 30 jours au plus.
    let mois_retenus = mois_cp + u32::from(reste_cp >= 28);
    let jours = ((Decimal::from(mois_retenus) * dec!(2.5)).ceil().to_string().parse::<u32>().unwrap_or(0)).min(30);
    let brut_periode = arrondi(brut_sur(debut_periode, sortie, mensuel));
    let dixieme = arrondi(brut_periode / dec!(10));
    let maintien = arrondi(mensuel / JOURS_OUVRABLES_MOIS * Decimal::from(jours));
    let conges = Conges {
        debut_periode,
        jours,
        brut_periode,
        dixieme,
        maintien,
        indemnite: dixieme.max(maintien),
    };
    hypotheses.push(
        "Maintien de salaire des congés valorisé au forfait de 1/26e du salaire mensuel par jour ouvrable ; le plus favorable du 1/10e et du maintien est retenu (art. L3141-24).".into(),
    );

    // ── Indemnité de rupture ────────────────────────────────────────────────
    let formule_legale = || {
        let jusqu_a_dix = anc_mois.min(120);
        let au_dela = anc_mois.saturating_sub(120);
        let montant = arrondi(mensuel * (Decimal::from(jusqu_a_dix) / dec!(48) + Decimal::from(au_dela) / dec!(36)));
        let annees = |m: u32| {
            let (a, r) = (m / 12, m % 12);
            match (a, r) {
                (0, r) => format!("{r} mois"),
                (a, 0) => format!("{a} an{}", if a > 1 { "s" } else { "" }),
                (a, r) => format!("{a} an{} et {r} mois", if a > 1 { "s" } else { "" }),
            }
        };
        let mut f = format!("{} € × 1/4 × {}", super::document::euros(mensuel), annees(jusqu_a_dix));
        if au_dela > 0 {
            f.push_str(&format!(" + {} € × 1/3 × {}", super::document::euros(mensuel), annees(au_dela)));
        }
        f.push_str(&format!(" (ancienneté de {} à la sortie, en mois complets : art. R1234-1 et R1234-2)", annees(anc_mois)));
        (montant, f)
    };

    let indemnite = match motif {
        Motif::Demission => None,
        Motif::Licenciement => {
            if anc_mois < 8 {
                hypotheses.push("Ancienneté inférieure à 8 mois : pas d'indemnité légale de licenciement (art. L1234-9).".into());
                None
            } else {
                let (montant, formule) = formule_legale();
                Some(Indemnite { libelle: "Indemnité légale de licenciement".into(), montant, formule, soumise: false })
            }
        }
        Motif::RuptureConventionnelle => {
            if anc_mois < 8 {
                return Err("Rupture conventionnelle avec moins de 8 mois d'ancienneté : cas non modélisé.".into());
            }
            // Régime social : exonérée dans la limite légale SAUF si le salarié
            // est en droit de liquider une pension de retraite. À 64 ans, l'âge
            // légal est atteint quelle que soit la génération ; avant 62 ans,
            // jamais (carrières longues non modélisées) ; entre les deux, il
            // dépend de la génération : on ne tranche pas.
            if (62..64).contains(&age_sortie) {
                return Err("Rupture conventionnelle entre 62 et 64 ans : l'âge légal de départ dépend de la génération, cas non modélisé.".into());
            }
            let soumise = age_sortie >= 64;
            let (montant, formule) = formule_legale();
            if soumise {
                hypotheses.push(format!(
                    "Salarié de {age_sortie} ans, réputé en droit de liquider sa retraite : l'indemnité de rupture conventionnelle est soumise aux cotisations, à la CSG/CRDS et à l'impôt."
                ));
            } else {
                hypotheses.push("Salarié réputé ne pas être en droit de liquider une pension de retraite (carrières longues non modélisées).".into());
            }
            Some(Indemnite {
                libelle: "Indemnité spécifique de rupture conventionnelle (montant légal minimal)".into(),
                montant,
                formule,
                soumise,
            })
        }
    };
    if let Some(i) = &indemnite {
        // L'exonération est bornée ; au-delà de deux plafonds annuels de la
        // sécurité sociale, le régime se complique : on ne simule pas.
        let pass = ctx.pmss * dec!(12);
        if !i.soumise && i.montant > pass * dec!(2) {
            return Err("Indemnité supérieure à deux plafonds annuels de la sécurité sociale : cas non modélisé.".into());
        }
    }

    let preavis = match motif {
        Motif::Licenciement => preavis_licenciement(embauche, sortie),
        Motif::RuptureConventionnelle => "sans objet (rupture conventionnelle)".into(),
        Motif::Demission => "durée fixée par la loi, la convention collective ou les usages (art. L1237-1), effectué".into(),
    };

    // ── Du brut au net, par le moteur ───────────────────────────────────────
    let indem_soumise = indemnite.as_ref().filter(|i| i.soumise).map_or(Decimal::ZERO, |i| i.montant);
    let indem_exoneree = indemnite.as_ref().filter(|i| !i.soumise).map_or(Decimal::ZERO, |i| i.montant);
    let brut_soumis = salaire_mois + conges.indemnite + indem_soumise;
    let salarie: Salarie = serde_json::from_value(serde_json::json!({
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
    let b = generer_bulletin(salarie, ctx, None);
    let retenues = b.brut - b.net_a_payer;
    let (pas_taux, pas_montant, pas_personnalise) = b
        .pas
        .as_ref()
        .map_or((Decimal::ZERO, Decimal::ZERO, false), |p| (p.taux, p.montant, p.origine == "personnalise"));
    hypotheses.push("Prélèvement à la source au taux par défaut de la grille (art. 204 H du code général des impôts), appliqué à la seule part imposable.".into());

    let net_avant_impot = b.net_a_payer + indem_exoneree;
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
        jours_presence_mois,
        jours_mois,
        conges,
        brut_total: brut_soumis + indem_exoneree,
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
        assert_eq!(brut_sur(d("2026-06-01"), d("2026-12-31"), dec!(3000)), dec!(21000));
        assert_eq!(arrondi(brut_sur(d("2026-12-17"), d("2026-12-31"), dec!(3100))), dec!(1500));
    }

    #[test]
    fn preavis_selon_anciennete() {
        assert!(preavis_licenciement(d("2016-04-11"), d("2026-12-31")).starts_with("2 mois"));
        assert!(preavis_licenciement(d("2025-10-01"), d("2026-12-31")).starts_with("1 mois"));
        assert!(preavis_licenciement(d("2026-09-01"), d("2026-12-31")).starts_with("durée fixée"));
    }
}

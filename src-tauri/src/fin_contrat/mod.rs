//! Documents de fin de contrat (module RH Gaabrielle, bouton « −1 ») : reçu
//! pour solde de tout compte, certificat de travail et notice de portabilité
//! des garanties santé et prévoyance, à la suite dans un seul PDF, chaque page
//! sous un filigrane « SPÉCIMEN ».
//!
//! Contrairement au contrat de travail, dont le texte est écrit par le front,
//! tout vit ici : les sommes sont des calculs de droit (indemnités, congés), et
//! le net vient du moteur de paie. Sans état : rien n'est stocké.

pub mod calcul;
pub mod document;
pub mod mise_en_page;

use serde::Deserialize;

use crate::db::ContextPaie;
use crate::pdf::police::Polices;
use crate::pdf::rendu;

pub use calcul::{Motif, Options, Preavis, Prorata, SalarieGaab, Solde};
pub use document::Employeur;

#[derive(Debug, Clone, Deserialize)]
pub struct FinContratReq {
    pub salarie: SalarieGaab,
    pub motif: Motif,
    /// Dernier jour du contrat, AAAA-MM-JJ.
    #[serde(rename = "dateSortie")]
    pub date_sortie: String,
    #[serde(default)]
    pub employeur: Employeur,
    /// Préavis effectué ou non (lot H) ; absent : effectué.
    #[serde(default)]
    pub preavis: Preavis,
    /// Méthode de prorata du dernier mois ; absente : jours calendaires.
    #[serde(default)]
    pub prorata: Prorata,
    /// Indemnité de rupture versée au-delà du minimum légal, en euros.
    #[serde(default, rename = "indemniteVersee")]
    pub indemnite_versee: Option<String>,
    /// Montant annuel du 13e mois dû au prorata, en euros.
    #[serde(default)]
    pub treizieme: Option<String>,
    /// Jours du forfait annuel, si le salarié est au forfait jours.
    #[serde(default, rename = "forfaitJours")]
    pub forfait_jours: Option<String>,
}

impl FinContratReq {
    pub fn options(&self) -> Result<Options, String> {
        let indemnite_versee = match self.indemnite_versee.as_deref().map(str::trim) {
            None | Some("") => None,
            Some(t) => {
                let v: rust_decimal::Decimal = t.replace(',', ".").parse()
                    .map_err(|_| format!("Indemnité versée invalide : « {t} »."))?;
                if v <= rust_decimal::Decimal::ZERO || v > rust_decimal_macros::dec!(10000000) {
                    return Err("Indemnité versée hors limites (0 à 10 000 000 €).".into());
                }
                Some(v.round_dp(2))
            }
        };
        let treizieme = match self.treizieme.as_deref().map(str::trim) {
            None | Some("") => None,
            Some(t) => {
                let v: rust_decimal::Decimal = t.replace(',', ".").replace(' ', "").parse()
                    .map_err(|_| format!("13e mois invalide : « {t} »."))?;
                if v < rust_decimal::Decimal::ZERO || v > rust_decimal_macros::dec!(1000000) {
                    return Err("13e mois hors limites (0 à 1 000 000 €).".into());
                }
                Some(v.round_dp(2))
            }
        };
        let forfait_jours = match self.forfait_jours.as_deref().map(str::trim) {
            None | Some("") => None,
            Some(t) => Some(t.parse::<u32>().map_err(|_| format!("Forfait jours invalide : « {t} »."))?),
        };
        Ok(Options { preavis: self.preavis, prorata: self.prorata, indemnite_versee, treizieme, forfait_jours })
    }
}

/// Calcule le solde puis compose le PDF ; rend les octets en base64 et le
/// nombre de pages, comme le bulletin et le contrat.
pub fn generer_base64(req: &FinContratReq, ctx: &ContextPaie) -> Result<(String, usize), String> {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    let solde = calcul::calculer(&req.salarie, req.motif, &req.date_sortie, &req.options()?, ctx)?;
    let docs = document::documents(&req.salarie, req.motif, &req.employeur, &solde);
    let polices = Polices::charger()?;
    let pages = mise_en_page::composer(&docs, &polices);
    let titre = format!("Fin de contrat — {} {}", req.salarie.prenom, req.salarie.nom);
    let (octets, n) = rendu::rendre(&pages, &titre, &polices)?;
    Ok((STANDARD.encode(octets), n))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf::rendu::Dessin;
    use chrono::NaiveDate;
    use rust_decimal_macros::dec;

    fn solde(portabilite: Option<u32>) -> Solde {
        let d = |s: &str| NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
        Solde {
            sortie: d("2026-12-31"),
            embauche: d("2016-04-11"),
            brut_mensuel: dec!(6673.48),
            anciennete_mois: 128,
            anciennete_jours: 21,
            salaire_mois: dec!(6673.48),
            preavis_compense: false,
            jours_presence_mois: 31,
            jours_mois: 31,
            prorata: calcul::Prorata::Calendaires,
            precarite: None,
            treizieme: None,
            forfait: None,
            conges: calcul::Conges {
                debut_periode: d("2026-06-01"),
                jours: 18,
                brut_periode: dec!(46714.36),
                dixieme: dec!(4671.44),
                maintien: dec!(4620.10),
                indemnite: dec!(4671.44),
            },
            indemnite: Some(calcul::Indemnite {
                libelle: "Indemnité de licenciement".into(),
                montant: dec!(18166.70),
                legal: dec!(18166.70),
                formule: "formule".into(),
                soumise: false,
                exoneree_impot: dec!(18166.70),
                exoneree_cotisations: dec!(18166.70),
                exoneree_csg: dec!(18166.70),
                contribution_patronale: None,
            }),
            preavis: "2 mois".into(),
            brut_total: dec!(29511.62),
            retenues: dec!(2292.84),
            net_avant_impot: dec!(27218.78),
            pas_taux: dec!(0.24),
            pas_montant: dec!(2250.08),
            pas_personnalise: false,
            net_paye: dec!(24968.70),
            portabilite_mois: portabilite,
            hypotheses: vec!["Une hypothèse.".into(); 6],
        }
    }

    fn salarie() -> SalarieGaab {
        serde_json::from_value(serde_json::json!({
            "mat": "XN-001", "nom": "de Riv", "prenom": "Geralt", "sexe": "H",
            "naissance": "1978-02-04", "embauche": "2016-04-11",
            "poste": "Chasseur de Bugs Mutants", "bh": "44", "etp": 100.0, "cadre": false
        }))
        .unwrap()
    }

    #[test]
    fn chaque_page_porte_le_filigrane_en_fond_et_le_texte_tient_dans_la_colonne() {
        let p = Polices::charger().unwrap();
        for (motif, porta) in [(Motif::Licenciement, Some(12)), (Motif::Demission, None)] {
            let docs = document::documents(&salarie(), motif, &Employeur::default(), &solde(porta));
            assert_eq!(docs.len(), 3, "solde, certificat, portabilité");
            let pages = mise_en_page::composer(&docs, &p);
            assert!(pages.len() >= 3);
            let (g, d) = mise_en_page::colonne();
            for page in &pages {
                match page.first() {
                    Some(Dessin::Filigrane { texte, .. }) => assert_eq!(texte, mise_en_page::FILIGRANE),
                    autre => panic!("le filigrane doit être tracé en premier (en fond) : {autre:?}"),
                }
                for t in page {
                    if let Dessin::Texte { x, texte, face, taille, .. } = t {
                        let fin = x + p.largeur(*face, texte, *taille);
                        assert!(*x >= g - 0.5 && fin <= d + 0.5, "« {texte} » sort de la colonne ({x} → {fin})");
                    }
                }
            }
            let (octets, n) = crate::pdf::rendu::rendre(&pages, "test", &p).unwrap();
            assert!(octets.starts_with(b"%PDF-"));
            assert_eq!(n, pages.len());
        }
    }

    #[test]
    fn montants_a_la_francaise() {
        assert_eq!(document::euros(dec!(24968.7)), "24\u{a0}968,70");
        assert_eq!(document::euros(dec!(5)), "5,00");
    }
}

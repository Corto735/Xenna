//! Potiidée (prototype) — des collègues qui se remercient entre eux.
//!
//! Simulation sur l'effectif fictif de Gaabrielle. Le visiteur dispose d'un
//! budget de jetons de gratitude : cinq **remerciements** et une
//! **reconnaissance**, qui vaut cinq remerciements. Chaque jeton porte un motif
//! écrit (pourquoi on remercie : un service, une idée, une réunion…) et se
//! convertit en prime exceptionnelle pour celui qui le reçoit.
//!
//! Ce module porte toutes les règles ; le front ne fait que les montrer :
//!   - le budget (`BUDGET_MERCI`, `BUDGET_RECO`) ne se dépasse pas ;
//!   - un jeton sans motif réel est refusé (`MOTIF_MIN`..=`MOTIF_MAX` caractères) ;
//!   - un jeton va à un collègue de l'effectif, et à personne d'autre.
//!
//! Le coût d'un jeton n'est pas sa valeur faciale. Une prime est du salaire :
//! cotisations salariales et patronales, réduction générale qui diminue quand
//! le brut monte. Le coût réel se mesure donc par **différence de deux
//! bulletins** du même collègue, sans puis avec la prime, calculés par le moteur
//! de paie France à la date demandée. Rien n'est estimé à part.
//!
//! Sans état : le front renvoie à chaque fois l'effectif et la liste complète
//! des jetons donnés ; le serveur revalide tout et refait le bilan.

use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};

use crate::calculs::bulletin::generer_bulletin;
use crate::db::ContextPaie;
use crate::models::Salarie;

/// Valeur d'un remerciement, en prime brute : 10 jetons = 50 €.
pub const VALEUR_MERCI: Decimal = dec!(5);
/// Une reconnaissance vaut cinq remerciements.
pub const VALEUR_RECO: Decimal = dec!(25);
/// Budget du visiteur : cinq remerciements et une reconnaissance (50 € brut).
pub const BUDGET_MERCI: usize = 5;
pub const BUDGET_RECO: usize = 1;
/// Un motif tient en une phrase vraie : ni « merci », ni un roman.
pub const MOTIF_MIN: usize = 10;
pub const MOTIF_MAX: usize = 280;
/// Garde-fous sur ce que le client envoie.
const EFFECTIF_MAX: usize = 500;
const BRUT_MAX: Decimal = dec!(1_000_000);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Sorte {
    Merci,
    Reconnaissance,
}

impl Sorte {
    fn valeur(self) -> Decimal {
        match self {
            Sorte::Merci => VALEUR_MERCI,
            Sorte::Reconnaissance => VALEUR_RECO,
        }
    }
}

/// Un collègue de l'effectif, tel que Gaabrielle le décrit.
#[derive(Debug, Clone, Deserialize)]
pub struct Collegue {
    pub mat: String,
    pub prenom: String,
    pub nom: String,
    /// Brut mensuel hors prime (taux horaire × 151,67 × quotité).
    #[serde(with = "rust_decimal::serde::str")]
    pub brut_mensuel: Decimal,
    /// Quotité de temps de travail, en % (100 = temps plein).
    pub etp: f64,
    pub cadre: bool,
    /// Ancienneté en années entières.
    pub anciennete: i64,
}

/// Un jeton donné : à qui, de quelle sorte, pourquoi.
#[derive(Debug, Clone, Deserialize)]
pub struct Don {
    pub mat: String,
    pub sorte: Sorte,
    pub motif: String,
}

/// Ce que reçoit un collègue, et ce que cela coûte.
#[derive(Debug, Clone, Serialize)]
pub struct LigneBilan {
    pub mat: String,
    pub merci: u32,
    pub reconnaissance: u32,
    #[serde(with = "rust_decimal::serde::str")]
    pub prime_brute: Decimal,
    /// Net à payer en plus (avant impôt sur le revenu).
    #[serde(with = "rust_decimal::serde::str")]
    pub net_en_plus: Decimal,
    /// Coût employeur en plus : prime + cotisations patronales − réduction générale perdue/gagnée.
    #[serde(with = "rust_decimal::serde::str")]
    pub cout_employeur: Decimal,
}

#[derive(Debug, Clone, Serialize)]
pub struct Bilan {
    pub lignes: Vec<LigneBilan>,
    pub restant_merci: usize,
    pub restant_reco: usize,
    #[serde(with = "rust_decimal::serde::str")]
    pub prime_brute: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub net_en_plus: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub cout_employeur: Decimal,
    /// Rappel des règles, pour que le front n'en écrive aucune en dur.
    pub regles: Regles,
}

#[derive(Debug, Clone, Serialize)]
pub struct Regles {
    pub budget_merci: usize,
    pub budget_reco: usize,
    #[serde(with = "rust_decimal::serde::str")]
    pub valeur_merci: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub valeur_reco: Decimal,
    pub motif_min: usize,
    pub motif_max: usize,
}

pub fn regles() -> Regles {
    Regles {
        budget_merci: BUDGET_MERCI,
        budget_reco: BUDGET_RECO,
        valeur_merci: VALEUR_MERCI,
        valeur_reco: VALEUR_RECO,
        motif_min: MOTIF_MIN,
        motif_max: MOTIF_MAX,
    }
}

/// Valide les jetons puis chiffre, collègue par collègue, ce qu'ils coûtent.
pub fn bilan(effectif: &[Collegue], dons: &[Don], ctx: &ContextPaie) -> Result<Bilan, String> {
    if effectif.len() > EFFECTIF_MAX {
        return Err("Effectif trop grand.".into());
    }
    for c in effectif {
        if c.brut_mensuel <= Decimal::ZERO || c.brut_mensuel > BRUT_MAX {
            return Err(format!("Salaire hors limites pour {} {}.", c.prenom, c.nom));
        }
        if !(1.0..=100.0).contains(&c.etp) {
            return Err(format!("Quotité hors limites pour {} {}.", c.prenom, c.nom));
        }
    }

    let n_merci = dons.iter().filter(|d| d.sorte == Sorte::Merci).count();
    let n_reco = dons.len() - n_merci;
    if n_merci > BUDGET_MERCI {
        return Err(format!("Budget dépassé : {BUDGET_MERCI} remerciements au plus."));
    }
    if n_reco > BUDGET_RECO {
        return Err(format!("Budget dépassé : {BUDGET_RECO} reconnaissance au plus."));
    }

    // Regroupement par collègue, dans l'ordre du premier jeton reçu.
    let mut lignes: Vec<LigneBilan> = Vec::new();
    for d in dons {
        let longueur = d.motif.trim().chars().count();
        if longueur < MOTIF_MIN {
            return Err(format!("Motif trop court : dites pourquoi, en {MOTIF_MIN} caractères au moins."));
        }
        if longueur > MOTIF_MAX {
            return Err(format!("Motif trop long : {MOTIF_MAX} caractères au plus."));
        }
        if !effectif.iter().any(|c| c.mat == d.mat) {
            return Err(format!("« {} » n'est pas dans l'effectif.", d.mat));
        }
        let i = match lignes.iter().position(|l| l.mat == d.mat) {
            Some(i) => i,
            None => {
                lignes.push(LigneBilan {
                    mat: d.mat.clone(),
                    merci: 0,
                    reconnaissance: 0,
                    prime_brute: Decimal::ZERO,
                    net_en_plus: Decimal::ZERO,
                    cout_employeur: Decimal::ZERO,
                });
                lignes.len() - 1
            }
        };
        let l = &mut lignes[i];
        match d.sorte {
            Sorte::Merci => l.merci += 1,
            Sorte::Reconnaissance => l.reconnaissance += 1,
        }
        l.prime_brute += d.sorte.valeur();
    }

    // Coût réel : bulletin avec prime moins bulletin sans prime.
    for l in &mut lignes {
        let c = effectif.iter().find(|c| c.mat == l.mat).expect("vérifié plus haut");
        let sans = generer_bulletin(salarie(c, c.brut_mensuel)?, ctx, None);
        let avec = generer_bulletin(salarie(c, c.brut_mensuel + l.prime_brute)?, ctx, None);
        l.net_en_plus = avec.net_a_payer - sans.net_a_payer;
        l.cout_employeur = avec.cout_total_employeur - sans.cout_total_employeur;
    }

    Ok(Bilan {
        restant_merci: BUDGET_MERCI - n_merci,
        restant_reco: BUDGET_RECO - n_reco,
        prime_brute: lignes.iter().map(|l| l.prime_brute).sum(),
        net_en_plus: lignes.iter().map(|l| l.net_en_plus).sum(),
        cout_employeur: lignes.iter().map(|l| l.cout_employeur).sum(),
        lignes,
        regles: regles(),
    })
}

/// Le collègue en salarié France du moteur. `salaire_base` reste le brut hors
/// prime : c'est lui qui fixe le taux horaire, une prime n'y entre pas.
fn salarie(c: &Collegue, brut: Decimal) -> Result<Salarie, String> {
    serde_json::from_value(serde_json::json!({
        "nom": c.nom,
        "prenom": c.prenom,
        "salaire_brut": brut.to_string(),
        "salaire_base": c.brut_mensuel.to_string(),
        "statut": if c.cadre { "cadre" } else { "non_cadre" },
        "pays": "france",
        "etp": c.etp,
        "anciennete": c.anciennete.clamp(0, 100),
    }))
    .map_err(|e| format!("Salarié invalide : {e}"))
}

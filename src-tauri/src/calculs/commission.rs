// Lot D — commission à barème progressif sur le chiffre d'affaires (France privé).
//
// Aucune règle légale : le barème vient du contrat de travail ou d'un avenant
// (le simulateur ne l'invente pas, l'utilisateur le saisit). Barème
// PROGRESSIF par tranches : chaque part du chiffre d'affaires est commissionnée
// au taux de sa tranche, comme un impôt par tranches — à ne pas confondre avec
// un barème à paliers, où tout le chiffre prend le taux du palier atteint.
//
// La commission devient un élément `COMMISSION_BAREME` de nature
// « commission » (lot D) : comptée pour le SMIC et le dixième des congés,
// selon les règles de calculs/elements.rs.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::models::{ElementRemuneration, NatureElement, Salarie};

/// Code de l'élément posé.
pub const CODE: &str = "COMMISSION_BAREME";
/// Tranches saisissables au plus.
pub const TRANCHES_MAX: usize = 6;

/// Une tranche : borne haute du chiffre d'affaires (vide = sans limite) et
/// taux en % (« 2,5 »).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Tranche {
    #[serde(default)]
    pub jusqua: String,
    #[serde(default)]
    pub taux: String,
}

/// Chiffre d'affaires du mois et barème du contrat.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CommissionBareme {
    #[serde(default)]
    pub ca: String,
    #[serde(default)]
    pub tranches: Vec<Tranche>,
    /// Rendu : détail tranche par tranche, pour l'écran.
    #[serde(default, skip_deserializing)]
    pub detail: Vec<PartTranche>,
}

/// Part d'une tranche dans le calcul, pour l'affichage.
#[derive(Debug, Clone, Default, Serialize)]
pub struct PartTranche {
    #[serde(with = "rust_decimal::serde::str")] pub de: Decimal,
    #[serde(with = "rust_decimal::serde::str_option")] pub a: Option<Decimal>,
    #[serde(with = "rust_decimal::serde::str")] pub assiette: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub taux: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub montant: Decimal,
}

fn nombre(v: &str) -> Option<Decimal> {
    let t = v.trim().replace(',', ".").replace([' ', '\u{a0}', '\u{202f}'], "");
    if t.is_empty() { return None; }
    t.parse::<Decimal>().ok().filter(|d| *d >= Decimal::ZERO)
}

fn fr(d: Decimal) -> String {
    d.normalize().to_string().replace('.', ",")
}

impl CommissionBareme {
    pub fn ca(&self) -> Option<Decimal> { nombre(&self.ca) }

    /// Tranches lues dans l'ordre : (borne haute, taux en fraction). Une
    /// tranche sans taux est ignorée ; les bornes doivent croître, la
    /// dernière peut être sans limite. None si le barème est incohérent.
    pub fn bareme(&self) -> Option<Vec<(Option<Decimal>, Decimal)>> {
        let mut v = Vec::new();
        let mut precedente = Decimal::ZERO;
        for t in self.tranches.iter().take(TRANCHES_MAX) {
            let Some(taux) = nombre(&t.taux) else { continue };
            if taux > Decimal::from(100) { return None; }
            let borne = nombre(&t.jusqua);
            if let Some(b) = borne {
                if b <= precedente { return None; }
                precedente = b;
            }
            v.push((borne, taux / Decimal::from(100)));
            if borne.is_none() { break; }
        }
        (!v.is_empty()).then_some(v)
    }

    /// Détail tranche par tranche ; vide si rien à calculer.
    pub fn parts(&self) -> Vec<PartTranche> {
        let (Some(ca), Some(bareme)) = (self.ca(), self.bareme()) else { return Vec::new() };
        let mut de = Decimal::ZERO;
        let mut out = Vec::new();
        for (borne, taux) in bareme {
            if ca <= de { break; }
            let haut = borne.map_or(ca, |b| b.min(ca));
            let assiette = haut - de;
            out.push(PartTranche { de, a: borne, assiette, taux, montant: (assiette * taux).round_dp(2) });
            match borne { Some(b) => de = b, None => break }
        }
        out
    }

    pub fn montant(&self) -> Decimal {
        self.parts().iter().map(|p| p.montant).sum()
    }

    /// Chiffre d'affaires au-delà de la dernière borne : non commissionné.
    pub fn hors_bareme(&self) -> Decimal {
        let (Some(ca), Some(bareme)) = (self.ca(), self.bareme()) else { return Decimal::ZERO };
        match bareme.last() {
            Some((Some(b), _)) if ca > *b => ca - *b,
            _ => Decimal::ZERO,
        }
    }
}

/// Libellé de la ligne : chiffre d'affaires et barème.
pub fn libelle(c: &CommissionBareme) -> String {
    let ca = c.ca().map(fr).unwrap_or_default();
    format!("Commission sur chiffre d'affaires de {ca} € (barème progressif)")
}

/// Pose l'élément de commission. Idempotent : l'élément déjà posé est retiré.
pub fn appliquer(s: &mut Salarie) {
    let ancien: Decimal = s.elements.iter().filter(|e| e.code == CODE).map(|e| e.montant).sum();
    s.elements.retain(|e| e.code != CODE);
    s.salaire_brut -= ancien;
    let Some(c) = s.commission_bareme.as_mut() else { return };
    c.detail = c.parts();
    let c = c.clone();
    let m = c.montant();
    if m <= Decimal::ZERO { return; }
    s.salaire_brut += m;
    s.elements.push(ElementRemuneration {
        code: CODE.into(),
        libelle: libelle(&c),
        montant: m,
        nature: NatureElement::Commission,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn c(ca: &str, t: &[(&str, &str)]) -> CommissionBareme {
        CommissionBareme {
            ca: ca.into(),
            tranches: t.iter().map(|(j, x)| Tranche { jusqua: j.to_string(), taux: x.to_string() }).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn progressif_par_tranches() {
        // 19 000 € : 10 000 à 2 % + 5 000 à 4 % + 4 000 à 6 % = 200 + 200 + 240.
        let b = c("19 000", &[("10000", "2"), ("15000", "4"), ("", "6")]);
        assert_eq!(b.montant(), dec!(640));
        assert_eq!(b.parts().len(), 3);
        assert_eq!(b.hors_bareme(), Decimal::ZERO);
        // Sous la première borne : une seule tranche.
        assert_eq!(c("8000", &[("10000", "2"), ("", "6")]).montant(), dec!(160));
    }

    #[test]
    fn bornes_et_saisies() {
        // Dernière borne fixée : au-delà, rien.
        let b = c("20000", &[("10000", "2"), ("15000", "4")]);
        assert_eq!(b.montant(), dec!(400));
        assert_eq!(b.hors_bareme(), dec!(5000));
        // Bornes décroissantes : barème refusé.
        assert!(c("20000", &[("15000", "2"), ("10000", "4")]).bareme().is_none());
        // Taux à virgule.
        assert_eq!(c("1000", &[("", "2,5")]).montant(), dec!(25));
        assert_eq!(c("", &[("", "2")]).montant(), Decimal::ZERO);
    }
}

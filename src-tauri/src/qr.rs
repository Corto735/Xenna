//! QR code du code de conformité : combien de QR il faut pour le porter, de
//! quelle taille, à chaque niveau de correction d'erreur.
//!
//! Un QR code porte au plus 2 953 octets (version 40, niveau L) en mode
//! binaire ; le code de conformité (`XP1.` + base64url) en fait souvent plus de
//! 2 000. Au-delà de la capacité d'un seul symbole, le code est coupé en parts
//! égales, une par QR. Rien n'est stocké : pur calcul, par `qrcodegen`.

use qrcodegen::{QrCode, QrCodeEcc, QrSegment, Version};
use serde::Serialize;

/// Un symbole : sa version (1 à 40), son côté en modules (sans la marge) et
/// son dessin SVG (marge de 4 modules comprise).
#[derive(Debug, Clone, Serialize)]
pub struct Symbole {
    pub version: u8,
    pub modules: i32,
    pub octets: usize,
    pub svg: String,
}

/// Ce que demande un niveau de correction : nombre de symboles et le plus
/// grand d'entre eux.
#[derive(Debug, Clone, Serialize)]
pub struct Niveau {
    /// L (7 %), M (15 %), Q (25 %), H (30 %) de mots de code restaurables.
    pub niveau: &'static str,
    pub restauration: &'static str,
    pub symboles: usize,
    pub version: u8,
    pub modules: i32,
}

/// Plan complet : octets du code, coût à chaque niveau, et les symboles
/// dessinés au niveau le plus compact (L).
#[derive(Debug, Clone, Serialize)]
pub struct PlanQr {
    pub octets: usize,
    pub niveaux: Vec<Niveau>,
    pub dessin: Vec<Symbole>,
}

const NIVEAUX: [(QrCodeEcc, &str, &str); 4] = [
    (QrCodeEcc::Low, "L", "7 %"),
    (QrCodeEcc::Medium, "M", "15 %"),
    (QrCodeEcc::Quartile, "Q", "25 %"),
    (QrCodeEcc::High, "H", "30 %"),
];

/// Marge blanche autour du symbole, en modules (zone de silence de la norme).
const MARGE: i32 = 4;

fn encoder(octets: &[u8], ecl: QrCodeEcc) -> Option<QrCode> {
    let seg = QrSegment::make_bytes(octets);
    QrCode::encode_segments_advanced(&[seg], ecl, Version::MIN, Version::MAX, None, false).ok()
}

/// Coupe en `n` parts égales (la dernière éventuellement plus courte).
fn parts(octets: &[u8], n: usize) -> Vec<&[u8]> {
    let taille = octets.len().div_ceil(n).max(1);
    octets.chunks(taille).collect()
}

/// Le moins de symboles possible à ce niveau.
fn symboles(octets: &[u8], ecl: QrCodeEcc) -> Vec<(QrCode, usize)> {
    for n in 1..=64 {
        let v: Option<Vec<_>> = parts(octets, n).into_iter().map(|p| encoder(p, ecl).map(|q| (q, p.len()))).collect();
        if let Some(v) = v { return v; }
    }
    Vec::new()
}

/// SVG d'un symbole : un seul chemin, un rectangle par suite de modules noirs.
pub fn svg(q: &QrCode) -> String {
    let n = q.size();
    let cote = n + 2 * MARGE;
    let mut d = String::new();
    // Une suite de modules noirs d'une même rangée = un seul rectangle.
    for y in 0..n {
        let mut x = 0;
        while x < n {
            if !q.get_module(x, y) { x += 1; continue; }
            let debut = x;
            while x < n && q.get_module(x, y) { x += 1; }
            d.push_str(&format!("M{},{}h{}v1h-{}z", debut + MARGE, y + MARGE, x - debut, x - debut));
        }
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {cote} {cote}\" shape-rendering=\"crispEdges\">\
         <rect width=\"{cote}\" height=\"{cote}\" fill=\"#fff\"/><path d=\"{d}\" fill=\"#000\"/></svg>"
    )
}

/// Plan des QR codes pour un texte.
pub fn plan(texte: &str) -> PlanQr {
    let octets = texte.as_bytes();
    let mut niveaux = Vec::new();
    let mut dessin = Vec::new();
    for (i, (ecl, nom, rest)) in NIVEAUX.iter().enumerate() {
        let s = symboles(octets, *ecl);
        let plus_grand = s.iter().max_by_key(|(q, _)| q.size());
        niveaux.push(Niveau {
            niveau: nom,
            restauration: rest,
            symboles: s.len(),
            version: plus_grand.map_or(0, |(q, _)| q.version().value()),
            modules: plus_grand.map_or(0, |(q, _)| q.size()),
        });
        if i == 0 {
            dessin = s.iter().map(|(q, n)| Symbole {
                version: q.version().value(), modules: q.size(), octets: *n, svg: svg(q),
            }).collect();
        }
    }
    PlanQr { octets: octets.len(), niveaux, dessin }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn court_tient_dans_un_symbole() {
        let p = plan("XP1.abc");
        assert_eq!(p.octets, 7);
        assert!(p.niveaux.iter().all(|n| n.symboles == 1));
        assert_eq!(p.niveaux[0].version, 1);
        assert_eq!(p.niveaux[0].modules, 21);
        assert!(p.dessin[0].svg.starts_with("<svg"));
    }

    #[test]
    fn long_se_coupe() {
        // 3 000 octets : au-delà de 2 953 (version 40, L) → deux symboles en L ;
        // en H (1 273 octets au plus par symbole), trois.
        let t = "A".repeat(3000);
        let p = plan(&t);
        assert_eq!(p.niveaux[0].symboles, 2);
        assert_eq!(p.niveaux[3].symboles, 3);
        assert_eq!(p.dessin.len(), 2);
        assert_eq!(p.dessin.iter().map(|s| s.octets).sum::<usize>(), 3000);
        // 2 900 octets : un seul symbole en L, version 40 (177 modules).
        let p = plan(&"A".repeat(2900));
        assert_eq!((p.niveaux[0].symboles, p.niveaux[0].version, p.niveaux[0].modules), (1, 40, 177));
    }
}

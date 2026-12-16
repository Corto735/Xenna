// Code de conformité : la preuve qu'un bulletin a été produit par Xenna Paie.
//
// Ce n'est PAS un hash : un hash ne contient rien, on n'en retrouverait ni la
// date, ni la version, ni les montants. C'est un scellé autoportant : le
// bulletin, compressé puis chiffré et authentifié (AES-256-GCM) par le serveur.
// Rien n'est stocké — la promesse « aucune donnée collectée » tient — et une
// seule lettre changée rend le code invalide (étiquette GCM).
//
// Ce que le code atteste : ce contenu est sorti du moteur de Xenna Paie, dans
// la version et à l'instant qu'il indique. Il n'atteste PAS que le bulletin
// soit juste : c'est un simulateur. Le serveur recalcule lui-même le bulletin à
// partir de la saisie (jamais un bulletin envoyé par le navigateur, qu'on
// pourrait falsifier avant de le faire sceller).
//
// Format : `XP1.` + base64url(nonce ‖ chiffré), le clair étant le JSON de
// `Scelle` compressé (deflate). Le préfixe est aussi la donnée associée GCM :
// un code d'un autre format ne s'ouvre pas avec cette clé.

use std::io::{Read, Write};

use aes_gcm::{
    aead::{Aead, Payload},
    Aes256Gcm, Key, KeyInit, Nonce,
};
use base64::Engine;
use hmac::{Hmac, Mac};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::Sha256;

use crate::models::Bulletin;

pub const PREFIXE: &str = "XP1.";
pub const LOGICIEL: &str = "Xenna Paie";
/// Taille maximale d'un code accepté à l'ouverture (garde-fou contre un envoi
/// démesuré ; un bulletin France tient en 3 Ko environ).
const TAILLE_MAX: usize = 64 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LigneScellee {
    pub code: String,
    pub libelle: String,
    pub base: String,
    pub taux_sal: String,
    pub montant_sal: String,
    pub taux_pat: String,
    pub montant_pat: String,
}

/// Contenu d'un code : ce que le vérificateur restitue, lisible tel quel.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scelle {
    pub format: u8,
    pub logiciel: String,
    pub version: String,
    /// Instant de production, UTC, RFC 3339.
    pub produit_le: String,
    /// Saisie telle que reçue (salarié, date de paie, absence, net visé) : de
    /// quoi refaire le calcul.
    pub saisie: serde_json::Value,
    pub devise: String,
    pub brut: String,
    pub net_imposable: String,
    pub net_a_payer: String,
    pub cout_total_employeur: String,
    /// Prélèvement à la source (taux, montant…), s'il y en a un.
    pub pas: Option<serde_json::Value>,
    pub lignes: Vec<LigneScellee>,
    pub frais: serde_json::Value,
    pub avantages: serde_json::Value,
}

impl Scelle {
    pub fn depuis(b: &Bulletin, saisie: serde_json::Value, version: &str) -> Self {
        Scelle {
            format: 1,
            logiciel: LOGICIEL.into(),
            version: version.into(),
            produit_le: chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
            saisie,
            devise: b.devise.clone(),
            brut: b.brut.to_string(),
            net_imposable: b.net_imposable.to_string(),
            net_a_payer: b.net_a_payer.to_string(),
            cout_total_employeur: b.cout_total_employeur.to_string(),
            pas: b.pas.as_ref().and_then(|p| serde_json::to_value(p).ok()),
            lignes: b.cotisations.iter().map(|c| LigneScellee {
                code: c.code.clone(),
                libelle: c.libelle.clone(),
                base: c.base.to_string(),
                taux_sal: c.taux_sal.to_string(),
                montant_sal: c.montant_sal.to_string(),
                taux_pat: c.taux_pat.to_string(),
                montant_pat: c.montant_pat.to_string(),
            }).collect(),
            frais: serde_json::to_value(&b.frais_professionnels).unwrap_or_default(),
            avantages: serde_json::to_value(&b.avantages_nature).unwrap_or_default(),
        }
    }
}

/// Clé propre aux codes de conformité, dérivée de la clé maîtresse : un code ne
/// s'ouvre pas avec la clé des e-mails, et inversement.
fn cle(maitresse: &[u8; 32]) -> [u8; 32] {
    let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(maitresse).expect("HMAC accepte toute longueur de clé");
    mac.update(b"xenna-paie/conformite/v1");
    mac.finalize().into_bytes().into()
}

pub fn sceller(s: &Scelle, maitresse: &[u8; 32]) -> Result<String, String> {
    let json = serde_json::to_vec(s).map_err(|e| e.to_string())?;
    let mut z = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
    z.write_all(&json).map_err(|e| e.to_string())?;
    let clair = z.finish().map_err(|e| e.to_string())?;

    let k = cle(maitresse);
    let chiffre = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&k));
    let mut nonce = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce);
    let ct = chiffre
        .encrypt(Nonce::from_slice(&nonce), Payload { msg: &clair, aad: PREFIXE.as_bytes() })
        .map_err(|_| "chiffrement impossible".to_string())?;
    let mut octets = nonce.to_vec();
    octets.extend(ct);
    Ok(format!("{PREFIXE}{}", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(octets)))
}

const INVALIDE: &str = "Code invalide ou altéré : il n'a pas été produit par Xenna Paie, ou il a été modifié.";

/// Ouvre un code collé tel quel, ou un texte qui le contient : un copier-coller
/// depuis le PDF ramène souvent la phrase d'avant et le paragraphe d'après, sans
/// ligne vide entre eux. On part de `XP1.` et on ne garde que les groupes du
/// code (16 caractères, le dernier plus court) ; comme un mot du paragraphe
/// suivant peut ressembler à un groupe, on essaie les longueurs candidates de la
/// plus longue à la plus courte : seule la bonne passe l'authentification GCM.
pub fn ouvrir(texte: &str, maitresse: &[u8; 32]) -> Result<Scelle, String> {
    if texte.len() > TAILLE_MAX {
        return Err(INVALIDE.into());
    }
    // Chaque occurrence du préfixe est un départ possible : le texte collé peut
    // le citer avant le code lui-même.
    texte.match_indices(PREFIXE)
        .find_map(|(debut, _)| ouvrir_depuis(&texte[debut..], maitresse))
        .ok_or_else(|| INVALIDE.to_string())
}

/// Lit le code à partir d'un préfixe, groupe par groupe (voir `ouvrir`).
fn ouvrir_depuis(texte: &str, maitresse: &[u8; 32]) -> Option<Scelle> {
    let b64 = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    let mut code = String::new();
    let mut candidats: Vec<String> = Vec::new();
    for (i, jeton) in texte.split_whitespace().enumerate() {
        let corps = if i == 0 { &jeton[PREFIXE.len()..] } else { jeton };
        if corps.is_empty() && i > 0 || !corps.chars().all(b64) {
            break;
        }
        code.push_str(jeton);
        candidats.push(code.clone());
        // Code collé d'un bloc (sans groupes) ou dernier groupe : on s'arrête.
        if jeton.chars().count() != 16 {
            break;
        }
    }
    candidats.iter().rev().find_map(|c| ouvrir_code(c, maitresse).ok())
}

/// Ouvre un code exact, sans blanc ni texte autour.
fn ouvrir_code(code: &str, maitresse: &[u8; 32]) -> Result<Scelle, String> {
    let corps = code.strip_prefix(PREFIXE).ok_or_else(|| INVALIDE.to_string())?;
    let octets = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(corps)
        .map_err(|_| INVALIDE.to_string())?;
    if octets.len() < 12 + 16 {
        return Err(INVALIDE.into());
    }
    let (nonce, ct) = octets.split_at(12);
    let k = cle(maitresse);
    let clair = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&k))
        .decrypt(Nonce::from_slice(nonce), Payload { msg: ct, aad: PREFIXE.as_bytes() })
        .map_err(|_| INVALIDE.to_string())?;
    // Borne de décompression : un code authentique ne dépasse jamais quelques
    // dizaines de Ko une fois ouvert.
    let mut json = Vec::new();
    flate2::read::DeflateDecoder::new(&clair[..])
        .take(1024 * 1024)
        .read_to_end(&mut json)
        .map_err(|_| INVALIDE.to_string())?;
    serde_json::from_slice(&json).map_err(|_| INVALIDE.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exemple() -> Scelle {
        Scelle {
            format: 1,
            logiciel: LOGICIEL.into(),
            version: "0.2.0".into(),
            produit_le: "2026-12-16T17:00:00Z".into(),
            saisie: serde_json::json!({ "datePaie": "2026-12-31" }),
            devise: "EUR".into(),
            brut: "2500.00".into(),
            net_imposable: "2000.00".into(),
            net_a_payer: "1950.00".into(),
            cout_total_employeur: "3300.00".into(),
            pas: None,
            lignes: vec![],
            frais: serde_json::json!([]),
            avantages: serde_json::json!([]),
        }
    }

    #[test]
    fn aller_retour_et_blancs_ignores() {
        let k = [7u8; 32];
        let code = sceller(&exemple(), &k).unwrap();
        assert!(code.starts_with(PREFIXE));
        // Coupé en groupes comme dans le PDF : s'ouvre quand même.
        let coupe: String = code.chars().collect::<Vec<_>>().chunks(16)
            .map(|c| c.iter().collect::<String>()).collect::<Vec<_>>().join(" \n");
        let s = ouvrir(&coupe, &k).unwrap();
        assert_eq!(s.brut, "2500.00");
        assert_eq!(s.version, "0.2.0");
    }

    #[test]
    fn une_lettre_changee_invalide_le_code() {
        let k = [7u8; 32];
        let code = sceller(&exemple(), &k).unwrap();
        let mut c: Vec<char> = code.chars().collect();
        let i = c.len() / 2;
        c[i] = if c[i] == 'A' { 'B' } else { 'A' };
        assert!(ouvrir(&c.into_iter().collect::<String>(), &k).is_err());
        // Autre clé : refusé aussi.
        assert!(ouvrir(&code, &[8u8; 32]).is_err());
        assert!(ouvrir("n'importe quoi", &k).is_err());
    }

    #[test]
    fn code_retrouve_dans_un_copier_coller_du_pdf() {
        let k = [7u8; 32];
        // Plusieurs codes : l'un finira tôt ou tard sur un groupe de 16 pile,
        // cas où le premier mot du paragraphe suivant ressemble à un groupe.
        for _ in 0..20 {
            let code = sceller(&exemple(), &k).unwrap();
            let groupes: String = code.chars().collect::<Vec<_>>().chunks(16)
                .map(|c| c.iter().collect::<String>()).collect::<Vec<_>>().join(" ");
            let texte = format!("… copier le code (il commence par XP1. et va jusqu'au bout) :\n{groupes}\nLe bulletin regroupe les cotisations. Elle ne fait pas partie du bulletin.");
            assert_eq!(ouvrir(&texte, &k).unwrap().brut, "2500.00");
            let colle = format!("{groupes} Abcdefghijklmnop suite");
            assert_eq!(ouvrir(&colle, &k).unwrap().brut, "2500.00");
        }
    }
}

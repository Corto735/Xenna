//! Aargo — coffre-fort amnésique. Tout le chiffrement se fait DANS LE NAVIGATEUR
//! (ce crate compilé en WebAssembly) : le serveur ne voit jamais ni le texte, ni
//! la phrase secrète, ni la clé du coffre.
//!
//! # Les deux clés
//! - la **phrase secrète**, choisie par l'utilisateur ;
//! - la **clé du coffre** (`AARGO1-…`), 32 octets tirés au hasard par le
//!   navigateur et remis une seule fois. C'est la graine d'une paire de clés
//!   ML-KEM-1024 : la clé du coffre EST la clé privée post-quantique.
//!
//! # Dérivations (HKDF-SHA-512, sel « Aargo v1 »)
//! De la graine G : l'identifiant du dépôt (16 octets), le sel d'Argon2id
//! (16 octets) et l'aléa de génération ML-KEM (64 octets). Sans G, on ne peut
//! même pas désigner le dépôt.
//!
//! P = Argon2id(phrase, sel ; 64 Mio, 3 passes) ralentit les essais.
//! - clé d'accès A = HKDF(P ‖ G) : envoyée au serveur pour ouvrir ; il n'en
//!   garde que SHA-256(A), compte les essais ratés (5 au plus) et détruit le
//!   dépôt à la première ouverture réussie. A ne permet pas de déchiffrer.
//! - clé de chiffrement K = HKDF(P ‖ ss ‖ G), où ss est le secret ML-KEM
//!   encapsulé vers la clé publique issue de G. K ne quitte jamais le navigateur.
//!
//! Texte chiffré par XChaCha20-Poly1305 (clé de 256 bits, nonce de 192 bits),
//! l'identifiant en donnée associée.
//!
//! # Honnêteté
//! Face à un ordinateur quantique, la sécurité repose sur la taille des clés
//! symétriques (256 bits, soit 128 bits face à l'algorithme de Grover) et sur
//! ML-KEM-1024 (catégorie 5 du NIST). ML-KEM n'apporte ici pas de secret de
//! plus que la graine elle-même — ss se recalcule de G et de la capsule — mais
//! il fait de la clé du coffre une vraie clé privée post-quantique, ce que le
//! prototype veut montrer.
//!
//! Aucun hasard n'est tiré ici : le navigateur le fournit
//! (`crypto.getRandomValues`), ce qui évite toute dépendance à `getrandom` et
//! toute liaison JavaScript générée. Le module WASM n'importe RIEN.

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use hkdf::Hkdf;
use libcrux_ml_kem::mlkem1024;
use sha2::{Digest, Sha256, Sha512};
use zeroize::Zeroize;

pub const PREFIXE_CLE: &str = "AARGO1-";
pub const MAX_CARACTERES: usize = 300;
pub const TAILLE_GRAINE: usize = 32;
pub const TAILLE_ID: usize = 16;
pub const TAILLE_NONCE: usize = 24;
pub const TAILLE_KEM: usize = 1568;
/// Mémoire d'Argon2id, en Kio (64 Mio), passes, parallélisme.
pub const ARGON_M: u32 = 64 * 1024;
pub const ARGON_T: u32 = 3;
pub const ARGON_P: u32 = 1;

const SEL_HKDF: &[u8] = b"Aargo v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Erreur {
    TexteVide = 1,
    TexteTropLong = 2,
    PhraseVide = 3,
    Argon = 4,
    Dechiffrement = 5,
    Taille = 6,
}

struct Derive {
    id: [u8; TAILLE_ID],
    sel: [u8; 16],
    alea_kem: [u8; 64],
}

impl Drop for Derive {
    fn drop(&mut self) {
        self.alea_kem.zeroize();
    }
}

fn deriver(graine: &[u8; TAILLE_GRAINE]) -> Derive {
    let hk = Hkdf::<Sha512>::new(Some(SEL_HKDF), graine);
    let mut d = Derive { id: [0; TAILLE_ID], sel: [0; 16], alea_kem: [0; 64] };
    hk.expand(b"aargo/v1/id", &mut d.id).expect("longueur HKDF valide");
    hk.expand(b"aargo/v1/argon2/sel", &mut d.sel).expect("longueur HKDF valide");
    hk.expand(b"aargo/v1/ml-kem/keygen", &mut d.alea_kem).expect("longueur HKDF valide");
    d
}

/// P = Argon2id(phrase, sel).
fn etirer(phrase: &[u8], sel: &[u8; 16]) -> Result<[u8; 32], Erreur> {
    if phrase.is_empty() {
        return Err(Erreur::PhraseVide);
    }
    let params = Params::new(ARGON_M, ARGON_T, ARGON_P, Some(32)).map_err(|_| Erreur::Argon)?;
    let mut p = [0u8; 32];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(phrase, sel, &mut p)
        .map_err(|_| Erreur::Argon)?;
    Ok(p)
}

fn hkdf32(morceaux: &[&[u8]], info: &[u8]) -> [u8; 32] {
    let mut ikm: Vec<u8> = morceaux.concat();
    let hk = Hkdf::<Sha512>::new(Some(SEL_HKDF), &ikm);
    ikm.zeroize();
    let mut k = [0u8; 32];
    hk.expand(info, &mut k).expect("longueur HKDF valide");
    k
}

fn cle_acces(p: &[u8; 32], graine: &[u8; TAILLE_GRAINE]) -> [u8; 32] {
    hkdf32(&[p, graine], b"aargo/v1/acces")
}

fn cle_chiffrement(p: &[u8; 32], ss: &[u8], graine: &[u8; TAILLE_GRAINE]) -> [u8; 32] {
    hkdf32(&[p, ss, graine], b"aargo/v1/chiffrement")
}

/// Empreinte que le serveur garde de la clé d'accès (il la recalcule à
/// l'ouverture pour comparer).
pub fn verificateur(acces: &[u8; 32]) -> [u8; 32] {
    Sha256::digest(acces).into()
}

pub struct Depot {
    pub id: [u8; TAILLE_ID],
    pub verificateur: [u8; 32],
    pub nonce: [u8; TAILLE_NONCE],
    pub kem: Vec<u8>,
    pub chiffre: Vec<u8>,
}

/// Chiffre `texte` pour un dépôt. `graine`, `alea_encaps` et `nonce` viennent
/// du générateur aléatoire du navigateur.
pub fn deposer(
    texte: &str,
    phrase: &[u8],
    graine: &[u8; TAILLE_GRAINE],
    alea_encaps: [u8; 32],
    nonce: [u8; TAILLE_NONCE],
) -> Result<Depot, Erreur> {
    let n = texte.chars().count();
    if texte.trim().is_empty() {
        return Err(Erreur::TexteVide);
    }
    if n > MAX_CARACTERES {
        return Err(Erreur::TexteTropLong);
    }
    let d = deriver(graine);
    let mut p = etirer(phrase, &d.sel)?;

    let paire = mlkem1024::generate_key_pair(d.alea_kem);
    let (capsule, mut ss) = mlkem1024::encapsulate(paire.public_key(), alea_encaps);

    let mut acces = cle_acces(&p, graine);
    let mut k = cle_chiffrement(&p, &ss, graine);
    let chiffre = XChaCha20Poly1305::new((&k).into())
        .encrypt(XNonce::from_slice(&nonce), Payload { msg: texte.as_bytes(), aad: &d.id })
        .map_err(|_| Erreur::Dechiffrement)?;
    let verif = verificateur(&acces);

    p.zeroize();
    ss.zeroize();
    acces.zeroize();
    k.zeroize();
    Ok(Depot { id: d.id, verificateur: verif, nonce, kem: capsule.as_slice().to_vec(), chiffre })
}

/// Avant d'ouvrir : identifiant du dépôt, clé d'accès à présenter au serveur,
/// et P, gardé par l'appelant pour `ouvrir` (Argon2id ne tourne qu'une fois).
pub fn preparer(phrase: &[u8], graine: &[u8; TAILLE_GRAINE]) -> Result<([u8; TAILLE_ID], [u8; 32], [u8; 32]), Erreur> {
    let d = deriver(graine);
    let p = etirer(phrase, &d.sel)?;
    Ok((d.id, cle_acces(&p, graine), p))
}

/// Déchiffre ce que le serveur a rendu après une ouverture réussie.
pub fn ouvrir(
    p: &[u8; 32],
    graine: &[u8; TAILLE_GRAINE],
    kem: &[u8],
    nonce: &[u8],
    chiffre: &[u8],
) -> Result<String, Erreur> {
    let kem: [u8; TAILLE_KEM] = kem.try_into().map_err(|_| Erreur::Taille)?;
    if nonce.len() != TAILLE_NONCE {
        return Err(Erreur::Taille);
    }
    let d = deriver(graine);
    let paire = mlkem1024::generate_key_pair(d.alea_kem);
    let mut ss = mlkem1024::decapsulate(paire.private_key(), &kem.into());
    let mut k = cle_chiffrement(p, &ss, graine);
    let clair = XChaCha20Poly1305::new((&k).into())
        .decrypt(XNonce::from_slice(nonce), Payload { msg: chiffre, aad: &d.id })
        .map_err(|_| Erreur::Dechiffrement);
    ss.zeroize();
    k.zeroize();
    String::from_utf8(clair?).map_err(|_| Erreur::Dechiffrement)
}

// ── Interface WebAssembly ─────────────────────────────────────────────────────
// Sans wasm-bindgen : le JS réserve de la mémoire (`aargo_alloc`), y copie les
// entrées, appelle une fonction qui rend un pointeur vers [statut u8][longueur
// u32 LE][charge utile], lit, puis libère (`aargo_free`). Statut 0 = succès,
// sinon le code d'`Erreur`.
#[cfg(target_arch = "wasm32")]
mod wasm {
    use super::*;

    fn rendre(r: Result<Vec<u8>, Erreur>) -> *mut u8 {
        let (statut, charge) = match r {
            Ok(v) => (0u8, v),
            Err(e) => (e as u8, Vec::new()),
        };
        let mut out = Vec::with_capacity(5 + charge.len());
        out.push(statut);
        out.extend_from_slice(&(charge.len() as u32).to_le_bytes());
        out.extend_from_slice(&charge);
        let mut out = out.into_boxed_slice();
        let ptr = out.as_mut_ptr();
        core::mem::forget(out);
        ptr
    }

    unsafe fn tranche<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
        if len == 0 { &[] } else { core::slice::from_raw_parts(ptr, len) }
    }

    unsafe fn tableau<const N: usize>(ptr: *const u8) -> [u8; N] {
        tranche(ptr, N).try_into().expect("taille fixe")
    }

    #[no_mangle]
    pub extern "C" fn aargo_alloc(len: usize) -> *mut u8 {
        let mut v = vec![0u8; len].into_boxed_slice();
        let ptr = v.as_mut_ptr();
        core::mem::forget(v);
        ptr
    }

    /// Libère ET efface : les tampons portent des secrets.
    #[no_mangle]
    pub unsafe extern "C" fn aargo_free(ptr: *mut u8, len: usize) {
        if len == 0 {
            return;
        }
        let mut b = Box::from_raw(core::slice::from_raw_parts_mut(ptr, len));
        b.zeroize();
        drop(b);
    }

    /// Entrées : texte UTF-8, phrase UTF-8, aléa (32 graine + 32 encapsulation
    /// + 24 nonce). Sortie : id 16 | vérificateur 32 | nonce 24 | capsule 1568 | chiffré.
    #[no_mangle]
    pub unsafe extern "C" fn aargo_deposer(
        texte: *const u8, texte_len: usize,
        phrase: *const u8, phrase_len: usize,
        alea: *const u8,
    ) -> *mut u8 {
        let r = (|| {
            let texte = core::str::from_utf8(tranche(texte, texte_len)).map_err(|_| Erreur::Taille)?;
            let a = tranche(alea, 88);
            let graine: [u8; 32] = a[..32].try_into().unwrap();
            let encaps: [u8; 32] = a[32..64].try_into().unwrap();
            let nonce: [u8; 24] = a[64..88].try_into().unwrap();
            let d = deposer(texte, tranche(phrase, phrase_len), &graine, encaps, nonce)?;
            let mut out = Vec::new();
            out.extend_from_slice(&d.id);
            out.extend_from_slice(&d.verificateur);
            out.extend_from_slice(&d.nonce);
            out.extend_from_slice(&d.kem);
            out.extend_from_slice(&d.chiffre);
            Ok(out)
        })();
        rendre(r)
    }

    /// Entrées : phrase UTF-8, graine 32. Sortie : id 16 | accès 32 | P 32.
    #[no_mangle]
    pub unsafe extern "C" fn aargo_preparer(phrase: *const u8, phrase_len: usize, graine: *const u8) -> *mut u8 {
        let graine: [u8; 32] = tableau(graine);
        rendre(preparer(tranche(phrase, phrase_len), &graine).map(|(id, acces, p)| [&id[..], &acces[..], &p[..]].concat()))
    }

    /// Entrées : P 32, graine 32, capsule, nonce 24, chiffré. Sortie : texte UTF-8.
    #[no_mangle]
    pub unsafe extern "C" fn aargo_ouvrir(
        p: *const u8, graine: *const u8,
        kem: *const u8, kem_len: usize,
        nonce: *const u8,
        chiffre: *const u8, chiffre_len: usize,
    ) -> *mut u8 {
        let p: [u8; 32] = tableau(p);
        let graine: [u8; 32] = tableau(graine);
        rendre(
            ouvrir(&p, &graine, tranche(kem, kem_len), tranche(nonce, TAILLE_NONCE), tranche(chiffre, chiffre_len))
                .map(String::into_bytes),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: [u8; 32] = [7; 32];

    #[test]
    fn aller_retour() {
        let d = deposer("Le trésor est sous le troisième olivier.", b"phrase secrete", &G, [1; 32], [2; 24]).unwrap();
        assert_eq!(d.kem.len(), TAILLE_KEM);
        let (id, acces, p) = preparer(b"phrase secrete", &G).unwrap();
        assert_eq!(id, d.id);
        assert_eq!(verificateur(&acces), d.verificateur);
        assert_eq!(ouvrir(&p, &G, &d.kem, &d.nonce, &d.chiffre).unwrap(), "Le trésor est sous le troisième olivier.");
    }

    #[test]
    fn mauvaise_phrase_ou_mauvaise_cle() {
        let d = deposer("secret", b"bonne", &G, [1; 32], [2; 24]).unwrap();
        let (_, acces, p) = preparer(b"mauvaise", &G).unwrap();
        assert_ne!(verificateur(&acces), d.verificateur, "le serveur refuse");
        assert_eq!(ouvrir(&p, &G, &d.kem, &d.nonce, &d.chiffre), Err(Erreur::Dechiffrement));
        let (id, _, _) = preparer(b"bonne", &[8; 32]).unwrap();
        assert_ne!(id, d.id, "une autre clé du coffre désigne un autre dépôt");
    }

    #[test]
    fn bornes_du_texte() {
        assert_eq!(deposer("   ", b"p", &G, [1; 32], [2; 24]).err(), Some(Erreur::TexteVide));
        let long = "é".repeat(301);
        assert_eq!(deposer(&long, b"p", &G, [1; 32], [2; 24]).err(), Some(Erreur::TexteTropLong));
        assert!(deposer(&"é".repeat(300), b"p", &G, [1; 32], [2; 24]).is_ok());
        assert_eq!(deposer("x", b"", &G, [1; 32], [2; 24]).err(), Some(Erreur::PhraseVide));
    }

    #[test]
    fn chiffre_altere_refuse() {
        let mut d = deposer("secret", b"p", &G, [1; 32], [2; 24]).unwrap();
        let (_, _, p) = preparer(b"p", &G).unwrap();
        d.chiffre[0] ^= 1;
        assert_eq!(ouvrir(&p, &G, &d.kem, &d.nonce, &d.chiffre), Err(Erreur::Dechiffrement));
    }
}

//! Aargo — le côté serveur du coffre-fort amnésique (prototype, web seulement).
//!
//! Le chiffrement se fait dans le navigateur (crate `aargo/`, compilé en
//! WebAssembly). Le serveur ne reçoit que des octets opaques : une capsule
//! ML-KEM-1024, un nonce, un texte chiffré, l'identifiant du dépôt (dérivé de
//! la clé du coffre) et SHA-256 de la clé d'accès. Il n'a jamais ni le texte,
//! ni la phrase secrète, ni la clé du coffre, et ne pourrait rien déchiffrer.
//!
//! Ce qu'il fait respecter :
//! 1. **48 heures**, puis purge (toutes les 10 min) ; un coffre expiré est
//!    introuvable même avant la purge.
//! 2. **Lecture unique** : une ouverture réussie SUPPRIME le dépôt dans la même
//!    requête (`DELETE … RETURNING`) — deux ouvertures simultanées ne peuvent
//!    pas réussir toutes les deux.
//! 3. **Cinq essais** : chaque clé d'accès fausse décompte un essai ; au
//!    cinquième raté, le dépôt est détruit.
//! 4. **Amnésie** : aucune adresse IP, aucun journal du contenu ; la base tourne
//!    avec `secure_delete` (les octets supprimés sont écrasés) et un point de
//!    contrôle du journal suit chaque destruction. « Introuvable » ne dit pas si
//!    le coffre a existé, a été ouvert, détruit ou a expiré.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;

pub const ESSAIS: i64 = 5;
pub const DUREE_HEURES: i64 = 48;
const TAILLE_ID_HEX: usize = 32;
const TAILLE_VERIF: usize = 32;
const TAILLE_NONCE: usize = 24;
const TAILLE_KEM: usize = 1568;
/// 300 caractères de 4 octets au plus, plus l'étiquette Poly1305.
const CHIFFRE_MAX: usize = 300 * 4 + 16;
const CHIFFRE_MIN: usize = 1 + 16;
/// Garde-fou contre le remplissage : au-delà, les dépôts sont refusés.
const COFFRES_MAX: i64 = 20_000;

#[derive(Debug, Deserialize)]
pub struct Depot {
    pub id: String,
    pub verificateur: String,
    pub nonce: String,
    pub kem: String,
    pub chiffre: String,
}

#[derive(Debug, Deserialize)]
pub struct Ouverture {
    pub id: String,
    pub acces: String,
}

#[derive(Debug, Serialize)]
pub struct Contenu {
    pub nonce: String,
    pub kem: String,
    pub chiffre: String,
}

#[derive(Debug, PartialEq)]
pub enum Refus {
    Invalide(String),
    Plein,
    /// Introuvable : clé fausse, déjà ouvert, détruit ou expiré — on ne dit pas lequel.
    Introuvable,
    /// Clé d'accès fausse ; il reste n essais.
    Faux(i64),
    /// Cinquième essai raté : le dépôt vient d'être détruit.
    Detruit,
    Interne,
}

impl From<sqlx::Error> for Refus {
    fn from(e: sqlx::Error) -> Self {
        tracing::error!("aargo : {e}");
        Refus::Interne
    }
}

fn maintenant() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

fn octets(champ: &str, v: &str, taille: Option<usize>) -> Result<Vec<u8>, Refus> {
    let b = URL_SAFE_NO_PAD
        .decode(v.trim())
        .map_err(|_| Refus::Invalide(format!("{champ} : encodage invalide")))?;
    if let Some(t) = taille {
        if b.len() != t {
            return Err(Refus::Invalide(format!("{champ} : taille invalide")));
        }
    }
    Ok(b)
}

fn id_valide(id: &str) -> Result<(), Refus> {
    if id.len() == TAILLE_ID_HEX && id.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)) {
        Ok(())
    } else {
        Err(Refus::Introuvable)
    }
}

pub async fn init(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS aargo_coffres (
            id            TEXT PRIMARY KEY,
            verificateur  BLOB NOT NULL,
            nonce         BLOB NOT NULL,
            kem           BLOB NOT NULL,
            chiffre       BLOB NOT NULL,
            essais        INTEGER NOT NULL,
            expire_le     TEXT NOT NULL
        )"#,
    )
    .execute(pool)
    .await?;
    purger(pool).await?;
    Ok(())
}

/// Écrase le journal après une destruction (sans effet hors du mode WAL).
async fn oublier(pool: &SqlitePool) {
    let _ = sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)").execute(pool).await;
}

pub async fn purger(pool: &SqlitePool) -> Result<u64, sqlx::Error> {
    let n = sqlx::query("DELETE FROM aargo_coffres WHERE expire_le <= ?")
        .bind(maintenant())
        .execute(pool)
        .await?
        .rows_affected();
    if n > 0 {
        oublier(pool).await;
    }
    Ok(n)
}

/// Enregistre un dépôt ; rend sa date d'expiration.
pub async fn deposer(pool: &SqlitePool, d: &Depot) -> Result<String, Refus> {
    id_valide(&d.id).map_err(|_| Refus::Invalide("identifiant invalide".into()))?;
    let verif = octets("vérificateur", &d.verificateur, Some(TAILLE_VERIF))?;
    let nonce = octets("nonce", &d.nonce, Some(TAILLE_NONCE))?;
    let kem = octets("capsule", &d.kem, Some(TAILLE_KEM))?;
    let chiffre = octets("chiffré", &d.chiffre, None)?;
    if !(CHIFFRE_MIN..=CHIFFRE_MAX).contains(&chiffre.len()) {
        return Err(Refus::Invalide("texte chiffré de taille invalide".into()));
    }
    let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM aargo_coffres").fetch_one(pool).await?;
    if n >= COFFRES_MAX {
        return Err(Refus::Plein);
    }
    let expire = (chrono::Utc::now() + chrono::Duration::hours(DUREE_HEURES))
        .format("%Y-%m-%dT%H:%M:%SZ")
        .to_string();
    let r = sqlx::query(
        "INSERT INTO aargo_coffres (id, verificateur, nonce, kem, chiffre, essais, expire_le)
         VALUES (?, ?, ?, ?, ?, ?, ?) ON CONFLICT(id) DO NOTHING",
    )
    .bind(&d.id)
    .bind(verif)
    .bind(nonce)
    .bind(kem)
    .bind(chiffre)
    .bind(ESSAIS)
    .bind(&expire)
    .execute(pool)
    .await?;
    if r.rows_affected() == 0 {
        // 128 bits tirés au hasard qui se rencontrent : n'arrive pas.
        return Err(Refus::Invalide("identifiant déjà pris".into()));
    }
    Ok(expire)
}

/// Ouvre (et détruit) un dépôt si la clé d'accès est la bonne ; sinon décompte.
pub async fn ouvrir(pool: &SqlitePool, o: &Ouverture) -> Result<Contenu, Refus> {
    id_valide(&o.id)?;
    let acces = octets("clé d'accès", &o.acces, Some(32)).map_err(|_| Refus::Introuvable)?;
    let verif: Vec<u8> = Sha256::digest(&acces).to_vec();
    let now = maintenant();

    let ok: Option<(Vec<u8>, Vec<u8>, Vec<u8>)> = sqlx::query_as(
        "DELETE FROM aargo_coffres WHERE id = ? AND verificateur = ? AND expire_le > ?
         RETURNING nonce, kem, chiffre",
    )
    .bind(&o.id)
    .bind(&verif)
    .bind(&now)
    .fetch_optional(pool)
    .await?;
    if let Some((nonce, kem, chiffre)) = ok {
        oublier(pool).await;
        return Ok(Contenu {
            nonce: URL_SAFE_NO_PAD.encode(nonce),
            kem: URL_SAFE_NO_PAD.encode(kem),
            chiffre: URL_SAFE_NO_PAD.encode(chiffre),
        });
    }

    let reste: Option<(i64,)> = sqlx::query_as(
        "UPDATE aargo_coffres SET essais = essais - 1 WHERE id = ? AND expire_le > ? RETURNING essais",
    )
    .bind(&o.id)
    .bind(&now)
    .fetch_optional(pool)
    .await?;
    match reste {
        None => Err(Refus::Introuvable),
        Some((r,)) if r <= 0 => {
            sqlx::query("DELETE FROM aargo_coffres WHERE id = ?").bind(&o.id).execute(pool).await?;
            oublier(pool).await;
            Err(Refus::Detruit)
        }
        Some((r,)) => Err(Refus::Faux(r)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn base() -> SqlitePool {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        init(&pool).await.unwrap();
        pool
    }

    fn b64(v: &[u8]) -> String {
        URL_SAFE_NO_PAD.encode(v)
    }

    fn depot(acces: &[u8; 32]) -> Depot {
        Depot {
            id: "0123456789abcdef0123456789abcdef".into(),
            verificateur: b64(&Sha256::digest(acces)),
            nonce: b64(&[1; TAILLE_NONCE]),
            kem: b64(&[2; TAILLE_KEM]),
            chiffre: b64(&[3; 40]),
        }
    }

    fn ouverture(acces: &[u8; 32]) -> Ouverture {
        Ouverture { id: "0123456789abcdef0123456789abcdef".into(), acces: b64(acces) }
    }

    #[tokio::test]
    async fn lecture_unique() {
        let pool = base().await;
        deposer(&pool, &depot(&[9; 32])).await.unwrap();
        let c = ouvrir(&pool, &ouverture(&[9; 32])).await.unwrap();
        assert_eq!(c.chiffre, b64(&[3; 40]));
        assert_eq!(ouvrir(&pool, &ouverture(&[9; 32])).await.err(), Some(Refus::Introuvable));
    }

    #[tokio::test]
    async fn cinq_essais_puis_destruction() {
        let pool = base().await;
        deposer(&pool, &depot(&[9; 32])).await.unwrap();
        for reste in (1..ESSAIS).rev() {
            assert_eq!(ouvrir(&pool, &ouverture(&[8; 32])).await.err(), Some(Refus::Faux(reste)));
        }
        assert_eq!(ouvrir(&pool, &ouverture(&[8; 32])).await.err(), Some(Refus::Detruit));
        // Même la bonne clé ne trouve plus rien.
        assert_eq!(ouvrir(&pool, &ouverture(&[9; 32])).await.err(), Some(Refus::Introuvable));
    }

    #[tokio::test]
    async fn expire_introuvable_puis_purge() {
        let pool = base().await;
        deposer(&pool, &depot(&[9; 32])).await.unwrap();
        sqlx::query("UPDATE aargo_coffres SET expire_le = '2000-01-01T00:00:00Z'").execute(&pool).await.unwrap();
        assert_eq!(ouvrir(&pool, &ouverture(&[9; 32])).await.err(), Some(Refus::Introuvable));
        assert_eq!(purger(&pool).await.unwrap(), 1);
    }

    #[tokio::test]
    async fn tailles_controlees() {
        let pool = base().await;
        let mut d = depot(&[9; 32]);
        d.kem = b64(&[2; 10]);
        assert!(matches!(deposer(&pool, &d).await, Err(Refus::Invalide(_))));
        let mut d = depot(&[9; 32]);
        d.chiffre = b64(&[3; CHIFFRE_MAX + 1]);
        assert!(matches!(deposer(&pool, &d).await, Err(Refus::Invalide(_))));
        let mut d = depot(&[9; 32]);
        d.id = "../etc".into();
        assert!(matches!(deposer(&pool, &d).await, Err(Refus::Invalide(_))));
    }
}

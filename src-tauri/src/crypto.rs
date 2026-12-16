//! Clé maîtresse du serveur (`ENCRYPTION_KEY`), dont dérivent les clés des
//! scellés de conformité (`conformite.rs`).

use base64::Engine;

pub fn parse_encryption_key() -> [u8; 32] {
    match std::env::var("ENCRYPTION_KEY") {
        Ok(b64) => {
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(&b64)
                .expect("ENCRYPTION_KEY base64 invalide");
            bytes.try_into().expect("ENCRYPTION_KEY doit faire 32 bytes (openssl rand -base64 32)")
        }
        Err(_) => {
            tracing::warn!("ENCRYPTION_KEY non définie — utilisation d'une clé de développement INSÉCURISÉE");
            [0u8; 32]
        }
    }
}

// Potiidée : règles du budget de jetons et coût réel par différence de bulletins.
// Rejoue les vraies migrations sur une base jetable, comme fiabilite.rs.

use std::path::PathBuf;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::SqlitePool;

use xenna_paie_lib::db::{init_db, ContextPaie};
use xenna_paie_lib::potiidee::{bilan, Collegue, Don, Sorte};

async fn base_test() -> (SqlitePool, PathBuf) {
    let path = std::env::temp_dir().join(format!("xenna_potiidee_{}.db", std::process::id()));
    for s in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{}", path.display(), s));
    }
    (init_db(&path).await.expect("les migrations doivent passer"), path)
}

fn collegue(mat: &str, brut: Decimal, cadre: bool) -> Collegue {
    Collegue {
        mat: mat.into(),
        prenom: "Test".into(),
        nom: mat.into(),
        brut_mensuel: brut,
        etp: 100.0,
        cadre,
        anciennete: 5,
    }
}

fn don(mat: &str, sorte: Sorte) -> Don {
    Don { mat: mat.into(), sorte, motif: "A repris mon dossier pendant mon absence.".into() }
}

#[tokio::test]
async fn regles_et_cout_reel() {
    let (pool, path) = base_test().await;
    let ctx = ContextPaie::charger(&pool, NaiveDate::from_ymd_opt(2026, 6, 15).unwrap())
        .await
        .unwrap();
    let effectif = vec![
        collegue("BAS", dec!(2000), false),   // proche du SMIC : réduction générale en jeu
        collegue("HAUT", dec!(8000), true),   // au-delà : plus de réduction générale
    ];

    // Budget complet : 5 remerciements + 1 reconnaissance = 50 € brut.
    let mut dons: Vec<Don> = (0..5).map(|_| don("BAS", Sorte::Merci)).collect();
    dons.push(don("HAUT", Sorte::Reconnaissance));
    let b = bilan(&effectif, &dons, &ctx).expect("budget respecté");
    assert_eq!(b.restant_merci, 0);
    assert_eq!(b.restant_reco, 0);
    assert_eq!(b.prime_brute, dec!(50));
    for l in &b.lignes {
        eprintln!("{} : prime {} € → net +{} €, coût employeur +{} €", l.mat, l.prime_brute, l.net_en_plus, l.cout_employeur);
        assert_eq!(l.prime_brute, dec!(25));
        // Une prime coûte plus que sa valeur faciale, et rapporte moins en net.
        assert!(l.cout_employeur > l.prime_brute, "{} : coût {}", l.mat, l.cout_employeur);
        assert!(l.net_en_plus > Decimal::ZERO && l.net_en_plus < l.prime_brute, "{} : net {}", l.mat, l.net_en_plus);
    }

    // Au-delà du budget : refusé.
    let mut trop = dons.clone();
    trop.push(don("BAS", Sorte::Merci));
    assert!(bilan(&effectif, &trop, &ctx).is_err());
    let deux_reco = vec![don("BAS", Sorte::Reconnaissance), don("HAUT", Sorte::Reconnaissance)];
    assert!(bilan(&effectif, &deux_reco, &ctx).is_err());

    // Motif creux ou destinataire inconnu : refusé.
    let creux = vec![Don { mat: "BAS".into(), sorte: Sorte::Merci, motif: "  merci   ".into() }];
    assert!(bilan(&effectif, &creux, &ctx).is_err());
    assert!(bilan(&effectif, &[don("PERSONNE", Sorte::Merci)], &ctx).is_err());

    // Rien donné : rien ne coûte.
    let vide = bilan(&effectif, &[], &ctx).unwrap();
    assert_eq!(vide.cout_employeur, Decimal::ZERO);
    assert_eq!(vide.restant_merci, 5);

    pool.close().await;
    for s in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{}", path.display(), s));
    }
}

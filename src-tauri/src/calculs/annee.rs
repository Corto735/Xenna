use anyhow::{anyhow, Result};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::SqlitePool;

use crate::db::ContextPaie;
use crate::models::{LigneMensuelle, Salarie, SimulationAnnuelle, Statut};
use super::bulletin::generer_bulletin;
use super::cotisations::{fillon_coeff, fillon_tmax};

const MOIS_FR: [&str; 12] = [
    "Janvier", "Février", "Mars", "Avril", "Mai", "Juin",
    "Juillet", "Août", "Septembre", "Octobre", "Novembre", "Décembre (13e mois)",
];

/// Simule 12 bulletins mensuels avec Fillon annualisé et régularisation.
///
/// La régularisation corrige chaque mois l'écart entre :
/// - le Fillon théorique calculé sur les cumuls (brut et SMIC depuis janvier)
/// - le Fillon déjà versé les mois précédents
///
/// Cela permet de refléter fidèlement les hausses de SMIC en cours d'année
/// (ex : 3 revalorisations en 2022 : janvier, mai, août).
pub async fn generer_annee(
    pool: &SqlitePool,
    brut: Decimal,
    statut: Statut,
    annee: i32,
    etp: f64,
    effectif: Option<String>,
) -> Result<SimulationAnnuelle> {
    let mut lignes        = Vec::with_capacity(12);
    let mut brut_cumule   = Decimal::ZERO;
    let mut smic_cumule   = Decimal::ZERO;
    let mut fillon_verse  = Decimal::ZERO;  // cumul Fillon régularisé déjà versé

    // Ratio de proratisation temps partiel (ETP/100), borné comme dans le calcul mensuel.
    let etp_ratio: Decimal = format!("{:.6}", (etp / 100.0).clamp(0.0, 2.0))
        .parse()
        .unwrap_or(dec!(1));

    for mois in 1u32..=12 {
        let date = NaiveDate::from_ymd_opt(annee, mois, 1)
            .ok_or_else(|| anyhow!("Date invalide : {annee}-{mois:02}-01"))?;

        let ctx = ContextPaie::charger(pool, date).await?;

        // Décembre = salaire de base + 13e mois → brut doublé.
        let brut_mois = if mois == 12 { brut * dec!(2) } else { brut };

        // On génère un bulletin complet pour réutiliser toute la logique de
        // cotisations (SS, AGIRC-ARRCO, etc.) sans la dupliquer ici.
        // Le Fillon inclus dans ce bulletin est le calcul mensuel simple ;
        // on l'extrait séparément pour le remplacer par la version régularisée.
        let dummy = Salarie {
            nom: String::new(), prenom: String::new(),
            salaire_brut: brut_mois, statut: statut.clone(),
            alsace_moselle: false,
            pays: crate::models::Pays::France,
            canton: None,
            tarif_is: None,
            assujetti_is: false,
            regione: None,
            contratto_termine: false,
            province: None,
            steuerklasse: None,
            kinderlos: None,
            land: None,
            kirchenmitglied: None,
            region_be: None,
            etp,
            entreprise_adaptee: false,
            esat: false,
            convention_idcc: None,
            indemnites_repas: None,
            avantages_nature: Vec::new(),
            tranche_age_ea: None,
            // La projection annuelle modélise le salaire de base seul (comme les
            // primes et absences, non reportées) → pas d'heures supp/compl ici.
            heures_supp_25: 0.0,
            heures_supp_50: 0.0,
            heures_comp_10: 0.0,
            heures_comp_25: 0.0,
            heures_struct_25: 0.0,
            heures_struct_50: 0.0,
            salaire_base: None,
            // Effectif de l'entreprise : coefficient de la réduction générale
            // (seuil FNAL), le même pour le mois et pour la régularisation.
            effectif: effectif.clone(),
            anciennete: None,
            taux_pas: None,
            pas_zone: None,
            contrat_court: false,
            ccn_branche: None, ccn_categorie: None, ccn_coefficient: None,
            us_state: None,
            inde_regime: None,
            emirati_national: None,
        taux_at: None, taux_vm: None, mutuelle: None, prevoyance: None,
        };
        let bulletin = generer_bulletin(dummy, &ctx, None);

        // total_pat_brut = charges patronales hors Fillon.
        // On exclu REDUCTION_FILLON du cumul car on recalcule le montant
        // régularisé ci-dessous (fillon_verse/fillon_reg).
        let total_sal: Decimal = bulletin.cotisations.iter()
            .map(|c| c.montant_sal)
            .sum();
        let total_pat_brut: Decimal = bulletin.cotisations.iter()
            .filter(|c| c.code != "REDUCTION_FILLON")
            .map(|c| c.montant_pat)
            .sum();

        // Fillon mensuel simple (pour la colonne Δ régularisation)
        let fillon_simple = bulletin.cotisations.iter()
            .find(|c| c.code == "REDUCTION_FILLON")
            .map(|c| c.montant_pat.abs())
            .unwrap_or(Decimal::ZERO);

        // ── Fillon régularisé (annualisé sur les cumuls réels) ───────────
        // Le 13e mois de décembre entre dans brut_cumule → le coeff
        // est recalculé sur la rémunération annuelle totale, comme
        // l'exige la méthode URSSAF de régularisation annuelle.
        brut_cumule  += brut_mois;
        // Cumul du SMIC de référence Fillon (gelé au 1er janvier) : le coefficient
        // annualisé ne doit pas tenir compte d'une revalorisation en cours d'année.
        smic_cumule  += (ctx.smic_mensuel_fillon * etp_ratio).round_dp(2);

        let fillon_reg = fillon_regularise_mois(
            brut_cumule, smic_cumule, fillon_verse, effectif.as_deref(), &ctx,
        );
        fillon_verse += fillon_reg;

        lignes.push(LigneMensuelle {
            mois,
            mois_libelle:     MOIS_FR[(mois - 1) as usize].to_string(),
            brut:             brut_mois,
            smic:             ctx.smic_mensuel,
            smic_fillon:      ctx.smic_mensuel_fillon,
            pmss:             ctx.pmss,
            total_sal,
            total_pat_brut,
            fillon_simple,
            fillon_regularise: fillon_reg,
            net_a_payer:      bulletin.net_a_payer,
            cout_employeur:   (brut_mois + total_pat_brut - fillon_reg).round_dp(2),
        });
    }

    Ok(SimulationAnnuelle {
        annee,
        total_brut:     lignes.iter().map(|l| l.brut).sum(),
        total_fillon:   lignes.iter().map(|l| l.fillon_regularise).sum(),
        total_net:      lignes.iter().map(|l| l.net_a_payer).sum(),
        total_cout:     lignes.iter().map(|l| l.cout_employeur).sum(),
        total_sal:      lignes.iter().map(|l| l.total_sal).sum(),
        total_pat_brut: lignes.iter().map(|l| l.total_pat_brut).sum(),
        lignes,
    })
}

/// Fillon régularisé pour le mois N (méthode officielle annualisée).
///
/// Principe de la régularisation :
///   1. On calcule le Fillon THÉORIQUE cumulé depuis janvier, avec le coefficient
///      calculé sur les cumuls de brut et de SMIC (= moyenne pondérée si SMIC change).
///   2. On soustrait le Fillon déjà versé les mois précédents.
///   3. Le résultat est forcément ≥ 0 (on ne peut pas "rembourser" une réduction).
///
/// L'utilisation de `fillon_coeff(smic_cumule, brut_cumule, ctx)` applique
/// automatiquement la bonne formule (puissance 2019+ ou linéaire 2015-2018)
/// selon les paramètres chargés depuis la DB pour la date du mois en cours.
fn fillon_regularise_mois(
    brut_cumule:  Decimal,
    smic_cumule:  Decimal,
    fillon_verse: Decimal,
    effectif:     Option<&str>,
    ctx:          &ContextPaie,
) -> Decimal {
    if brut_cumule <= Decimal::ZERO {
        return Decimal::ZERO;
    }

    // Le ratio smic_cumule/brut_cumule représente la moyenne pondérée SMIC/brut
    // sur les mois écoulés → reflète correctement les revalorisations du SMIC en cours d'année.
    // Coefficient maximal selon l'effectif (seuil FNAL daté), comme au mois.
    let coeff = fillon_coeff(smic_cumule, brut_cumule, fillon_tmax(effectif, ctx).0, ctx);
    if coeff == Decimal::ZERO {
        return Decimal::ZERO;
    }

    let theorique_cumule = (brut_cumule * coeff).round_dp(2);
    (theorique_cumule - fillon_verse).max(Decimal::ZERO)
}

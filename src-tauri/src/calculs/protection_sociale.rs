//! Protection sociale complémentaire collective : complémentaire santé
//! (mutuelle d'entreprise) et prévoyance (incapacité, invalidité, décès).
//!
//! Régime (BOSS, « Protection sociale complémentaire ») :
//! - parts patronales dans l'assiette de la CSG/CRDS, sans abattement (CSS
//!   art. L136-1-1) et soumises au forfait social à partir de 11 salariés
//!   (CSS art. L137-15) : voir csg_contributions et contributions.rs ;
//! - part patronale SANTÉ réintégrée au net imposable ; parts salariales
//!   déductibles (CGI art. 83, 1° quater). Les limites d'exonération sociale
//!   et de déduction fiscale ne sont pas modélisées.
//! Les montants et taux viennent du contrat, saisi : rien en base.

use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use crate::db::ContextPaie;
use crate::models::{ContratCollectif, LigneCotisation, Salarie};

fn valeur(v: &str) -> Decimal {
    v.trim().replace(',', ".").parse::<Decimal>().ok().filter(|d| *d >= Decimal::ZERO).unwrap_or_default()
}

/// Base et parts (salariale, patronale) d'un contrat. Forfait : base nulle,
/// montants pris tels quels.
fn calculer(c: &ContratCollectif, brut: Decimal, plafond: Decimal, ctx: &ContextPaie)
    -> Option<(Decimal, Decimal, Decimal, Decimal, Decimal)> {
    let (s, p) = (valeur(&c.sal), valeur(&c.pat));
    let base = match c.assiette.as_str() {
        "forfait" => return Some((Decimal::ZERO, Decimal::ZERO, s.round_dp(2), Decimal::ZERO, p.round_dp(2)))
            .filter(|_| s + p > Decimal::ZERO),
        "pmss" => ctx.pmss,
        "brut" => brut,
        "t1" => brut.min(plafond),
        "t2" => (brut - plafond).max(Decimal::ZERO).min(plafond * dec!(3)),
        _ => return None,
    };
    if base <= Decimal::ZERO || s + p <= Decimal::ZERO || s > dec!(0.5) || p > dec!(0.5) {
        return None;
    }
    Some((base, s, (base * s).round_dp(2), p, (base * p).round_dp(2)))
}

/// Lignes MUTUELLE et PREVOYANCE_CONV du bulletin, et le montant de la part
/// patronale santé à réintégrer au net imposable.
pub fn lignes(brut: Decimal, salarie: &Salarie, plafond: Decimal, ctx: &ContextPaie) -> Vec<LigneCotisation> {
    let mut l = Vec::new();
    if let Some((base, ts, ms, tp, mp)) = salarie.mutuelle.as_ref().and_then(|c| calculer(c, brut, plafond, ctx)) {
        l.push(LigneCotisation {
            code: "MUTUELLE".into(),
            libelle: ctx.libelle("MUTUELLE", "Complémentaire santé (mutuelle d'entreprise)"),
            base, taux_sal: ts, montant_sal: ms, taux_pat: tp, montant_pat: mp,
            categorie: "Prévoyance".into(),
            explication: ctx.expl("MUTUELLE", "Complémentaire santé collective, obligatoire dans le privé \
                depuis 2016 (ANI du 11/01/2013), financée au moins pour moitié par l'employeur. Sa part \
                patronale entre dans l'assiette de la CSG/CRDS et dans votre revenu imposable ; votre part \
                en est déduite."),
            loi_ref: Some(ctx.loi_ref("CSS art. L911-7 — CGI art. 83")),
        });
    }
    if let Some((base, ts, ms, tp, mp)) = salarie.prevoyance.as_ref().and_then(|c| calculer(c, brut, plafond, ctx)) {
        l.push(LigneCotisation {
            code: "PREVOYANCE_CONV".into(),
            libelle: ctx.libelle("PREVOYANCE_CONV", "Prévoyance complémentaire (incapacité, invalidité, décès)"),
            base, taux_sal: ts, montant_sal: ms, taux_pat: tp, montant_pat: mp,
            categorie: "Prévoyance".into(),
            explication: ctx.expl("PREVOYANCE_CONV", "Prévoyance collective prévue par le contrat ou la \
                convention collective : elle complète les indemnités de la Sécurité sociale en cas \
                d'arrêt, d'invalidité ou de décès. Sa part patronale entre dans l'assiette de la CSG/CRDS \
                mais pas dans votre revenu imposable ; votre part en est déduite."),
            loi_ref: Some(ctx.loi_ref("CSS art. L136-1-1 et L137-15 — CGI art. 83")),
        });
    }
    l
}

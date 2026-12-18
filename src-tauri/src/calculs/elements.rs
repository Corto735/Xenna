// Éléments de rémunération typés (lot D du dossier des règles France).
//
// Une prime n'est pas un montant mais un montant ET une nature. Trois
// assiettes trient les éléments du mois, chacune selon sa règle ; la table
// `regle` est la SEULE déclaration de ces règles (le panneau du front en lit
// les verdicts et les clés de motif, jamais une copie).
//
// 1. SMIC — rémunération comparée au salaire minimum (C. trav. D3231-5 et
//    D3231-6). Tableau « Montants pris en compte dans le calcul du Smic »,
//    service-public.gouv.fr F2300 (vérifié le 1er décembre 2026) :
//    OUI salaire de base, avantages en nature, primes liées à la productivité ;
//    NON remboursements de frais, majorations pour heures supplémentaires,
//    participation et intéressement, primes d'ancienneté, d'assiduité ou
//    relatives à des conditions particulières de travail (insalubrité), primes
//    de vacances ou de fin d'année sauf versées par acomptes mensuels.
//    Sous le minimum, un complément différentiel est ajouté au brut (décision
//    de l'auteur, 18/12/2026) : c'est ce que la loi impose à l'employeur.
//
// 2. Taux horaire des heures supplémentaires — éléments versés en contrepartie
//    directe du travail ou inhérents à sa nature ; sont écartés ceux qui ne
//    dépendent pas du travail fourni, dont la prime d'ancienneté et le 13e mois
//    (Cass. soc. 22 juin 2017, n° 16-16.113 et s.). ATTENTION : l'attendu n'a
//    pas pu être relu (Légifrance refuse les robots) ; règle tirée du sommaire
//    de l'arrêt, à confronter au texte. L'assiduité, qui dépend de la présence
//    et non du travail fourni, est écartée par le même critère (déduction).
//
// 3. Dixième des congés payés (C. trav. L3141-24 à L3141-31). Tableau de
//    service-public.gouv.fr F33359 (vérifié le 6 février 2026) :
//    OUI salaire de base, majorations (heures supp., nuit…), primes
//    d'ancienneté et d'assiduité mensuelles, commissions, avantages en nature,
//    13e mois s'il n'est pas versé pour l'année périodes de travail et de
//    congés confondues ; NON prime de fin d'année, intéressement, participation,
//    prime de bilan, frais professionnels. F2258 : « toutes les sommes ayant le
//    caractère de salaire » entrent en compte. Hypothèse du simulateur (mois
//    isolé) : salaire constant, assiette annuelle = 12 × éléments mensuels admis
//    (décision de l'auteur, 18/12/2026 : le 13e mois versé pour l'année en est
//    exclu, Cass. soc. 8 juin 2011, n° 09-71056).
//
// Les natures que les pages ne nomment pas (prime exceptionnelle, nature
// « autre ») sont rangées par HYPOTHÈSE, et la clé de motif le dit.

use rust_decimal::prelude::FromPrimitive;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use crate::db::ContextPaie;
use crate::models::{
    AssiettesResult, ElementRemuneration, LigneComposition, LigneVerdict, NatureElement, Pays, Salarie,
};

/// Verdict d'une assiette : retenu ou non, et la clé du motif (texte côté
/// front, `src/textes.js`, préfixe `comp.`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Verdict {
    pub retenu: bool,
    pub motif: &'static str,
}

const fn oui(motif: &'static str) -> Verdict { Verdict { retenu: true, motif } }
const fn non(motif: &'static str) -> Verdict { Verdict { retenu: false, motif } }

/// Sort d'une nature dans les trois assiettes.
#[derive(Debug, Clone, Copy)]
pub struct Regle {
    pub smic: Verdict,
    pub taux_hs: Verdict,
    pub dixieme: Verdict,
}

/// La table des règles : une ligne par nature.
pub fn regle(n: NatureElement) -> Regle {
    use NatureElement::*;
    match n {
        Rendement => Regle {
            smic: oui("smic.productivite"),
            taux_hs: oui("hs.contrepartie"),
            dixieme: oui("cp.salaire"),
        },
        Commission => Regle {
            smic: oui("smic.productivite"),
            taux_hs: oui("hs.contrepartie"),
            dixieme: oui("cp.commission"),
        },
        Anciennete => Regle {
            smic: non("smic.anciennete"),
            taux_hs: non("hs.anciennete"),
            dixieme: oui("cp.anciennete"),
        },
        Assiduite => Regle {
            smic: non("smic.assiduite"),
            taux_hs: non("hs.assiduite"),
            dixieme: oui("cp.assiduite"),
        },
        Conditions => Regle {
            smic: non("smic.conditions"),
            taux_hs: oui("hs.nature_travail"),
            dixieme: oui("cp.salaire"),
        },
        Treizieme => Regle {
            smic: non("smic.annuelle"),
            taux_hs: non("hs.treizieme"),
            dixieme: non("cp.annuelle"),
        },
        Exceptionnelle => Regle {
            smic: non("smic.exceptionnelle"),
            taux_hs: non("hs.exceptionnelle"),
            dixieme: non("cp.exceptionnelle"),
        },
        Autre => Regle {
            smic: non("smic.autre"),
            taux_hs: non("hs.autre"),
            dixieme: oui("cp.autre"),
        },
        ComplementSmic => Regle {
            smic: oui("smic.complement"),
            taux_hs: oui("hs.complement"),
            dixieme: oui("cp.complement"),
        },
    }
}

/// Règle du salaire de base : retenu partout.
const BASE: Regle = Regle {
    smic: oui("smic.base"),
    taux_hs: oui("hs.base"),
    dixieme: oui("cp.base"),
};

/// Règle des avantages en nature (champ à part, `avantages_nature`). Le taux
/// des heures supp. ne les retient pas : aucune des sources lues ne le dit.
const AVANTAGES: Regle = Regle {
    smic: oui("smic.avantages"),
    taux_hs: non("hs.avantages"),
    dixieme: oui("cp.avantages"),
};

/// Écart toléré entre le brut et la somme base + éléments (centimes d'arrondi).
const TOLERANCE: Decimal = dec!(0.005);

/// Salaire de base du mois : `salaire_base` s'il est saisi, sinon le brut
/// diminué des éléments décrits.
pub fn base(s: &Salarie) -> Decimal {
    s.salaire_base.as_deref()
        .and_then(|v| v.parse::<Decimal>().ok())
        .filter(|v| *v > Decimal::ZERO)
        .unwrap_or_else(|| s.salaire_brut - somme(&s.elements))
        .max(Decimal::ZERO)
}

fn somme(elements: &[ElementRemuneration]) -> Decimal {
    elements.iter().map(|e| e.montant.max(Decimal::ZERO)).sum()
}

/// Éléments du mois : ceux décrits, plus ce qui dépasse la base sans être
/// décrit (nature « autre » : l'ancienne saisie, un brut envoyé par l'API).
pub fn elements_du_mois(s: &Salarie) -> Vec<ElementRemuneration> {
    let mut v: Vec<ElementRemuneration> = s.elements.iter()
        .filter(|e| e.montant > Decimal::ZERO)
        .cloned()
        .collect();
    let reste = s.salaire_brut - base(s) - somme(&s.elements);
    if reste > TOLERANCE {
        v.push(ElementRemuneration {
            code: "PRIME".into(),
            libelle: "Prime".into(),
            montant: reste.round_dp(2),
            nature: NatureElement::Autre,
        });
    }
    v
}

fn assiette(s: &Salarie, avantages: Decimal, choisir: fn(&Regle) -> Verdict) -> Decimal {
    let mut total = if choisir(&BASE).retenu { base(s) } else { Decimal::ZERO };
    for e in elements_du_mois(s) {
        if choisir(&regle(e.nature)).retenu {
            total += e.montant;
        }
    }
    if choisir(&AVANTAGES).retenu {
        total += avantages;
    }
    total
}

/// Rémunération du mois comparée au SMIC.
pub fn assiette_smic(s: &Salarie, avantages: Decimal) -> Decimal {
    assiette(s, avantages, |r| r.smic)
}

/// Rémunération mensuelle d'où se déduit le taux horaire des heures supp.
pub fn assiette_taux_hs(s: &Salarie) -> Decimal {
    assiette(s, Decimal::ZERO, |r| r.taux_hs)
}

/// Rémunération mensuelle admise au dixième des congés payés.
pub fn assiette_dixieme(s: &Salarie, avantages: Decimal) -> Decimal {
    assiette(s, avantages, |r| r.dixieme)
}

/// Éléments versés pour l'année ou une seule fois (13e mois, prime
/// exceptionnelle) : une absence du mois ne les réduit pas. Ils restent hors
/// de la base de la retenue, du maintien et des IJSS.
pub fn hors_prorata(s: &Salarie) -> Decimal {
    s.elements.iter()
        .filter(|e| matches!(e.nature, NatureElement::Treizieme | NatureElement::Exceptionnelle))
        .map(|e| e.montant.max(Decimal::ZERO))
        .sum()
}

/// Quotité de travail en fraction (1 = temps plein).
fn quotite(s: &Salarie) -> Decimal {
    Decimal::from_f64(s.etp / 100.0).unwrap_or(Decimal::ONE).round_dp(6)
}

/// SMIC du mois pour ce temps de travail : SMIC mensuel × quotité.
pub fn smic_minimum(s: &Salarie, ctx: &ContextPaie) -> Decimal {
    (ctx.smic_mensuel * quotite(s)).round_dp(2)
}

/// Le complément différentiel s'applique-t-il à ce salarié ? France privé,
/// hors ESAT (pas de contrat de travail : rémunération garantie, autres
/// règles), hors sondage de la paie inversée.
fn soumis_au_smic(s: &Salarie, ctx: &ContextPaie) -> bool {
    s.pays == Pays::France && !s.esat && !s.sans_complement_smic
        && ctx.smic_mensuel > Decimal::ZERO && quotite(s) > Decimal::ZERO
}

/// Complément différentiel SMIC du mois (0 si la rémunération admise atteint
/// le minimum).
pub fn complement_smic(s: &Salarie, avantages: Decimal, ctx: &ContextPaie) -> Decimal {
    if !soumis_au_smic(s, ctx) {
        return Decimal::ZERO;
    }
    let ecart = smic_minimum(s, ctx) - assiette_smic(s, avantages);
    if ecart > TOLERANCE { ecart.round_dp(2) } else { Decimal::ZERO }
}

/// Le salarié avec son complément SMIC : ajouté au brut et décrit comme un
/// élément, pour que les trois assiettes le voient.
pub fn avec_complement(s: &Salarie, complement: Decimal) -> Salarie {
    let mut c = s.clone();
    if complement > Decimal::ZERO {
        // Le salaire de base est figé AVANT d'ajouter l'élément : sans
        // `salaire_base` saisi, il se déduit du brut moins les éléments.
        c.salaire_base = Some(base(s).to_string());
        c.salaire_brut += complement;
        c.elements.push(ElementRemuneration {
            code: "COMPLEMENT_SMIC".into(),
            libelle: "Complément différentiel SMIC".into(),
            montant: complement,
            nature: NatureElement::ComplementSmic,
        });
    }
    c
}

fn verdict(v: Verdict) -> LigneVerdict {
    LigneVerdict { retenu: v.retenu, motif: v.motif.into() }
}

fn ligne(libelle: &str, nature: Option<NatureElement>, montant: Decimal, r: &Regle) -> LigneComposition {
    LigneComposition {
        libelle: libelle.into(),
        nature,
        montant: montant.round_dp(2),
        smic: verdict(r.smic),
        taux_hs: verdict(r.taux_hs),
        dixieme: verdict(r.dixieme),
    }
}

/// Composition de la rémunération pour le panneau du front. `s` porte déjà
/// le complément éventuel (voir `avec_complement`).
pub fn composition(s: &Salarie, avantages: Decimal, complement: Decimal, ctx: &ContextPaie) -> AssiettesResult {
    let mut lignes = vec![ligne("Salaire de base", None, base(s), &BASE)];
    for e in elements_du_mois(s) {
        lignes.push(ligne(&e.libelle, Some(e.nature), e.montant, &regle(e.nature)));
    }
    if avantages > Decimal::ZERO {
        lignes.push(ligne("Avantages en nature", None, avantages, &AVANTAGES));
    }
    AssiettesResult {
        smic: assiette_smic(s, avantages).round_dp(2),
        smic_minimum: smic_minimum(s, ctx),
        complement_smic: complement,
        taux_hs: assiette_taux_hs(s).round_dp(2),
        dixieme: assiette_dixieme(s, avantages).round_dp(2),
        lignes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_nature_a_trois_motifs_distincts_par_assiette() {
        use NatureElement::*;
        for n in [Rendement, Commission, Anciennete, Assiduite, Conditions, Treizieme,
                  Exceptionnelle, Autre, ComplementSmic] {
            let r = regle(n);
            assert!(r.smic.motif.starts_with("smic."), "{n:?}");
            assert!(r.taux_hs.motif.starts_with("hs."), "{n:?}");
            assert!(r.dixieme.motif.starts_with("cp."), "{n:?}");
        }
    }

    #[test]
    fn regles_de_service_public() {
        use NatureElement::*;
        // F2300 : productivité oui ; ancienneté, assiduité, conditions, fin d'année non.
        assert!(regle(Rendement).smic.retenu);
        assert!(!regle(Anciennete).smic.retenu);
        assert!(!regle(Assiduite).smic.retenu);
        assert!(!regle(Conditions).smic.retenu);
        assert!(!regle(Treizieme).smic.retenu);
        // F33359 : ancienneté, assiduité mensuelle, commissions oui ; fin d'année non.
        assert!(regle(Anciennete).dixieme.retenu);
        assert!(regle(Assiduite).dixieme.retenu);
        assert!(regle(Commission).dixieme.retenu);
        assert!(!regle(Treizieme).dixieme.retenu);
        // Cass. soc. 22 juin 2017 : ni ancienneté ni 13e mois dans le taux des HS.
        assert!(!regle(Anciennete).taux_hs.retenu);
        assert!(!regle(Treizieme).taux_hs.retenu);
    }
}

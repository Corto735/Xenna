//! Le texte des trois documents, à partir du solde calculé.
//!
//! Chaque phrase de droit renvoie à son texte. Sources vérifiées :
//! - code.travail.gouv.fr (versions Légifrance affichées) : L1234-20 (dénonciation
//!   du reçu dans les six mois), D1234-7 (double exemplaire), L1234-19 et D1234-6
//!   (mentions du certificat de travail : dates d'entrée et de sortie, nature des
//!   emplois et périodes — « exclusivement ») ;
//! - service-public.gouv.fr, fiche F20744 (vérifiée le 26 novembre 2025) :
//!   conditions de la portabilité (art. L911-8 du code de la sécurité sociale),
//!   signalement du maintien dans le certificat de travail, maintien individuel
//!   « loi Évin » (art. 4 de la loi n° 89-1009) et plafonnement de ses tarifs.
//!
//! Le texte de l'article L911-8 lui-même n'a pas pu être relu (Légifrance refuse
//! les robots) : rien n'est donc affirmé qui ne figure pas dans la fiche F20744
//! — notamment ni la gratuité du maintien, ni l'arrondi de sa durée, ni le
//! plafonnement des indemnités de prévoyance. La durée imprimée est donc
//! « au plus » celle du dernier contrat, dans la limite de 12 mois.

use rust_decimal::Decimal;
use serde::Deserialize;

use super::calcul::{Motif, SalarieGaab, Solde};
use super::mise_en_page::{Bloc, Document};

/// L'employeur fictif (`_ctAleatoire` côté front, le même que celui du bulletin PDF).
#[derive(Debug, Clone, Deserialize, Default)]
pub struct Employeur {
    #[serde(default)]
    pub raison_sociale: String,
    #[serde(default)]
    pub forme: String,
    #[serde(default)]
    pub adresse: String,
    #[serde(default)]
    pub ville: String,
    #[serde(default)]
    pub siret: String,
    #[serde(default)]
    pub ape: String,
    #[serde(default)]
    pub signataire: String,
    #[serde(default)]
    pub qualite: String,
    #[serde(default)]
    pub mutuelle: String,
    #[serde(default)]
    pub prevoyance: String,
}

const MOIS: [&str; 12] = [
    "janvier", "février", "mars", "avril", "mai", "juin",
    "juillet", "août", "septembre", "octobre", "novembre", "décembre",
];

/// « 1 234,56 » : espace insécable des milliers, virgule décimale.
pub fn euros(d: Decimal) -> String {
    let s = format!("{:.2}", d.round_dp(2));
    let (signe, s) = match s.strip_prefix('-') {
        Some(r) => ("-", r.to_string()),
        None => ("", s),
    };
    let (ent, frac) = s.split_once('.').unwrap_or((&s, "00"));
    let mut g = String::new();
    for (i, c) in ent.chars().enumerate() {
        if i > 0 && (ent.len() - i) % 3 == 0 {
            g.push('\u{00A0}');
        }
        g.push(c);
    }
    format!("{signe}{g},{frac}")
}

fn eur(d: Decimal) -> String {
    format!("{}\u{00A0}€", euros(d))
}

pub fn date_longue(d: chrono::NaiveDate) -> String {
    use chrono::Datelike;
    let j = if d.day() == 1 { "1er".to_string() } else { d.day().to_string() };
    format!("{j} {} {}", MOIS[d.month0() as usize], d.year())
}

fn date_iso(iso: &str) -> String {
    chrono::NaiveDate::parse_from_str(iso, "%Y-%m-%d").map_or_else(|_| iso.to_string(), date_longue)
}

fn ou<'a>(v: &'a str, defaut: &'a str) -> &'a str {
    if v.trim().is_empty() { defaut } else { v }
}

fn en_tete(e: &Employeur) -> Bloc {
    let mut l = vec![ou(&e.raison_sociale, "Employeur").to_string()];
    if !e.forme.is_empty() {
        l.push(e.forme.clone());
    }
    if !e.adresse.is_empty() {
        l.push(e.adresse.clone());
    }
    let mut ids = Vec::new();
    if !e.siret.is_empty() {
        ids.push(format!("SIRET {}", e.siret));
    }
    if !e.ape.is_empty() {
        ids.push(format!("Code APE {}", e.ape));
    }
    if !ids.is_empty() {
        l.push(ids.join(" — "));
    }
    Bloc::EnTete(l)
}

fn anciennete(s: &Solde) -> String {
    let (a, m) = (s.anciennete_mois / 12, s.anciennete_mois % 12);
    let mut parts = Vec::new();
    if a > 0 {
        parts.push(format!("{a} an{}", if a > 1 { "s" } else { "" }));
    }
    if m > 0 {
        parts.push(format!("{m} mois"));
    }
    if s.anciennete_jours > 0 || parts.is_empty() {
        parts.push(format!("{} jour{}", s.anciennete_jours, if s.anciennete_jours > 1 { "s" } else { "" }));
    }
    parts.join(", ")
}

fn signature_employeur(e: &Employeur) -> Vec<String> {
    let mut v = vec!["Pour l'employeur".to_string()];
    if !e.signataire.is_empty() {
        v.push(if e.qualite.is_empty() { e.signataire.clone() } else { format!("{}, {}", e.signataire, e.qualite) });
    }
    v.push("Signature et cachet".into());
    v
}

fn fait_a(e: &Employeur, s: &Solde) -> String {
    format!("Fait à {}, le {}.", ou(&e.ville, "…"), date_longue(s.sortie))
}

fn pl(n: i64) -> &'static str { if n > 1 { "s" } else { "" } }

// ── 1. Reçu pour solde de tout compte ─────────────────────────────────────────
fn solde_de_tout_compte(sal: &SalarieGaab, motif: Motif, e: &Employeur, s: &Solde) -> Document {
    let nom = format!("{} {}", sal.prenom, sal.nom);
    let soussigne = if sal.femme() { "soussignée" } else { "soussigné" };
    let mois = format!("{} {}", MOIS[chrono::Datelike::month0(&s.sortie) as usize], chrono::Datelike::year(&s.sortie));

    let ligne_mois = if s.preavis_compense {
        format!("Indemnité compensatrice de préavis, {mois} (dispense d'exécution à l'initiative de l'employeur)")
    } else {
        format!("Salaire du mois de {mois}")
    };
    let mut elements = vec![(
        if let Some(f) = s.forfait.filter(|f| f.hors_contrat > 0) {
            format!("{ligne_mois}, forfait de {} jours : {} jour{} ouvré{} hors contrat retenu{} au salaire journalier ({} € × 12 ÷ {})",
                f.jours, f.hors_contrat, pl(f.hors_contrat), pl(f.hors_contrat), pl(f.hors_contrat), euros(s.brut_mensuel), f.diviseur)
        } else if s.forfait.is_some() {
            format!("{ligne_mois}, forfait de {} jours", s.forfait.map_or(0, |f| f.jours))
        } else if s.jours_presence_mois == s.jours_mois {
            ligne_mois
        } else {
            format!("{ligne_mois}, au prorata : {} jours {} sur {}", s.jours_presence_mois, s.prorata.nom(), s.jours_mois)
        },
        eur(s.salaire_mois),
    )];
    if let Some(t) = s.treizieme {
        elements.push((
            format!(
                "13e mois au prorata : {} € × {} jours de présence du {} au {} ÷ {} jours",
                euros(t.annuel), t.jours, date_longue(t.debut), date_longue(s.sortie), t.jours_annee,
            ),
            eur(t.montant),
        ));
    }
    if let Some((precarite, base)) = s.precarite {
        elements.push((
            format!(
                "Indemnité de fin de contrat (précarité) : 10 % de la rémunération brute totale versée du {} au {} ({} €), art. L1243-8 du code du travail",
                date_longue(s.embauche),
                date_longue(s.sortie),
                euros(base),
            ),
            eur(precarite),
        ));
    }
    let c = &s.conges;
    elements.push((
        format!(
            "Indemnité compensatrice de congés payés : {} jours ouvrables acquis du {} au {} et non pris ({} : {} € ; maintien : {} €)",
            c.jours,
            date_longue(c.debut_periode),
            date_longue(s.sortie),
            if s.precarite.is_some() { "1/10e, précarité comprise" } else { "1/10e" },
            euros(c.dixieme),
            euros(c.maintien),
        ),
        eur(c.indemnite),
    ));
    if let Some(i) = &s.indemnite {
        let titre = if i.montant > i.legal {
            format!("{} versée (minimum légal : {} € — {})", i.libelle, euros(i.legal), i.formule)
        } else {
            format!("{} — {}", i.libelle, i.formule)
        };
        elements.push((titre, eur(i.montant)));
        if i.soumise {
            elements.push(("    entièrement soumise aux cotisations, à la CSG/CRDS (sans abattement) et à l'impôt".into(), eur(i.montant)));
        } else {
            let parts = [
                ("    dont exonérée de cotisations, de CSG/CRDS et d'impôt", i.exoneree_csg),
                ("    dont exonérée de cotisations et d'impôt, soumise à la CSG/CRDS", i.csg_seule()),
                ("    dont soumise à cotisations et à la CSG/CRDS, exonérée d'impôt", i.exoneree_impot - i.exoneree_cotisations),
                ("    dont soumise à cotisations, à la CSG/CRDS et à l'impôt", i.imposable()),
            ];
            for (libelle, montant) in parts {
                if montant > Decimal::ZERO {
                    elements.push((libelle.into(), eur(montant)));
                }
            }
        }
    }

    let pas = if s.pas_personnalise { "taux personnalisé" } else { "taux par défaut" };
    let net = vec![
        ("Total brut".to_string(), eur(s.brut_total)),
        ("Cotisations et contributions salariales (part soumise)".to_string(), format!("− {}", eur(s.retenues))),
        ("Net à payer avant impôt sur le revenu".to_string(), eur(s.net_avant_impot)),
        (format!("Prélèvement à la source ({pas} de {} %)", euros(s.pas_taux * Decimal::from(100))), format!("− {}", eur(s.pas_montant))),
    ];

    let mut blocs = vec![
        en_tete(e),
        Bloc::Titre("REÇU POUR SOLDE DE TOUT COMPTE".into()),
        Bloc::SousTitre("Article L1234-20 du code du travail — document SPÉCIMEN, employeur et identités fictifs".into()),
        Bloc::Mentions(vec![
            ("Salarié".into(), format!("{nom} — matricule {}", sal.mat)),
            ("Emploi".into(), sal.poste.clone()),
            ("Entrée".into(), date_iso(&sal.embauche)),
            ("Sortie".into(), date_longue(s.sortie)),
            ("Ancienneté".into(), anciennete(s)),
            ("Motif de la rupture".into(), motif.libelle().into()),
            ("Préavis".into(), s.preavis.clone()),
        ]),
        Bloc::Para(format!(
            "Je {soussigne}, {nom}, reconnais avoir reçu de {}, pour solde de tout compte, la somme nette de {}, versée le {} par virement, en paiement des sommes suivantes, dues au titre de l'exécution et de la rupture de mon contrat de travail :",
            ou(&e.raison_sociale, "mon employeur"),
            eur(s.net_paye),
            date_longue(s.sortie),
        )),
        Bloc::Intertitre("Sommes versées (montants bruts)".into()),
        Bloc::Tableau { lignes: elements, total: None },
        Bloc::Intertitre("Du brut au net".into()),
        Bloc::Tableau { lignes: net, total: Some(("Net payé".into(), eur(s.net_paye))) },
    ];
    if let Some(i) = &s.indemnite {
        if let Some((taux, montant)) = i.contribution_patronale {
            blocs.push(Bloc::Note(format!(
                "À la charge de l'employeur, sans effet sur le net : contribution patronale spécifique de {} % sur la part de l'indemnité exonérée de cotisations ({} €), soit {} (service-public F31539).",
                (taux * Decimal::from(100)).normalize(),
                euros(i.exoneree_cotisations),
                eur(montant),
            )));
        }
    }
    blocs.extend([
        Bloc::Para(
            "Le présent reçu peut être dénoncé dans les six mois qui suivent sa signature, délai au-delà duquel il devient libératoire pour l'employeur pour les sommes qui y sont mentionnées (article L1234-20 du code du travail).".into(),
        ),
        Bloc::Para("Établi en double exemplaire, dont l'un est remis au salarié (article D1234-7 du code du travail).".into()),
        Bloc::Signatures {
            lieu: Some(fait_a(e, s)),
            gauche: signature_employeur(e),
            droite: vec![
                "Le salarié".into(),
                "Mention manuscrite d'usage : « Pour solde de tout compte »".into(),
            ],
        },
        Bloc::Intertitre("Hypothèses du simulateur".into()),
    ]);
    for h in &s.hypotheses {
        blocs.push(Bloc::Note(format!("– {h}")));
    }
    Document { nom: "Reçu pour solde de tout compte".into(), blocs }
}

// ── 2. Certificat de travail ──────────────────────────────────────────────────
fn certificat(sal: &SalarieGaab, _motif: Motif, e: &Employeur, s: &Solde) -> Document {
    let f = sal.femme();
    let civ = if f { "Madame" } else { "Monsieur" };
    let (ne, employe, il) = if f { ("née", "employée", "Elle") } else { ("né", "employé", "Il") };
    let representant = if e.signataire.is_empty() {
        String::new()
    } else if e.qualite.is_empty() {
        format!(", représentée par {},", e.signataire)
    } else {
        format!(", représentée par {}, {},", e.signataire, e.qualite)
    };
    let mut blocs = vec![
        en_tete(e),
        Bloc::Titre("CERTIFICAT DE TRAVAIL".into()),
        Bloc::SousTitre("Articles L1234-19 et D1234-6 du code du travail — document SPÉCIMEN".into()),
        Bloc::Espace(10.0),
        Bloc::Para(format!(
            "{}{representant} dont l'établissement est situé {}, certifie que :",
            ou(&e.raison_sociale, "L'employeur"),
            ou(&e.adresse, "…"),
        )),
        Bloc::Para(format!(
            "{civ} {} {}, {ne} le {}, a été {employe} du {} au {} inclus, en qualité de : {}.",
            sal.prenom,
            sal.nom,
            date_iso(&sal.naissance),
            date_iso(&sal.embauche),
            date_longue(s.sortie),
            sal.poste,
        )),
    ];
    blocs.push(Bloc::Para(match s.portabilite_mois {
        Some(m) => format!(
            "{il} bénéficie du maintien des garanties collectives de complémentaire santé et de prévoyance de l'entreprise (portabilité, article L911-8 du code de la sécurité sociale), sous réserve de sa prise en charge par l'assurance chômage, pendant la durée de cette prise en charge et au plus {m} mois."
        ),
        None if _motif == Motif::Demission => "La rupture résultant d'une démission, le maintien des garanties collectives de complémentaire santé et de prévoyance (portabilité, article L911-8 du code de la sécurité sociale) ne lui est ouvert que si sa démission est reconnue légitime par l'assurance chômage.".to_string(),
        None => "Le maintien des garanties collectives de complémentaire santé et de prévoyance (portabilité, article L911-8 du code de la sécurité sociale) ne lui est ouvert que s'il est pris en charge par l'assurance chômage.".to_string(),
    }));
    blocs.extend([
        Bloc::Para("Le présent certificat est délivré pour servir et valoir ce que de droit.".into()),
        Bloc::Signatures { lieu: Some(fait_a(e, s)), gauche: Vec::new(), droite: signature_employeur(e) },
        Bloc::Espace(10.0),
        Bloc::Note(
            "Le certificat ne porte que les mentions de l'article D1234-6 du code du travail (dates d'entrée et de sortie, nature de l'emploi et périodes), plus le maintien des garanties que l'employeur doit y signaler au titre de la portabilité.".into(),
        ),
    ]);
    Document { nom: "Certificat de travail".into(), blocs }
}

// ── 3. Portabilité santé et prévoyance ────────────────────────────────────────
fn portabilite(sal: &SalarieGaab, motif: Motif, e: &Employeur, s: &Solde) -> Document {
    let nom = format!("{} {}", sal.prenom, sal.nom);
    let (m_contrat, j_contrat) = super::calcul::duree(s.embauche, s.sortie.succ_opt().expect("lendemain"));
    let duree_contrat = {
        let (a, m) = (m_contrat / 12, m_contrat % 12);
        let mut p = Vec::new();
        if a > 0 { p.push(format!("{a} an{}", if a > 1 { "s" } else { "" })); }
        if m > 0 { p.push(format!("{m} mois")); }
        if j_contrat > 0 || p.is_empty() { p.push(format!("{j_contrat} jour{}", if j_contrat > 1 { "s" } else { "" })); }
        match p.len() {
            1 => p.remove(0),
            _ => { let fin = p.pop().unwrap(); format!("{} et {fin}", p.join(", ")) }
        }
    };
    let situation = match s.portabilite_mois {
        Some(_) if m_contrat >= 12 => format!(
            "La rupture de votre contrat ({}) ouvre droit, sous réserve de votre prise en charge par l'assurance chômage, au maintien de vos garanties. Votre dernier contrat a duré {duree_contrat} : le maintien peut donc atteindre le maximum de 12 mois, sans dépasser la durée de votre indemnisation par l'assurance chômage.",
            motif.libelle().to_lowercase()
        ),
        Some(_) => format!(
            "La rupture de votre contrat ({}) ouvre droit, sous réserve de votre prise en charge par l'assurance chômage, au maintien de vos garanties. Votre dernier contrat a duré {duree_contrat} : le maintien ne peut pas dépasser cette durée, ni celle de votre indemnisation par l'assurance chômage.",
            motif.libelle().to_lowercase()
        ),
        None if motif != Motif::Demission => format!(
            "Votre contrat prend fin par un {}. Le maintien de vos garanties suppose une prise en charge par l'assurance chômage : si c'est votre cas, les conditions ci-dessous s'appliquent ; sinon, le maintien à titre individuel décrit plus bas vous reste ouvert pour les frais de santé.",
            if motif == Motif::MiseRetraite { "mise à la retraite" } else { "départ volontaire à la retraite" }
        ),
        None => "Vous avez démissionné. Une démission n'ouvre droit à l'assurance chômage, et donc au maintien de vos garanties, que si elle est reconnue légitime. Si c'est votre cas, les conditions ci-dessous s'appliquent ; sinon, le maintien à titre individuel décrit plus bas vous reste ouvert pour les frais de santé.".to_string(),
    };

    let blocs = vec![
        en_tete(e),
        Bloc::Titre("PORTABILITÉ DES GARANTIES SANTÉ ET PRÉVOYANCE".into()),
        Bloc::SousTitre("Notice d'information remise au salarié à la fin de son contrat — document SPÉCIMEN".into()),
        Bloc::Mentions(vec![
            ("Salarié".into(), format!("{nom} — matricule {}", sal.mat)),
            ("Fin du contrat".into(), date_longue(s.sortie)),
            ("Frais de santé".into(), ou(&e.mutuelle, "organisme non renseigné").into()),
            ("Prévoyance".into(), ou(&e.prevoyance, "organisme non renseigné").into()),
        ]),
        Bloc::Intertitre("Votre situation".into()),
        Bloc::Para(situation),
        Bloc::Intertitre("Les conditions du maintien (article L911-8 du code de la sécurité sociale)".into()),
        Bloc::Puce("Vous avez adhéré à la couverture complémentaire santé de l'entreprise.".into()),
        Bloc::Puce("Votre contrat a été rompu pour un motif autre que la faute lourde, et cette rupture ouvre droit à une prise en charge par l'assurance chômage (par exemple : démission légitime, rupture conventionnelle homologuée, licenciement sauf faute lourde, y compris économique, fin d'un contrat à durée déterminée).".into()),
        Bloc::Puce("Le maintien dure autant que votre indemnisation par l'assurance chômage, dans la limite de la durée de votre dernier contrat (ou de vos derniers contrats lorsqu'ils sont consécutifs chez le même employeur), et sans pouvoir excéder 12 mois.".into()),
        Bloc::Puce("Vous conservez à l'identique la garantie collective et obligatoire « frais de santé » dont vous bénéficiiez en quittant l'entreprise ; les garanties de prévoyance (décès, incapacité, invalidité) sont maintenues si l'entreprise dispose d'un régime de prévoyance.".into()),
        Bloc::Puce("Vos ayants droit couverts à la date de la fin du contrat en bénéficient dans les mêmes conditions.".into()),
        Bloc::Puce("Vous devez justifier auprès de l'organisme assureur de votre prise en charge par l'assurance chômage.".into()),
        Bloc::Puce("L'employeur signale le maintien des garanties dans le certificat de travail et informe l'organisme assureur de la fin de votre contrat.".into()),
        Bloc::Intertitre("Après la portabilité : le maintien à titre individuel (« loi Évin »)".into()),
        Bloc::Puce("L'organisme assureur vous adresse une proposition de maintien de la garantie frais de santé à titre individuel au plus tard 2 mois après la fin de la portabilité.".into()),
        Bloc::Puce("Pour en bénéficier, vous devez le demander au plus tard 6 mois après la fin de la portabilité.".into()),
        Bloc::Puce("Ce contrat est payant, n'est pas limité dans le temps et ne concerne que les frais de santé, pas la prévoyance.".into()),
        Bloc::Puce("Ses tarifs sont plafonnés par rapport aux tarifs globaux (parts patronale et salariale) des salariés actifs : égaux la 1re année, au plus 25 % au-dessus la 2e année, au plus 50 % au-dessus la 3e année ; ils sont libres à partir de la 4e année.".into()),
        Bloc::Espace(4.0),
        Bloc::Signatures {
            lieu: Some(format!("Notice remise le {}.", date_longue(s.sortie))),
            gauche: signature_employeur(e),
            droite: vec!["Le salarié".into(), "Reçu le".into()],
        },
        Bloc::Espace(8.0),
        Bloc::Note("Sources : article L911-8 du code de la sécurité sociale ; article 4 de la loi n° 89-1009 du 31 décembre 1989 ; fiche F20744 de service-public.gouv.fr (vérifiée le 26 novembre 2025). Organismes assureurs fictifs ; les garanties elles-mêmes ne sont pas modélisées par le simulateur.".into()),
    ];
    Document { nom: "Portabilité des garanties santé et prévoyance".into(), blocs }
}

pub fn documents(sal: &SalarieGaab, motif: Motif, e: &Employeur, s: &Solde) -> Vec<Document> {
    vec![
        solde_de_tout_compte(sal, motif, e, s),
        certificat(sal, motif, e, s),
        portabilite(sal, motif, e, s),
    ]
}

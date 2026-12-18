// Lot I — ce qui se règle après le net (France privé) : titres-restaurant,
// prise en charge du transport public, saisie sur salaire, pension
// alimentaire, acompte. Saisi dans le menu « + » (`Salarie::apres_net`).
//
// Sources (lues le 18/12/2026) :
// - titres-restaurant : service-public F21059 (vérifié le 08/07/2026). Part
//   patronale entre 50 % et 60 % de la valeur du titre, exonérée dans la
//   limite de 7,32 € par titre pour les titres 2026 ; la fraction qui excède
//   est réintégrée dans l'assiette des cotisations ; le reste est à la charge
//   du salarié ; un titre par repas compris dans l'horaire journalier ;
// - transport public : C. trav. L3261-2, R3261-1 (50 % du coût des titres
//   d'abonnement), R3261-3 (tarif de 2e classe) ; F19846 (vérifié le
//   28/10/2026) : prorata sous le mi-temps, exonération d'impôt, montant
//   mentionné sur le bulletin ;
// - acompte : C. trav. L3242-1 ; F2308 (vérifié le 24/10/2025) ;
// - saisie : C. trav. L3252-2, L3252-3 (rémunération nette des cotisations ET
//   de la retenue à la source, hors remboursements de frais), L3252-5 (pension
//   alimentaire sur l'intégralité, imputée d'abord sur la fraction
//   insaisissable), R3252-2 et R3252-3 (barème 2026), R3252-5 (somme laissée
//   dans tous les cas = RSA d'une personne seule) ; F115, F19778.
//
// Non relus (BOSS, Légifrance) et donc DÉCLARÉS dans les explications :
// - l'exonération de cotisations et de CSG de la prise en charge du transport
//   (F19846 n'écrit que celle de l'impôt) ;
// - le régime fiscal de l'excédent de titres-restaurant (suivi ici comme un
//   salaire) ;
// - la retenue de la part salariale des titres sur le net (F21059 dit
//   seulement qu'elle est à la charge du salarié).

use rust_decimal::prelude::FromPrimitive;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use crate::db::ContextPaie;
use crate::models::{ApresNetInput, Bulletin, LigneApresNet, LigneAvantage, LigneFrais, Pays, Salarie};

const REF_TITRES: &str = "Service-public F21059 (titres-restaurant)";
const REF_TRANSPORT: &str = "C. trav. art. L3261-2, R3261-1 et R3261-3";
const REF_SAISIE: &str = "C. trav. art. L3252-2, L3252-3, R3252-2, R3252-3 et R3252-5";
const REF_PENSION: &str = "C. trav. art. L3252-5 et R3252-5";
const REF_ACOMPTE: &str = "C. trav. art. L3242-1";

/// Saisie du mois, ou rien hors France privé.
fn entree(s: &Salarie) -> Option<&ApresNetInput> {
    (s.pays == Pays::France && !s.esat).then_some(s.apres_net.as_ref()?)
}

/// Montant saisi borné, au centime.
fn montant(x: f64, max: f64) -> Decimal {
    format!("{:.2}", x.clamp(0.0, max)).parse().unwrap_or(Decimal::ZERO)
}

/// « 1234,5 » → « 1234,50 € ».
fn eur(d: Decimal) -> String {
    format!("{:.2} €", d.round_dp(2)).replace('.', ",")
}

fn fr(d: Decimal) -> String {
    d.normalize().to_string().replace('.', ",")
}

fn ligne(code: &str, libelle: String, montant: Decimal, apres_impot: bool, calcul: String,
         explication: String, loi_ref: &str) -> LigneApresNet {
    LigneApresNet { code: code.into(), libelle, montant, apres_impot, calcul, explication,
                    loi_ref: Some(loi_ref.into()), charge_employeur: None }
}

// ── Titres-restaurant ────────────────────────────────────────────────────────

/// Effet des titres-restaurant sur le bulletin.
#[derive(Default)]
pub struct Titres {
    /// Part patronale au-delà de la limite : réintégrée dans l'assiette
    /// (ajoutée au brut et retenue sur le net, comme un avantage en nature).
    pub excedent: Option<LigneAvantage>,
    /// Part patronale exonérée : coût employeur, hors brut.
    pub exonere: Decimal,
    /// Part salariale, retenue dans le net à payer avant impôt.
    pub retenue: Option<LigneApresNet>,
}

pub fn titres_restaurant(s: &Salarie, ctx: &ContextPaie) -> Titres {
    let Some(a) = entree(s) else { return Titres::default() };
    let n = Decimal::from(a.titres_nombre.clamp(0.0, 31.0).floor() as i64);
    if n.is_zero() {
        return Titres::default();
    }
    let libelle = ctx.libelle("TITRES_RESTAURANT", "Titres-restaurant — part salariale");
    let refus = |explication: String| Titres {
        retenue: Some(ligne("TITRES_RESTAURANT", libelle.clone(), Decimal::ZERO, false,
                            String::new(), explication, REF_TITRES)),
        ..Titres::default()
    };
    let valeur = montant(a.titres_valeur, 100.0);
    if valeur.is_zero() {
        return refus(ctx.expl("TITRES_RESTAURANT_SANS_VALEUR",
            "Valeur faciale du titre non saisie : rien n'est calculé."));
    }
    // Part patronale non saisie : le minimum légal.
    let pct = if a.titres_part_patronale > 0.0 { montant(a.titres_part_patronale, 100.0) } else { dec!(50) };
    if pct < dec!(50) || pct > dec!(60) {
        return refus(ctx.expl("TITRES_RESTAURANT_HORS_FOURCHETTE",
            "L'employeur doit financer entre 50 % et 60 % de la valeur du titre (service-public \
            F21059) : {pct} % saisis, ligne refusée.").replace("{pct}", &fr(pct)));
    }
    let Some(limite) = ctx.plafond("TITRE_RESTAURANT_EXO") else {
        return refus(ctx.expl("TITRES_RESTAURANT_SANS_PLAFOND",
            "Aucune limite d'exonération n'est intégrée pour cette date : seuls les titres 2026 \
            sont couverts (service-public F21059). Ligne laissée à 0 plutôt qu'inventée."));
    };

    let patronal = (valeur * pct / dec!(100)).round_dp(2);
    let salarial = valeur - patronal;
    let exonere_titre = patronal.min(limite);
    let excedent_titre = (patronal - limite).max(Decimal::ZERO);
    let retenue = n * salarial;

    let mut explication = ctx.expl("TITRES_RESTAURANT",
        "{n} titres de {valeur}, financés à {pct} % par l'employeur ({patronal} par titre) : le \
        salarié paie le reste, {salarial} par titre, retenu ici sur le net à payer. La part \
        patronale est exonérée de cotisations dans la limite de {limite} par titre (titres 2026, \
        service-public F21059) : {exonere} ce mois, ajoutés au coût employeur, hors brut. Un \
        titre par repas compris dans l'horaire de travail journalier. La retenue sur le net est la \
        pratique de paie : la fiche dit seulement que ce reste est à la charge du salarié.")
        .replace("{n}", &n.to_string())
        .replace("{valeur}", &eur(valeur))
        .replace("{pct}", &fr(pct))
        .replace("{patronal}", &eur(patronal))
        .replace("{salarial}", &eur(salarial))
        .replace("{limite}", &eur(limite))
        .replace("{exonere}", &eur(n * exonere_titre));
    let excedent = (excedent_titre > Decimal::ZERO).then(|| {
        explication.push(' ');
        explication.push_str(&ctx.expl("TITRES_RESTAURANT_AU_DELA",
            "La part patronale dépasse cette limite de {excedent} par titre : l'excédent est \
            réintégré au brut (ligne d'avantage).")
            .replace("{excedent}", &eur(excedent_titre)));
        let total = n * excedent_titre;
        LigneAvantage {
            code: "TITRES_RESTAURANT_EXCEDENT".into(),
            libelle: ctx.libelle("TITRES_RESTAURANT_EXCEDENT", "Titres-restaurant — part patronale non exonérée"),
            montant: total,
            calcul: format!("{n} × ({} − {}) = {}", eur(patronal), eur(limite), eur(total)),
            explication: ctx.expl("TITRES_RESTAURANT_EXCEDENT",
                "La part patronale de {patronal} par titre dépasse la limite d'exonération de \
                {limite} : la fraction qui excède est réintégrée dans l'assiette des cotisations \
                sociales (service-public F21059). Ajoutée au brut, elle est retenue sur le net \
                puisqu'elle a été fournie en titres. Elle entre aussi dans le net imposable : son \
                régime fiscal n'a pas été relu, il suit ici celui des cotisations.")
                .replace("{patronal}", &eur(patronal))
                .replace("{limite}", &eur(limite)),
            loi_ref: Some(REF_TITRES.into()),
        }
    });
    let mut ligne_titres = ligne("TITRES_RESTAURANT", libelle, retenue, false,
        format!("{n} × ({} − {}) = {}", eur(valeur), eur(patronal), eur(retenue)), explication, REF_TITRES);
    ligne_titres.charge_employeur = Some(n * exonere_titre);
    Titres { excedent, exonere: n * exonere_titre, retenue: Some(ligne_titres) }
}

// ── Transport public ─────────────────────────────────────────────────────────

/// Prise en charge obligatoire de l'abonnement, versée en net comme un frais.
pub fn transport(s: &Salarie, ctx: &ContextPaie) -> Option<LigneFrais> {
    let a = entree(s)?;
    let prix = montant(a.transport_abonnement, 10_000.0);
    if prix.is_zero() {
        return None;
    }
    // Moins d'un mi-temps : au prorata des heures rapportées à un mi-temps.
    let etp = Decimal::from_f64(s.etp).unwrap_or(dec!(100)).round_dp(2);
    let ratio = if etp < dec!(50) && etp > Decimal::ZERO { etp / dec!(50) } else { Decimal::ONE };
    let taux = (dec!(0.5) * ratio).round_dp(4);
    let total = (prix * dec!(0.5) * ratio).round_dp(2);
    let mut explication = ctx.expl("TRANSPORT_PUBLIC",
        "Prise en charge obligatoire de 50 % du prix de l'abonnement de transport public (C. trav. \
        art. L3261-2 et R3261-1), au tarif de 2e classe et sur le trajet le plus court (R3261-3) : \
        50 % de {prix}. Exonérée d'impôt sur le revenu (service-public F19846), versée en net, \
        hors brut. Son exonération de cotisations et de CSG n'a pas été relue (BOSS) : elle est \
        supposée ici.")
        .replace("{prix}", &eur(prix));
    if ratio < Decimal::ONE {
        explication.push(' ');
        explication.push_str(&ctx.expl("TRANSPORT_PUBLIC_MI_TEMPS",
            "Moins d'un mi-temps : prise en charge au prorata des heures travaillées rapportées à \
            un mi-temps, {etp} % / 50 % (F19846), soit {total}.")
            .replace("{etp}", &fr(etp))
            .replace("{total}", &eur(total)));
    }
    Some(LigneFrais {
        code: "TRANSPORT_PUBLIC".into(),
        libelle: ctx.libelle("TRANSPORT_PUBLIC", "Prise en charge du transport public"),
        nombre: taux,
        montant_unitaire: Some(prix),
        montant: total,
        explication,
        loi_ref: Some(REF_TRANSPORT.into()),
    })
}

// ── Saisie, pension alimentaire, acompte : après l'impôt ─────────────────────

/// Fraction saisissable du mois et majoration totale des seuils : barème
/// annuel de R3252-2 ramené au mois, seuils majorés par personne à charge
/// (R3252-3). None si la date n'est pas couverte.
pub fn quotite(base: Decimal, personnes: u32, ctx: &ContextPaie) -> Option<(Decimal, Decimal)> {
    let tranches = ctx.bareme("SAISIE_SALAIRE")?;
    let majoration = ctx.plafond("SAISIE_MAJORATION_PERSONNE")? * Decimal::from(personnes);
    let mut total = Decimal::ZERO;
    let mut bas = Decimal::ZERO;
    for t in tranches {
        let borne = t.borne_sup.map(|b| (b + majoration) / dec!(12));
        let haut = borne.map_or(base, |b| base.min(b));
        if haut > bas {
            total += (haut - bas) * t.taux;
        }
        match borne {
            Some(b) if base > b => bas = b,
            _ => break,
        }
    }
    Some((total.round_dp(2), majoration))
}

/// Retenues après le prélèvement à la source, dans l'ordre du bulletin :
/// pension alimentaire, saisie, acompte.
pub fn retenues_apres_impot(b: &Bulletin, ctx: &ContextPaie) -> Vec<LigneApresNet> {
    let Some(a) = entree(&b.salarie) else { return Vec::new() };
    let mut lignes = Vec::new();
    let pas = b.pas.as_ref().map(|p| p.montant).unwrap_or(Decimal::ZERO);
    let net_apres_impot = b.net_a_payer - pas;
    let pension = montant(a.pension, 100_000.0);
    let mut saisi = Decimal::ZERO;

    if a.saisie || pension > Decimal::ZERO {
        // Rémunération saisissable : net après cotisations et impôt, hors
        // remboursements de frais ; la part salariale des titres-restaurant
        // n'est pas une cotisation, elle y revient.
        let frais: Decimal = b.frais_professionnels.iter().map(|f| f.montant).sum();
        let titres: Decimal = b.apres_net.iter().filter(|l| !l.apres_impot).map(|l| l.montant).sum();
        let base = (net_apres_impot + titres - frais).max(Decimal::ZERO);
        let personnes = a.personnes_a_charge.min(20);
        match (quotite(base, personnes, ctx), ctx.plafond("RSA_PERSONNE_SEULE")) {
            (Some((quotite, majoration)), Some(rsa)) => {
                let insaisissable = base - quotite;
                let laisse = (base - rsa).max(Decimal::ZERO);
                let p1 = pension.min((insaisissable - rsa).max(Decimal::ZERO));
                let p2 = (pension - p1).min(quotite).min((laisse - p1).max(Decimal::ZERO));
                if pension > Decimal::ZERO {
                    let pris = p1 + p2;
                    let mut explication = ctx.expl("PENSION_ALIMENTAIRE",
                        "Pension alimentaire recouvrée sur le salaire : elle peut l'être sur \
                        l'intégralité de la rémunération et s'impute d'abord sur la fraction \
                        insaisissable, puis sur la fraction saisissable (C. trav. art. L3252-5), \
                        en laissant au salarié {rsa}, le RSA d'une personne seule (art. R3252-5). \
                        Ce mois : {p1} sur la fraction insaisissable ({insaisissable}), {p2} sur \
                        la fraction saisissable ({quotite}).")
                        .replace("{rsa}", &eur(rsa))
                        .replace("{p1}", &eur(p1))
                        .replace("{insaisissable}", &eur(insaisissable))
                        .replace("{p2}", &eur(p2))
                        .replace("{quotite}", &eur(quotite));
                    if pris < pension {
                        explication.push(' ');
                        explication.push_str(&ctx.expl("PENSION_ALIMENTAIRE_RESTE",
                            "Reste {reste} non recouvrés ce mois.")
                            .replace("{reste}", &eur(pension - pris)));
                    }
                    lignes.push(ligne("PENSION_ALIMENTAIRE",
                        ctx.libelle("PENSION_ALIMENTAIRE", "Pension alimentaire (paiement sur salaire)"),
                        pris, true, format!("{} + {} = {}", eur(p1), eur(p2), eur(pris)),
                        explication, REF_PENSION));
                    saisi += pris;
                }
                if a.saisie {
                    let disponible = (quotite - p2).min(laisse - p1 - p2).max(Decimal::ZERO);
                    let creance = montant(a.saisie_creance, 10_000_000.0);
                    let retenu = if creance > Decimal::ZERO { disponible.min(creance) } else { disponible };
                    let mut explication = ctx.expl("SAISIE_SALAIRE",
                        "La part saisissable se calcule sur la rémunération nette des cotisations et \
                        de l'impôt prélevé à la source, hors remboursements de frais (C. trav. art. \
                        L3252-3) : {base} ce mois. Barème annuel de l'article R3252-2 (décret n° \
                        2025-1299), seuils majorés de {majoration} pour {personnes} personne(s) à \
                        charge (art. R3252-3), puis ramenés au mois : {quotite} saisissables. Le salarié \
                        garde dans tous les cas {rsa}, le RSA d'une personne seule (art. R3252-5). \
                        Le barème porte en principe sur les salaires des douze derniers mois \
                        (service-public F115) : un mois isolé en prend le douzième.")
                        .replace("{base}", &eur(base))
                        .replace("{majoration}", &eur(majoration))
                        .replace("{personnes}", &personnes.to_string())
                        .replace("{quotite}", &eur(quotite))
                        .replace("{rsa}", &eur(rsa));
                    if p2 > Decimal::ZERO {
                        explication.push(' ');
                        explication.push_str(&ctx.expl("SAISIE_SALAIRE_APRES_PENSION",
                            "La pension alimentaire en a déjà pris {p2}.")
                            .replace("{p2}", &eur(p2)));
                    }
                    if creance > Decimal::ZERO && creance < disponible {
                        explication.push(' ');
                        explication.push_str(&ctx.expl("SAISIE_SALAIRE_SOLDE",
                            "Limitée au reste dû, {creance}.")
                            .replace("{creance}", &eur(creance)));
                    }
                    lignes.push(ligne("SAISIE_SALAIRE",
                        ctx.libelle("SAISIE_SALAIRE", "Saisie sur salaire"),
                        retenu, true,
                        if creance > Decimal::ZERO {
                            format!("min({}, {}) = {}", eur(disponible), eur(creance), eur(retenu))
                        } else {
                            eur(retenu)
                        },
                        explication, REF_SAISIE));
                    saisi += retenu;
                }
            }
            _ => {
                let explication = ctx.expl("SAISIE_SANS_BAREME",
                    "Aucun barème de saisie, ou aucun montant du RSA, n'est intégré pour cette \
                    date : le simulateur couvre le barème 2026 et le RSA connu depuis le \
                    01/04/2026. Montant laissé à 0 plutôt qu'inventé.");
                if pension > Decimal::ZERO {
                    lignes.push(ligne("PENSION_ALIMENTAIRE",
                        ctx.libelle("PENSION_ALIMENTAIRE", "Pension alimentaire (paiement sur salaire)"),
                        Decimal::ZERO, true, String::new(), explication.clone(), REF_PENSION));
                }
                if a.saisie {
                    lignes.push(ligne("SAISIE_SALAIRE", ctx.libelle("SAISIE_SALAIRE", "Saisie sur salaire"),
                        Decimal::ZERO, true, String::new(), explication, REF_SAISIE));
                }
            }
        }
    }

    let acompte = montant(a.acompte, 1_000_000.0);
    if acompte > Decimal::ZERO {
        let mut explication = ctx.expl("ACOMPTE",
            "Acompte déjà versé dans le mois, déduit du net qui reste à payer. Le salarié mensualisé \
            y a droit sur demande, pour une quinzaine, à hauteur de la moitié de sa rémunération \
            mensuelle (C. trav. art. L3242-1 ; service-public F2308).");
        let moitie = (net_apres_impot / dec!(2)).round_dp(2);
        if acompte > moitie {
            explication.push(' ');
            explication.push_str(&ctx.expl("ACOMPTE_AU_DELA",
                "Il dépasse ici la moitié du net du mois après impôt ({moitie}) : au-delà, ce \
                n'est plus l'acompte de droit, l'employeur peut le refuser (F2308).")
                .replace("{moitie}", &eur(moitie)));
        }
        let reste = net_apres_impot - saisi;
        if acompte > reste {
            explication.push(' ');
            explication.push_str(&ctx.expl("ACOMPTE_NEGATIF",
                "Il dépasse le net restant ({reste}) : le net payé est négatif, c'est un trop-perçu.")
                .replace("{reste}", &eur(reste)));
        }
        lignes.push(ligne("ACOMPTE", ctx.libelle("ACOMPTE", "Acompte"), acompte, true,
                          eur(acompte), explication, REF_ACOMPTE));
    }
    lignes
}

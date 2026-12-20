use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use crate::db::ContextPaie;
use crate::models::{AbsenceInput, AbsenceResult, Bulletin, LigneCotisation, Pays, Salarie};
use super::cotisations::*;
use super::heures_sup::HeuresSup;
use super::ch_bulletin::generer_bulletin_ch;
use super::lu_bulletin::generer_bulletin_lu;
use super::fpt_bulletin::generer_bulletin_fpt;
use super::it_bulletin::generer_bulletin_it;
use super::ca_bulletin::generer_bulletin_ca;
use super::qc_bulletin::generer_bulletin_qc;
use super::de_bulletin::generer_bulletin_de;
use super::es_bulletin::generer_bulletin_es;
use super::pt_bulletin::generer_bulletin_pt;
use super::be_bulletin::generer_bulletin_be;
use super::uk_bulletin::generer_bulletin_uk;
use super::jp_bulletin::generer_bulletin_jp;
use super::cn_bulletin::generer_bulletin_cn;
use super::nl_bulletin::generer_bulletin_nl;
use super::au_bulletin::generer_bulletin_au;
use super::nz_bulletin::generer_bulletin_nz;
use super::pl_bulletin::generer_bulletin_pl;
use super::kr_bulletin::generer_bulletin_kr;
use super::ad_bulletin::generer_bulletin_ad;
use super::mc_bulletin::generer_bulletin_mc;
use super::dk_bulletin::generer_bulletin_dk;
use super::fi_bulletin::generer_bulletin_fi;
use super::se_bulletin::generer_bulletin_se;
use super::ee_bulletin::generer_bulletin_ee;
use super::lv_bulletin::generer_bulletin_lv;
use super::lt_bulletin::generer_bulletin_lt;
use super::at_bulletin::generer_bulletin_at;
use super::cz_bulletin::generer_bulletin_cz;
use super::sk_bulletin::generer_bulletin_sk;
use super::hu_bulletin::generer_bulletin_hu;
use super::si_bulletin::generer_bulletin_si;
use super::gr_bulletin::generer_bulletin_gr;
use super::cy_bulletin::generer_bulletin_cy;
use super::mt_bulletin::generer_bulletin_mt;
use super::hr_bulletin::generer_bulletin_hr;
use super::ie_bulletin::generer_bulletin_ie;
use super::ro_bulletin::generer_bulletin_ro;
use super::bg_bulletin::generer_bulletin_bg;
use super::us_bulletin::generer_bulletin_us;
use super::mx_bulletin::generer_bulletin_mx;
use super::br_bulletin::generer_bulletin_br;
use super::ae_bulletin::generer_bulletin_ae;
use super::in_bulletin::generer_bulletin_in;

pub fn generer_bulletin(mut salarie: Salarie, ctx: &ContextPaie, absence: Option<&AbsenceInput>) -> Bulletin {
    // Lot F — un relevé hebdomadaire remplace les heures saisies par taux.
    // Lot F2 — fériés travaillés : éléments posés dans le brut.
    // Lot F3 — forfait jours : d'abord, il écarte les heures et le relevé.
    let mut amenagement = None;
    let releve = if salarie.pays == Pays::France {
        // Lot D — commission à barème progressif : élément posé d'abord, il
        // compte pour le SMIC et le dixième comme toute commission.
        super::commission::appliquer(&mut salarie);
        super::forfait_jours::appliquer(&mut salarie, ctx.date_paie);
        // Lot F4 — astreintes : interventions versées au relevé, indemnité.
        super::astreintes::appliquer(&mut salarie);
        // Lot F7 — journée de solidarité : heures non payées retirées du
        // relevé, de l'aménagement et de la majoration du férié.
        super::solidarite::appliquer(&mut salarie, ctx.date_paie);
        super::feries::appliquer(&mut salarie);
        // Lot F5 — aménagement pluri-hebdomadaire : il prime sur le relevé.
        match super::amenagement::appliquer(&mut salarie) {
            Some(am) => { amenagement = Some(am); None }
            None => super::temps_travail::appliquer(&mut salarie),
        }
    } else {
        salarie.releve_heures = None;
        salarie.feries_travailles = Vec::new();
        salarie.forfait_jours = None;
        salarie.astreinte = None;
        salarie.amenagement = None;
        salarie.solidarite = None;
        salarie.commission_bareme = None;
        None
    };
    // Lot F3 — forfait jours : une absence (hors congés payés) se retient au
    // salaire journalier du forfait (calculs::absence::jours_payes_forfait).
    let absence_fj: Option<AbsenceInput> = match (absence, salarie.forfait_jours.as_ref().and_then(|f| f.jours())) {
        (Some(a), Some(j)) if a.type_arret != "conge" => Some(AbsenceInput { jours_forfait: Some(j), ..a.clone() }),
        _ => None,
    };
    let absence = absence_fj.as_ref().or(absence);
    let mut bulletin = calculer_bulletin_pays(salarie, ctx, absence);
    if let Some(hs) = bulletin.heures_sup.as_mut() {
        hs.releve = releve;
        hs.amenagement = amenagement;
    }
    // Prélèvement à la source : France et fonction publique territoriale.
    // Les autres régimes portent leur propre impôt dans leurs cotisations.
    if matches!(bulletin.salarie.pays, Pays::France | Pays::FonctionPublique) {
        bulletin.pas = super::pas::calculer(&bulletin.salarie, bulletin.net_imposable, ctx);
    }
    // Lot I — saisie, pension alimentaire, acompte : après l'impôt, dont la
    // base de la saisie dépend (C. trav. L3252-3).
    if bulletin.salarie.pays == Pays::France {
        let retenues = super::apres_net::retenues_apres_impot(&bulletin, ctx);
        bulletin.apres_net.extend(retenues);
    }
    // Taux qui ont changé dans les douze mois : seulement si la ligne affiche
    // bien le taux de la base (une ligne calculée — réduction générale,
    // forfait — n'a pas de « taux de la période » à comparer).
    let il_y_a_un_an = (ctx.date_paie - chrono::Months::new(12)).format("%Y-%m-%d").to_string();
    for c in &bulletin.cotisations {
        if let Some((depuis, ancien_sal, ancien_pat)) = ctx.evolutions.get(&c.code) {
            if *depuis > il_y_a_un_an
                && c.taux_sal == ctx.taux_sal(&c.code) && c.taux_pat == ctx.taux_pat(&c.code) {
                bulletin.evolutions.push(crate::models::EvolutionTaux {
                    code: c.code.clone(),
                    depuis: depuis.clone(),
                    ancien_sal: *ancien_sal,
                    ancien_pat: *ancien_pat,
                    nouveau_sal: c.taux_sal,
                    nouveau_pat: c.taux_pat,
                });
            }
        }
    }
    // Droits à la retraite du mois : régime général et Agirc-Arrco (privé).
    if bulletin.salarie.pays == Pays::France {
        bulletin.droits = super::droits::calculer(&bulletin, ctx);
        bulletin.alertes = super::alertes::controler(&bulletin.salarie, bulletin.assiettes.as_ref(), ctx);
        if let (Some(a), Some(_)) = (absence_fj.as_ref(), bulletin.absence.as_ref()) {
            bulletin.alertes.extend(super::alertes::forfait_absence(a, ctx.date_paie, bulletin.salarie.alsace_moselle));
        }
        bulletin.alertes.extend(super::alertes::caisse_conges(&bulletin.salarie, bulletin.conges.is_some(), ctx.date_paie));
        bulletin.alertes.extend(super::alertes::cdd(&bulletin.salarie, ctx.date_paie));
    } else if bulletin.salarie.pays != Pays::FonctionPublique {
        bulletin.alertes.extend(super::alertes::lignes_sans_montant(&bulletin.cotisations));
    }
    // Histoire de chaque cotisation (crate::anecdotes), accolée à l'explication
    // derrière un séparateur que le front détache pour l'afficher à part.
    for ligne in &mut bulletin.cotisations {
        if let Some(texte) = crate::anecdotes::anecdote(&ligne.code, &ctx.lang) {
            ligne.explication.push(crate::anecdotes::SEPARATEUR);
            ligne.explication.push_str(texte);
        }
    }
    bulletin
}

fn calculer_bulletin_pays(salarie: Salarie, ctx: &ContextPaie, absence: Option<&AbsenceInput>) -> Bulletin {
    match salarie.pays {
        Pays::Suisse            => return generer_bulletin_ch(salarie, ctx),
        Pays::Luxembourg        => return generer_bulletin_lu(salarie, ctx),
        Pays::FonctionPublique  => return generer_bulletin_fpt(salarie, ctx),
        Pays::Italia            => return generer_bulletin_it(salarie, ctx),
        Pays::Canada            => return generer_bulletin_ca(salarie, ctx),
        Pays::Quebec            => return generer_bulletin_qc(salarie, ctx),
        Pays::Allemagne         => return generer_bulletin_de(salarie, ctx),
        Pays::Espagne           => return generer_bulletin_es(salarie, ctx),
        Pays::Portugal          => return generer_bulletin_pt(salarie, ctx),
        Pays::Belgique          => return generer_bulletin_be(salarie, ctx),
        Pays::Angleterre        => return generer_bulletin_uk(salarie, ctx),
        Pays::Japon             => return generer_bulletin_jp(salarie, ctx),
        Pays::Chine             => return generer_bulletin_cn(salarie, ctx),
        Pays::PaysBas           => return generer_bulletin_nl(salarie, ctx),
        Pays::Australie         => return generer_bulletin_au(salarie, ctx),
        Pays::NouvelleZelande   => return generer_bulletin_nz(salarie, ctx),
        Pays::Pologne           => return generer_bulletin_pl(salarie, ctx),
        Pays::CoreeDuSud        => return generer_bulletin_kr(salarie, ctx),
        Pays::Andorre           => return generer_bulletin_ad(salarie, ctx),
        Pays::Monaco            => return generer_bulletin_mc(salarie, ctx),
        Pays::Danemark          => return generer_bulletin_dk(salarie, ctx),
        Pays::Finlande          => return generer_bulletin_fi(salarie, ctx),
        Pays::Suede             => return generer_bulletin_se(salarie, ctx),
        Pays::Estonie           => return generer_bulletin_ee(salarie, ctx),
        Pays::Lettonie          => return generer_bulletin_lv(salarie, ctx),
        Pays::Lituanie          => return generer_bulletin_lt(salarie, ctx),
        Pays::Autriche          => return generer_bulletin_at(salarie, ctx),
        Pays::Tchequie          => return generer_bulletin_cz(salarie, ctx),
        Pays::Slovaquie         => return generer_bulletin_sk(salarie, ctx),
        Pays::Hongrie           => return generer_bulletin_hu(salarie, ctx),
        Pays::Slovenie          => return generer_bulletin_si(salarie, ctx),
        Pays::Grece             => return generer_bulletin_gr(salarie, ctx),
        Pays::Chypre            => return generer_bulletin_cy(salarie, ctx),
        Pays::Malte             => return generer_bulletin_mt(salarie, ctx),
        Pays::Croatie           => return generer_bulletin_hr(salarie, ctx),
        Pays::Irlande           => return generer_bulletin_ie(salarie, ctx),
        Pays::Roumanie          => return generer_bulletin_ro(salarie, ctx),
        Pays::Bulgarie          => return generer_bulletin_bg(salarie, ctx),
        Pays::EtatsUnis         => return generer_bulletin_us(salarie, ctx),
        Pays::Mexique           => return generer_bulletin_mx(salarie, ctx),
        Pays::Bresil            => return generer_bulletin_br(salarie, ctx),
        Pays::Emirats           => return generer_bulletin_ae(salarie, ctx),
        Pays::Inde              => return generer_bulletin_in(salarie, ctx),
        Pays::France            => {}
    }

    // Lot D — éléments typés et complément différentiel SMIC, posé AVANT tout
    // calcul : il fait partie du salaire du mois (retenue d'absence, maintien,
    // taux des heures supp. et dixième le voient). Le bulletin rend la saisie
    // telle quelle (`salarie_saisi`) ; le complément vit dans `assiettes`.
    // Avantages en nature évalués sur le brut saisi : ils entrent dans la
    // comparaison au SMIC (F2300).
    let salarie_saisi = salarie.clone();
    let an_saisi = super::avantages_nature::total(
        &super::avantages_nature::valoriser(&salarie, salarie.salaire_brut, ctx));
    let complement = super::elements::complement_smic(&salarie, an_saisi, ctx);
    let salarie = super::elements::avec_complement(&salarie, complement);
    let assiettes = (!salarie.esat)
        .then(|| super::elements::composition(&salarie, an_saisi, complement, ctx));

    // Brut mensuel plein = référence pour le SJB des IJSS et le per-day du maintien.
    // Le 13e mois et la prime exceptionnelle du mois n'y entrent pas : une
    // absence ne les réduit pas (lot D). Ils reviennent dans l'assiette.
    let hors_prorata = super::elements::hors_prorata(&salarie);
    let base_ref = salarie.salaire_brut - hors_prorata;
    let anciennete = salarie.anciennete.unwrap_or(1).clamp(0, 100);
    // Dispatch par type d'arrêt : "conge" → congés payés (retenue + indemnité
    // max maintien/dixième, sans IJSS) ; sinon → compute_absence, qui gère
    // "maladie" (IJSS + maintien), "pro" (AT/MP : IJSS 60 %/80 % sans carence,
    // maintien sans carence) et "sans_solde" (retenue sèche).
    let est_conge = absence.map(|a| a.type_arret == "conge").unwrap_or(false);

    // Heures supplémentaires / complémentaires : majoration ajoutée au brut, puis
    // réduction salariale, déduction patronale et exonération d'impôt. Le gain majoré
    // s'ajoute par-dessus le brut (éventuellement déjà ajusté par l'absence).
    let hs = super::heures_sup::calculer(&salarie, ctx);
    let gain_hs_total = hs.as_ref().map(|h| h.gain_total).unwrap_or(Decimal::ZERO);

    // Dixième des congés payés : éléments mensuels admis (lot D) + heures
    // supp. STRUCTURELLES, qui reviennent chaque mois. Les heures ponctuelles
    // d'un mois isolé ne disent rien de l'année : écartées (hypothèse).
    let mensuel_dixieme = super::elements::assiette_dixieme(&salarie, an_saisi)
        + hs.as_ref().map(|h| h.result.gain_hs_struct).unwrap_or(Decimal::ZERO);
    let mut conges_res = if est_conge {
        absence.and_then(|a| super::conges_payes::compute_conges(base_ref, mensuel_dixieme, a))
    } else {
        None
    };
    // Caisse de congés payés : l'indemnité est versée par la caisse, pas par
    // l'employeur (C. trav. L3141-32) ; seule la retenue reste sur le
    // bulletin. Le SMIC de la réduction générale exclut alors les périodes de
    // congés (BOSS RGDU §430) : rapport salaire versé ÷ salaire du mois entier.
    let mut salarie = salarie;
    if salarie.caisse_conges {
        if let Some(c) = conges_res.as_mut() {
            c.indemnite = Decimal::ZERO;
            c.methode_indemnite = "caisse".into();
            let manque = salarie.forfait_jours.as_ref()
                .and_then(|f| f.hors_contrat.as_ref())
                .map_or(Decimal::ZERO, |h| h.montant);
            if salarie.ratio_smic_rg.is_none() && base_ref + manque > Decimal::ZERO {
                salarie.ratio_smic_rg = Some(((base_ref - c.retenue) / (base_ref + manque))
                    .clamp(Decimal::ZERO, Decimal::ONE));
            }
        }
    }
    let mut absence_res = if est_conge { None } else {
        absence.and_then(|a| super::absence::compute_absence(base_ref, a, anciennete, salarie.alsace_moselle, ctx))
    };

    // Assiette de RÉFÉRENCE : brut plein − retenue + maintien (+ HS), AVANT
    // déduction des IJSS. C'est le bulletin « neutre » qui fixe le net cible de
    // la garantie du net : la subrogation ne doit ni enrichir ni appauvrir.
    let assiette_ref = match (&absence_res, &conges_res) {
        (Some(r), _) => (base_ref - r.retenue + r.maintien).max(Decimal::ZERO) + gain_hs_total,
        // Congés payés : retenue − puis indemnité + (max maintien/dixième).
        // Pas d'IJSS → la garantie du net ci-dessous ne s'active pas.
        (None, Some(c)) => (base_ref - c.retenue + c.indemnite).max(Decimal::ZERO) + gain_hs_total,
        _ => base_ref + gain_hs_total,
    } + hors_prorata;
    // Avantages en nature : valorisés sur la rémunération en espèces du mois
    // (tranche du barème logement), puis ajoutés à l'assiette — ils sont soumis
    // comme un salaire — et retenus sur le net plus bas.
    let mut avantages_nature = super::avantages_nature::valoriser(&salarie, assiette_ref, ctx);
    // Lot I — titres-restaurant : la part patronale au-delà de la limite
    // d'exonération est réintégrée dans l'assiette, comme un avantage en nature.
    let titres = super::apres_net::titres_restaurant(&salarie, ctx);
    avantages_nature.extend(titres.excedent.clone());
    let an_total = super::avantages_nature::total(&avantages_nature);
    let assiette_ref = assiette_ref + an_total;
    let ijss_brut = absence_res.as_ref().map(|r| r.ijss_brut).unwrap_or(Decimal::ZERO);
    let ijss_net = absence_res.as_ref().map(|r| r.ijss_net).unwrap_or(Decimal::ZERO);

    // Fin de CDD (L1243-8) : indemnité de 10 % (6 % par accord, L1243-9) de la
    // rémunération brute versée pendant tout le contrat, celle du mois
    // comprise, hors IJSS (versées par la caisse) et hors part des
    // titres-restaurant réintégrée. « Complément de salaire » : elle entre
    // dans l'assiette des cotisations et le net imposable.
    //
    // Puis l'indemnité compensatrice de congés payés (L1242-16, L3141-28) :
    // dixième de la rémunération du contrat, indemnité de fin de contrat
    // comprise (F24661), 13e mois et prime exceptionnelle du mois exclus
    // (primes versées pour l'année, comme au dixième des congés pris), contre
    // le maintien du salaire mensuel pour les jours restants. Salaire : dans
    // l'assiette des cotisations et le net imposable (F24661). Caisse de
    // congés payés : versée par la caisse, absente du bulletin.
    let mut fin_cdd = salarie.fin_cdd.clone();
    let mut montant_precarite = Decimal::ZERO;
    let mut montant_iccp = Decimal::ZERO;
    if let Some(f) = fin_cdd.as_mut() {
        let mut r = super::cdd::ResultatFin::default();
        match salarie.cdd.as_ref().filter(|_| !salarie.esat) {
            None => r.sans_cdd = true,
            Some(c) => {
                r.non_due = super::cdd::non_due(c, f).map(Into::into);
                let excedent_titres = titres.excedent.as_ref().map_or(Decimal::ZERO, |l| l.montant);
                let du_mois = assiette_ref - ijss_brut - excedent_titres;
                r.precarite = super::cdd::precarite(c, f, du_mois);
                montant_precarite = r.precarite.as_ref().map_or(Decimal::ZERO, |p| p.montant);
                let base_cp = f.remuneration_anterieure.unwrap_or(Decimal::ZERO).max(Decimal::ZERO)
                    + (du_mois - hors_prorata).max(Decimal::ZERO) + montant_precarite;
                r.arret = absence_res.is_some()
                    && absence.is_some_and(|a| !matches!(a.type_arret.as_str(), "greve" | "sans_solde"));
                match super::cdd::iccp(f, base_cp, base_ref) {
                    Ok(_) if salarie.caisse_conges => r.iccp_absente = Some("caisse".into()),
                    Ok(i) => { montant_iccp = i.montant; r.iccp = Some(i); }
                    Err(e) => r.iccp_absente = Some(e.into()),
                }
            }
        }
        f.resultat = Some(r);
    }
    let assiette_ref = assiette_ref + montant_precarite + montant_iccp;

    // Ajustement du net (garantie du net) : les IJSS brutes déduites du brut
    // échappent aux cotisations salariales → sans correction, le salarié
    // percevrait un net supérieur au bulletin de référence. On retient donc en
    // haut de bulletin un « ajustement » tel que, une fois les IJSS NETTES
    // (brutes − CSG/CRDS 6,7 % précomptées par la CPAM) réintégrées en bas de
    // bulletin, net(assiette) + IJSS nettes = net(assiette_ref).
    // Résolution par dichotomie à absence FIGÉE (seule l'assiette varie) —
    // le net France est strictement croissant en l'assiette.
    let mut net_cible_gn = Decimal::ZERO; // exposé dans AbsenceResult (transparence f(x))
    let ajustement = if ijss_brut > Decimal::ZERO {
        let lignes_ref = lignes_france(assiette_ref, &salarie, ctx, &hs, &absence_res, base_ref);
        let net_cible = net_de(assiette_ref, &lignes_ref);
        net_cible_gn = net_cible.round_dp(2);
        let cible_hors_ijss = net_cible - ijss_net;

        let mut lo = cible_hors_ijss.max(Decimal::ZERO); // invariant net ≤ assiette
        let mut hi = (assiette_ref - ijss_brut).max(lo);
        for _ in 0..60 {
            if hi - lo <= dec!(0.005) {
                break;
            }
            let mid = ((lo + hi) / dec!(2)).round_dp(4);
            let lignes = lignes_france(mid, &salarie, ctx, &hs, &absence_res, base_ref);
            if net_de(mid, &lignes) < cible_hors_ijss {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (assiette_ref - ijss_brut - hi).round_dp(2).max(Decimal::ZERO)
    } else {
        Decimal::ZERO
    };
    if let Some(r) = absence_res.as_mut() {
        r.ajustement_net = ajustement;
        r.assiette_ref = assiette_ref.round_dp(2);
        r.net_cible = net_cible_gn;
    }

    // Bulletin de RÉFÉRENCE : le même salarié en mois plein SANS absence (même
    // brut, HS incluses à l'identique donc neutres dans l'écart). Sert à chiffrer
    // la perte de salaire du salarié (net avant impôt = net_a_payer, PAS non
    // soustrait ici). Le coût employeur de l'absence, lui, ne s'en déduit pas :
    // il ne porte que sur les jours d'arrêt du mois (cf. _coutAbsencePeriode).
    // Pas de récursion : le bulletin de référence n'a pas d'absence.
    if absence_res.is_some() {
        let reference = generer_bulletin(salarie_saisi.clone(), ctx, None);
        if let Some(r) = absence_res.as_mut() {
            r.net_reference = reference.net_a_payer;
            r.cout_reference = reference.cout_total_employeur;
        }
    }

    // Assiette de cotisations du mois : référence − IJSS brutes − ajustement.
    // Toutes les cotisations (Fillon, tranches, plafonds) tournent sur cette assiette.
    let brut = (assiette_ref - ijss_brut - ajustement).max(Decimal::ZERO);
    let cotisations = lignes_france(brut, &salarie, ctx, &hs, &absence_res, base_ref);

    let total_sal: Decimal = cotisations.iter().map(|c| c.montant_sal).sum();
    let total_pat: Decimal = cotisations.iter().map(|c| c.montant_pat).sum();

    // Net imposable = brut - cotisations salariales
    // (la CSG non déductible et la CRDS sont dans total_sal mais ne réduisent pas le net imposable)
    let csg_non_ded_et_crds: Decimal = cotisations.iter()
        .filter(|c| matches!(c.code.as_str(), "CSG_NON_DEDUCTIBLE" | "CRDS" | "CSG_CRDS_HS"))
        .map(|c| c.montant_sal)
        .sum();

    // IJSS réintégrées : NETTES dans le net à payer (bas de bulletin — la CPAM
    // précompte CSG 6,2 % + CRDS 0,5 % avant de verser à l'employeur subrogé) ;
    // imposables (60 premiers jours d'arrêt) dans le net imposable (base PAS).
    let ijss_imposable = absence_res.as_ref().map(|r| r.ijss_imposable).unwrap_or(Decimal::ZERO);

    // Part patronale de la complémentaire santé : imposable (CGI art. 83, 1° quater).
    let sante_pat: Decimal = cotisations.iter()
        .filter(|c| c.code == "MUTUELLE")
        .map(|c| c.montant_pat)
        .sum();
    let mut net_imposable = (brut - total_sal + csg_non_ded_et_crds + ijss_imposable + sante_pat).round_dp(2);
    // Frais professionnels conventionnels (IDCC 0016) : versés en net, hors
    // brut, hors cotisations, hors net imposable.
    // Lot I : prise en charge du transport public, versée en net de même.
    let mut frais_professionnels = super::frais_ccn::lignes_frais(&salarie, ctx);
    frais_professionnels.extend(super::apres_net::transport(&salarie, ctx));
    // Versement santé : versé en net, imposable (lecture MSA), hors brut.
    let vs = super::versement_sante::ligne(&salarie, ctx);
    if let Some(v) = vs.as_ref() { net_imposable = (net_imposable + v.montant).round_dp(2); }
    frais_professionnels.extend(vs);
    let frais_net = super::frais_ccn::total(&frais_professionnels);
    // Avantages en nature : dans le brut et le net imposable, mais pas payés.
    // Part salariale des titres-restaurant : retenue avant l'impôt.
    let titres_sal = titres.retenue.as_ref().map(|l| l.montant).unwrap_or(Decimal::ZERO);
    let net_a_payer   = (brut - total_sal + ijss_net + frais_net - an_total - titres_sal).round_dp(2);

    // Exonération d'impôt sur le revenu des HS/HC : retranchée du net imposable
    // (base PAS), plafonnée à l'enveloppe annuelle (mois isolé = plafond plein).
    let heures_sup = hs.map(|h| {
        let mut r = h.result;
        let exo = super::heures_sup::net_imposable_exo(h.gain_total, &cotisations, brut, ctx)
            .min(r.exo_plafond);
        net_imposable = (net_imposable - exo).round_dp(2);
        r.exo_fiscale = exo;
        r
    });

    Bulletin {
        cotisations,
        brut,
        net_imposable,
        net_a_payer,
        // Les indemnités de repas versées en net sont une dépense de l'employeur :
        // elles entrent dans le coût total (super brut), pas dans le brut.
        // La part patronale exonérée des titres-restaurant aussi.
        cout_total_employeur: (brut + total_pat + frais_net + titres.exonere).round_dp(2),
        devise: "EUR".into(),
        absence: absence_res,
        heures_sup,
        conges: conges_res,
        frais_professionnels,
        avantages_nature, pas: None, droits: None, alertes: Vec::new(), evolutions: Vec::new(),
        apres_net: titres.retenue.into_iter().collect(), assiettes,
        salarie: Salarie { fin_cdd, ..salarie_saisi },
    }
}

/// Lignes de cotisations françaises pour une assiette donnée. Fonction pure de
/// l'assiette (absence et HS figées) : c'est elle que la dichotomie de la
/// garantie du net sonde à répétition.
fn lignes_france(
    assiette: Decimal,
    salarie: &Salarie,
    ctx: &ContextPaie,
    hs: &Option<HeuresSup>,
    absence_res: &Option<AbsenceResult>,
    base_ref: Decimal,
) -> Vec<LigneCotisation> {
    let mut cotisations = Vec::new();

    // ESAT : hors du champ de la réduction générale, donc sans taux réduits
    // maladie / famille (réservés aux employeurs éligibles, CSS art. L241-2-1).
    if salarie.esat {
        cotisations.push(ss_maladie(assiette, ctx));
    } else {
        cotisations.push(ss_maladie_prive(assiette, salarie.etp, ctx));
    }
    cotisations.push(ss_vieillesse_plafonnee(assiette, salarie.etp, ctx));
    cotisations.push(ss_vieillesse_deplafonnee(assiette, ctx));
    if salarie.esat {
        cotisations.push(famille(assiette, ctx));
    } else {
        cotisations.push(famille_prive(assiette, salarie.etp, ctx));
    }
    let taux_at = super::contributions::taux_saisi(salarie.taux_at.as_deref(), dec!(0.30));
    cotisations.push(accident_travail(assiette, taux_at, ctx));
    // ESAT : pas de contrat de travail, donc ni assurance chômage ni AGS.
    if !salarie.esat {
        cotisations.push(chomage(assiette, salarie.etp, ctx));
        if let Some(l) = ags(assiette, salarie.etp, ctx) {
            cotisations.push(l);
        }
    }
    // Retraite complémentaire avant la CSG : la prévoyance cadre qu'elle porte
    // entre dans l'assiette de la CSG/CRDS (CSS art. L136-1-1).
    let (plafond, _) = pmss_proratise(ctx, salarie.etp);
    let mut retraite = retraite_complementaire(assiette, &salarie.statut, salarie.etp, ctx);
    // Mutuelle et prévoyance collectives saisies (ESAT exclus : pas de contrat).
    if !salarie.esat {
        retraite.extend(super::protection_sociale::lignes(assiette, salarie, plafond, ctx));
    }
    // Contributions patronales de prévoyance ET de santé : assiette CSG et
    // forfait social.
    let prevoyance_pat: Decimal = retraite.iter()
        .filter(|c| c.code.starts_with("PREVOYANCE") || c.code == "MUTUELLE")
        .map(|c| c.montant_pat)
        .sum();
    // Versement santé (CDD ou mission dispensé) : CSG/CRDS et forfait social.
    let versement_sante = super::versement_sante::montant(salarie, ctx).unwrap_or(Decimal::ZERO);
    cotisations.extend(csg_contributions(assiette, hs_exoneree(hs, ctx), prevoyance_pat, salarie.csg_sans_abattement,
        versement_sante, plafond, ctx));
    cotisations.extend(retraite);
    // FNAL, CSA, dialogue social, formation, apprentissage, PEEC, forfait
    // social, versement mobilité. ESAT : pas de contrat de travail.
    if !salarie.esat {
        cotisations.extend(super::contributions::contributions_patronales(
            assiette, salarie, prevoyance_pat + versement_sante, plafond, ctx,
        ));
    }

    if salarie.alsace_moselle {
        if let Some(am) = maladie_alsace_moselle(assiette, ctx) {
            cotisations.push(am);
        }
    }

    // Correction du SMIC de la réduction générale en cas d'absence (CSS art. D241-7 IV) :
    // le SMIC de référence est proratisé selon le rapport des revenus d'activité dus sur
    // ceux dus si le salarié avait été présent tout le mois. Le maintien employeur (soumis
    // à cotisations) entre au numérateur, les IJSS non ; maintien intégral → ratio 1.
    // Calculé depuis absence_res (retenue/maintien figés) → constant pendant la dichotomie
    // de la garantie du net. Congés payés : absence_res = None → ratio 1 (rémunéré).
    // Forfait jours, entrée ou sortie dans le mois : la retenue des jours hors
    // contrat a déjà réduit le brut (base_ref) ; la rémunération « si présent
    // tout le mois » la réintègre au dénominateur (BOSS RGDU §710).
    let manque = salarie.forfait_jours.as_ref()
        .and_then(|f| f.hors_contrat.as_ref())
        .map_or(Decimal::ZERO, |h| h.montant);
    let absence_ratio = match (salarie.ratio_smic_rg, absence_res) {
        (Some(r), _) => r.clamp(Decimal::ZERO, Decimal::ONE),
        (None, Some(r)) if base_ref + manque > Decimal::ZERO =>
            ((base_ref - r.retenue + r.maintien) / (base_ref + manque)).clamp(Decimal::ZERO, Decimal::ONE),
        (None, None) if manque > Decimal::ZERO && base_ref + manque > Decimal::ZERO =>
            (base_ref / (base_ref + manque)).clamp(Decimal::ZERO, Decimal::ONE),
        _ => Decimal::ONE,
    };
    // Forfait en jours : SMIC annuel × jours du forfait ÷ 218, sans majoration
    // pour les jours de repos rachetés (BOSS RGDU §860).
    let forfait_rg = salarie.forfait_jours.as_ref().and_then(|f| f.jours());
    // ESAT : hors du champ de la réduction générale (employeur non soumis à
    // l'assurance chômage pour ces travailleurs, CSS art. L241-13).
    if !salarie.esat {
        let heures = hs.as_ref().map(|h| h.heures_total()).unwrap_or(Decimal::ZERO);
        if let Some(fillon) = reduction_fillon(
            assiette, salarie.etp, absence_ratio, heures, forfait_rg, salarie.effectif.as_deref(),
            salarie.caisse_conges && !salarie.esat, ctx,
        ) {
            cotisations.push(fillon);
        }
    }

    // ESAT : aide au poste et compensation des charges par l'État, calculées
    // sur les cotisations patronales ci-dessus.
    if salarie.esat {
        let lignes = super::esat::lignes_esat(assiette, salarie.etp, &cotisations, ctx);
        cotisations.extend(lignes);
    }

    // Entreprise adaptée : aide au poste (État/ASP) au titre d'un salarié RQTH.
    // Aide versée à l'employeur → ligne patronale négative, n'affecte pas le net.
    if salarie.entreprise_adaptee && !salarie.esat {
        let absent_fraction = match absence_res {
            Some(r) if base_ref > Decimal::ZERO => (r.retenue / base_ref).min(Decimal::ONE),
            _ => Decimal::ZERO,
        };
        if let Some(aide) = super::ea::aide_poste_ea(salarie, base_ref, absent_fraction, ctx) {
            cotisations.push(aide);
        }
    }

    // Lignes heures supp/compl : réduction salariale (négatif salarial) + déduction
    // forfaitaire patronale (négatif patronal). Poussées avant les totaux.
    if let Some(h) = hs {
        cotisations.extend(h.lignes.iter().cloned());
    }

    cotisations
}

/// Net à payer (hors IJSS réintégrées) d'une assiette : assiette − cotisations salariales.
fn net_de(assiette: Decimal, lignes: &[LigneCotisation]) -> Decimal {
    let total_sal: Decimal = lignes.iter().map(|c| c.montant_sal).sum();
    assiette - total_sal
}

/// Rémunération des heures supp./compl. exonérée d'impôt sur le revenu (régime
/// en vigueur depuis le 01/01/2019), dans la limite de l'enveloppe annuelle :
/// c'est l'assiette de la CSG/CRDS non déductible des heures (CGI art. 154
/// quinquies). Zéro sans heures ou avant 2019.
fn hs_exoneree(hs: &Option<HeuresSup>, ctx: &ContextPaie) -> Decimal {
    let Some(h) = hs else { return Decimal::ZERO };
    if ctx.date_paie < chrono::NaiveDate::from_ymd_opt(2019, 1, 1).unwrap() {
        return Decimal::ZERO;
    }
    h.gain_total.min(h.result.exo_plafond).max(Decimal::ZERO)
}

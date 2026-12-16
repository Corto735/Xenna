// Page /taux/{annee} : les paramètres de paie d'une année, lus dans la base.
//
// Rien n'est retapé ici : SMIC, plafonds, taux et réduction générale viennent
// des tables datées (`plafond_reference`, `cotisation_taux`, `allegement_param`)
// que le moteur lit pour calculer un bulletin. Ce module choisit seulement QUOI
// montrer (les codes de la France et de la fonction publique territoriale) et
// COMMENT le dire (libellé, assiette, conditions).
//
// Règle de la veille, appliquée à la page : au-delà de `integre_jusqu_a`, la
// dernière période en base (`date_fin NULL`) se prolonge sans être confirmée.
// Pour une année non intégrée, la page ne publie donc AUCUNE valeur de cette
// année qui ne commence réellement en base dans l'année ; elle montre les
// dernières valeurs connues sous leur vraie date (31 décembre de l'année
// précédente), jamais comme celles de l'année demandée.

use std::collections::HashMap;

use serde_json::json;
use sqlx::SqlitePool;

use crate::models::Pays;
use crate::veille;

use super::gabarit::{date_longue, decimal_fr, esc, euros_fr, parse_dec, taux_fr, Page, NOM_SITE, SITE};
use super::journal;

/// Première année servie. Les années antérieures sont en base (le simulateur
/// calcule des paies passées), mais leurs tableaux n'ont pas été relus pour une
/// publication : on n'expose pas ce qu'on n'a pas vérifié.
pub const PREMIERE_ANNEE: i32 = 2025;

/// Années servies : de `PREMIERE_ANNEE` à l'année qui suit la dernière intégrée
/// (celle qu'on cherche en décembre, et dont la page dit ce qui est déjà acté).
pub fn annees() -> Vec<i32> {
    (PREMIERE_ANNEE..=integre(&Pays::France) + 1).collect()
}

fn integre(p: &Pays) -> i32 {
    veille::veille(p).integre_jusqu_a
}

// ── Ce que la page montre ───────────────────────────────────────────────────

#[derive(Clone, Copy)]
enum Unite {
    Euro,
    Taux,
    CoefSmic,
    Salaries,
}

struct Param {
    code: &'static str,
    libelle: &'static str,
    unite: Unite,
}

const fn p(code: &'static str, libelle: &'static str, unite: Unite) -> Param {
    Param { code, libelle, unite }
}

const PARAMETRES: &[Param] = &[
    p("SMIC_HORAIRE", "SMIC horaire brut", Unite::Euro),
    p("SMIC_MENSUEL", "SMIC mensuel brut (151,67 heures)", Unite::Euro),
    p("SMIC_FILLON", "SMIC mensuel de référence de la réduction générale", Unite::Euro),
    p("PMSS", "Plafond mensuel de la Sécurité sociale (PMSS)", Unite::Euro),
    p("PASS", "Plafond annuel de la Sécurité sociale (PASS)", Unite::Euro),
    p("TX_REDUIT_MALADIE_TAUX", "Taux réduit de la cotisation maladie (employeur)", Unite::Taux),
    p("TX_REDUIT_MALADIE_SEUIL", "Rémunération maximale ouvrant droit au taux réduit maladie", Unite::CoefSmic),
    p("TX_REDUIT_FAMILLE_TAUX", "Taux réduit des allocations familiales (employeur)", Unite::Taux),
    p("TX_REDUIT_FAMILLE_SEUIL", "Rémunération maximale ouvrant droit au taux réduit famille", Unite::CoefSmic),
    p("IJSS_PLAFOND_SMIC", "Plafond du salaire de référence des indemnités journalières maladie", Unite::CoefSmic),
    p("AN_REPAS", "Avantage en nature nourriture, par repas", Unite::Euro),
    p("EXO_FISCALE_HS_ANNUEL", "Plafond annuel d'exonération d'impôt des heures supplémentaires", Unite::Euro),
];

const SEUILS: &[Param] = &[
    p("VM_SEUIL_EFFECTIF", "Versement mobilité", Unite::Salaries),
    p("FORMATION_SEUIL_EFFECTIF", "Contribution à la formation professionnelle au taux plein", Unite::Salaries),
    p("FORFAIT_SOCIAL_SEUIL_EFFECTIF", "Forfait social sur les contributions patronales de prévoyance", Unite::Salaries),
    p("FNAL_SEUIL_EFFECTIF", "FNAL sur la totalité de la rémunération", Unite::Salaries),
    p("PEEC_SEUIL_EFFECTIF", "Participation des employeurs à l'effort de construction (PEEC)", Unite::Salaries),
];

/// Une cotisation affichée. `condition` peut citer un seuil de la base sous la
/// forme `{CODE}` : il est remplacé par sa valeur, jamais écrit en dur.
struct Cot {
    code: &'static str,
    condition: &'static str,
    /// Assiette à afficher quand le type stocké ne la dit pas bien.
    assiette: Option<&'static str>,
    /// Taux propre à chaque entreprise : la base n'en garde qu'une valeur par
    /// défaut, qu'on ne publie pas comme un taux officiel.
    variable: bool,
}

const fn c(code: &'static str, condition: &'static str) -> Cot {
    Cot { code, condition, assiette: None, variable: false }
}

const TIB: Option<&str> = Some("Traitement indiciaire brut et NBI");

struct Groupe {
    titre: &'static str,
    cots: &'static [Cot],
}

const PRIVE: &[Groupe] = &[
    Groupe { titre: "Sécurité sociale", cots: &[
        c("SS_MALADIE", ""),
        c("SS_VIEILLESSE_PLAF", ""),
        c("SS_VIEILLESSE_DEPLAF", ""),
        c("FAMILLE", ""),
        Cot { code: "AT_MP", condition: "Taux propre à chaque établissement, notifié par la Carsat. Faute de taux saisi, le simulateur applique {DEFAUT}.", assiette: Some("Totalité du brut"), variable: true },
        c("ALSACE_MOSELLE_MALADIE", "Bas-Rhin, Haut-Rhin et Moselle (régime local)"),
    ]},
    Groupe { titre: "CSG et CRDS", cots: &[
        c("CSG_DEDUCTIBLE", "Déductible du revenu imposable"),
        c("CSG_NON_DEDUCTIBLE", "Reste dans le net imposable"),
        c("CRDS", "Reste dans le net imposable"),
    ]},
    Groupe { titre: "Assurance chômage et garantie des salaires", cots: &[
        c("CHOMAGE", ""),
        c("AGS", ""),
    ]},
    Groupe { titre: "Retraite complémentaire Agirc-Arrco et Apec", cots: &[
        c("AGIRC_ARRCO_T1", ""),
        c("AGIRC_ARRCO_CEG_T1", ""),
        c("AGIRC_ARRCO_T2", ""),
        c("AGIRC_ARRCO_CEG_T2", ""),
        c("AGIRC_ARRCO_CET", "Salariés dont la rémunération dépasse le plafond de la Sécurité sociale"),
        c("APEC", "Cadres"),
    ]},
    Groupe { titre: "Prévoyance", cots: &[
        c("PREVOYANCE_CADRE_MIN", "Cadres : minimum conventionnel à la charge de l'employeur"),
    ]},
    Groupe { titre: "Formation professionnelle et apprentissage", cots: &[
        c("FORMATION_PROF_MOINS11", "Moins de {FORMATION_SEUIL_EFFECTIF} salariés"),
        c("FORMATION_PROF", "{FORMATION_SEUIL_EFFECTIF} salariés et plus"),
        c("TAXE_APPRENTISSAGE", "Hors Alsace-Moselle"),
        c("TAXE_APPRENTISSAGE_SOLDE", "Hors Alsace-Moselle"),
        c("TAXE_APPRENTISSAGE_AM", "Bas-Rhin, Haut-Rhin et Moselle (pas de solde)"),
    ]},
    Groupe { titre: "Autres contributions patronales", cots: &[
        c("FNAL", "Moins de {FNAL_SEUIL_EFFECTIF} salariés"),
        c("FNAL_DEPLAFONNE", "{FNAL_SEUIL_EFFECTIF} salariés et plus"),
        c("CSA", ""),
        c("DIALOGUE_SOCIAL", ""),
        c("PEEC", "{PEEC_SEUIL_EFFECTIF} salariés et plus"),
        Cot { code: "FORFAIT_SOCIAL_PREV", condition: "{FORFAIT_SOCIAL_SEUIL_EFFECTIF} salariés et plus", assiette: Some("Contributions patronales de prévoyance"), variable: false },
        Cot { code: "TRANSPORT", condition: "Versement mobilité : taux fixé par l'autorité organisatrice de la mobilité du lieu de travail, dû à partir de {VM_SEUIL_EFFECTIF} salariés.", assiette: None, variable: true },
    ]},
];

const FPT: &[Groupe] = &[
    Groupe { titre: "Fonction publique territoriale (fonctionnaires affiliés à la CNRACL)", cots: &[
        Cot { code: "FPT_CNRACL", condition: "", assiette: TIB, variable: false },
        Cot { code: "FPT_MALADIE", condition: "", assiette: TIB, variable: false },
        Cot { code: "FPT_ATIACL", condition: "", assiette: TIB, variable: false },
        c("FPT_FNAL", ""),
        c("FPT_FNAL_50", ""),
        c("FPT_CSA", ""),
        c("FPT_CNFPT", ""),
    ]},
];

// ── Lecture de la base ──────────────────────────────────────────────────────

#[derive(sqlx::FromRow, Clone)]
struct LigneCot {
    code: String,
    libelle: String,
    type_assiette: String,
    plafond_coeff_max: Option<String>,
    date_debut: String,
    date_fin: Option<String>,
    taux_salarial: String,
    taux_patronal: String,
    notes: Option<String>,
    texte_titre: Option<String>,
    texte_url: Option<String>,
}

#[derive(sqlx::FromRow, Clone)]
struct LigneParam {
    code: String,
    date_debut: String,
    date_fin: Option<String>,
    valeur: String,
}

#[derive(sqlx::FromRow, Clone)]
struct LigneReduction {
    date_debut: String,
    date_fin: Option<String>,
    coeff_max_fillon: Option<String>,
    seuil_smic_coeff: Option<String>,
    formule_texte: Option<String>,
}

trait Datee {
    fn debut(&self) -> &str;
    fn fin(&self) -> Option<&str>;
    fn couvre(&self, jour: &str) -> bool {
        self.debut() <= jour && self.fin().map_or(true, |f| jour < f)
    }
}
impl Datee for LigneCot {
    fn debut(&self) -> &str { &self.date_debut }
    fn fin(&self) -> Option<&str> { self.date_fin.as_deref() }
}
impl Datee for LigneParam {
    fn debut(&self) -> &str { &self.date_debut }
    fn fin(&self) -> Option<&str> { self.date_fin.as_deref() }
}
impl Datee for LigneReduction {
    fn debut(&self) -> &str { &self.date_debut }
    fn fin(&self) -> Option<&str> { self.date_fin.as_deref() }
}

fn placeholders(n: usize) -> String {
    vec!["?"; n].join(",")
}

async fn lire_cotisations(pool: &SqlitePool, codes: &[&str]) -> sqlx::Result<Vec<LigneCot>> {
    let sql = format!(
        "SELECT c.code, c.libelle, c.type_assiette, c.plafond_coeff_max,
                t.date_debut, t.date_fin, t.taux_salarial, t.taux_patronal, t.notes,
                tl.titre AS texte_titre, tl.url_legifrance AS texte_url
         FROM cotisation_taux t
         JOIN cotisation c ON c.id = t.cotisation_id
         LEFT JOIN texte_loi tl ON tl.id = t.texte_loi_id
         WHERE c.code IN ({})
         ORDER BY c.code, t.date_debut",
        placeholders(codes.len())
    );
    let mut q = sqlx::query_as::<_, LigneCot>(&sql);
    for code in codes {
        q = q.bind(*code);
    }
    q.fetch_all(pool).await
}

async fn lire_parametres(pool: &SqlitePool, codes: &[&str]) -> sqlx::Result<Vec<LigneParam>> {
    let sql = format!(
        "SELECT code, date_debut, date_fin, valeur FROM plafond_reference
         WHERE code IN ({}) ORDER BY code, date_debut",
        placeholders(codes.len())
    );
    let mut q = sqlx::query_as::<_, LigneParam>(&sql);
    for code in codes {
        q = q.bind(*code);
    }
    q.fetch_all(pool).await
}

async fn lire_reduction(pool: &SqlitePool) -> sqlx::Result<Vec<LigneReduction>> {
    sqlx::query_as::<_, LigneReduction>(
        "SELECT p.date_debut, p.date_fin, p.coeff_max_fillon, p.seuil_smic_coeff, p.formule_texte
         FROM allegement_param p JOIN allegement_type a ON a.id = p.allegement_type_id
         WHERE a.code = 'FILLON' ORDER BY p.date_debut",
    )
    .fetch_all(pool)
    .await
}

// ── Période et sélection ────────────────────────────────────────────────────

struct Periode {
    /// 1er janvier de l'année.
    debut: String,
    /// 1er janvier de l'année suivante (exclu).
    fin: String,
    /// Jour dont on montre les valeurs : le 1er janvier d'une année intégrée,
    /// le 31 décembre précédent d'une année qui ne l'est pas.
    reference: String,
    integree: bool,
}

impl Periode {
    fn nouvelle(annee: i32) -> Self {
        let integree = annee <= integre(&Pays::France);
        Periode {
            debut: format!("{annee}-01-01"),
            fin: format!("{}-01-01", annee + 1),
            reference: if integree { format!("{annee}-01-01") } else { format!("{}-12-31", annee - 1) },
            integree,
        }
    }

    /// Lignes d'une série à afficher : celle en vigueur au jour de référence,
    /// puis, pour une année intégrée, celles qui prennent effet en cours d'année.
    fn lignes<'a, T: Datee>(&self, serie: &[&'a T]) -> Vec<&'a T> {
        let mut v: Vec<&T> = serie.iter().copied().filter(|l| l.couvre(&self.reference)).collect();
        if self.integree {
            v.extend(serie.iter().copied().filter(|l| {
                l.debut() > self.debut.as_str() && l.debut() < self.fin.as_str()
            }));
        }
        v
    }
}

/// Une évolution datée : ce qui change, de quoi à quoi.
struct Changement {
    date: String,
    quoi: String,
    detail: String,
}

/// Évolutions d'une série dans l'année : valeur qui change, série qui apparaît,
/// série qui s'arrête sans successeur. `formater(avant, après)` rend le détail,
/// ou `None` si rien de visible n'a changé.
fn changements<T: Datee>(
    serie: &[&T],
    per: &Periode,
    quoi: &str,
    formater: impl Fn(Option<&T>, Option<&T>) -> Option<String>,
) -> Vec<Changement> {
    let mut v = Vec::new();
    for &l in serie {
        let d = l.debut();
        if d >= per.debut.as_str() && d < per.fin.as_str() {
            let prec = serie.iter().copied()
                .filter(|p| p.debut() < d)
                .max_by(|a, b| a.debut().cmp(b.debut()));
            if let Some(detail) = formater(prec, Some(l)) {
                v.push(Changement { date: d.to_string(), quoi: quoi.to_string(), detail });
            }
        }
        if let Some(f) = l.fin() {
            let a_un_successeur = serie.iter().any(|s| s.debut() == f);
            if f >= per.debut.as_str() && f < per.fin.as_str() && !a_un_successeur {
                if let Some(detail) = formater(Some(l), None) {
                    v.push(Changement { date: f.to_string(), quoi: quoi.to_string(), detail });
                }
            }
        }
    }
    v
}

// ── Mise en forme ───────────────────────────────────────────────────────────

fn valeur(u: Unite, s: &str) -> String {
    match u {
        Unite::Euro => euros_fr(s),
        Unite::Taux => taux_fr(s),
        Unite::CoefSmic => match parse_dec(s) {
            Some(d) => format!("{}\u{202F}×\u{202F}SMIC", decimal_fr(d, 0)),
            None => esc(s),
        },
        Unite::Salaries => match parse_dec(s) {
            Some(d) => format!("{} salariés", decimal_fr(d, 0)),
            None => esc(s),
        },
    }
}

fn assiette(l: &LigneCot, def: &Cot) -> String {
    if let Some(a) = def.assiette {
        return a.to_string();
    }
    let plafond = l.plafond_coeff_max.as_deref().and_then(parse_dec);
    match l.type_assiette.as_str() {
        "BRUT_TOTAL" => "Totalité du brut".into(),
        "BRUT_PLAFONNÉ" => match plafond {
            Some(p) if p == rust_decimal::Decimal::ONE => "Brut dans la limite du PMSS".into(),
            Some(p) => format!("Brut dans la limite de {} PMSS", decimal_fr(p, 0)),
            None => "Brut plafonné".into(),
        },
        "TRANCHE_A" | "TRANCHE_1" => "Tranche 1 (jusqu'au PMSS)".into(),
        "TRANCHE_B" | "TRANCHE_2" => match plafond {
            Some(p) => format!("Tranche 2 (de 1 à {} PMSS)", decimal_fr(p, 0)),
            None => "Tranche 2 (au-delà du PMSS)".into(),
        },
        "CSG" => "98,25\u{202F}% du brut (abattement de 1,75\u{202F}% dans la limite de 4 PASS), plus les contributions patronales de prévoyance".into(),
        _ => "Spécifique".into(),
    }
}

/// Les notes de la base sont écrites pour la traçabilité interne : on en
/// retire les renvois au code (« voir TX_… ») et à l'historique des migrations,
/// qui ne disent rien au lecteur.
fn note_publique(note: &str) -> String {
    let mut s = note.to_string();
    // « … : voir TX_REDUIT_MALADIE_* »
    if let Some(i) = s.find(" : voir ") {
        let reste = &s[i + 8..];
        let fin = reste.find(|c: char| !(c.is_ascii_uppercase() || c == '_' || c == '*')).unwrap_or(reste.len());
        if fin > 0 {
            s = format!("{}{}", &s[..i], &reste[fin..]);
        }
    }
    // Parenthèses : on garde les morceaux (séparés par « ; ») sans « migration ».
    let mut sortie = String::new();
    let mut reste = s.as_str();
    while let Some(o) = reste.find('(') {
        let Some(f) = reste[o..].find(')') else { break };
        sortie.push_str(&reste[..o]);
        let morceaux: Vec<&str> = reste[o + 1..o + f]
            .split(';')
            .map(str::trim)
            .filter(|m| !m.contains("migration"))
            .collect();
        if !morceaux.is_empty() {
            sortie.push('(');
            sortie.push_str(&morceaux.join(" ; "));
            sortie.push(')');
        }
        reste = &reste[o + f + 1..];
    }
    sortie.push_str(reste);
    sortie.split_whitespace().collect::<Vec<_>>().join(" ").replace(" .", ".")
}

fn substituer(modele: &str, seuils: &HashMap<String, String>, defaut: &str) -> String {
    let mut s = modele.replace("{DEFAUT}", defaut);
    for (code, v) in seuils {
        s = s.replace(&format!("{{{code}}}"), v);
    }
    s
}

/// Cellule de valeurs d'une série : la première, puis chaque changement daté.
fn cellule<T>(lignes: &[&T], fmt: impl Fn(&T) -> String, debut: impl Fn(&T) -> String) -> String {
    let mut out = String::new();
    let mut precedent: Option<String> = None;
    for (i, l) in lignes.iter().enumerate() {
        let v = fmt(l);
        if precedent.as_deref() == Some(v.as_str()) {
            continue;
        }
        if i == 0 {
            out.push_str(&v);
        } else {
            out.push_str(&format!(r#"<br><span class="disc">puis {} au {}</span>"#, v, date_longue(&debut(l))));
        }
        precedent = Some(v);
    }
    if out.is_empty() { "—".into() } else { out }
}

// ── La page ─────────────────────────────────────────────────────────────────

pub async fn page(pool: &SqlitePool, annee: i32) -> Result<String, sqlx::Error> {
    let per = Periode::nouvelle(annee);

    let codes_cot: Vec<&str> = PRIVE.iter().chain(FPT).flat_map(|g| g.cots.iter().map(|c| c.code)).collect();
    let codes_par: Vec<&str> = PARAMETRES.iter().chain(SEUILS).map(|p| p.code).collect();
    let cots = lire_cotisations(pool, &codes_cot).await?;
    let pars = lire_parametres(pool, &codes_par).await?;
    let reds = lire_reduction(pool).await?;

    let serie_cot = |code: &str| -> Vec<&LigneCot> { cots.iter().filter(|l| l.code == code).collect() };
    let serie_par = |code: &str| -> Vec<&LigneParam> { pars.iter().filter(|l| l.code == code).collect() };
    let serie_red: Vec<&LigneReduction> = reds.iter().collect();

    // Seuils d'effectif au jour de référence : ils remplissent les conditions.
    let seuils: HashMap<String, String> = SEUILS.iter()
        .filter_map(|s| {
            serie_par(s.code).into_iter().find(|l| l.couvre(&per.reference))
                .and_then(|l| parse_dec(&l.valeur))
                .map(|d| (s.code.to_string(), decimal_fr(d, 0)))
        })
        .collect();

    // ── Évolutions de l'année ───────────────────────────────────────────────
    // Une série qui COMMENCE dans l'année n'est pas forcément une nouveauté : la
    // base peut simplement n'avoir été relevée qu'à partir de là (l'avantage en
    // nature repas existait avant 2025). Pour une année intégrée, on ne la
    // présente donc pas comme un changement. Pour une année à venir, une ligne
    // qui y commence a été saisie exprès comme déjà actée : on la montre.
    let montrer_debut = !per.integree;
    let mut evol: Vec<Changement> = Vec::new();
    for par in PARAMETRES.iter().chain(SEUILS) {
        evol.extend(changements(&serie_par(par.code), &per, par.libelle, |a, b| match (a, b) {
            (Some(a), Some(b)) => {
                let (va, vb) = (valeur(par.unite, &a.valeur), valeur(par.unite, &b.valeur));
                (va != vb).then(|| format!("{va} → {vb}"))
            }
            (None, Some(b)) => montrer_debut.then(|| format!("première valeur en base : {}", valeur(par.unite, &b.valeur))),
            (Some(a), None) => Some(format!("ne s'applique plus (dernière valeur : {})", valeur(par.unite, &a.valeur))),
            (None, None) => None,
        }));
    }
    for groupe in PRIVE.iter().chain(FPT) {
        for def in groupe.cots {
            let serie = serie_cot(def.code);
            let Some(libelle) = serie.first().map(|l| l.libelle.clone()) else { continue };
            evol.extend(changements(&serie, &per, &libelle, |a, b| match (a, b) {
                (Some(a), Some(b)) => {
                    let mut parts = Vec::new();
                    let (sa, sb) = (taux_fr(&a.taux_salarial), taux_fr(&b.taux_salarial));
                    let (pa, pb) = (taux_fr(&a.taux_patronal), taux_fr(&b.taux_patronal));
                    if sa != sb { parts.push(format!("salarié {sa} → {sb}")); }
                    if pa != pb { parts.push(format!("employeur {pa} → {pb}")); }
                    (!parts.is_empty() && !def.variable).then(|| parts.join(" ; "))
                }
                (None, Some(b)) => montrer_debut.then(|| format!("première valeur en base : salarié {}, employeur {}",
                    taux_fr(&b.taux_salarial), taux_fr(&b.taux_patronal))),
                (Some(_), None) => Some("ne s'applique plus".into()),
                (None, None) => None,
            }));
        }
    }
    evol.extend(changements(&serie_red, &per, "Réduction générale des cotisations patronales", |a, b| match (a, b) {
        (Some(a), Some(b)) => {
            let mut parts = Vec::new();
            if a.seuil_smic_coeff != b.seuil_smic_coeff {
                parts.push(format!("s'annule à {} au lieu de {}",
                    coef_smic(b.seuil_smic_coeff.as_deref()), coef_smic(a.seuil_smic_coeff.as_deref())));
            }
            if a.coeff_max_fillon != b.coeff_max_fillon {
                parts.push(format!("coefficient maximal {} → {}",
                    coef(a.coeff_max_fillon.as_deref()), coef(b.coeff_max_fillon.as_deref())));
            }
            if a.formule_texte != b.formule_texte { parts.push("nouvelle formule de calcul".into()); }
            (!parts.is_empty()).then(|| parts.join(" ; "))
        }
        _ => None,
    }));
    evol.sort_by(|a, b| a.date.cmp(&b.date).then(a.quoi.cmp(&b.quoi)));

    let evol_html = if evol.is_empty() {
        format!("<p>Aucune évolution datée de {annee} n'est encore en base.</p>")
    } else {
        let lignes: String = evol.iter().map(|e| format!(
            r#"<tr><td class="n">{}</td><td>{}</td><td>{}</td></tr>"#,
            date_longue(&e.date), esc(&e.quoi), e.detail
        )).collect();
        format!(r#"<div class="table"><table><thead><tr><th class="n">Date d'effet</th><th>Élément</th><th>Évolution</th></tr></thead><tbody>{lignes}</tbody></table></div>"#)
    };

    // ── Paramètres ──────────────────────────────────────────────────────────
    let entete_valeur = if per.integree {
        format!("Au 1er janvier {annee}")
    } else {
        format!("Au 31 décembre {}", annee - 1)
    };
    let tab_params = |defs: &[Param], titre_col: &str| -> String {
        let lignes: String = defs.iter().filter_map(|par| {
            let serie = serie_par(par.code);
            let l = per.lignes(&serie);
            if l.is_empty() { return None; }
            Some(format!(
                r#"<tr><td>{}</td><td class="n">{}</td></tr>"#,
                esc(par.libelle),
                cellule(&l, |x| valeur(par.unite, &x.valeur), |x| x.date_debut.clone()),
            ))
        }).collect();
        format!(r#"<div class="table"><table><thead><tr><th>{titre_col}</th><th class="n">{entete_valeur}</th></tr></thead><tbody>{lignes}</tbody></table></div>"#)
    };

    // ── Cotisations ─────────────────────────────────────────────────────────
    let tab_groupe = |g: &Groupe| -> String {
        let lignes: String = g.cots.iter().filter_map(|def| {
            let serie = serie_cot(def.code);
            let l = per.lignes(&serie);
            let premiere = *l.first()?;
            let (sal, pat) = if def.variable {
                ("—".to_string(), "variable".to_string())
            } else {
                (
                    cellule(&l, |x| taux_fr(&x.taux_salarial), |x| x.date_debut.clone()),
                    cellule(&l, |x| taux_fr(&x.taux_patronal), |x| x.date_debut.clone()),
                )
            };
            let mut prec: Vec<String> = Vec::new();
            let cond = substituer(def.condition, &seuils, &taux_fr(&premiere.taux_patronal));
            if !cond.is_empty() { prec.push(esc(&cond)); }
            for x in &l {
                if let Some(n) = x.notes.as_deref().map(note_publique).filter(|n| !n.is_empty()) {
                    let n = esc(&n);
                    if !prec.contains(&n) { prec.push(n); }
                }
            }
            if let Some(t) = premiere.texte_titre.as_deref() {
                prec.push(match premiere.texte_url.as_deref() {
                    Some(u) if !u.is_empty() => format!(r#"<a href="{}" rel="noopener">{}</a>"#, esc(u), esc(t)),
                    _ => esc(t),
                });
            }
            Some(format!(
                r#"<tr><td>{}</td><td>{}</td><td class="n">{}</td><td class="n">{}</td><td class="disc">{}</td></tr>"#,
                esc(&premiere.libelle), esc(&assiette(premiere, def)), sal, pat, prec.join("<br>"),
            ))
        }).collect();
        format!(
            r#"<h3>{}</h3><div class="table"><table><thead><tr><th>Cotisation</th><th>Assiette</th><th class="n">Salarié</th><th class="n">Employeur</th><th>Conditions et précisions</th></tr></thead><tbody>{lignes}</tbody></table></div>"#,
            esc(g.titre)
        )
    };
    let prive_html: String = PRIVE.iter().map(|g| tab_groupe(g)).collect();
    let fpt_html: String = FPT.iter().map(|g| tab_groupe(g)).collect();

    // ── Réduction générale ──────────────────────────────────────────────────
    let red_html: String = per.lignes(&serie_red).iter().map(|r| {
        let periode = match r.date_fin.as_deref() {
            Some(f) => format!("du {} au {}", date_longue(&r.date_debut), date_longue(&veille_de(f))),
            None => format!("depuis le {}", date_longue(&r.date_debut)),
        };
        format!(
            r#"<p>Paramètres en vigueur {periode} : coefficient maximal {}, nul à partir de {} de rémunération.</p>{}"#,
            coef(r.coeff_max_fillon.as_deref()),
            coef_smic(r.seuil_smic_coeff.as_deref()),
            r.formule_texte.as_deref().map(|f| format!(r#"<code class="formule">{}</code>"#, esc(f))).unwrap_or_default(),
        )
    }).collect();

    // ── Dernières entrées du journal pour la France ─────────────────────────
    let derniers: String = veille::journal().iter()
        .filter(|m| matches!(m.pays, Pays::France | Pays::FonctionPublique))
        .take(5)
        .map(|m| journal::article(m, 3))
        .collect();

    // ── Assemblage ──────────────────────────────────────────────────────────
    let annees = annees();
    let autres: String = annees.iter().filter(|a| **a != annee)
        .map(|a| format!(r#"<a href="/taux/{a}">{a}</a>"#)).collect::<Vec<_>>().join(" · ");
    let v_fr = veille::veille(&Pays::France);
    let v_fpt = veille::veille(&Pays::FonctionPublique);
    let note_fpt = if annee > v_fpt.integre_jusqu_a {
        format!(r#"<p class="disc">Barèmes de la fonction publique territoriale intégrés jusqu'en {} : comme pour le privé, les valeurs ci-dessous sont celles du 31 décembre {}, sauf évolution déjà actée.</p>"#, v_fpt.integre_jusqu_a, annee - 1)
    } else { String::new() };
    let fin_texte = format!(
        r#"<p class="disc">Taux en pourcentage de l'assiette. Valeurs lues dans la base du simulateur, celle qu'il utilise pour calculer un bulletin ; chaque évolution est datée et sourcée dans la <a href="/veille">veille des barèmes</a>. Autres années : {autres}.</p>"#
    );

    let smic_ref = serie_par("SMIC_HORAIRE").into_iter().find(|l| l.couvre(&per.reference)).map(|l| euros_fr(&l.valeur));
    let pmss_ref = serie_par("PMSS").into_iter().find(|l| l.couvre(&per.reference)).map(|l| euros_fr(&l.valeur));

    let (titre, description, h1, corps, json_ld);
    if per.integree {
        titre = format!("Taux de cotisations {annee}, SMIC et plafond de la Sécurité sociale | {NOM_SITE}");
        description = format!(
            "Paie {annee} : SMIC horaire {} au 1er janvier, PMSS {}, taux des cotisations salariales et patronales ligne à ligne, réduction générale. Valeurs datées et sourcées.",
            smic_ref.clone().unwrap_or_else(|| "—".into()), pmss_ref.clone().unwrap_or_else(|| "—".into())
        ).replace('\u{202F}', " ");
        h1 = format!("Paie {annee} : taux de cotisations, SMIC et plafonds");
        corps = format!(r#"
<p class="chapo">Les paramètres de paie de {annee} tels que le simulateur les applique, chacun avec sa date d'effet : SMIC, plafond de la Sécurité sociale, taux des cotisations salariales et patronales du secteur privé et de la fonction publique territoriale, réduction générale.</p>
<div class="encadre">Barèmes {annee} intégrés pour la France{maj}. Pour voir ces taux appliqués à un salaire : <a href="/#brut=2500&amp;date={annee}-01-31">calculer un bulletin de janvier {annee}</a>, chaque ligne expliquée.</div>
<h2>Ce qui change en {annee}</h2>
{evol_html}
<h2>SMIC et plafonds de la Sécurité sociale en {annee}</h2>
{params}
<h3>Seuils d'effectif</h3>
{seuils_html}
<h2>Taux des cotisations du secteur privé en {annee}</h2>
{prive_html}
<h2>Réduction générale des cotisations patronales</h2>
{red_html}
<h2>Fonction publique territoriale</h2>
{note_fpt}{fpt_html}
<h2>Dernières mises à jour</h2>
<div class="journal">{derniers}</div>
<p><a href="/veille">Tout le journal de veille</a> · <a href="/veille.xml">flux Atom</a></p>
{fin_texte}
"#,
            maj = v_fr.derniere_maj.map(|d| format!(" ; dernière évolution de taux journalisée le {}", date_longue(d))).unwrap_or_default(),
            params = tab_params(PARAMETRES, "Paramètre"),
            seuils_html = tab_params(SEUILS, "Dispositif dû à partir de"),
        );
        json_ld = vec![json!({
            "@context": "https://schema.org",
            "@type": "Dataset",
            "name": format!("Taux de cotisations sociales, SMIC et plafonds de la Sécurité sociale {annee}"),
            "description": format!("Paramètres de paie français de {annee} : SMIC, plafond mensuel et annuel de la Sécurité sociale, taux des cotisations salariales et patronales (secteur privé et fonction publique territoriale), réduction générale. Chaque valeur est datée."),
            "url": format!("{SITE}/taux/{annee}"),
            "inLanguage": "fr",
            "temporalCoverage": annee.to_string(),
            "spatialCoverage": { "@type": "Place", "name": "France" },
            "isAccessibleForFree": true,
            "license": "https://www.gnu.org/licenses/gpl-3.0.html",
            "dateModified": v_fr.derniere_maj.unwrap_or(veille::AUDIT_DU),
            "creator": { "@type": "Organization", "name": NOM_SITE, "url": format!("{SITE}/") },
            "variableMeasured": ["SMIC horaire", "SMIC mensuel", "Plafond mensuel de la Sécurité sociale", "Plafond annuel de la Sécurité sociale", "Taux de cotisation salariale", "Taux de cotisation patronale"],
        })];
    } else {
        titre = format!("Paie {annee} : taux de cotisations, SMIC, PMSS — ce qui est déjà connu | {NOM_SITE}");
        description = format!(
            "Barèmes de paie {annee} : ce qui est déjà acté, et les dernières valeurs en vigueur au 31 décembre {}. Page mise à jour dès l'intégration du SMIC et du plafond de la Sécurité sociale {annee}.",
            annee - 1
        );
        h1 = format!("Paie {annee} : ce qui est déjà connu");
        corps = format!(r#"
<p class="chapo">Les barèmes {annee} ne sont pas encore intégrés au simulateur : la France y est à jour jusqu'en {integre}.</p>
<div class="encadre alerte">Le SMIC et le plafond de la Sécurité sociale de {annee} sont fixés en fin d'année {prec} : par décret pour le SMIC, par arrêté pour le plafond. Tant qu'ils ne sont pas intégrés, cette page ne publie aucune valeur {annee} qui ne soit déjà actée en base. Elle donne ce qui est connu pour {annee}, puis les dernières valeurs en vigueur, au 31 décembre {prec} — qui ne sont pas celles de {annee}.</div>
<h2>Déjà acté pour {annee}</h2>
{evol_html}
<h2>Dernières valeurs connues, au 31 décembre {prec}</h2>
<p>Valeurs en vigueur au 31 décembre {prec}, à ne pas prendre pour celles de {annee}. Le détail de l'année {prec} est sur la page des <a href="/taux/{prec}">taux {prec}</a>.</p>
{params}
<h3>Seuils d'effectif</h3>
{seuils_html}
<h3>Taux des cotisations du secteur privé au 31 décembre {prec}</h3>
{prive_html}
<h3>Réduction générale au 31 décembre {prec}</h3>
{red_html}
<h3>Fonction publique territoriale au 31 décembre {prec}</h3>
{note_fpt}{fpt_html}
<h2>Dernières mises à jour</h2>
<div class="journal">{derniers}</div>
<p>Pour être averti de l'intégration des barèmes {annee} : <a href="/veille.xml">flux Atom de la veille</a>.</p>
{fin_texte}
"#,
            integre = v_fr.integre_jusqu_a,
            prec = annee - 1,
            params = tab_params(PARAMETRES, "Paramètre"),
            seuils_html = tab_params(SEUILS, "Dispositif dû à partir de"),
        );
        json_ld = vec![json!({
            "@context": "https://schema.org",
            "@type": "WebPage",
            "name": h1,
            "url": format!("{SITE}/taux/{annee}"),
            "inLanguage": "fr",
            "dateModified": journal::derniere_date(),
            "isPartOf": { "@type": "WebSite", "name": NOM_SITE, "url": format!("{SITE}/") },
        })];
    }

    Ok(super::gabarit::rendre(&Page {
        chemin: format!("/taux/{annee}"),
        titre,
        description,
        h1,
        ariane: vec![(format!("/taux/{annee}"), format!("Taux {annee}"))],
        corps,
        json_ld,
        annees_taux: annees,
    }))
}

fn coef(s: Option<&str>) -> String {
    s.and_then(parse_dec).map(|d| decimal_fr(d, 0)).unwrap_or_else(|| "—".into())
}

fn coef_smic(s: Option<&str>) -> String {
    s.and_then(parse_dec).map(|d| format!("{}\u{202F}×\u{202F}SMIC", decimal_fr(d, 0))).unwrap_or_else(|| "—".into())
}

/// Veille d'une date ISO (dernier jour d'une période à fin exclusive).
fn veille_de(iso: &str) -> String {
    chrono::NaiveDate::parse_from_str(iso, "%Y-%m-%d")
        .ok()
        .and_then(|d| d.pred_opt())
        .map(|d| d.format("%Y-%m-%d").to_string())
        .unwrap_or_else(|| iso.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_sans_renvois_internes() {
        assert_eq!(
            note_publique("Taux plein 13 % depuis 2018 (part salariale supprimée, LFSS 2018). Taux réduit 7 % de 2019 à 2025 : voir TX_REDUIT_MALADIE_*"),
            "Taux plein 13 % depuis 2018 (part salariale supprimée, LFSS 2018). Taux réduit 7 % de 2019 à 2025"
        );
        assert_eq!(
            note_publique("APEC : 0,024 % salarié, 0,036 % employeur, jusqu'à 4 PMSS (corrigé par la migration 0156 : 0,0024 / 0,0036 auparavant)"),
            "APEC : 0,024 % salarié, 0,036 % employeur, jusqu'à 4 PMSS"
        );
        assert_eq!(
            note_publique("Tranche 2 : 17,00 % × 127 % (Chiffr'Agirc-Arrco 2026 ; corrigé par la migration 0157, 12,96 % auparavant)"),
            "Tranche 2 : 17,00 % × 127 % (Chiffr'Agirc-Arrco 2026)"
        );
        assert_eq!(note_publique("CSS art. L137-40"), "CSS art. L137-40");
    }

    #[test]
    fn annees_servies() {
        let a = annees();
        assert_eq!(a.first(), Some(&PREMIERE_ANNEE));
        assert_eq!(a.last(), Some(&(integre(&Pays::France) + 1)));
    }
}

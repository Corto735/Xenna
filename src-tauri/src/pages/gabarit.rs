// Gabarit commun des pages publiques et mise en forme à la française.
//
// Une page publique est du HTML complet, lisible sans JavaScript : c'est ce que
// lisent les moteurs de recherche et la plupart des robots d'IA, qui n'exécutent
// pas le script du simulateur. Elle ne charge donc ni le bundle de l'application
// ni sa feuille de style : quelques règles en ligne suffisent.

use std::str::FromStr;

use rust_decimal::Decimal;
use serde_json::{json, Value};

/// Adresse canonique du site : celle que portent les liens canoniques, le plan
/// du site et le flux. L'apex et `*.cleverapps.io` n'en sont que des alias.
pub const SITE: &str = "https://www.payetonbulletin.fr";
/// Nom du site, tel qu'il doit apparaître partout (moteurs, IA, partages).
pub const NOM_SITE: &str = "Paye ton bulletin";
pub const DEPOT: &str = "https://github.com/Corto735/Xenna";

/// Échappe un texte pour le HTML et le XML (contenu et valeurs d'attribut).
pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            _ => o.push(c),
        }
    }
    o
}

/// Une page à rendre. `ariane` va de l'accueil (exclu) à la page courante.
pub struct Page {
    pub chemin: String,
    pub titre: String,
    pub description: String,
    pub h1: String,
    pub ariane: Vec<(String, String)>,
    pub corps: String,
    pub json_ld: Vec<Value>,
    /// Années servies par /taux/{annee}, pour la navigation.
    pub annees_taux: Vec<i32>,
}

pub fn rendre(p: &Page) -> String {
    let url = format!("{SITE}{}", p.chemin);

    // Fil d'Ariane : visible, et repris en données structurées.
    let mut elements = vec![json!({
        "@type": "ListItem", "position": 1, "name": "Accueil", "item": format!("{SITE}/")
    })];
    let mut ariane_html = String::from(r#"<a href="/">Accueil</a>"#);
    for (i, (chemin, libelle)) in p.ariane.iter().enumerate() {
        elements.push(json!({
            "@type": "ListItem", "position": i + 2, "name": libelle,
            "item": format!("{SITE}{chemin}")
        }));
        if i + 1 == p.ariane.len() {
            ariane_html.push_str(&format!(r#" › <span aria-current="page">{}</span>"#, esc(libelle)));
        } else {
            ariane_html.push_str(&format!(r#" › <a href="{}">{}</a>"#, esc(chemin), esc(libelle)));
        }
    }
    let mut ld = p.json_ld.clone();
    ld.push(json!({
        "@context": "https://schema.org", "@type": "BreadcrumbList", "itemListElement": elements
    }));
    // « </ » dans une chaîne JSON fermerait la balise <script> : on l'échappe.
    let ld_html: String = ld.iter()
        .map(|v| format!(
            "<script type=\"application/ld+json\">{}</script>\n",
            v.to_string().replace("</", "<\\/")
        ))
        .collect();

    let nav_taux: String = p.annees_taux.iter().rev()
        .map(|a| format!(r#"<a href="/taux/{a}">Taux {a}</a>"#))
        .collect::<Vec<_>>()
        .join("");

    format!(r#"<!DOCTYPE html>
<html lang="fr">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{titre}</title>
<meta name="description" content="{description}">
<link rel="canonical" href="{url}">
<link rel="icon" href="/favicon.ico" sizes="any">
<link rel="alternate" type="application/atom+xml" title="Veille des barèmes de paie" href="/veille.xml">
<meta property="og:type" content="website">
<meta property="og:site_name" content="{nom_site}">
<meta property="og:locale" content="fr_FR">
<meta property="og:title" content="{titre}">
<meta property="og:description" content="{description}">
<meta property="og:url" content="{url}">
<meta property="og:image" content="{site}/cakr.jpg">
<meta name="twitter:card" content="summary">
{ld_html}<style>{css}</style>
</head>
<body>
<header class="haut">
  <a class="marque" href="/">paye ton bulletin</a>
  <span class="sous">// simulateur pédagogique de bulletin de paie</span>
  <nav aria-label="Pages publiques">
    <a href="/">Simulateur</a>{nav_taux}<a href="/veille">Veille des barèmes</a><a href="/methode">Méthode</a>
  </nav>
</header>
<main>
<nav class="ariane" aria-label="Fil d'Ariane">{ariane_html}</nav>
<h1>{h1}</h1>
{corps}
</main>
<footer class="bas">
  <a href="/mentions-legales">Mentions légales</a> ·
  <a href="/confidentialite">Confidentialité</a> ·
  <a href="/methode">Méthode et sources</a> ·
  <a href="/veille.xml">Flux Atom de la veille</a> ·
  <a href="{depot}">Code source (GPL-3.0)</a>
</footer>
</body>
</html>
"#,
        titre = esc(&p.titre),
        description = esc(&p.description),
        url = esc(&url),
        nom_site = NOM_SITE,
        site = SITE,
        h1 = esc(&p.h1),
        corps = p.corps,
        depot = DEPOT,
        css = CSS,
    )
}

/// Feuille de style des pages publiques : la palette sombre du simulateur, sans
/// ses effets. Contraste du texte courant sur le fond : environ 13:1.
const CSS: &str = r#"
:root { color-scheme: dark; }
* { box-sizing: border-box; }
body { margin: 0; background: #060810; color: #d8dde6; font: 16px/1.6 system-ui, -apple-system, "Segoe UI", Roboto, sans-serif; }
a { color: #6cb6ff; }
a:hover { color: #a5d2ff; }
.haut { padding: 1rem 1.25rem; border-bottom: 1px solid #1c2233; display: flex; flex-wrap: wrap; align-items: baseline; gap: .4rem 1rem; }
.marque { font: 700 1.35rem/1 ui-monospace, "Cascadia Mono", Menlo, monospace; color: #fff; text-decoration: none; letter-spacing: .04em; }
.sous { color: #8a93a6; font: .8rem ui-monospace, Menlo, monospace; }
.haut nav { flex-basis: 100%; display: flex; flex-wrap: wrap; gap: .3rem 1.1rem; font-size: .92rem; }
main { max-width: 72rem; margin: 0 auto; padding: 1rem 1.25rem 3rem; }
.ariane { font-size: .85rem; color: #8a93a6; margin: .5rem 0 1rem; }
h1 { font-size: 1.75rem; line-height: 1.25; margin: .5rem 0 1rem; color: #fff; }
h2 { font-size: 1.3rem; margin: 2.2rem 0 .8rem; color: #fff; border-bottom: 1px solid #1c2233; padding-bottom: .3rem; }
h3 { font-size: 1.05rem; margin: 1.6rem 0 .6rem; color: #e8ecf3; }
p, li { max-width: 50rem; }
.chapo { font-size: 1.06rem; color: #e8ecf3; }
.encadre { border: 1px solid #2b3550; background: #0d1220; padding: .8rem 1rem; border-radius: 4px; margin: 1rem 0; max-width: 50rem; }
.encadre.alerte { border-color: #8a6d1f; background: #1a1607; }
.table { overflow-x: auto; margin: .6rem 0 1.2rem; }
table { border-collapse: collapse; width: 100%; font-size: .93rem; }
th, td { text-align: left; vertical-align: top; padding: .45rem .6rem; border-bottom: 1px solid #1c2233; }
th { color: #aab3c5; font-weight: 600; background: #0b1019; }
td.n, th.n { text-align: right; white-space: nowrap; font-variant-numeric: tabular-nums; }
.disc { color: #8a93a6; font-size: .86rem; }
.badge { display: inline-block; font-size: .72rem; padding: .05rem .45rem; border-radius: 3px; border: 1px solid #3b6ea8; color: #9cc8ff; margin-left: .4rem; vertical-align: middle; }
.badge.lacune { border-color: #8a6d1f; color: #e7c35a; }
.journal article { border-bottom: 1px solid #1c2233; padding: .7rem 0; }
.journal .meta { font-size: .86rem; color: #8a93a6; }
.journal ul { margin: .3rem 0 0; padding-left: 1.2rem; font-size: .86rem; }
code, .formule { font-family: ui-monospace, Menlo, monospace; font-size: .88rem; }
.formule { display: block; white-space: pre-wrap; background: #0b1019; border: 1px solid #1c2233; padding: .6rem .8rem; border-radius: 4px; max-width: 50rem; }
.bas { border-top: 1px solid #1c2233; padding: 1.2rem; text-align: center; font-size: .86rem; color: #8a93a6; }
@media print { body { background: #fff; color: #000; } a { color: #000; } .haut nav, .bas { display: none; } th { background: #eee; color: #000; } }
"#;

// ── Nombres, taux et dates à la française ───────────────────────────────────

const ESPACE_FINE: char = '\u{202F}';

/// Écrit un décimal à la française : virgule, espace fine des milliers, au
/// moins `min_dp` décimales, jamais de zéro inutile au-delà.
pub fn decimal_fr(d: Decimal, min_dp: u32) -> String {
    let n = d.normalize();
    let dp = n.scale().max(min_dp) as usize;
    let brut = format!("{:.*}", dp, n);
    let (signe, brut) = match brut.strip_prefix('-') {
        Some(r) => ("-", r.to_string()),
        None => ("", brut),
    };
    let (ent, frac) = match brut.split_once('.') {
        Some((e, f)) => (e.to_string(), Some(f.to_string())),
        None => (brut, None),
    };
    let mut groupes = String::new();
    for (i, c) in ent.chars().enumerate() {
        if i > 0 && (ent.len() - i) % 3 == 0 {
            groupes.push(ESPACE_FINE);
        }
        groupes.push(c);
    }
    match frac {
        Some(f) => format!("{signe}{groupes},{f}"),
        None => format!("{signe}{groupes}"),
    }
}

pub fn parse_dec(s: &str) -> Option<Decimal> {
    Decimal::from_str(s.trim()).ok()
}

/// « 0.0690 » → « 6,90 % » ; « 0.00024 » → « 0,024 % » ; zéro → « — ».
pub fn taux_fr(s: &str) -> String {
    match parse_dec(s) {
        Some(d) if !d.is_zero() => format!("{}{ESPACE_FINE}%", decimal_fr(d * Decimal::from(100), 2)),
        Some(_) => "—".into(),
        None => esc(s),
    }
}

/// « 4005.00 » → « 4 005 € » ; « 1823.03 » → « 1 823,03 € ».
pub fn euros_fr(s: &str) -> String {
    match parse_dec(s) {
        Some(d) => {
            let min = if d.fract().is_zero() { 0 } else { 2 };
            format!("{}{ESPACE_FINE}€", decimal_fr(d, min))
        }
        None => esc(s),
    }
}

const MOIS: [&str; 12] = [
    "janvier", "février", "mars", "avril", "mai", "juin",
    "juillet", "août", "septembre", "octobre", "novembre", "décembre",
];

/// « 2026-05-01 » → « 1er mai 2026 ».
pub fn date_longue(iso: &str) -> String {
    let p: Vec<&str> = iso.split('-').collect();
    if p.len() != 3 {
        return esc(iso);
    }
    let (Ok(a), Ok(m), Ok(j)) = (p[0].parse::<i32>(), p[1].parse::<usize>(), p[2].parse::<u32>()) else {
        return esc(iso);
    };
    if !(1..=12).contains(&m) {
        return esc(iso);
    }
    let jour = if j == 1 { "1er".to_string() } else { j.to_string() };
    format!("{jour} {} {a}", MOIS[m - 1])
}

/// « 2026-05 » ou « 2026-05-01 » → « mai 2026 ».
pub fn mois_annee(iso: &str) -> String {
    let p: Vec<&str> = iso.split('-').collect();
    match (p.first().and_then(|a| a.parse::<i32>().ok()), p.get(1).and_then(|m| m.parse::<usize>().ok())) {
        (Some(a), Some(m)) if (1..=12).contains(&m) => format!("{} {a}", MOIS[m - 1]),
        _ => esc(iso),
    }
}

/// Lien externe lisible : on affiche l'hôte, pas l'URL entière.
pub fn lien_source(url: &str) -> String {
    let hote = url.split("://").nth(1).unwrap_or(url).split('/').next().unwrap_or(url);
    let hote = hote.strip_prefix("www.").unwrap_or(hote);
    format!(r#"<a href="{}" rel="noopener">{}</a>"#, esc(url), esc(hote))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nombres_a_la_francaise() {
        assert_eq!(taux_fr("0.0690"), "6,90\u{202F}%");
        assert_eq!(taux_fr("0.00024"), "0,024\u{202F}%");
        assert_eq!(taux_fr("0.08"), "8,00\u{202F}%");
        assert_eq!(taux_fr("0"), "—");
        assert_eq!(euros_fr("4005.00"), "4\u{202F}005\u{202F}€");
        assert_eq!(euros_fr("1823.03"), "1\u{202F}823,03\u{202F}€");
        assert_eq!(euros_fr("48060.00"), "48\u{202F}060\u{202F}€");
        assert_eq!(euros_fr("12.5"), "12,50\u{202F}€");
        assert_eq!(date_longue("2026-05-01"), "1er mai 2026");
        assert_eq!(date_longue("2025-12-16"), "16 décembre 2025");
        assert_eq!(mois_annee("2026-12-16"), "décembre 2026");
    }

    #[test]
    fn echappement() {
        assert_eq!(esc(r#"<a href="x">&'"#), "&lt;a href=&quot;x&quot;&gt;&amp;&#39;");
    }
}

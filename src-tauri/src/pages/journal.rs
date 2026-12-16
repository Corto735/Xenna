// Page /veille et flux /veille.xml : la veille des barèmes rendue publique.
//
// Aucune donnée propre : tout vient de `crate::veille` — le `JOURNAL` daté et
// sourcé, la fraîcheur déclarée de chaque régime. Qui intègre des barèmes et
// tient le journal à jour (règle de CLAUDE.md) met donc aussi à jour cette page
// et le flux, sans rien toucher ici.

use chrono::Datelike;
use serde_json::json;

use crate::models::Pays;
use crate::veille::{self, MiseAJour, Specificite};

use super::gabarit::{date_longue, esc, lien_source, mois_annee, Page, NOM_SITE, SITE};

/// Identifiant stable d'une entrée : sa date, son régime et une empreinte de son
/// texte. Pas son rang : le journal s'allonge par le haut, un rang changerait à
/// chaque ajout et casserait les liens du flux.
pub fn ancre(m: &MiseAJour) -> String {
    // FNV-1a 32 bits : stable d'une compilation à l'autre, contrairement au
    // hachage par défaut de la bibliothèque standard.
    let mut h: u32 = 0x811c_9dc5;
    for b in m.objet.bytes() {
        h ^= u32::from(b);
        h = h.wrapping_mul(0x0100_0193);
    }
    format!("maj-{}-{}-{:08x}", m.date, slug_regime(&m.pays), h)
}

/// Valeur `snake_case` du régime, celle de l'API (`france`, `pays_bas`…).
pub fn slug_regime(p: &Pays) -> String {
    serde_json::to_value(p).ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

pub fn libelle_specificite(s: Specificite) -> &'static str {
    match s {
        Specificite::AlsaceMoselle => "Alsace-Moselle",
        Specificite::Esat => "ESAT",
        Specificite::Idcc0016 => "Transports routiers (IDCC 0016)",
    }
}

/// « France », « France — Alsace-Moselle »…
pub fn libelle_regime(m: &MiseAJour) -> String {
    match m.specificite {
        Some(s) => format!("{} — {}", m.pays.nom_fr(), libelle_specificite(s)),
        None => m.pays.nom_fr().to_string(),
    }
}

/// Une entrée du journal en HTML (page /veille, page des taux).
pub fn article(m: &MiseAJour, niveau_titre: u8) -> String {
    let sources: String = m.sources.iter()
        .map(|s| format!("<li>{}</li>", lien_source(s)))
        .collect();
    let badge = if m.taux { r#"<span class="badge">évolution de taux</span>"# } else { "" };
    format!(
        r#"<article id="{id}"><h{n} class="meta"><time datetime="{date}">{date_l}</time> · {regime}{badge}</h{n}><p>{objet}</p>{sources}</article>"#,
        id = ancre(m),
        n = niveau_titre,
        date = m.date,
        date_l = date_longue(m.date),
        regime = esc(&libelle_regime(m)),
        objet = esc(m.objet),
        sources = if sources.is_empty() { String::new() } else { format!("<ul>{sources}</ul>") },
    )
}

/// Date de la dernière entrée du journal (date de dernière modification de la
/// page et du flux).
pub fn derniere_date() -> &'static str {
    veille::journal().iter().map(|m| m.date).max().unwrap_or(veille::AUDIT_DU)
}

pub fn page(annees_taux: Vec<i32>) -> String {
    let journal = veille::journal();
    let annee_courante = chrono::Local::now().year();

    // ── Fraîcheur par régime ────────────────────────────────────────────────
    let lignes: String = veille::veille_tous().iter().map(|vp| {
        let v = &vp.veille;
        let en_retard = v.integre_jusqu_a < annee_courante;
        let lacunes = if v.lacunes.is_empty() {
            "—".to_string()
        } else {
            v.lacunes.iter().map(|l| esc(l)).collect::<Vec<_>>().join("<br>")
        };
        format!(
            r#"<tr><td>{nom}</td><td class="n">{annee}{retard}</td><td class="n">{maj}</td><td>{lacunes}</td></tr>"#,
            nom = esc(vp.pays.nom_fr()),
            annee = v.integre_jusqu_a,
            retard = if en_retard { r#"<span class="badge lacune">en retard</span>"# } else { "" },
            maj = v.derniere_maj.map(date_longue).unwrap_or_else(|| "—".into()),
        )
    }).collect();

    // ── Journal, groupé par mois ────────────────────────────────────────────
    let mut journal_html = String::new();
    let mut mois_courant = String::new();
    for m in journal {
        let mois = &m.date[..7.min(m.date.len())];
        if mois != mois_courant {
            if !mois_courant.is_empty() {
                journal_html.push_str("</section>");
            }
            journal_html.push_str(&format!(
                r#"<section><h3>{}</h3>"#, esc(&premiere_majuscule(&mois_annee(mois)))
            ));
            mois_courant = mois.to_string();
        }
        journal_html.push_str(&article(m, 4));
    }
    if !mois_courant.is_empty() {
        journal_html.push_str("</section>");
    }

    let nb_regimes = Pays::TOUS.len();
    let corps = format!(r#"
<p class="chapo">Ce que le simulateur sait, et depuis quand. Chaque mise à jour de barème — taux, plafond, tranche d'impôt, nouveau dispositif — est inscrite ici, datée et accompagnée de ses sources. Les {nb} entrées vont de la plus récente à la plus ancienne.</p>
<div class="encadre">S'abonner : <a href="/veille.xml">flux Atom de la veille</a>, lisible par tout lecteur de flux (Feedly, Thunderbird, Inoreader…). Les valeurs de l'année en cours sont regroupées sur la page des <a href="/taux/{annee_taux}">taux de cotisations {annee_taux}</a>.</div>

<h2>Fraîcheur des barèmes, régime par régime</h2>
<p>Pour chacun des {nb_regimes} régimes : la dernière année dont tous les barèmes sont intégrés, la date de la dernière évolution de taux, et ce qui manque. Au-delà de l'année indiquée, le simulateur prolonge les dernières valeurs connues et le signale sous le bulletin. Relevé du {audit}.</p>
<div class="table"><table>
<thead><tr><th>Régime</th><th class="n">Intégré jusqu'à</th><th class="n">Dernière évolution de taux</th><th>Lacunes déclarées</th></tr></thead>
<tbody>{lignes}</tbody>
</table></div>

<h2>Journal des mises à jour</h2>
<p class="disc">« Évolution de taux » marque une entrée qui change un taux, un plafond ou un barème déjà modélisé ; les autres ajoutent un dispositif ou consignent un relevé sans changement.</p>
<div class="journal">{journal_html}</div>
"#,
        nb = journal.len(),
        annee_taux = annees_taux.iter().copied().filter(|a| *a <= annee_courante).max().unwrap_or(annee_courante),
        audit = date_longue(veille::AUDIT_DU),
    );

    let json_ld = vec![json!({
        "@context": "https://schema.org",
        "@type": "CollectionPage",
        "name": "Veille des barèmes de paie",
        "url": format!("{SITE}/veille"),
        "inLanguage": "fr",
        "dateModified": derniere_date(),
        "isPartOf": { "@type": "WebSite", "name": NOM_SITE, "url": format!("{SITE}/") },
        "about": ["Paie", "Cotisations sociales", "Barèmes de paie", "Veille réglementaire"],
    })];

    super::gabarit::rendre(&Page {
        chemin: "/veille".into(),
        titre: format!("Veille des barèmes de paie : journal daté et sourcé ({nb_regimes} régimes) | {NOM_SITE}"),
        description: format!(
            "Journal des mises à jour des barèmes de paie : taux de cotisations, plafonds, impôt à la source, en France et dans {} autres régimes. Chaque entrée datée et sourcée. Flux Atom.",
            nb_regimes - 1
        ),
        h1: "Veille des barèmes de paie".into(),
        ariane: vec![("/veille".into(), "Veille des barèmes".into())],
        corps,
        json_ld,
        annees_taux,
    })
}

fn premiere_majuscule(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(p) => p.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// Flux Atom (RFC 4287) du journal. Une entrée par mise à jour, datée du jour
/// de l'intégration, pointant vers son ancre sur /veille.
pub fn flux_atom() -> String {
    let entrees: String = veille::journal().iter().map(|m| {
        let id = ancre(m);
        let sources: String = m.sources.iter()
            .map(|s| format!(r#"<li><a href="{0}">{0}</a></li>"#, esc(s)))
            .collect();
        let contenu = format!("<p>{}</p>{}", esc(m.objet),
            if sources.is_empty() { String::new() } else { format!("<p>Sources :</p><ul>{sources}</ul>") });
        format!(
            r#"  <entry>
    <title>{titre}</title>
    <link rel="alternate" type="text/html" href="{site}/veille#{id}"/>
    <id>tag:payetonbulletin.fr,{date}:veille/{id}</id>
    <updated>{date}T00:00:00Z</updated>
    <category term="{slug}" label="{regime}"/>
    <summary type="text">{resume}</summary>
    <content type="html">{contenu}</content>
  </entry>
"#,
            titre = esc(&format!("{} — {}", libelle_regime(m), resume(m.objet, 110))),
            site = SITE,
            id = id,
            date = m.date,
            slug = esc(&slug_regime(&m.pays)),
            regime = esc(&libelle_regime(m)),
            resume = esc(m.objet),
            contenu = esc(&contenu),
        )
    }).collect();

    format!(r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom" xml:lang="fr">
  <title>{nom} — veille des barèmes de paie</title>
  <subtitle>Mises à jour datées et sourcées des taux de cotisations, plafonds et barèmes d'impôt intégrés au simulateur.</subtitle>
  <link rel="self" type="application/atom+xml" href="{site}/veille.xml"/>
  <link rel="alternate" type="text/html" href="{site}/veille"/>
  <id>{site}/veille</id>
  <updated>{maj}T00:00:00Z</updated>
  <author><name>{nom}</name><uri>{site}/</uri></author>
{entrees}</feed>
"#,
        nom = NOM_SITE,
        site = SITE,
        maj = derniere_date(),
    )
}

/// Début d'un texte, coupé sur un mot, pour le titre d'une entrée du flux.
fn resume(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let coupe: String = s.chars().take(max).collect();
    let coupe = match coupe.rfind(' ') {
        Some(i) => &coupe[..i],
        None => &coupe[..],
    };
    format!("{}…", coupe.trim_end_matches([',', ';', ':', ' ']))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ancres_uniques_et_stables() {
        let mut vues = std::collections::HashSet::new();
        for m in veille::journal() {
            assert!(vues.insert(ancre(m)), "ancre en double : {}", ancre(m));
        }
    }

    #[test]
    fn flux_bien_forme() {
        let f = flux_atom();
        assert!(f.starts_with("<?xml"));
        assert_eq!(f.matches("<entry>").count(), veille::journal().len());
        // Aucun texte du journal ne doit passer sans échappement.
        assert!(!f.contains(" & "));
    }
}

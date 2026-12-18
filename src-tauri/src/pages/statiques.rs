// Pages /methode, /mentions-legales et /confidentialite, et plan du site /sitemap.xml.
//
// Ce qui est affirmé ici doit rester vrai du code : la page « méthode » décrit
// les règles que CLAUDE.md impose (valeurs datées et sourcées, tests golden,
// veille déclarée). Qui change l'une de ces règles relit cette page.

use serde_json::json;
use sqlx::SqlitePool;

use crate::models::Pays;
use crate::veille;

use super::gabarit::{date_longue, esc, Page, DEPOT, NOM_SITE, SITE};
use super::{journal, taux};

/// Adresse de contact publiée, la même qu'en pied de page du simulateur.
const CONTACT: &str = "jnfavari@proton.me";

pub async fn methode(pool: &SqlitePool, annees_taux: Vec<i32>) -> String {
    // Nombre de migrations appliquées : la base telle qu'elle tourne, pas un
    // chiffre recopié qui vieillirait.
    let migrations: Option<i64> = sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations")
        .fetch_one(pool).await.ok();
    let nb_regimes = Pays::TOUS.len();
    let annee_taux = annees_taux.iter().copied()
        .filter(|a| *a <= veille::veille(&Pays::France).integre_jusqu_a).max();

    let corps = format!(r#"
<p class="chapo">{nom} calcule un bulletin de paie complet et explique chaque ligne. Voici d'où viennent ses chiffres, comment ils sont vérifiés, et ce qu'il ne sait pas faire.</p>

<h2>Ce que fait le simulateur</h2>
<p>À partir d'un salaire brut, ou d'un net visé dont il retrouve le brut, d'une date de paie et de la situation du salarié (statut, temps de travail, heures supplémentaires, absence, avantages en nature), il produit le bulletin : chaque cotisation avec sa base, son taux, ses montants salarié et employeur, une explication en clair et le texte qui la fonde. Il couvre le secteur privé français, la fonction publique territoriale et {autres} autres régimes, pour comparer.</p>

<h2>D'où viennent les chiffres</h2>
<ul>
<li>Les taux, plafonds et barèmes sont en base, chacun avec sa date de début, sa date de fin et sa source. Le simulateur charge ceux qui sont en vigueur à la date de paie : un bulletin de mars 2025 n'utilise pas les taux de 2026.</li>
<li>{migrations}Chaque ajout ou correction de valeur est versionné avec le code, daté et commenté.</li>
<li>Aucune valeur n'est inventée : ce que le simulateur ne sait pas, il ne l'affiche pas, et il le dit.</li>
<li>{taux}</li>
</ul>

<h2>Comment c'est vérifié</h2>
<ul>
<li>Pour chacun des {nb_regimes} régimes, un test fige au centime toutes les lignes d'un bulletin de référence : base, taux, montant. Pour la France, la référence est un vrai bulletin anonymisé ; pour les autres régimes, le barème officiel, recalculé à la main. Une ligne qui change, apparaît ou disparaît fait échouer le test.</li>
<li>D'autres tests vérifient des invariants sur tous les régimes (le net ne dépasse pas le brut, le coût employeur n'est pas inférieur au net…) et la vraisemblance des bulletins français (rapport du net au brut, réduction générale, progression avec le salaire).</li>
<li>Les calculs se font en décimales exactes, sans nombres à virgule flottante : pas d'erreur d'arrondi au centime.</li>
</ul>

<h2>Fraîcheur des barèmes</h2>
<p>Pour chaque régime, le code déclare la dernière année dont tous les barèmes sont intégrés, et ce qui manque au-delà ; le simulateur l'affiche sous le bulletin. Chaque intégration est inscrite au <a href="/veille">journal de veille</a>, datée et sourcée (dernière entrée : {derniere}).</p>

<h2>Limites</h2>
<ul>
<li>C'est un outil pédagogique. Ses résultats sont indicatifs : ils ne constituent ni un bulletin de paie, ni un conseil juridique, social ou fiscal.</li>
<li>La plupart des conventions collectives ne sont pas modélisées (seules certaines dispositions des transports routiers, IDCC 0016, le sont), ni toutes les situations particulières. Les lacunes connues sont déclarées régime par régime dans la <a href="/veille">veille</a>.</li>
</ul>

<h2>Données</h2>
<p>Le calcul d'un bulletin ne demande ni nom, ni numéro de sécurité sociale, ni donnée de santé ; les montants saisis servent au calcul et ne sont pas enregistrés.</p>

<h2>Code source</h2>
<p>Le moteur est écrit en Rust ; le même code sert le site et l'application de bureau. Il est publié sous licence GPL-3.0 : chacun peut le lire, vérifier un calcul, signaler une erreur ou proposer une correction, sur <a href="{depot}">GitHub</a> ou par courriel (<a href="/mentions-legales#contact">contact</a>).</p>
"#,
        nom = NOM_SITE,
        autres = nb_regimes - 2,
        migrations = migrations
            .map(|n| format!("La base est construite par {n} migrations successives, rejouées à chaque démarrage. "))
            .unwrap_or_default(),
        taux = match annee_taux {
            Some(a) => format!(r#"Les paramètres français de l'année sont publiés tels que le simulateur les applique : <a href="/taux/{a}">taux de cotisations {a}</a>."#),
            None => String::new(),
        },
        derniere = date_longue(journal::derniere_date()),
        depot = DEPOT,
    );

    super::gabarit::rendre(&Page {
        chemin: "/methode".into(),
        titre: format!("Méthode et sources du simulateur de bulletin de paie | {NOM_SITE}"),
        description: "D'où viennent les chiffres du simulateur : taux et plafonds datés et sourcés, bulletins de référence vérifiés au centime, veille des barèmes, limites. Code ouvert sous GPL-3.0.".into(),
        h1: "Méthode et sources".into(),
        ariane: vec![("/methode".into(), "Méthode et sources".into())],
        corps,
        json_ld: vec![json!({
            "@context": "https://schema.org",
            "@type": "AboutPage",
            "name": "Méthode et sources",
            "url": format!("{SITE}/methode"),
            "inLanguage": "fr",
            "isPartOf": { "@type": "WebSite", "name": NOM_SITE, "url": format!("{SITE}/") },
        })],
        annees_taux,
    })
}

pub fn mentions_legales(annees_taux: Vec<i32>) -> String {
    let corps = format!(r#"
<h2>Éditeur</h2>
<p>{nom} (www.payetonbulletin.fr) est édité à titre non professionnel par un particulier, qui a choisi de ne pas rendre public son nom, comme le permet la loi n° 2004-575 du 21 juin 2004 pour la confiance dans l'économie numérique ; ses éléments d'identification ont été communiqués à l'hébergeur.</p>
<p id="contact">Contact : <a href="mailto:{contact}">{contact}</a></p>

<h2>Hébergeur</h2>
<p>Clever Cloud SAS, société par actions simplifiée<br>
4 rue Voltaire, 44000 Nantes, France<br>
Téléphone : 02 85 52 07 69<br>
RCS Nantes B 524 172 699</p>

<h2>Propriété intellectuelle et licences</h2>
<p>Le code du site et de son moteur de calcul est publié sous licence <a href="https://www.gnu.org/licenses/gpl-3.0.html">GNU GPL version 3</a> ; il est consultable sur <a href="{depot}">GitHub</a>. Les textes législatifs et réglementaires cités sont des documents publics ; les liens renvoient à Légifrance et aux sites officiels.</p>
<p>Polices : Roboto (licence Apache 2.0) et OpenDyslexic (licence SIL Open Font License), hébergées par le site ; la police du mode Minitel dérive du tracé EF9345 publié par Zigazou sous licence CC0.</p>

<h2>Responsabilité</h2>
<p>{nom} est un simulateur pédagogique. Ses résultats sont indicatifs : ils ne constituent ni un bulletin de paie, ni un conseil juridique, social ou fiscal. Les barèmes sont tenus à jour et chaque mise à jour est datée dans la <a href="/veille">veille</a>, mais leur exactitude et leur exhaustivité ne sont pas garanties ; aucune décision ne devrait reposer sur ces seuls résultats.</p>
"#,
        nom = NOM_SITE,
        contact = esc(CONTACT),
        depot = DEPOT,
    );

    super::gabarit::rendre(&Page {
        chemin: "/mentions-legales".into(),
        titre: format!("Mentions légales | {NOM_SITE}"),
        description: format!("Mentions légales de {NOM_SITE} : éditeur, hébergeur, licences et responsabilité."),
        h1: "Mentions légales".into(),
        ariane: vec![("/mentions-legales".into(), "Mentions légales".into())],
        corps,
        json_ld: vec![],
        annees_taux,
    })
}

/// Politique de confidentialité. Ce qu'elle affirme doit rester vrai du code :
/// qui ajoute un traitement (route qui écrit en base, appel à un tiers, clé de
/// stockage navigateur) met cette page à jour dans le même commit.
pub fn confidentialite(annees_taux: Vec<i32>) -> String {
    let corps = format!(r#"
<h2>En bref</h2>
<p>Ni compte obligatoire, ni cookie, ni mesure d'audience, ni publicité, ni outil de suivi d'un tiers. Les polices et les scripts sont servis par le site lui-même. Le simulateur ne conserve rien de ce que vous saisissez. Quelques prototypes conservent des données : ils sont décrits un par un ci-dessous.</p>

<h2>Le simulateur</h2>
<p>Votre saisie (salaire, statut, options) est envoyée au serveur pour le calcul, puis le résultat vous est renvoyé ; rien n'est enregistré. Un lien partageable porte la saisie dans l'adresse elle-même, après le signe #, qui n'est pas transmis au serveur. Le code de conformité contient le bulletin chiffré : le serveur n'en garde aucune copie. Les documents PDF sont fabriqués à la demande et ne sont pas conservés.</p>

<h2>Adresse IP</h2>
<p>Pour limiter le nombre de requêtes, le serveur lit votre adresse IP et la garde en mémoire le temps de la fenêtre de comptage (de une à quinze minutes), jamais en base. Si la limite est dépassée, l'adresse et la page demandée sont inscrites dans le journal du serveur. L'hébergeur, Clever Cloud, tient ses propres journaux d'accès selon ses règles (voir les <a href="/mentions-legales">mentions légales</a>).</p>

<h2>Dans votre navigateur</h2>
<p>Le site range dans le stockage local de votre navigateur, sans jamais l'envoyer pour cela : vos préférences d'affichage (noir et blanc, police pour la dyslexie, mode Minitel, zoom, contraste, vue des cotisations), le brouillon du contrat de travail, les jetons donnés dans Potiidée, l'identifiant de session d'Amphipoolis et un identifiant tiré au hasard qui évite de voter deux fois pour une même suggestion du quizz. La partie de quizz en cours vit dans le stockage de session, effacé à la fermeture de l'onglet. Vous pouvez tout effacer depuis les réglages de votre navigateur.</p>

<h2>Traduction automatique</h2>
<p>Si vous choisissez une autre langue que le français, les textes absents du dictionnaire intégré sont envoyés par votre navigateur au service MyMemory (Translated srl, Italie). Ces textes peuvent contenir les montants affichés ; MyMemory voit aussi votre adresse IP. En français, rien ne lui est envoyé.</p>

<h2>Les prototypes qui conservent des données</h2>
<h3>Quizz</h3>
<p>Un score publié au classement est conservé avec le pseudonyme que vous choisissez ; une suggestion de question avec son texte, sa source et, si vous le donnez, un pseudonyme ; un vote avec l'identifiant tiré au hasard décrit plus haut. Tout est effacé au bout de 90 jours : le classement porte donc sur les 90 derniers jours. Seule une suggestion retenue par l'éditeur garde sa question au-delà, sans le pseudonyme de son auteur. Ne choisissez pas votre vrai nom comme pseudonyme.</p>
<h3>Amphipoolis</h3>
<p>Un pseudonyme et une phrase secrète, conservée sous forme d'empreinte (Argon2id) ; aucune adresse électronique, aucune adresse IP en base. Pour limiter les créations, une empreinte de l'adresse IP est gardée en mémoire pendant 24 heures. Les sujets et messages sont lus par les modérateurs avant publication et effacés après 7 à 30 jours ; les pseudonymes restent, pour qu'un nom ne soit pas repris. L'éditeur peut lire et supprimer tout texte. N'y écrivez rien qui permette d'identifier quelqu'un.</p>
<h3>Meliinda</h3>
<p>Enregistrer une séquence envoie au serveur chaque touche frappée et son instant, avec le titre donné. La séquence est effacée au bout de 90 jours, ou plus tôt par l'éditeur ; la liste des titres et des dates est visible de tous, et chaque séquence peut être rejouée par qui connaît son identifiant. Le rythme de frappe peut être propre à une personne : n'enregistrez rien de personnel.</p>
<h3>Aargo</h3>
<p>Le texte est chiffré dans votre navigateur ; le serveur ne reçoit que des octets illisibles, sans adresse IP. Le coffre est détruit à la première ouverture, au cinquième essai raté ou après 48 heures.</p>
<h3>Potiidée</h3>
<p>Les jetons restent dans votre navigateur ; ils sont envoyés pour calculer le bilan, qui n'est pas conservé.</p>

<h2>Courriel</h2>
<p>Un message envoyé à <a href="mailto:{contact}">{contact}</a> reste dans la boîte de l'éditeur le temps de l'échange.</p>

<h2>Vos droits</h2>
<p>Le responsable de ces traitements est l'éditeur du site. Vous pouvez demander l'accès à vos données, leur rectification ou leur effacement (articles 15 à 17 du RGPD) en écrivant à l'adresse ci-dessus ; une donnée sous pseudonyme ne peut être retrouvée que si vous indiquez le pseudonyme, l'identifiant ou le titre concerné. Vous pouvez aussi saisir la <a href="https://www.cnil.fr/fr/plaintes">CNIL</a>.</p>

<h2>Application de bureau</h2>
<p>L'application de bureau calcule sur votre ordinateur et n'envoie rien, sauf la demande des cours de change au service Frankfurter et, si vous choisissez une autre langue, les textes à traduire à MyMemory.</p>
"#,
        contact = esc(CONTACT),
    );

    super::gabarit::rendre(&Page {
        chemin: "/confidentialite".into(),
        titre: format!("Confidentialité | {NOM_SITE}"),
        description: format!("Ce que {NOM_SITE} reçoit, conserve et transmet, module par module."),
        h1: "Politique de confidentialité".into(),
        ariane: vec![("/confidentialite".into(), "Confidentialité".into())],
        corps,
        json_ld: vec![],
        annees_taux,
    })
}

/// Plan du site : l'accueil et les pages publiques. `lastmod` n'est donné que
/// là où il est vrai (date de la dernière entrée du journal).
pub fn sitemap() -> String {
    let maj = journal::derniere_date();
    let mut urls = vec![
        (format!("{SITE}/"), None),
        (format!("{SITE}/veille"), Some(maj)),
    ];
    for a in taux::annees() {
        urls.push((format!("{SITE}/taux/{a}"), Some(maj)));
    }
    urls.push((format!("{SITE}/methode"), None));
    urls.push((format!("{SITE}/mentions-legales"), None));
    urls.push((format!("{SITE}/confidentialite"), None));

    let corps: String = urls.iter().map(|(loc, lastmod)| match lastmod {
        Some(d) => format!("  <url><loc>{}</loc><lastmod>{d}</lastmod></url>\n", esc(loc)),
        None => format!("  <url><loc>{}</loc></url>\n", esc(loc)),
    }).collect();
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{corps}</urlset>\n")
}

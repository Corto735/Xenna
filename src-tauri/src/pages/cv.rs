// CV animé de Jean-Noël Favari — page non listée, servie à `CHEMIN`.
//
// Tout est composé ici, en Rust : le HTML, les tracés SVG — hexagones du
// monogramme, pistes de circuit des titres, champ d'étoiles — dont la géométrie
// et les longueurs de trait sont calculées au rendu, la durée du poste en cours
// (recalculée à chaque requête), et la feuille de style qui anime le tout.
//
// Le navigateur ne reçoit ni JavaScript ni WebAssembly : les animations sont du
// CSS, jouées par le moteur de rendu (opacité et transformations sur le
// compositeur). C'est le rendu le plus léger possible — une seule réponse
// d'environ 30 Ko — et le texte reste du vrai texte : sélectionnable, lu par un
// lecteur d'écran, imprimable (feuille d'impression sobre, fond blanc).
//
// Deux niveaux d'animation, chacun optionnel :
// - au chargement (en-tête, compteurs) : si l'utilisateur n'a pas demandé de
//   réduire les animations (`prefers-reduced-motion`) ;
// - au défilement (frise qui se trace, cartes qui entrent) : en plus, si le
//   navigateur connaît `animation-timeline: view()`. Sinon tout est visible
//   d'emblée : aucun contenu ne dépend d'une animation pour apparaître.
//
// Non listée : absente du plan du site et de tout lien, `noindex` en balise et
// en en-tête. Ce n'est PAS une protection : qui a l'adresse lit la page, et le
// code (donc le contenu) est dans le dépôt public.

use chrono::{Datelike, NaiveDate};

use super::cv_ats::{telephone_international, telephone_lisible, Coordonnees};
use super::gabarit::esc;

/// Adresse de la page (sensible à la casse, comme toute route Axum).
pub const CHEMIN: &str = "/CVJNF2027";
/// Le même CV en PDF « ATS » (texte simple sur une colonne), produit par `cv_ats`.
/// Le nom de fichier est dans l'adresse : le navigateur l'enregistre sous ce nom.
pub const PDF_ATS: &str = "/CVJNF2027/Jean-Noel_FAVARI_CV_ATS.pdf";

pub(super) const NOM: &str = "Jean-Noël Favari";
pub(super) const METIER: &str = "Gestionnaire du personnel et de la paie";
pub(super) const LINKEDIN: &str = "https://www.linkedin.com/in/jean-noel-favari/";
pub(super) const LINKEDIN_COURT: &str = "linkedin.com/in/jean-noel-favari";

// ── Contenu ──────────────────────────────────────────────────────────────────

pub(super) enum Periode {
    /// Poste en cours : la durée est recalculée au jour de la requête.
    Depuis { annee: i32, mois: u32 },
    Duree(&'static str),
    Aucune,
}

pub(super) struct Bloc {
    pub(super) titre: Option<&'static str>,
    pub(super) intro: Option<&'static str>,
    pub(super) puces: &'static [&'static str],
}

pub(super) struct Poste {
    pub(super) annee: &'static str,
    pub(super) periode: Periode,
    pub(super) intitule: &'static str,
    pub(super) employeur: &'static str,
    pub(super) details: &'static [&'static str],
    pub(super) lien: Option<(&'static str, &'static str)>,
    pub(super) blocs: &'static [Bloc],
}

pub(super) const POSTES: &[Poste] = &[
    Poste {
        annee: "2024",
        periode: Periode::Depuis { annee: 2024, mois: 2 },
        intitule: "Gestionnaire du personnel et de la paie",
        employeur: "ROD SERVICES",
        details: &["CDI", "Hésingue (Grand Est)", "hybride"],
        lien: Some(("https://www.rodservices.fr", "rodservices.fr")),
        blocs: &[
            Bloc {
                titre: Some("Paie et administration"),
                intro: None,
                puces: &[
                    "Production de la paie : 30 bulletins, d'Excel à Silæ",
                    "Automatisation des variables de paie (Python → Excel)",
                    "Gestion administrative du personnel",
                    "Recrutements et entretiens individuels",
                    "Élections et réunions du CSE",
                ],
            },
            Bloc {
                titre: Some("Outils et projets"),
                intro: None,
                puces: &[
                    "Vibe codage d'une application de GTA (gestion des temps et des activités) : Cursor puis Claude Code, Python, Django, PostgreSQL",
                    "Déploiement d'une application de réservation de courses VTC, comme client métier, bêta-testeur et administrateur",
                    "Billing reconciliation : pointage des écarts sur Excel et avec Claude, mise en place d'une procédure",
                ],
            },
            Bloc {
                titre: Some("Sur le terrain"),
                intro: Some("L'entreprise est en difficulté, on retrousse les manches !"),
                puces: &[
                    "Démarchage commercial en personne : présentation de l'entreprise et prise de contact",
                ],
            },
        ],
    },
    Poste {
        annee: "2021",
        periode: Periode::Duree("8 mois"),
        intitule: "Agent de gestion des RH",
        employeur: "Mairie de Rombas",
        details: &["CDD"],
        lien: None,
        blocs: &[Bloc {
            titre: None,
            intro: None,
            puces: &[
                "Gestion des congés, des visites médicales et des frais de mission",
                "Suivi des entretiens individuels d'évaluation",
                "Élaboration et suivi du plan de formation",
                "Création d'une base de données du personnel",
            ],
        }],
    },
    Poste {
        annee: "2019",
        periode: Periode::Aucune,
        intitule: "Consultant junior",
        employeur: "DFC vet",
        details: &["Rennes", "mission ponctuelle"],
        lien: None,
        blocs: &[Bloc {
            titre: None,
            intro: None,
            puces: &[
                "Entretiens individuels au sein d'une équipe de 14 personnes",
                "Analyse, synthèse et préconisations aux associés",
            ],
        }],
    },
    Poste {
        annee: "2015",
        periode: Periode::Duree("1 an et 3 mois"),
        intitule: "Chargé de développement RH",
        employeur: "Areva NP",
        details: &["Lyon", "contrat de professionnalisation"],
        lien: None,
        blocs: &[Bloc {
            titre: None,
            intro: None,
            puces: &[
                "Développement d'outils d'analyse des salaires",
                "Suivi des effectifs et reporting (plus de 2 000 collaborateurs)",
                "Études statistiques et présentations",
                "Mise en place d'un SharePoint dédié aux managers",
            ],
        }],
    },
    Poste {
        annee: "2013",
        periode: Periode::Duree("1 an"),
        intitule: "Chargé de développement RH Europe",
        employeur: "Lennox",
        details: &["Genas", "apprentissage"],
        lien: None,
        blocs: &[Bloc {
            titre: None,
            intro: None,
            puces: &[
                "Constitution et suivi du plan de formation",
                "Élaboration des bilans sociaux de deux entreprises en fusion, avec consolidation",
                "Travaux statistiques préalables aux NAO",
                "Veille juridique",
                "Traductions et communication en anglais",
            ],
        }],
    },
    Poste {
        annee: "2012",
        periode: Periode::Duree("4 mois"),
        intitule: "Assistant RH",
        employeur: "Olympus Biotech",
        details: &["Lyon", "stage"],
        lien: None,
        blocs: &[Bloc {
            titre: None,
            intro: None,
            puces: &[
                "Mise en conformité des dossiers du personnel",
                "Création d'une base de données administrative",
                "Recrutements en CDD : rédaction et publication des annonces, entretiens",
                "Suivi des congés",
                "Traductions et communication en anglais",
            ],
        }],
    },
];

pub(super) struct Diplome {
    pub(super) annee: &'static str,
    pub(super) intitule: &'static str,
    pub(super) precision: Option<&'static str>,
    pub(super) ecole: &'static str,
    pub(super) mention: Option<&'static str>,
    /// Formation au métier de la paie : mise en avant (couleur du poste actuel).
    pub(super) paie: bool,
}

/// Ordre chronologique : la frise des formations se lit de gauche à droite et
/// aboutit au métier exercé.
pub(super) const DIPLOMES: &[Diplome] = &[
    Diplome {
        annee: "2008",
        intitule: "Bac S Physique-Chimie",
        precision: None,
        ecole: "Lycée Fabert, Metz",
        mention: Some("Mention assez bien"),
        paie: false,
    },
    Diplome {
        annee: "2010",
        intitule: "DUT GEA, option RH",
        precision: Some("Gestion des entreprises et des administrations"),
        ecole: "IUT, Metz",
        mention: None,
        paie: false,
    },
    Diplome {
        annee: "2016",
        intitule: "Master 2 Responsable en management et direction des RH",
        precision: None,
        ecole: "IGS-RH, Lyon",
        mention: None,
        paie: false,
    },
    Diplome {
        annee: "2018",
        intitule: "POE Gestionnaire de paie",
        precision: Some("Préparation opérationnelle à l'emploi"),
        ecole: "Metz",
        mention: None,
        paie: true,
    },
    Diplome {
        annee: "2023",
        intitule: "Titre professionnel Gestionnaire de paie",
        precision: None,
        ecole: "IRFA EST, Colmar",
        mention: None,
        paie: true,
    },
];

/// (classe, titre, étiquettes) — tirées des expériences ci-dessus, rien d'autre.
pub(super) const COMPETENCES: &[(&str, &str, &[&str])] = &[
    ("fam-metier", "Métier", &[
        "Production de la paie", "Variables de paie", "Administration du personnel",
        "Recrutement", "Entretiens individuels", "Plan de formation",
        "Relations sociales (CSE, NAO)", "Bilans sociaux",
        "Reporting et statistiques RH", "Veille juridique",
    ]),
    ("fam-outils", "Outils", &[
        "Silæ", "Pack Office", "Excel avancé (SOMMEPROD)", "Python", "Django",
        "PostgreSQL", "Claude Code", "Cursor", "SharePoint",
    ]),
    ("fam-langue", "Langue", &["Anglais (traductions et communication)"]),
];

pub(super) struct Interet {
    pub(super) titre: &'static str,
    pub(super) precision: Option<&'static str>,
    /// Cœur rouge (vectoriel, il bat) après la précision.
    pub(super) coeur: bool,
}

/// Centres d'intérêt ; la liste se termine par trois points animés.
pub(super) const INTERETS: &[Interet] = &[
    Interet { titre: "Technologies libres et open source", precision: Some("Linux, Nobara"), coeur: false },
    Interet { titre: "IA et automatisation", precision: Some("Claude : niveau vibe coding"), coeur: false },
    Interet { titre: "Drone FPV", precision: None, coeur: false },
    Interet { titre: "Développement personnel", precision: Some("PNL"), coeur: false },
    Interet { titre: "Communication interpersonnelle", precision: Some("CNV"), coeur: true },
];

/// (valeur finale, préfixe, légende) des compteurs animés.
const CHIFFRES: &[(u32, &str, &str)] = &[
    (30, "", "bulletins de paie produits chez ROD SERVICES"),
    (2000, "+", "collaborateurs suivis en reporting chez Areva NP"),
    (5, "", "formations, du bac S au titre professionnel de paie"),
];

// ── Géométrie et calculs ─────────────────────────────────────────────────────

/// Hexagone régulier pointe en haut : sommets pour `points`, et périmètre —
/// la longueur exacte de trait que l'animation de tracé doit parcourir
/// (le côté d'un hexagone régulier est égal à son rayon).
fn hexagone(cx: f64, cy: f64, r: f64) -> (String, f64) {
    let sommets: Vec<String> = (0..6)
        .map(|k| {
            let a = (-90.0 + 60.0 * k as f64).to_radians();
            format!("{:.2},{:.2}", cx + r * a.cos(), cy + r * a.sin())
        })
        .collect();
    (sommets.join(" "), 6.0 * r)
}

/// Piste de circuit (ligne brisée) : attribut `d` et longueur totale.
fn piste(points: &[(f64, f64)]) -> (String, f64) {
    let mut d = String::new();
    let mut longueur = 0.0;
    for (i, &(x, y)) in points.iter().enumerate() {
        d.push_str(&format!("{}{x} {y}", if i == 0 { "M" } else { " L" }));
        if i > 0 {
            let (px, py) = points[i - 1];
            longueur += (x - px).hypot(y - py);
        }
    }
    (d, longueur)
}

/// Générateur congruentiel : décor (étoiles, scintillement des lettres)
/// identique d'une requête à l'autre, sans dépendance au hasard du système.
struct Alea(u64);

impl Alea {
    fn suivant(&mut self) -> f64 {
        self.0 = self.0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Mois écoulés, bornes comprises (février 2024 → décembre 2026 = 35),
/// comme les compte LinkedIn.
pub(super) fn mois_ecoules(annee: i32, mois: u32, jour: NaiveDate) -> u32 {
    let n = (jour.year() - annee) * 12 + jour.month() as i32 - mois as i32 + 1;
    n.max(1) as u32
}

pub(super) fn duree_lisible(mois: u32) -> String {
    let (a, m) = (mois / 12, mois % 12);
    let ans = match a {
        0 => String::new(),
        1 => "1 an".to_string(),
        n => format!("{n} ans"),
    };
    match (ans.is_empty(), m) {
        (true, m) => format!("{m} mois"),
        (false, 0) => ans,
        (false, m) => format!("{ans} et {m} mois"),
    }
}

pub(super) fn nom_du_mois(m: u32) -> &'static str {
    [
        "janvier", "février", "mars", "avril", "mai", "juin", "juillet",
        "août", "septembre", "octobre", "novembre", "décembre",
    ][(m.clamp(1, 12) - 1) as usize]
}

pub(super) fn majuscule_initiale(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|p| p.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// Typographie française, puis échappement HTML : apostrophe courbe, espace
/// fine insécable devant « : ; ! ? ».
fn fr(s: &str) -> String {
    let t = s
        .replace('\'', "\u{2019}")
        .replace(" :", "\u{202F}:")
        .replace(" ;", "\u{202F};")
        .replace(" !", "\u{202F}!")
        .replace(" ?", "\u{202F}?");
    esc(&t)
}

// ── Rendu ────────────────────────────────────────────────────────────────────

pub fn page(aujourdhui: NaiveDate, coordonnees: &Coordonnees) -> String {
    let mut alea = Alea(0x4A4E_4632_3032_37); // « JNF2027 »
    let mut h = String::with_capacity(48 * 1024);

    let titre = format!("{NOM} — {METIER}");
    let (hex_fav, _) = hexagone(16.0, 16.0, 13.0);
    let favicon = format!(
        "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'>\
         <polygon points='{hex_fav}' fill='%2305060f' stroke='%2322f3ff' stroke-width='2.4'/></svg>"
    );
    h.push_str(&format!(
        "<!DOCTYPE html>\n<html lang=\"fr\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{t}</title>\n\
         <meta name=\"description\" content=\"CV de {n}, {m}.\">\n\
         <meta name=\"robots\" content=\"noindex, nofollow, noarchive\">\n\
         <meta name=\"theme-color\" content=\"#05060f\">\n\
         <meta property=\"og:type\" content=\"profile\">\n\
         <meta property=\"og:title\" content=\"{t}\">\n\
         <meta property=\"og:description\" content=\"Parcours, formations et compétences.\">\n\
         <link rel=\"icon\" href=\"{f}\">\n<style>{CSS}</style>\n</head>\n<body>\n",
        t = esc(&titre),
        n = esc(NOM),
        m = esc(&METIER.to_lowercase()),
        f = esc(&favicon),
    ));

    decor(&mut h, &mut alea);
    intro(&mut h);
    entete(&mut h, &mut alea, coordonnees);
    h.push_str("<main>\n");
    chiffres(&mut h);
    parcours(&mut h, aujourdhui);
    formation(&mut h);
    competences(&mut h);
    interets(&mut h);
    contact(&mut h, coordonnees);
    h.push_str("</main>\n");
    h.push_str(
        "<footer class=\"pied\"><p>Page composée en Rust par le serveur de \
         <a href=\"/\">Paye ton bulletin</a>\u{202F}: HTML, tracés vectoriels et animations CSS, \
         sans une ligne de JavaScript.</p></footer>\n</body>\n</html>\n",
    );
    // Poids réel de la page, annoncé dans l'intro : mesuré, pas recopié.
    let poids = format!("{}\u{A0}Ko", (h.len() + 512) / 1024);
    h.replace(POIDS, &poids)
}

const POIDS: &str = "\u{27E6}POIDS\u{27E7}";
const ICONE_DL: &str = "<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M12 3v12M6.5 10.5 12 16l5.5-5.5M4 20h16\"/></svg>";

/// Écran d'accueil : bouton du CV ATS, compte à rebours de 4 s (anneau dont la
/// circonférence est calculée ici), et ce qui anime la page, à lire pendant le
/// décompte. Avec animations : voile plein écran qui s'efface tout seul. Sans
/// (réglage « réduire les animations ») : simple bandeau en tête de page.
fn intro(h: &mut String) {
    let circonference = 2.0 * std::f64::consts::PI * 28.0;
    h.push_str(&format!(
        "<section class=\"accueil\" aria-labelledby=\"t-intro\">\n\
         <p class=\"intro-qui\" id=\"t-intro\">{nom} · CV</p>\n\
         <a class=\"bouton-neon bouton-ats\" href=\"{pdf}\" target=\"_blank\" rel=\"noopener\">{ICONE_DL}\
         <span>Télécharger le CV au format ATS</span></a>\n\
         <p class=\"intro-note\">PDF sobre, en texte, lisible par les logiciels de recrutement.</p>\n\
         <div class=\"decompte\" aria-hidden=\"true\"><svg class=\"anneau\" viewBox=\"0 0 64 64\">\
         <circle class=\"anneau-fond\" cx=\"32\" cy=\"32\" r=\"28\"/>\
         <circle class=\"anneau-trait\" cx=\"32\" cy=\"32\" r=\"28\" style=\"--l:{circonference:.2}\"/></svg>\
         <span class=\"dec-n\"></span></div>\n\
         <p class=\"annonce\"><span class=\"annonce-mouv\">L\u{2019}animation du CV va se lancer…</span>\
         <span class=\"annonce-fixe\">Animations désactivées\u{202F}: votre appareil demande de les réduire.</span></p>\n\
         <div class=\"capot\"><h2>Comment ce CV est animé</h2><ul>\
         <li><b>Rust</b>\u{202F}: le serveur web (Axum) compose toute la page — HTML et tracés vectoriels SVG, \
         dont la géométrie est calculée à chaque visite — et fabrique le PDF ATS (printpdf).</li>\
         <li><b>SVG + CSS</b>\u{202F}: c\u{2019}est le navigateur qui anime — images clés, propriétés animées \
         (<code>@property</code>), animations liées au défilement (<code>animation-timeline</code>).</li>\
         <li><b>Zéro JavaScript, zéro WebAssembly</b>\u{202F}: la page entière pèse {POIDS}.</li>\
         </ul></div>\n</section>\n\
         <a class=\"dl-fixe\" href=\"{pdf}\" target=\"_blank\" rel=\"noopener\">{ICONE_DL}<span>CV ATS (PDF)</span></a>\n",
        nom = esc(NOM),
        pdf = esc(PDF_ATS),
    ));
}

/// Fond fixe : grille qui dérive, deux halos, champ d'étoiles scintillantes.
fn decor(h: &mut String, alea: &mut Alea) {
    h.push_str(
        "<div class=\"decor\" aria-hidden=\"true\">\n<div class=\"grille\"></div>\
         <div class=\"halo halo-a\"></div><div class=\"halo halo-b\"></div>\n\
         <svg class=\"etoiles\" viewBox=\"0 0 1000 1000\" preserveAspectRatio=\"xMidYMid slice\">",
    );
    const TEINTES: [&str; 4] = ["#ffffff", "#ffffff", "#22f3ff", "#ff3fb4"];
    for _ in 0..42 {
        let x = alea.suivant() * 1000.0;
        let y = alea.suivant() * 1000.0;
        let r = 0.6 + alea.suivant() * 1.6;
        let teinte = TEINTES[(alea.suivant() * 4.0) as usize % 4];
        let duree = 2.5 + alea.suivant() * 4.0;
        let retard = alea.suivant() * 5.0;
        h.push_str(&format!(
            "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{r:.2}\" fill=\"{teinte}\" \
             style=\"--t:{duree:.2}s;--d:{retard:.2}s\"/>"
        ));
    }
    h.push_str("</svg>\n</div>\n");
}

/// En-tête plein écran : monogramme tracé, nom en tubes néon qui s'allument
/// lettre à lettre (le « Ë » grésille ensuite, comme un tube fatigué), métier
/// tapé à la machine, sol en perspective qui défile.
fn entete(h: &mut String, alea: &mut Alea, coordonnees: &Coordonnees) {
    let (hex_ext, perimetre) = hexagone(60.0, 60.0, 52.0);
    let (hex_int, _) = hexagone(60.0, 60.0, 40.0);
    h.push_str(&format!(
        "<header class=\"entete\">\n\
         <svg class=\"monogramme\" viewBox=\"0 0 120 120\" aria-hidden=\"true\">\
         <polygon class=\"hex-trace\" points=\"{hex_ext}\" style=\"--l:{perimetre:.2}\"/>\
         <polygon class=\"hex-interne\" points=\"{hex_int}\"/>\
         <text class=\"mono-txt\" x=\"60\" y=\"71\">JNF</text></svg>\n\
         <p class=\"surtitre\">Curriculum vitæ</p>\n\
         <h1 class=\"nom\"><span class=\"lecteur\">{nom}</span><span aria-hidden=\"true\">",
        nom = esc(NOM),
    ));
    for mot in NOM.to_uppercase().split(' ') {
        h.push_str("<span class=\"mot\">");
        for c in mot.chars() {
            let retard = 0.5 + alea.suivant() * 1.3;
            let classe = if c == 'Ë' { "l panne" } else { "l" };
            h.push_str(&format!(
                "<span class=\"{classe}\" style=\"--d:{retard:.2}s\">{}</span>",
                esc(&c.to_string())
            ));
        }
        h.push_str("</span>");
    }
    h.push_str(&format!(
        "</span></h1>\n\
         <p class=\"metier\"><span class=\"frappe\" style=\"--car:{n}\">{m}</span></p>\n\
         <p class=\"axes\">Paie · Administration du personnel · Automatisation</p>\n\
         <p class=\"contact-imprime\">{imprime}</p>\n\
         <a class=\"defiler\" href=\"#parcours\" aria-label=\"Aller au parcours\">\
         <svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M5 9l7 7 7-7\"/></svg></a>\n\
         <div class=\"horizon\" aria-hidden=\"true\"><div class=\"sol\"></div></div>\n\
         </header>\n",
        n = METIER.chars().count(),
        m = esc(METIER),
        imprime = {
            // En-tête du CV papier : coordonnées connues, puis LinkedIn.
            let mut morceaux: Vec<String> = Vec::new();
            morceaux.extend(coordonnees.email.as_deref().map(entites));
            morceaux.extend(coordonnees.telephone.as_deref().map(|t| entites(&telephone_lisible(t))));
            morceaux.push(format!("LinkedIn\u{202F}: {}", esc(LINKEDIN_COURT)));
            morceaux.join(" · ")
        },
    ));
}

/// Titre de section suivi d'une piste de circuit tracée à l'entrée dans l'écran.
fn titre_section(h: &mut String, id: &str, texte: &str) {
    let (d, longueur) = piste(&[
        (2.0, 18.0), (64.0, 18.0), (76.0, 6.0), (150.0, 6.0), (162.0, 18.0), (204.0, 18.0),
    ]);
    h.push_str(&format!(
        "<h2 class=\"titre\" id=\"t-{id}\"><span>{t}</span>\
         <svg viewBox=\"0 0 214 24\" aria-hidden=\"true\">\
         <path class=\"piste\" d=\"{d}\" style=\"--l:{longueur:.2}\"/>\
         <circle class=\"plot\" cx=\"208\" cy=\"18\" r=\"4\"/></svg></h2>\n",
        t = fr(texte),
    ));
}

fn chiffres(h: &mut String) {
    h.push_str("<ul class=\"chiffres\" aria-label=\"En chiffres\">\n");
    for &(fin, prefixe, legende) in CHIFFRES {
        let lu = if prefixe == "+" {
            format!("plus de {fin}")
        } else {
            fin.to_string()
        };
        h.push_str(&format!(
            "<li class=\"chiffre\"><span class=\"lecteur\">{lu} {l}</span>\
             <span class=\"val\" style=\"--fin:{fin}\" aria-hidden=\"true\">{p}</span>\
             <p aria-hidden=\"true\">{l}</p></li>\n",
            l = fr(legende),
            p = esc(prefixe),
        ));
    }
    h.push_str("</ul>\n");
}

fn parcours(h: &mut String, aujourdhui: NaiveDate) {
    h.push_str("<section id=\"parcours\" aria-labelledby=\"t-parcours\">\n");
    titre_section(h, "parcours", "Parcours");
    h.push_str("<ol class=\"frise\">\n");
    for p in POSTES {
        let en_poste = matches!(p.periode, Periode::Depuis { .. });
        let periode = match p.periode {
            Periode::Depuis { annee, mois } => format!(
                "<span class=\"badge\"><i></i>En poste</span> {} {annee} – aujourd\u{2019}hui · {}",
                majuscule_initiale(nom_du_mois(mois)),
                duree_lisible(mois_ecoules(annee, mois, aujourdhui)),
            ),
            Periode::Duree(d) => format!("{} · {}", p.annee, fr(d)),
            Periode::Aucune => p.annee.to_string(),
        };
        let details: Vec<String> = p.details.iter().map(|d| fr(d)).collect();
        h.push_str(&format!(
            "<li class=\"etape{c}\">\n<div class=\"noeud\" aria-hidden=\"true\"><span>{a}</span></div>\n\
             <article class=\"carte\">\n<p class=\"periode\">{periode}</p>\n\
             <h3>{i}</h3>\n<p class=\"employeur\"><b>{e}</b> · {d}</p>\n",
            c = if en_poste { " en-poste" } else { "" },
            a = esc(p.annee),
            i = fr(p.intitule),
            e = esc(p.employeur),
            d = details.join(" · "),
        ));
        let plusieurs = p.blocs.len() > 1;
        if plusieurs {
            h.push_str("<div class=\"blocs\">\n");
        }
        for b in p.blocs {
            h.push_str("<div class=\"bloc\">");
            if let Some(t) = b.titre {
                h.push_str(&format!("<h4>{}</h4>", fr(t)));
            }
            if let Some(i) = b.intro {
                h.push_str(&format!("<p class=\"intro\">{}</p>", fr(i)));
            }
            h.push_str("<ul class=\"puces\">");
            for puce in b.puces {
                h.push_str(&format!("<li>{}</li>", fr(puce)));
            }
            h.push_str("</ul></div>\n");
        }
        if plusieurs {
            h.push_str("</div>\n");
        }
        if let Some((url, libelle)) = p.lien {
            h.push_str(&format!(
                "<a class=\"lien-site\" href=\"{}\" rel=\"noopener noreferrer\" target=\"_blank\">{} ↗</a>\n",
                esc(url),
                esc(libelle),
            ));
        }
        h.push_str("</article>\n</li>\n");
    }
    h.push_str("</ol>\n</section>\n");
}

fn formation(h: &mut String) {
    h.push_str("<section id=\"formation\" aria-labelledby=\"t-formation\">\n");
    titre_section(h, "formation", "Formation");
    h.push_str("<ol class=\"cursus\">\n");
    for d in DIPLOMES {
        h.push_str(&format!(
            "<li class=\"diplome{c}\"><div class=\"an\" aria-hidden=\"true\">{a}</div>\
             <div class=\"boite\"><h3><span class=\"lecteur\">{a} : </span>{i}</h3>",
            c = if d.paie { " paie" } else { "" },
            a = esc(d.annee),
            i = fr(d.intitule),
        ));
        if let Some(p) = d.precision {
            h.push_str(&format!("<p class=\"precision\">{}</p>", fr(p)));
        }
        h.push_str(&format!("<p>{}</p>", fr(d.ecole)));
        if let Some(m) = d.mention {
            h.push_str(&format!("<p class=\"mention\">{}</p>", fr(m)));
        }
        h.push_str("</div></li>\n");
    }
    h.push_str("</ol>\n</section>\n");
}

fn competences(h: &mut String) {
    h.push_str("<section id=\"competences\" aria-labelledby=\"t-competences\">\n");
    titre_section(h, "competences", "Compétences");
    h.push_str("<div class=\"familles\">\n");
    for &(classe, titre, etiquettes) in COMPETENCES {
        h.push_str(&format!(
            "<div class=\"famille {classe}\"><h3>{}</h3><ul class=\"etiquettes\">",
            fr(titre)
        ));
        for e in etiquettes {
            h.push_str(&format!("<li>{}</li>", fr(e)));
        }
        h.push_str("</ul></div>\n");
    }
    h.push_str("</div>\n</section>\n");
}

/// Cœur rouge vectoriel (deux arcs et une pointe), à la place d'un « <3 ».
const COEUR: &str = "<svg class=\"coeur\" viewBox=\"0 0 24 22\" role=\"img\" aria-label=\"cœur\">\
<path d=\"M12 21 C5 15.5 1 12 1 7 A5.5 5.5 0 0 1 12 4.6 A5.5 5.5 0 0 1 23 7 C23 12 19 15.5 12 21 Z\"/></svg>";

fn interets(h: &mut String) {
    h.push_str("<section id=\"interets\" aria-labelledby=\"t-interets\">\n");
    titre_section(h, "interets", "Centres d'intérêt");
    h.push_str("<ul class=\"interets\">\n");
    for i in INTERETS {
        h.push_str(&format!("<li class=\"interet\"><h3>{}</h3>", fr(i.titre)));
        if let Some(p) = i.precision {
            h.push_str(&format!("<p>{}{}</p>", fr(p), if i.coeur { COEUR } else { "" }));
        }
        h.push_str("</li>\n");
    }
    // « … » : trois points néon qui s'allument en boucle, la liste continue.
    h.push_str(
        "<li class=\"suite\"><span class=\"lecteur\">et la liste continue</span>\
         <span class=\"point\" aria-hidden=\"true\"></span><span class=\"point\" aria-hidden=\"true\"></span>\
         <span class=\"point\" aria-hidden=\"true\"></span></li>\n</ul>\n</section>\n",
    );
}

/// Texte en entités numériques (`&#106;…`) : le navigateur l'affiche et le suit
/// normalement, l'aspirateur à adresses le plus bête n'y lit pas un e-mail.
fn entites(s: &str) -> String {
    s.chars().map(|c| format!("&#{};", c as u32)).collect()
}

fn contact(h: &mut String, coordonnees: &Coordonnees) {
    h.push_str("<section id=\"contact\" class=\"contact\" aria-labelledby=\"t-contact\">\n");
    titre_section(h, "contact", "Contact");
    h.push_str(&format!(
        "<p class=\"invite\">Pour échanger\u{202F}: LinkedIn, e-mail ou téléphone.</p>\n\
         <a class=\"bouton-neon\" href=\"{u}\" rel=\"noopener noreferrer\" target=\"_blank\">\
         <svg viewBox=\"0 0 32 32\" aria-hidden=\"true\"><rect x=\"2\" y=\"2\" width=\"28\" height=\"28\" rx=\"6\"/>\
         <text x=\"16\" y=\"22.5\">in</text></svg><span>{n} sur LinkedIn</span></a>\n\
         <p class=\"url\">{c}</p>\n{directs}\
         <p class=\"ats-contact\"><a href=\"{pdf}\" target=\"_blank\" rel=\"noopener\">{ICONE_DL}\
         Télécharger le CV au format ATS (PDF)</a></p>\n</section>\n",
        u = esc(LINKEDIN),
        n = esc(NOM),
        c = esc(LINKEDIN_COURT),
        pdf = esc(PDF_ATS),
        directs = {
            // E-mail et téléphone, s'ils sont fournis par l'environnement.
            let mut liens = String::new();
            if let Some(e) = coordonnees.email.as_deref() {
                liens.push_str(&format!(
                    "<a class=\"direct\" href=\"mailto:{a}\"><svg viewBox=\"0 0 24 24\" aria-hidden=\"true\">\
                     <rect x=\"3\" y=\"5\" width=\"18\" height=\"14\" rx=\"2\"/><path d=\"M3.5 6.5 12 13l8.5-6.5\"/></svg>{a}</a>",
                    a = entites(e),
                ));
            }
            if let Some(t) = coordonnees.telephone.as_deref() {
                liens.push_str(&format!(
                    "<a class=\"direct\" href=\"tel:{i}\"><svg viewBox=\"0 0 24 24\" aria-hidden=\"true\">\
                     <path d=\"M6.6 3.5h3l1.5 4-2 1.3a12 12 0 0 0 6.1 6.1l1.3-2 4 1.5v3a2 2 0 0 1-2.2 2A17 17 0 0 1 4.6 5.7a2 2 0 0 1 2-2.2z\"/></svg>{l}</a>",
                    i = entites(&telephone_international(t)),
                    l = entites(&telephone_lisible(t)),
                ));
            }
            if liens.is_empty() { liens } else { format!("<p class=\"directs\">{liens}</p>\n") }
        },
    ));
}

// ── Feuille de style ─────────────────────────────────────────────────────────
//
// Les états de départ des animations (opacité nulle, trait non tracé…) ne sont
// posés QUE dans les blocs qui lancent ces animations : sans elles, tout est
// visible.

const CSS: &str = r#"
@font-face{font-family:"Roboto CV";src:url(/fonts/roboto-latin-400-normal.woff2) format("woff2");font-weight:400;font-display:swap}
@font-face{font-family:"Roboto CV";src:url(/fonts/roboto-latin-500-normal.woff2) format("woff2");font-weight:500;font-display:swap}
@font-face{font-family:"Roboto CV";src:url(/fonts/roboto-latin-700-normal.woff2) format("woff2");font-weight:700;font-display:swap}
@property --n{syntax:"<integer>";inherits:false;initial-value:0}
@property --s{syntax:"<integer>";inherits:false;initial-value:4}
:root{--fond:#05060f;--cyan:#22f3ff;--rose:#ff3fb4;--violet:#9d6bff;--ambre:#ffc94d;--texte:#e4e9ff;--doux:#9aa3c7;
--mono:ui-monospace,"SF Mono","Cascadia Mono",Consolas,"JetBrains Mono","DejaVu Sans Mono",Menlo,"Liberation Mono",monospace;color-scheme:dark}
*,*::before,*::after{box-sizing:border-box}
html{scroll-behavior:smooth;-webkit-text-size-adjust:100%}
body{margin:0;background:var(--fond);color:var(--texte);font:400 16px/1.6 "Roboto CV",Roboto,system-ui,sans-serif;overflow-x:hidden}
a{color:var(--cyan)}
a:focus-visible{outline:2px solid var(--ambre);outline-offset:4px;border-radius:6px}
.lecteur{position:absolute;width:1px;height:1px;overflow:hidden;clip:rect(0 0 0 0);clip-path:inset(50%);white-space:nowrap}

/* Écran d'accueil : bandeau en tête de page (voile plein écran si animations) */
.accueil{position:relative;z-index:10;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;padding:2.6rem 1.2rem 2.2rem;
background:rgba(5,6,15,.92);border-bottom:1px solid rgba(157,107,255,.25)}
.intro-qui{margin:0 0 1.1rem;font:500 .78rem var(--mono);letter-spacing:.3em;text-transform:uppercase;color:var(--doux)}
.bouton-neon.bouton-ats{margin:0}
.bouton-ats svg,.dl-fixe svg,.ats-contact svg{fill:none;stroke:currentColor;stroke-width:2;stroke-linecap:round;stroke-linejoin:round}
.intro-note{margin:.8rem 0 0;color:var(--doux);font-size:.88rem}
.decompte{position:relative;display:none;width:78px;height:78px;margin:2rem 0 .5rem}
.anneau{width:100%;height:100%;transform:rotate(-90deg);overflow:visible}
.anneau-fond{fill:none;stroke:rgba(255,63,180,.18);stroke-width:3}
.anneau-trait{fill:none;stroke:var(--rose);stroke-width:3;stroke-linecap:round;stroke-dasharray:var(--l);filter:drop-shadow(0 0 4px var(--rose))}
.dec-n{position:absolute;inset:0;display:grid;place-items:center;counter-reset:s var(--s);font:700 1.9rem/1 var(--mono);font-variant-numeric:tabular-nums;color:#ffe3f3;text-shadow:0 0 10px var(--rose)}
.dec-n::after{content:counter(s)}
.annonce{margin:1.4rem 0 0;color:#ffb3df;font-size:.95rem}
.decompte+.annonce{margin-top:.2rem}
.annonce-mouv{display:none}
.capot{max-width:640px;margin:1.6rem auto 0;text-align:left;padding:1rem 1.25rem;border:1px solid rgba(157,107,255,.3);border-radius:12px;background:rgba(12,14,32,.72)}
.capot h2{margin:0 0 .5rem;font:500 .72rem/1.3 var(--mono);letter-spacing:.22em;text-transform:uppercase;color:#b99bff}
.capot ul{margin:0;padding:0 0 0 1.1rem;font-size:.9rem;line-height:1.55}
.capot li{margin:.3rem 0}
.capot b{color:var(--cyan);font-weight:500}
.capot code{font:.85em var(--mono);color:#ffd27a}
.dl-fixe{position:fixed;top:12px;right:12px;z-index:6;display:inline-flex;align-items:center;gap:.45rem;padding:.45rem .8rem;border:1px solid var(--cyan);border-radius:10px;
background:rgba(5,6,15,.82);color:#e8ffff;text-decoration:none;font:500 .78rem var(--mono);letter-spacing:.05em;box-shadow:0 0 10px rgba(34,243,255,.4);transition:background .25s}
.dl-fixe:hover{background:rgba(34,243,255,.14)}
.dl-fixe svg{width:14px;height:14px}
.directs{display:flex;flex-wrap:wrap;justify-content:center;gap:.8rem 1.2rem;margin:1.3rem 0 0}
.direct{display:inline-flex;align-items:center;gap:.55rem;padding:.6rem 1.05rem;border:1px solid var(--rose);border-radius:12px;color:#ffe3f3;text-decoration:none;
font:500 .95rem var(--mono);letter-spacing:.02em;text-shadow:0 0 6px rgba(255,63,180,.7);box-shadow:0 0 10px rgba(255,63,180,.4),inset 0 0 10px rgba(255,63,180,.18);transition:background .25s,box-shadow .25s}
.direct:hover{background:rgba(255,63,180,.12);box-shadow:0 0 20px rgba(255,63,180,.65),inset 0 0 12px rgba(255,63,180,.3)}
.direct svg{width:18px;height:18px;flex:none;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
.ats-contact{margin:1.6rem 0 0}
.ats-contact a{display:inline-flex;align-items:center;gap:.45rem;font-size:.95rem;text-decoration:none;border-bottom:1px solid rgba(34,243,255,.4)}
.ats-contact svg{width:16px;height:16px}

/* Fond */
.decor{position:fixed;inset:0;z-index:-1;overflow:hidden;pointer-events:none}
.grille{position:absolute;inset:-56px;background-image:linear-gradient(rgba(157,107,255,.09) 1px,transparent 1px),linear-gradient(90deg,rgba(157,107,255,.09) 1px,transparent 1px);background-size:56px 56px;
-webkit-mask-image:radial-gradient(ellipse 85% 75% at 50% 35%,#000 15%,transparent 75%);mask-image:radial-gradient(ellipse 85% 75% at 50% 35%,#000 15%,transparent 75%)}
.halo{position:absolute;width:70vmax;height:70vmax;border-radius:50%}
.halo-a{left:-25vmax;top:-30vmax;background:radial-gradient(circle,rgba(34,243,255,.14),transparent 62%)}
.halo-b{right:-30vmax;bottom:-35vmax;background:radial-gradient(circle,rgba(255,63,180,.13),transparent 62%)}
.etoiles{position:absolute;inset:0;width:100%;height:100%}
.etoiles circle{opacity:.55}

/* En-tête */
.entete{position:relative;isolation:isolate;min-height:100vh;min-height:100svh;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;padding:4rem 1.2rem 10rem;overflow:hidden}
.monogramme{width:min(128px,30vw);height:auto;overflow:visible}
.hex-trace{fill:none;stroke:var(--cyan);stroke-width:2.4;stroke-linejoin:round;filter:drop-shadow(0 0 3px var(--cyan)) drop-shadow(0 0 10px var(--cyan))}
.hex-interne{fill:none;stroke:var(--rose);stroke-width:1.2;stroke-dasharray:3 6;opacity:.75;transform-box:view-box;transform-origin:60px 60px}
.mono-txt{font:500 30px "Roboto CV",Roboto,sans-serif;letter-spacing:2px;fill:#fff2fb;text-anchor:middle;filter:drop-shadow(0 0 3px var(--rose)) drop-shadow(0 0 9px var(--rose))}
.surtitre{margin:1.5rem 0 0;font:500 .76rem/1 var(--mono);letter-spacing:.45em;text-transform:uppercase;color:var(--doux)}
.nom{margin:.5rem 0 .2rem;font-weight:500;font-size:clamp(2.3rem,8.4vw,5.8rem);line-height:1.08;letter-spacing:.08em;color:transparent;-webkit-text-stroke:1.6px #d2fdff;
text-shadow:0 0 6px rgba(34,243,255,.95),0 0 18px rgba(34,243,255,.6),0 0 44px rgba(34,243,255,.35)}
.nom .mot{display:inline-block;white-space:nowrap;margin:0 .2em}
.nom .l{display:inline-block}
.metier{margin:.9rem 0 .4rem;font:500 clamp(1rem,2.5vw,1.32rem)/1.45 var(--mono);color:#ff9ad6;text-shadow:0 0 8px rgba(255,63,180,.75),0 0 22px rgba(255,63,180,.35)}
.frappe{display:inline-block;overflow:hidden;white-space:nowrap;vertical-align:bottom}
.axes{margin:.6rem 0 0;font-size:.8rem;letter-spacing:.22em;text-transform:uppercase;color:var(--doux)}
.defiler{position:absolute;bottom:2.2rem;left:50%;width:36px;height:36px;margin-left:-18px;color:var(--cyan)}
.defiler svg{width:100%;height:100%;fill:none;stroke:currentColor;stroke-width:2;stroke-linecap:round;stroke-linejoin:round;filter:drop-shadow(0 0 4px var(--cyan))}
.horizon{position:absolute;left:0;right:0;bottom:0;height:32%;perspective:300px;perspective-origin:50% 0;overflow:hidden;z-index:-1;
-webkit-mask-image:linear-gradient(to top,#000 0%,rgba(0,0,0,.6) 55%,transparent 100%);mask-image:linear-gradient(to top,#000 0%,rgba(0,0,0,.6) 55%,transparent 100%)}
.horizon::before{content:"";position:absolute;left:0;right:0;top:0;height:2px;z-index:1;background:linear-gradient(90deg,transparent,var(--rose) 25%,var(--cyan) 50%,var(--rose) 75%,transparent);box-shadow:0 0 18px var(--rose),0 0 4px var(--cyan)}
.sol{position:absolute;left:-60%;right:-60%;top:0;height:260%;transform-origin:50% 0;transform:rotateX(64deg);
background-image:linear-gradient(rgba(255,63,180,.6) 2px,transparent 2px),linear-gradient(90deg,rgba(34,243,255,.45) 2px,transparent 2px);background-size:60px 60px}

/* Sections */
/* overflow-x:clip : les cartes qui entrent par la droite ne doivent pas élargir la page sur mobile */
main{max-width:1120px;margin:0 auto;padding:0 1.2rem;overflow-x:clip}
section{padding:4.5rem 0 1rem;scroll-margin-top:1rem}
.titre{display:flex;align-items:center;gap:1rem;margin:0 0 2.4rem;font-weight:500;font-size:clamp(1.4rem,3.2vw,2rem);letter-spacing:.16em;text-transform:uppercase;color:#f6f3ff;
text-shadow:0 0 10px rgba(157,107,255,.85),0 0 28px rgba(157,107,255,.45)}
.titre svg{flex:none;width:clamp(70px,20vw,214px);height:auto;overflow:visible}
.titre::after{content:"";flex:1;height:1px;background:linear-gradient(90deg,rgba(157,107,255,.55),transparent)}
.piste{fill:none;stroke:var(--violet);stroke-width:2;stroke-linecap:round;stroke-linejoin:round;filter:drop-shadow(0 0 3px var(--violet))}
.plot{fill:var(--fond);stroke:var(--violet);stroke-width:2}

/* Compteurs */
.chiffres{list-style:none;margin:0;padding:3.5rem 0 0;display:grid;grid-template-columns:repeat(auto-fit,minmax(min(230px,100%),1fr));gap:1rem}
.chiffre{position:relative;border:1px solid rgba(255,201,77,.35);border-radius:14px;padding:1.3rem 1.2rem 1.1rem;background:linear-gradient(160deg,rgba(28,24,40,.75),rgba(10,11,26,.8));text-align:center}
.val{display:block;--n:var(--fin);counter-reset:c var(--n);font:700 clamp(2.2rem,5vw,3rem)/1.1 var(--mono);font-variant-numeric:tabular-nums;color:#fff6dc;
text-shadow:0 0 8px rgba(255,201,77,.95),0 0 24px rgba(255,201,77,.5)}
.val::after{content:counter(c)}
.chiffre p{margin:.45rem 0 0;color:var(--doux);font-size:.92rem;line-height:1.45}

/* Frise du parcours */
.frise{list-style:none;margin:0;padding:0;position:relative;view-timeline:--frise block}
.frise::before{content:"";position:absolute;left:31px;top:10px;bottom:10px;width:2px;border-radius:2px;background:linear-gradient(var(--rose),var(--cyan) 30%,var(--violet));box-shadow:0 0 10px rgba(34,243,255,.6);transform-origin:top}
.frise::after{content:"";display:none;position:absolute;left:30px;top:10px;bottom:10px;width:4px;border-radius:4px;background:linear-gradient(transparent 0 46%,#fff 50%,transparent 54% 100%) 0 0/100% 300% no-repeat}
.etape{position:relative;padding-left:90px;margin:0 0 2rem}
.noeud{position:absolute;left:0;top:6px;width:64px;height:64px;border-radius:50%;display:grid;place-items:center;background:var(--fond);border:2px solid var(--cyan);
box-shadow:0 0 12px rgba(34,243,255,.7),inset 0 0 10px rgba(34,243,255,.35);font:700 .92rem/1 var(--mono);color:#e2fdff;text-shadow:0 0 6px var(--cyan)}
.en-poste .noeud{border-color:var(--rose);box-shadow:0 0 14px rgba(255,63,180,.8),inset 0 0 10px rgba(255,63,180,.4);color:#ffe3f3;text-shadow:0 0 6px var(--rose)}
.en-poste .noeud::after{content:"";position:absolute;inset:-7px;border-radius:50%;border:2px solid var(--rose);opacity:0}
.carte{position:relative;background:linear-gradient(160deg,rgba(20,26,58,.8),rgba(8,10,24,.86));border:1px solid rgba(34,243,255,.26);border-radius:14px;padding:1.25rem 1.45rem 1.3rem;
box-shadow:0 12px 32px rgba(0,0,0,.35);transition:border-color .3s,box-shadow .3s,transform .3s}
.carte:hover{border-color:rgba(34,243,255,.75);box-shadow:0 0 24px rgba(34,243,255,.22),0 12px 32px rgba(0,0,0,.35);transform:translateY(-3px)}
.carte::before{content:"";position:absolute;top:-1px;left:-1px;width:24px;height:24px;border-top:2px solid var(--cyan);border-left:2px solid var(--cyan);border-top-left-radius:14px;filter:drop-shadow(0 0 4px var(--cyan))}
.carte::after{content:"";position:absolute;left:-26px;top:37px;width:26px;height:2px;background:linear-gradient(90deg,transparent,var(--cyan))}
.en-poste .carte{border-color:rgba(255,63,180,.42)}
.en-poste .carte:hover{border-color:rgba(255,63,180,.85);box-shadow:0 0 24px rgba(255,63,180,.22),0 12px 32px rgba(0,0,0,.35)}
.en-poste .carte::before{border-color:var(--rose);filter:drop-shadow(0 0 4px var(--rose))}
.en-poste .carte::after{background:linear-gradient(90deg,transparent,var(--rose))}
.periode{margin:0;font:500 .8rem/1.5 var(--mono);letter-spacing:.05em;color:var(--cyan)}
.en-poste .periode{color:#ff9ad6}
.badge{display:inline-flex;align-items:center;gap:.45em;margin-right:.5em;padding:.1em .7em;border:1px solid var(--rose);border-radius:999px;font-size:.68rem;font-weight:700;letter-spacing:.14em;text-transform:uppercase;color:#ffe0f2;box-shadow:0 0 10px rgba(255,63,180,.45)}
.badge i{width:7px;height:7px;border-radius:50%;background:var(--rose);box-shadow:0 0 6px var(--rose)}
.carte h3{margin:.3rem 0 .15rem;font-size:1.27rem;font-weight:500;line-height:1.3;color:#fff}
.employeur{margin:0 0 .85rem;color:#c3c9e6;font-size:.95rem}
.employeur b{color:#ffc4e6;font-weight:700;letter-spacing:.05em}
.blocs{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(250px,100%),1fr));gap:1.1rem 1.8rem}
.bloc h4{margin:0 0 .4rem;font:500 .72rem/1.3 var(--mono);letter-spacing:.2em;text-transform:uppercase;color:#b99bff;text-shadow:0 0 8px rgba(157,107,255,.6)}
.intro{margin:0 0 .35rem;font-style:italic;color:#ffe2a0}
.puces{margin:0;padding:0;list-style:none}
.puces li{position:relative;padding-left:1.2rem;margin:.3rem 0;line-height:1.5}
.puces li::before{content:"";position:absolute;left:.15rem;top:.62em;width:6px;height:6px;transform:rotate(45deg);background:var(--cyan);box-shadow:0 0 6px var(--cyan)}
.en-poste .puces li::before{background:var(--rose);box-shadow:0 0 6px var(--rose)}
.lien-site{display:inline-block;margin-top:1rem;font:500 .85rem var(--mono);text-decoration:none;border-bottom:1px solid rgba(34,243,255,.4)}
.lien-site:hover{text-shadow:0 0 8px var(--cyan)}

/* Formation */
.cursus{list-style:none;margin:0;padding:0;position:relative;display:grid;grid-template-columns:repeat(5,1fr);gap:1rem}
.cursus::before{content:"";position:absolute;left:0;right:0;top:27px;height:2px;background:linear-gradient(90deg,var(--violet),var(--rose) 60%,var(--cyan));box-shadow:0 0 10px rgba(255,63,180,.5)}
.cursus::after{content:"";display:none;position:absolute;left:0;right:0;top:26px;height:4px;background:linear-gradient(90deg,transparent 0 46%,#fff 50%,transparent 54% 100%) 0 0/300% 100% no-repeat}
.diplome{position:relative;padding-top:74px}
.an{position:absolute;top:0;left:50%;margin-left:-28px;width:56px;height:56px;border-radius:50%;display:grid;place-items:center;background:var(--fond);border:2px solid var(--violet);
font:700 .84rem/1 var(--mono);color:#efe6ff;box-shadow:0 0 12px rgba(157,107,255,.7),inset 0 0 8px rgba(157,107,255,.35);z-index:1}
.paie .an{border-color:var(--cyan);color:#e2fdff;box-shadow:0 0 12px rgba(34,243,255,.75),inset 0 0 8px rgba(34,243,255,.35)}
.boite{height:100%;background:rgba(12,14,32,.78);border:1px solid rgba(157,107,255,.3);border-radius:12px;padding:.95rem 1rem 1rem;text-align:center;transition:border-color .3s,box-shadow .3s}
.paie .boite{border-color:rgba(34,243,255,.35)}
.boite:hover{border-color:rgba(157,107,255,.85);box-shadow:0 0 18px rgba(157,107,255,.25)}
.paie .boite:hover{border-color:rgba(34,243,255,.85);box-shadow:0 0 18px rgba(34,243,255,.25)}
.boite h3{margin:0 0 .4rem;font-size:.98rem;font-weight:500;line-height:1.38;color:#fff}
.boite p{margin:.15rem 0 0;color:var(--doux);font-size:.86rem;line-height:1.45}
.boite .precision{font-style:italic}
.boite .mention{color:var(--ambre)}

/* Compétences */
.familles{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(290px,100%),1fr));gap:1.6rem 2rem}
.famille{--c:var(--cyan)}
.fam-outils{--c:var(--rose)}
.fam-langue{--c:var(--ambre)}
.fam-metier{grid-column:1/-1}
.famille h3{margin:0 0 .8rem;font:500 .76rem/1 var(--mono);letter-spacing:.24em;text-transform:uppercase;color:var(--c);text-shadow:0 0 8px var(--c)}
.etiquettes{display:flex;flex-wrap:wrap;gap:.55rem;margin:0;padding:0;list-style:none}
.etiquettes li{padding:.42em .85em;border:1px solid var(--c);border-radius:8px;font-size:.9rem;color:#fff;text-shadow:0 0 6px var(--c);
box-shadow:0 0 8px color-mix(in srgb,var(--c) 40%,transparent),inset 0 0 8px color-mix(in srgb,var(--c) 22%,transparent);transition:background .25s,transform .25s}
.etiquettes li:hover{background:color-mix(in srgb,var(--c) 18%,transparent);transform:translateY(-2px)}

/* Centres d'intérêt */
.interets{list-style:none;margin:0;padding:0;display:grid;grid-template-columns:repeat(auto-fill,minmax(min(240px,100%),1fr));gap:1rem}
.interet{--c:var(--cyan);position:relative;padding:1rem 1.1rem 1.05rem 1.35rem;border:1px solid color-mix(in srgb,var(--c) 40%,transparent);border-radius:12px;
background:rgba(12,14,32,.78);transition:border-color .3s,box-shadow .3s,transform .3s}
.interet:nth-child(5n+2){--c:var(--rose)}
.interet:nth-child(5n+3){--c:var(--violet)}
.interet:nth-child(5n+4){--c:var(--ambre)}
.interet:nth-child(5n+5){--c:#3dff9a}
.interet::before{content:"";position:absolute;left:-1px;top:14px;bottom:14px;width:3px;border-radius:3px;background:var(--c);box-shadow:0 0 10px var(--c)}
.interet:hover{border-color:var(--c);box-shadow:0 0 20px color-mix(in srgb,var(--c) 30%,transparent);transform:translateY(-3px)}
.interet h3{margin:0;font-size:1.02rem;font-weight:500;line-height:1.35;color:#fff}
.interet p{margin:.3rem 0 0;color:var(--doux);font-size:.92rem}
.coeur{display:inline-block;width:1.05em;height:1em;margin-left:.35em;vertical-align:-.14em;fill:#ff2d55;overflow:visible;
filter:drop-shadow(0 0 3px #ff2d55) drop-shadow(0 0 9px rgba(255,45,85,.65))}
.suite{display:flex;align-items:center;gap:.75rem;padding:1rem 1.35rem;min-height:3.5rem}
.point{width:11px;height:11px;border-radius:50%;background:var(--cyan);box-shadow:0 0 8px var(--cyan),0 0 18px var(--cyan)}
.point:nth-child(3){background:var(--rose);box-shadow:0 0 8px var(--rose),0 0 18px var(--rose)}
.point:nth-child(4){background:var(--violet);box-shadow:0 0 8px var(--violet),0 0 18px var(--violet)}

/* Contact */
.contact{text-align:center;padding-bottom:3.5rem}
.contact .titre{justify-content:center}
.contact .titre::after{display:none}
.invite{margin:0;color:var(--doux)}
.bouton-neon{position:relative;display:inline-flex;align-items:center;gap:.85rem;margin:1.4rem 0 .7rem;padding:1rem 1.9rem;border:2px solid var(--cyan);border-radius:14px;color:#ecffff;text-decoration:none;
font-weight:500;font-size:1.1rem;letter-spacing:.04em;text-shadow:0 0 8px var(--cyan);box-shadow:0 0 14px rgba(34,243,255,.55),inset 0 0 14px rgba(34,243,255,.28);transition:background .25s,box-shadow .25s}
.bouton-neon:hover{background:rgba(34,243,255,.12);box-shadow:0 0 28px rgba(34,243,255,.8),inset 0 0 18px rgba(34,243,255,.4)}
.bouton-neon::before{content:"";position:absolute;inset:-9px;border-radius:20px;border:1px solid var(--cyan);opacity:0}
.bouton-neon svg{width:30px;height:30px;flex:none;overflow:visible}
.bouton-neon rect{fill:none;stroke:currentColor;stroke-width:2}
.bouton-neon text{font:700 15px "Roboto CV",Roboto,sans-serif;fill:currentColor;text-anchor:middle}
.url{margin:0;font:500 .85rem var(--mono);color:var(--doux)}
.contact-imprime{display:none}
.pied{max-width:1120px;margin:0 auto;padding:2rem 1.2rem 3rem;border-top:1px solid rgba(157,107,255,.2);text-align:center;color:var(--doux);font-size:.82rem}

/* Écrans étroits */
@media (max-width:900px){
.cursus{grid-template-columns:1fr;gap:1.1rem}
.cursus::before{left:27px;right:auto;top:0;bottom:0;width:2px;height:auto;background:linear-gradient(var(--violet),var(--rose) 60%,var(--cyan))}
.cursus::after{left:26px;right:auto;top:0;bottom:0;width:4px;height:auto;background:linear-gradient(transparent 0 46%,#fff 50%,transparent 54% 100%) 0 0/100% 300% no-repeat}
.diplome{padding:0 0 0 76px}
.an{left:0;margin-left:0}
.boite{text-align:left}
}
@media (max-width:640px){
.etape{padding-left:62px}
.noeud{width:46px;height:46px;font-size:.66rem}
.bouton-neon{padding:.85rem 1.2rem;font-size:1rem;gap:.65rem}
.frise::before{left:22px}
.frise::after{left:21px}
.carte{padding:1rem 1.05rem 1.1rem}
.carte::after{left:-16px;width:16px;top:28px}
.chiffres{padding-top:2.5rem}
}

/* Animations au chargement */
@media (prefers-reduced-motion:no-preference){
:root{--depart:4.3s}
.accueil{position:fixed;inset:0;overflow-y:auto;background:var(--fond);border:0;animation:sortie .7s ease 4s forwards}
.decompte{display:block}
.annonce-mouv{display:inline}
.annonce-fixe{display:none}
.anneau-trait{animation:vide 4s linear forwards}
.dec-n{animation:decompte 4s steps(4,end) forwards}
.dl-fixe{opacity:0;animation:apparait .6s ease var(--depart) forwards}
.grille{animation:derive 14s linear infinite}
.halo-a{animation:flotte 18s ease-in-out infinite alternate}
.halo-b{animation:flotte 23s ease-in-out infinite alternate-reverse}
.etoiles circle{animation:scintille var(--t) ease-in-out var(--d) infinite alternate}
.hex-trace{stroke-dasharray:var(--l);stroke-dashoffset:var(--l);animation:trace 1.7s cubic-bezier(.65,0,.35,1) calc(var(--depart) + .2s) forwards}
.hex-interne{animation:tourne 32s linear infinite}
.mono-txt{opacity:0;animation:apparait .9s ease calc(var(--depart) + 1.5s) forwards}
.surtitre{opacity:0;animation:apparait 1s ease calc(var(--depart) + .3s) forwards}
.nom .l{opacity:.06;animation:allumage 1.2s steps(1,end) calc(var(--depart) + var(--d)) forwards}
.nom .panne{animation:allumage 1.2s steps(1,end) calc(var(--depart) + var(--d)) forwards,gresille 9s steps(1,end) calc(var(--depart) + 5s) infinite}
.frappe{width:0;border-right:2px solid var(--rose);animation:frappe 2.2s steps(var(--car)) calc(var(--depart) + 2.1s) forwards,curseur .8s step-end infinite}
.axes{opacity:0;animation:apparait 1.2s ease calc(var(--depart) + 4.2s) forwards}
.sol{animation:avance 2.6s linear infinite}
.defiler{animation:rebond 2.2s ease-in-out infinite}
.frise::after{display:block;animation:courant 4.5s linear infinite}
.cursus::after{display:block;animation:courant-h 5s linear infinite}
.en-poste .noeud::after{animation:onde 2.4s ease-out infinite}
.bouton-neon::before{animation:onde-btn 2.8s ease-out infinite}
.badge i{animation:clignote 1.4s ease-in-out infinite}
.val{--n:0;animation:compte 2.4s cubic-bezier(.2,.7,.2,1) calc(var(--depart) + .8s) forwards}
.coeur{animation:bat 1.4s ease-in-out infinite}
.point{animation:point 1.5s ease-in-out infinite}
.point:nth-child(3){animation-delay:.25s}
.point:nth-child(4){animation-delay:.5s}
}
@media (prefers-reduced-motion:no-preference) and (max-width:900px){
.cursus::after{animation-name:courant}
}
@media (max-width:640px){
.frappe{white-space:normal;width:auto!important;border-right:0!important;animation:none!important}
}

/* Animations au défilement */
@supports (animation-timeline:view()){
@media (prefers-reduced-motion:no-preference){
.val{animation:compte linear both;animation-timeline:view();animation-range:entry 10% cover 45%}
.etape,.famille,.interet{animation:entre linear both;animation-timeline:view();animation-range:entry 0% cover 28%}
.diplome{animation:monte linear both;animation-timeline:view();animation-range:entry 0% cover 30%}
.frise::before{animation:pousse linear both;animation-timeline:--frise;animation-range:entry 40% exit 40%}
.titre .piste{stroke-dasharray:var(--l);animation:trace-vue linear both;animation-timeline:view();animation-range:entry 30% cover 45%}
}
}

@keyframes derive{to{transform:translate3d(56px,56px,0)}}
@keyframes flotte{to{transform:translate3d(6vmax,4vmax,0) scale(1.08)}}
@keyframes scintille{from{opacity:.1}to{opacity:.95}}
@keyframes trace{to{stroke-dashoffset:0}}
@keyframes trace-vue{from{stroke-dashoffset:var(--l)}to{stroke-dashoffset:0}}
@keyframes tourne{to{transform:rotate(360deg)}}
@keyframes apparait{to{opacity:1}}
@keyframes allumage{0%{opacity:.06}8%{opacity:1}12%{opacity:.12}20%{opacity:1}26%{opacity:.3}34%,100%{opacity:1}}
@keyframes gresille{0%,90%,96%,100%{opacity:1}91%{opacity:.2}92.5%{opacity:.85}94%{opacity:.3}}
@keyframes frappe{to{width:calc(var(--car) * 1ch)}}
@keyframes curseur{50%{border-right-color:transparent}}
@keyframes avance{from{transform:rotateX(64deg) translateY(-60px)}to{transform:rotateX(64deg) translateY(0)}}
@keyframes rebond{0%,100%{transform:translateY(0)}50%{transform:translateY(9px)}}
@keyframes courant{from{background-position:0 100%}to{background-position:0 0}}
@keyframes courant-h{from{background-position:100% 0}to{background-position:0 0}}
@keyframes onde{from{transform:scale(.92);opacity:.9}to{transform:scale(1.55);opacity:0}}
@keyframes onde-btn{from{transform:scale(.97);opacity:.8}to{transform:scale(1.12);opacity:0}}
@keyframes clignote{50%{opacity:.25}}
@keyframes compte{from{--n:0}to{--n:var(--fin)}}
@keyframes entre{from{opacity:0;transform:translateX(56px)}to{opacity:1;transform:none}}
@keyframes monte{from{opacity:0;transform:translateY(40px)}to{opacity:1;transform:none}}
@keyframes pousse{from{transform:scaleY(0)}to{transform:scaleY(1)}}
@keyframes sortie{to{opacity:0;visibility:hidden}}
@keyframes vide{from{stroke-dashoffset:0}to{stroke-dashoffset:var(--l)}}
@keyframes decompte{from{--s:4}to{--s:0}}
@keyframes bat{0%,60%,100%{transform:scale(1)}14%{transform:scale(1.25)}28%{transform:scale(1)}42%{transform:scale(1.15)}}
@keyframes point{0%,75%,100%{opacity:.15;transform:scale(.65)}35%{opacity:1;transform:scale(1.15)}}

/* Impression : un CV classique, sur fond blanc */
@media print{
@page{margin:12mm 13mm}
:root{color-scheme:light}
html,body{background:#fff}
body{color:#111;font-size:9.5pt;line-height:1.4}
.accueil,.dl-fixe,.ats-contact,.decor,.horizon,.defiler,.monogramme,.frise::after,.cursus::after,.titre svg,.titre::after,.chiffres{display:none!important}
*,*::before,*::after{animation:none!important;transition:none!important;text-shadow:none!important;box-shadow:none!important;filter:none!important}
.entete{min-height:0;padding:0 0 5mm;display:block}
.surtitre,.axes,.mono-txt{opacity:1!important;color:#555}
.nom{color:#111;-webkit-text-stroke:0;font-size:24pt;margin:2mm 0}
.nom .l,.etape,.diplome,.famille{opacity:1!important;transform:none!important}
.metier{color:#333}
.frappe{width:auto!important;border:0!important}
section{padding:3mm 0 0}
.titre{color:#111;font-size:13pt;margin:0 0 4mm;border-bottom:1px solid #999;padding-bottom:1mm}
.frise::before,.cursus::before,.noeud,.an,.carte::before,.carte::after{display:none}
.etape{padding-left:0;margin-bottom:3mm}
.periode,.carte h3,.employeur,.bloc h4,.intro{break-after:avoid}
.puces li{break-inside:avoid}
.puces li{margin:.05rem 0}
.employeur{margin-bottom:1.5mm}
.blocs{gap:1mm 6mm}
.carte,.boite{background:none;border:0;padding:0}
.periode,.en-poste .periode{color:#444}
.badge{border-color:#999;color:#333}
.carte h3,.boite h3{color:#111}
.employeur,.employeur b,.boite p,.intro,.bloc h4{color:#333}
.puces li::before,.en-poste .puces li::before{background:#555}
.cursus{display:block}
.diplome{padding:0;margin:0 0 1mm;break-inside:avoid}
.boite h3,.boite p{display:inline;font-size:9.5pt}
.boite p{margin:0 0 0 1mm}
.boite p::before{content:"· ";font-style:normal}
.boite{text-align:left}
.boite .mention,.invite{color:#444}
.boite h3 .lecteur{position:static;width:auto;height:auto;clip:auto;clip-path:none}
.etiquettes li{color:#111;border-color:#999;padding:.2em .6em;font-size:8.5pt}
.etiquettes{gap:1.5mm}
.famille h3{color:#333}
.familles{display:block}
.famille{display:flex;align-items:baseline;gap:4mm;margin-bottom:2mm;break-inside:avoid}
.famille h3{flex:none;width:16mm;margin:0}
.contact{display:none}
.contact-imprime{display:block;margin:2mm 0 0;font-size:9.5pt;color:#111}
.bouton-neon{color:#111;border:0;padding:0;margin:0}
.bouton-neon svg,.bouton-neon::before{display:none}
.url{color:#111}
a{color:#111}
.pied{display:none}
.interets{display:flex;flex-wrap:wrap;gap:1mm 6mm}
.interet{padding:0;border:0;background:none;opacity:1!important;transform:none!important}
.interet::before,.suite{display:none}
.interet h3{display:inline;font-size:9.5pt;color:#111}
.interet p{display:inline;margin:0 0 0 1mm;color:#444;font-size:9.5pt}
.interet p::before{content:"("}
.interet p::after{content:")"}
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn page_sans(j: NaiveDate) -> String {
        page(j, &Coordonnees::default())
    }

    #[test]
    fn coordonnees_dans_le_contact_et_l_impression() {
        let c = Coordonnees { email: Some("a@b.fr".into()), telephone: Some("06 00 00 00 00".into()) };
        let h = page(jour(2026, 12, 16), &c);
        assert!(h.contains(&format!("href=\"mailto:{}\"", entites("a@b.fr"))));
        assert!(h.contains(&format!("href=\"tel:{}\"", entites("+33600000000"))));
        assert!(!h.contains("a@b.fr"), "l'adresse n'apparaît qu'en entités");
        assert_eq!(h.matches("class=\"direct\"").count(), 2);
        assert!(h.split("class=\"contact-imprime\"").nth(1).unwrap().starts_with(&format!(">{}", entites("a@b.fr"))));
        // Sans coordonnées : ni lien, ni bloc vide.
        let vide = page_sans(jour(2026, 12, 16));
        assert!(!vide.contains("class=\"directs\"") && !vide.contains("mailto:"));
    }

    fn jour(a: i32, m: u32, j: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(a, m, j).unwrap()
    }

    #[test]
    fn duree_du_poste_en_cours_comme_linkedin() {
        // Février 2024 → décembre 2026 : LinkedIn affiche « 2 ans 11 mois ».
        assert_eq!(mois_ecoules(2024, 2, jour(2026, 12, 16)), 35);
        assert_eq!(duree_lisible(35), "2 ans et 11 mois");
        assert_eq!(duree_lisible(12), "1 an");
        assert_eq!(duree_lisible(15), "1 an et 3 mois");
        assert_eq!(duree_lisible(8), "8 mois");
        assert_eq!(mois_ecoules(2024, 2, jour(2024, 2, 1)), 1);
        assert!(page_sans(jour(2026, 12, 16)).contains("Février 2024 – aujourd\u{2019}hui · 2 ans et 11 mois"));
        assert!(page_sans(jour(2027, 2, 3)).contains("3 ans et 1 mois"));
    }

    #[test]
    fn geometrie() {
        let (pts, p) = hexagone(60.0, 60.0, 52.0);
        assert_eq!(pts.split(' ').count(), 6);
        assert!((p - 312.0).abs() < 1e-9);
        let (d, l) = piste(&[(0.0, 0.0), (3.0, 4.0), (3.0, 10.0)]);
        assert_eq!(d, "M0 0 L3 4 L3 10");
        assert!((l - 11.0).abs() < 1e-9);
    }

    #[test]
    fn contenu_complet_sans_script_et_non_indexe() {
        let h = page_sans(jour(2026, 12, 16));
        assert!(h.starts_with("<!DOCTYPE html>"));
        assert!(h.contains("Jean-Noël Favari"));
        assert!(h.contains(&format!("href=\"{LINKEDIN}\"")));
        assert!(h.contains("noindex"));
        assert!(!h.contains("<script"), "aucun JavaScript");
        assert!(!h.contains("mailto:"), "aucune adresse électronique");
        for p in POSTES {
            assert!(h.contains(&fr(p.intitule)), "{}", p.intitule);
            assert!(h.contains(&esc(p.employeur)), "{}", p.employeur);
            for b in p.blocs {
                for puce in b.puces {
                    assert!(h.contains(&fr(puce)), "{puce}");
                }
            }
        }
        for d in DIPLOMES {
            assert!(h.contains(&fr(d.intitule)), "{}", d.intitule);
            assert!(h.contains(&fr(d.ecole)), "{}", d.ecole);
        }
        // Un seul poste « en poste », et c'est le premier.
        assert_eq!(h.matches("class=\"etape en-poste\"").count(), 1);
    }

    #[test]
    fn absente_du_plan_du_site() {
        assert!(!super::super::statiques::sitemap().contains(CHEMIN));
    }

    #[test]
    fn accueil_bouton_ats_decompte_et_technologies() {
        let h = page_sans(jour(2026, 12, 16));
        let intro = h.find("class=\"accueil\"").unwrap();
        assert!(intro < h.find("class=\"entete\"").unwrap(), "l'accueil précède l'en-tête");
        assert!(h.contains(&format!("href=\"{PDF_ATS}\"")));
        assert!(h.contains("Télécharger le CV au format ATS"));
        assert!(h.contains("va se lancer"));
        assert!(h.contains("Axum") && h.contains("printpdf") && h.contains("animation-timeline"));
        assert!(!h.contains(POIDS), "le poids est mesuré et remplacé");
        let ko: usize = h.split("pèse ").nth(1).unwrap().split('\u{A0}').next().unwrap().parse().unwrap();
        assert!((h.len() / 1024).abs_diff(ko) <= 1, "{ko} Ko annoncés pour {} octets", h.len());
    }

    #[test]
    fn centres_d_interet_avec_coeur_et_points() {
        let h = page_sans(jour(2026, 12, 16));
        for i in INTERETS {
            assert!(h.contains(&fr(i.titre)), "{}", i.titre);
        }
        assert!(h.contains("Centres d\u{2019}intérêt"));
        assert!(h.contains("niveau vibe coding"));
        assert_eq!(h.matches("class=\"coeur\"").count(), 1);
        assert!(!h.contains("&lt;3"), "le « <3 » est remplacé par le cœur");
        assert_eq!(h.matches("class=\"point\"").count(), 3);
        // Avant le contact, après les compétences.
        let (c, i, k) = (h.find("id=\"competences\"").unwrap(), h.find("id=\"interets\"").unwrap(), h.find("id=\"contact\"").unwrap());
        assert!(c < i && i < k);
    }

    #[test]
    fn le_nom_typographie_garde_ses_accents() {
        let h = page_sans(jour(2026, 12, 16));
        assert!(h.contains(">Ë</span>"));
        assert!(h.contains("class=\"l panne\""));
        // Nombre de caractères du métier, pour l'effet machine à écrire.
        assert!(h.contains(&format!("--car:{}", METIER.chars().count())));
    }
}

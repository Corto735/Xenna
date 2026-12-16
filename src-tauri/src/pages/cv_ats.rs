// CV au format « ATS » : le même contenu que la page animée (`cv.rs`, seule
// source), en PDF lisible par les logiciels de recrutement.
//
// Ce qu'un ATS attend, et que ce module respecte : une seule colonne, du vrai
// texte (pas d'image, pas de tableau), des intitulés de section usuels, une
// ligne de texte par objet PDF, espaces comprises — un analyseur qui extrait le
// texte retrouve les mots tels quels. Deux faces seulement (Liberation Sans
// regular et gras), pour un fichier léger. Pas de cœur, pas d'animation : les
// fantaisies de la page restent sur la page.
//
// Composé par le moteur PDF commun (`crate::pdf::rendu`) ; régénéré une fois par
// jour au plus (la durée du poste en cours en dépend), gardé en mémoire sinon.

use std::sync::Mutex;

use axum::body::Bytes;
use chrono::NaiveDate;

use super::cv::{
    duree_lisible, majuscule_initiale, mois_ecoules, nom_du_mois, Periode, CHEMIN, COMPETENCES,
    DIPLOMES, INTERETS, LINKEDIN, METIER, POSTES,
};
use crate::pdf::police::{Face, Polices};
use crate::pdf::rendu::{rendre, Dessin, MM, PAGE_H, PAGE_L};

/// Nom imprimé : prénom, puis nom en capitales, l'usage d'un CV français.
const NOM_CV: &str = "Jean-Noël FAVARI";
const REGION: &str = "Grand Est";

/// Coordonnées personnelles, lues dans l'environnement du serveur (`CV_EMAIL`,
/// `CV_TELEPHONE`) et JAMAIS écrites dans le code : le dépôt est public, et un
/// numéro qui y entre n'en ressort plus (historique git, robots qui l'aspirent).
/// Absentes, elles sont simplement omises.
#[derive(Default)]
pub struct Coordonnees {
    pub email: Option<String>,
    pub telephone: Option<String>,
}

impl Coordonnees {
    pub fn depuis_env() -> Self {
        let lire = |cle: &str| {
            std::env::var(cle).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
        };
        Self { email: lire("CV_EMAIL"), telephone: lire("CV_TELEPHONE") }
    }
}

/// Numéro français à dix chiffres groupé par deux, groupes liés par des espaces
/// insécables (le numéro ne se coupe pas en fin de ligne) ; tout autre format
/// est rendu tel quel.
pub(super) fn telephone_lisible(t: &str) -> String {
    let chiffres: String = t.chars().filter(char::is_ascii_digit).collect();
    if chiffres.len() == 10 && chiffres.starts_with('0') {
        chiffres.as_bytes().chunks(2).map(|p| String::from_utf8_lossy(p).into_owned()).collect::<Vec<_>>().join("\u{A0}")
    } else {
        t.to_string()
    }
}

/// Cible d'un lien `tel:` : numéro français ramené au format international.
pub(super) fn telephone_international(t: &str) -> String {
    let chiffres: String = t.chars().filter(|c| c.is_ascii_digit() || *c == '+').collect();
    match chiffres.strip_prefix('0') {
        Some(reste) if chiffres.len() == 10 => format!("+33{reste}"),
        _ => chiffres,
    }
}

/// « Grand Est | courriel | téléphone », ce qui est connu.
fn ligne_coordonnees(c: &Coordonnees) -> String {
    let mut morceaux = vec![REGION.to_string()];
    morceaux.extend(c.email.clone());
    morceaux.extend(c.telephone.as_deref().map(telephone_lisible));
    morceaux.join(" | ")
}
const ADRESSE_ANIMEE: &str = "www.payetonbulletin.fr";

const MARGE: f32 = 18.0 * MM;
const HAUT: f32 = 16.0 * MM;
const BAS: f32 = 16.0 * MM;
const LARGEUR: f32 = PAGE_L - 2.0 * MARGE;
const RETRAIT_PUCE: f32 = 4.5 * MM;

/// Texte prêt pour un ATS : apostrophe courbe, espace insécable (U+00A0, la
/// mieux reconnue) devant « : ; ! ? », nom de logiciel sous sa graphie de
/// recherche (« Silae », que les recruteurs tapent), flèche remplacée par un mot.
fn ats(s: &str) -> String {
    s.replace('\'', "\u{2019}")
        .replace(" :", "\u{A0}:")
        .replace(" ;", "\u{A0};")
        .replace(" !", "\u{A0}!")
        .replace(" ?", "\u{A0}?")
        .replace("Silæ", "Silae")
        .replace(" → ", " vers ")
}

/// Découpe en lignes sur les seules espaces ordinaires : une espace insécable
/// garde ensemble ce qu'elle lie. `retrait` réduit la seule première ligne.
fn couper(p: &Polices, face: Face, taille: f32, texte: &str, largeur: f32, retrait: f32) -> Vec<String> {
    let mut lignes = Vec::new();
    let mut courante = String::new();
    let mut dispo = largeur - retrait;
    for mot in texte.split(' ').filter(|m| !m.is_empty()) {
        let essai = if courante.is_empty() { mot.to_string() } else { format!("{courante} {mot}") };
        if courante.is_empty() || p.largeur(face, &essai, taille) <= dispo {
            courante = essai;
        } else {
            lignes.push(std::mem::take(&mut courante));
            courante = mot.to_string();
            dispo = largeur;
        }
    }
    if !courante.is_empty() {
        lignes.push(courante);
    }
    lignes
}

/// Curseur de composition : `y` est la ligne de base du dernier texte posé.
struct Compo<'a> {
    p: &'a Polices,
    pages: Vec<Vec<Dessin>>,
    y: f32,
}

impl<'a> Compo<'a> {
    fn new(p: &'a Polices) -> Self {
        Self { p, pages: vec![Vec::new()], y: HAUT }
    }

    /// Garde ensemble ce qui suit (titre et premières lignes) : saute de page
    /// si `h` points ne tiennent plus.
    fn reserver(&mut self, h: f32) {
        if self.y + h > PAGE_H - BAS {
            self.pages.push(Vec::new());
            self.y = HAUT;
        }
    }

    fn texte(&mut self, x: f32, texte: &str, face: Face, taille: f32, gris: f32) {
        self.pages.last_mut().expect("une page au moins").push(Dessin::Texte {
            x,
            y: self.y,
            texte: texte.to_string(),
            face,
            taille,
            gris,
        });
    }

    /// Une ligne de plus, `interligne` sous la précédente.
    fn ligne(&mut self, x: f32, texte: &str, face: Face, taille: f32, gris: f32, interligne: f32) {
        self.reserver(interligne);
        self.y += interligne;
        self.texte(x, texte, face, taille, gris);
    }

    fn paragraphe(&mut self, x: f32, largeur: f32, texte: &str, face: Face, taille: f32, gris: f32) {
        let interligne = taille * 1.3;
        for l in couper(self.p, face, taille, texte, largeur, 0.0) {
            self.ligne(x, &l, face, taille, gris, interligne);
        }
    }

    /// Étiquette en gras suivie du texte, sur la même première ligne.
    fn etiquette(&mut self, etiquette: &str, texte: &str, taille: f32) {
        let interligne = taille * 1.3;
        let tete = format!("{etiquette} ");
        let retrait = self.p.largeur(Face::SansGras, &tete, taille);
        let lignes = couper(self.p, Face::Sans, taille, texte, LARGEUR, retrait);
        for (i, l) in lignes.iter().enumerate() {
            self.reserver(interligne);
            self.y += interligne;
            if i == 0 {
                self.texte(MARGE, &tete, Face::SansGras, taille, 0.0);
                self.texte(MARGE + retrait, l, Face::Sans, taille, 0.1);
            } else {
                self.texte(MARGE, l, Face::Sans, taille, 0.1);
            }
        }
    }

    fn puce(&mut self, texte: &str) {
        let taille = 9.8;
        let interligne = taille * 1.32;
        let lignes = couper(self.p, Face::Sans, taille, texte, LARGEUR - RETRAIT_PUCE, 0.0);
        self.reserver(interligne * lignes.len().min(2) as f32);
        for (i, l) in lignes.iter().enumerate() {
            self.ligne(MARGE + RETRAIT_PUCE, l, Face::Sans, taille, 0.1, interligne);
            if i == 0 {
                self.texte(MARGE + 1.2 * MM, "•", Face::Sans, taille, 0.1);
            }
        }
    }

    fn section(&mut self, titre: &str) {
        self.reserver(64.0);
        self.y += 22.0;
        self.texte(MARGE, &titre.to_uppercase(), Face::SansGras, 11.5, 0.0);
        let y = self.y + 4.5;
        self.pages.last_mut().expect("une page au moins").push(Dessin::Filet {
            x1: MARGE,
            y1: y,
            x2: PAGE_L - MARGE,
            y2: y,
            ep: 0.6,
            gris: 0.45,
        });
        self.y += 4.0;
    }
}

/// Le PDF et son nombre de pages.
pub fn pdf(aujourdhui: NaiveDate, coordonnees: &Coordonnees) -> Result<(Vec<u8>, usize), String> {
    let polices = Polices::charger()?;
    let mut c = Compo::new(&polices);

    // En-tête : identité, métier, contact.
    c.y = HAUT + 14.0;
    c.texte(MARGE, NOM_CV, Face::SansGras, 20.0, 0.0);
    c.ligne(MARGE, METIER, Face::Sans, 12.0, 0.15, 19.0);
    c.ligne(MARGE, &ligne_coordonnees(coordonnees), Face::Sans, 9.8, 0.1, 17.0);
    c.ligne(MARGE, &ats(&format!("LinkedIn : {LINKEDIN}")), Face::Sans, 9.8, 0.1, 13.0);
    c.ligne(
        MARGE,
        &ats(&format!("Version animée de ce CV : {ADRESSE_ANIMEE}{CHEMIN}")),
        Face::Sans,
        9.8,
        0.1,
        13.0,
    );

    c.section("Expérience professionnelle");
    for (n, poste) in POSTES.iter().enumerate() {
        // Avance jusqu'à la ligne de base de l'intitulé : sa hauteur, plus l'air
        // qui sépare deux postes.
        c.reserver(70.0);
        c.y += if n == 0 { 17.0 } else { 23.0 };
        let titre = ats(poste.intitule);
        for (i, l) in couper(&polices, Face::SansGras, 10.8, &titre, LARGEUR, 0.0).iter().enumerate() {
            if i > 0 {
                c.y += 13.5;
            }
            c.texte(MARGE, l, Face::SansGras, 10.8, 0.0);
        }
        let mut employeur = vec![poste.employeur.to_string()];
        employeur.extend(poste.details.iter().map(|d| ats(d)));
        c.paragraphe(MARGE, LARGEUR, &employeur.join(" | "), Face::Sans, 10.0, 0.1);
        let dates = match poste.periode {
            Periode::Depuis { annee, mois } => format!(
                "{} {annee} – aujourd\u{2019}hui ({})",
                majuscule_initiale(nom_du_mois(mois)),
                duree_lisible(mois_ecoules(annee, mois, aujourdhui)),
            ),
            Periode::Duree(d) => format!("{} ({})", poste.annee, ats(d)),
            Periode::Aucune => poste.annee.to_string(),
        };
        c.ligne(MARGE, &dates, Face::Sans, 9.6, 0.35, 12.5);
        c.y += 2.0;
        for b in poste.blocs {
            if let Some(t) = b.titre {
                c.reserver(30.0);
                c.y += 3.0;
                c.ligne(MARGE, &ats(t), Face::SansGras, 9.8, 0.15, 12.5);
            }
            if let Some(i) = b.intro {
                c.paragraphe(MARGE, LARGEUR, &ats(i), Face::Sans, 9.8, 0.25);
            }
            for p in b.puces {
                c.puce(&ats(p));
            }
        }
    }

    // Formation : du plus récent au plus ancien, l'ordre qu'attend un ATS.
    c.section("Formation");
    for (n, d) in DIPLOMES.iter().rev().enumerate() {
        c.reserver(34.0);
        c.y += if n == 0 { 4.0 } else { 6.0 };
        let titre = match d.precision {
            Some(p) => format!("{} – {} ({p})", d.annee, d.intitule),
            None => format!("{} – {}", d.annee, d.intitule),
        };
        c.paragraphe(MARGE, LARGEUR, &ats(&titre), Face::SansGras, 10.2, 0.0);
        let mut suite = vec![ats(d.ecole)];
        suite.extend(d.mention.map(ats));
        c.paragraphe(MARGE, LARGEUR, &suite.join(", "), Face::Sans, 9.8, 0.1);
    }

    c.section("Compétences");
    c.y += 2.0;
    for &(_, titre, etiquettes) in COMPETENCES {
        let liste: Vec<String> = etiquettes.iter().map(|e| ats(e)).collect();
        c.etiquette(&ats(&format!("{titre} :")), &liste.join(", "), 9.8);
        c.y += 2.0;
    }

    c.section("Centres d’intérêt");
    c.y += 2.0;
    for i in INTERETS {
        let texte = match i.precision {
            Some(p) => format!("{} ({})", i.titre, p),
            None => i.titre.to_string(),
        };
        c.puce(&ats(&texte));
    }

    rendre(&c.pages, &format!("{NOM_CV} — CV"), &polices)
}

/// Le PDF du jour, gardé en mémoire : on ne le recompose qu'au changement de
/// date. Le verrou évite deux compositions simultanées.
pub fn pdf_du_jour(aujourdhui: NaiveDate) -> Result<Bytes, String> {
    static CACHE: Mutex<Option<(NaiveDate, Bytes)>> = Mutex::new(None);
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((jour, octets)) = cache.as_ref() {
        if *jour == aujourdhui {
            return Ok(octets.clone());
        }
    }
    let (octets, _) = pdf(aujourdhui, &Coordonnees::depuis_env())?;
    let octets = Bytes::from(octets);
    *cache = Some((aujourdhui, octets.clone()));
    Ok(octets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_ats_bien_forme_et_court() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
        let coordonnees = Coordonnees {
            email: Some("prenom.nom@exemple.fr".into()),
            telephone: Some("0600000000".into()),
        };
        for c in [Coordonnees::default(), coordonnees] {
            let (octets, pages) = pdf(date, &c).unwrap();
            assert!(octets.starts_with(b"%PDF-"));
            assert!((1..=2).contains(&pages), "{pages} pages");
        }
    }

    #[test]
    fn coordonnees() {
        assert_eq!(telephone_lisible("0600000000"), "06\u{A0}00\u{A0}00\u{A0}00\u{A0}00");
        assert_eq!(telephone_lisible("06 00 00 00 00"), "06\u{A0}00\u{A0}00\u{A0}00\u{A0}00");
        assert_eq!(telephone_lisible("+41 22 000 00 00"), "+41 22 000 00 00");
        assert_eq!(ligne_coordonnees(&Coordonnees::default()), "Grand Est");
        assert_eq!(telephone_international("06 00 00 00 00"), "+33600000000");
        assert_eq!(telephone_international("+41 22 000 00 00"), "+41220000000");
        let c = Coordonnees { email: Some("a@b.fr".into()), telephone: Some("0600000000".into()) };
        assert_eq!(ligne_coordonnees(&c), "Grand Est | a@b.fr | 06\u{A0}00\u{A0}00\u{A0}00\u{A0}00");
    }

    #[test]
    fn texte_pour_ats() {
        assert_eq!(ats("Excel à Silæ"), "Excel à Silae");
        assert_eq!(ats("(Python → Excel)"), "(Python vers Excel)");
        assert_eq!(ats("Claude : niveau"), "Claude\u{A0}: niveau");
        assert_eq!(ats("d'Excel"), "d\u{2019}Excel");
    }

    #[test]
    fn coupe_sans_separer_l_insecable() {
        let p = Polices::charger().unwrap();
        let lignes = couper(&p, Face::Sans, 10.0, "un deux\u{A0}trois quatre", 40.0, 0.0);
        assert!(lignes.iter().any(|l| l.contains("deux\u{A0}trois")));
        assert!(lignes.iter().all(|l| !l.starts_with(' ')));
    }

    #[test]
    fn aucune_coordonnee_en_dur_dans_le_code() {
        for source in [include_str!("cv.rs"), include_str!("cv_ats.rs")] {
            let sans_tests = source.split("#[cfg(test)]").next().unwrap();
            assert!(!sans_tests.contains("@proton"), "e-mail en dur");
            let longue_suite = sans_tests.as_bytes().windows(10).any(|w| w.iter().all(u8::is_ascii_digit) && w[0] == b'0');
            assert!(!longue_suite, "numéro de téléphone en dur");
        }
    }

    #[test]
    fn adresse_du_pdf_sous_celle_de_la_page() {
        assert!(super::super::cv::PDF_ATS.starts_with(CHEMIN));
    }
}

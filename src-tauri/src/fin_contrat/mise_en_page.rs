//! Composition des documents de fin de contrat : des blocs simples (titres,
//! paragraphes justifiés, mentions, tableaux de montants, signatures) posés sur
//! des pages A4. Chaque document commence sur une page neuve ; chaque page
//! reçoit en FOND un filigrane « SPÉCIMEN » gris clair.
//!
//! Le filigrane passe ici DERRIÈRE le texte, contrairement au bulletin de paie :
//! ces documents n'ont aucun aplat qui pourrait le manger, il n'y a donc pas de
//! raison de le poser par-dessus. Il est tracé en premier sur chaque page —
//! l'ordre de la liste fait l'empilement.

use crate::pdf::police::{Face, Polices};
use crate::pdf::rendu::{Dessin, MM, PAGE_H, PAGE_L};

const MARGE_G: f32 = 22.0 * MM;
const MARGE_D: f32 = 22.0 * MM;
const MARGE_H: f32 = 18.0 * MM;
const MARGE_B: f32 = 18.0 * MM;
const COL: f32 = PAGE_L - MARGE_G - MARGE_D;
const COL_LBL: f32 = 42.0 * MM;
const COL_MONTANT: f32 = 34.0 * MM;

const T_CORPS: f32 = 9.5;
const T_TITRE: f32 = 15.0;
const T_INTER: f32 = 11.0;
const T_NOTE: f32 = 8.0;
const T_PIED: f32 = 7.5;
const NOIR: f32 = 0.0;
const GRIS: f32 = 0.42;

pub const FILIGRANE: &str = "SPÉCIMEN";
const T_FILIGRANE: f32 = 96.0;
const ANGLE_FILIGRANE: f32 = 52.0;
/// Gris clair, opaque : il est derrière, le texte reste lisible par-dessus.
const GRIS_FILIGRANE: f32 = 0.88;

#[derive(Debug, Clone)]
pub enum Bloc {
    Titre(String),
    /// Ligne centrée, petite, grise, sous le titre.
    SousTitre(String),
    /// Lignes au fer à gauche (en-tête de l'employeur), la première en gras.
    EnTete(Vec<String>),
    Intertitre(String),
    Para(String),
    /// Paragraphe précédé d'un tiret, en retrait.
    Puce(String),
    Note(String),
    Mentions(Vec<(String, String)>),
    /// Libellé et montant ; la ligne de total, s'il y en a une, en gras.
    Tableau { lignes: Vec<(String, String)>, total: Option<(String, String)> },
    /// « Fait à …, le … » puis deux colonnes de signature, côte à côte ; le tout
    /// tient sur une même page (jamais une signature orpheline en tête de page).
    Signatures { lieu: Option<String>, gauche: Vec<String>, droite: Vec<String> },
    Espace(f32),
}

pub struct Document {
    /// Repris au pied de chaque page.
    pub nom: String,
    pub blocs: Vec<Bloc>,
}

struct Compo<'a> {
    p: &'a Polices,
    pages: Vec<Vec<Dessin>>,
    y: f32,
}

impl<'a> Compo<'a> {
    fn page_neuve(&mut self) {
        self.pages.push(Vec::new());
        self.y = MARGE_H;
    }

    fn besoin(&mut self, h: f32) {
        if self.y + h > PAGE_H - MARGE_B {
            self.page_neuve();
        }
    }

    fn ecrire(&mut self, x: f32, y: f32, texte: &str, face: Face, taille: f32, gris: f32) {
        self.pages.last_mut().expect("une page").push(Dessin::Texte {
            x,
            y,
            texte: texte.to_string(),
            face,
            taille,
            gris,
        });
    }

    fn filet(&mut self, x1: f32, x2: f32, y: f32, ep: f32) {
        self.pages.last_mut().expect("une page").push(Dessin::Filet { x1, y1: y, x2, y2: y, ep, gris: 0.6 });
    }

    /// Découpe gloutonne en lignes de `largeur` au plus.
    fn lignes(&self, texte: &str, face: Face, taille: f32, largeur: f32) -> Vec<String> {
        let mut out = Vec::new();
        let mut cur = String::new();
        // Coupure sur l'espace ordinaire SEULEMENT : l'espace insécable des
        // milliers (« 24 968,70 € ») ne doit jamais finir une ligne.
        for mot in texte.split([' ', '\n']).filter(|m| !m.is_empty()) {
            let essai = if cur.is_empty() { mot.to_string() } else { format!("{cur} {mot}") };
            if !cur.is_empty() && self.p.largeur(face, &essai, taille) > largeur {
                out.push(std::mem::replace(&mut cur, mot.to_string()));
            } else {
                cur = essai;
            }
        }
        if !cur.is_empty() {
            out.push(cur);
        }
        out
    }

    /// Paragraphe justifié (sauf la dernière ligne) à partir de `x`.
    fn paragraphe(&mut self, texte: &str, x: f32, largeur: f32, face: Face, taille: f32, gris: f32) {
        let lignes = self.lignes(texte, face, taille, largeur);
        let inter = taille * 1.42;
        // Un paragraphe court ne se coupe pas : il passe en entier à la page.
        if lignes.len() <= 6 {
            self.besoin(inter * lignes.len() as f32);
        }
        let espace = self.p.largeur(face, " ", taille);
        let n = lignes.len();
        for (i, l) in lignes.into_iter().enumerate() {
            self.besoin(inter);
            self.y += inter;
            let y = self.y;
            let mots: Vec<&str> = l.split(' ').collect();
            let large: f32 = mots.iter().map(|m| self.p.largeur(face, m, taille)).sum::<f32>()
                + espace * (mots.len().saturating_sub(1)) as f32;
            let sup = if i + 1 < n && mots.len() > 1 {
                let s = (largeur - large) / (mots.len() - 1) as f32;
                if s > espace * 1.8 { 0.0 } else { s }
            } else {
                0.0
            };
            let mut cx = x;
            for m in mots {
                self.ecrire(cx, y, m, face, taille, gris);
                cx += self.p.largeur(face, m, taille) + espace + sup;
            }
        }
    }

    fn bloc(&mut self, b: &Bloc) {
        match b {
            Bloc::Titre(t) => {
                self.besoin(T_TITRE * 3.0);
                self.y += T_TITRE * 1.6;
                let l = self.p.largeur(Face::Gras, t, T_TITRE);
                let y = self.y;
                self.ecrire(MARGE_G + (COL - l) / 2.0, y, t, Face::Gras, T_TITRE, NOIR);
                self.y += 4.0;
            }
            Bloc::SousTitre(t) => {
                for l in self.lignes(t, Face::Italique, T_NOTE + 1.0, COL) {
                    self.y += (T_NOTE + 1.0) * 1.4;
                    let large = self.p.largeur(Face::Italique, &l, T_NOTE + 1.0);
                    let y = self.y;
                    self.ecrire(MARGE_G + (COL - large) / 2.0, y, &l, Face::Italique, T_NOTE + 1.0, GRIS);
                }
                self.y += 8.0;
            }
            Bloc::EnTete(lignes) => {
                for (i, l) in lignes.iter().enumerate() {
                    let (face, t) = if i == 0 { (Face::Gras, T_CORPS + 1.0) } else { (Face::Regulier, T_CORPS - 1.0) };
                    self.y += t * 1.35;
                    let y = self.y;
                    self.ecrire(MARGE_G, y, l, face, t, NOIR);
                }
                self.y += 6.0;
            }
            Bloc::Intertitre(t) => {
                self.besoin(T_INTER * 4.0);
                self.y += T_INTER * 1.9;
                let y = self.y;
                self.ecrire(MARGE_G, y, t, Face::Gras, T_INTER, NOIR);
                self.filet(MARGE_G, MARGE_G + COL, y + 3.0, 0.5);
                self.y += 2.0;
            }
            Bloc::Para(t) => {
                self.paragraphe(t, MARGE_G, COL, Face::Regulier, T_CORPS, NOIR);
                self.y += T_CORPS * 0.6;
            }
            Bloc::Puce(t) => {
                self.besoin(T_CORPS * 1.42);
                let y0 = self.y + T_CORPS * 1.42;
                self.ecrire(MARGE_G + 2.0 * MM, y0, "–", Face::Regulier, T_CORPS, NOIR);
                self.paragraphe(t, MARGE_G + 6.0 * MM, COL - 6.0 * MM, Face::Regulier, T_CORPS, NOIR);
                self.y += T_CORPS * 0.3;
            }
            Bloc::Note(t) => {
                self.paragraphe(t, MARGE_G, COL, Face::Italique, T_NOTE, GRIS);
                self.y += T_NOTE * 0.5;
            }
            Bloc::Mentions(m) => {
                for (l, v) in m {
                    let lignes = self.lignes(v, Face::Gras, T_CORPS, COL - COL_LBL);
                    self.besoin(T_CORPS * 1.42 * lignes.len() as f32);
                    for (i, ligne) in lignes.iter().enumerate() {
                        self.y += T_CORPS * 1.42;
                        let y = self.y;
                        if i == 0 {
                            self.ecrire(MARGE_G, y, l, Face::Regulier, T_CORPS, GRIS);
                        }
                        self.ecrire(MARGE_G + COL_LBL, y, ligne, Face::Gras, T_CORPS, NOIR);
                    }
                }
                self.y += 6.0;
            }
            Bloc::Tableau { lignes, total } => {
                let larg_lbl = COL - COL_MONTANT - 4.0 * MM;
                let rang = |c: &mut Self, l: &str, v: &str, face: Face| {
                    let ls = c.lignes(l, face, T_CORPS, larg_lbl);
                    let h = T_CORPS * 1.42 * ls.len() as f32 + 5.0;
                    c.besoin(h);
                    for (i, ligne) in ls.iter().enumerate() {
                        c.y += T_CORPS * 1.42;
                        let y = c.y;
                        c.ecrire(MARGE_G + 1.5 * MM, y, ligne, face, T_CORPS, NOIR);
                        if i == 0 {
                            let lv = c.p.largeur(face, v, T_CORPS);
                            c.ecrire(MARGE_G + COL - 1.5 * MM - lv, y, v, face, T_CORPS, NOIR);
                        }
                    }
                    c.y += 5.0;
                    let yf = c.y - 1.5;
                    c.filet(MARGE_G, MARGE_G + COL, yf, 0.3);
                };
                self.besoin(T_CORPS * 3.0);
                let y0 = self.y + 1.0;
                self.filet(MARGE_G, MARGE_G + COL, y0, 0.6);
                self.y += 1.0;
                for (l, v) in lignes {
                    rang(self, l, v, Face::Regulier);
                }
                if let Some((l, v)) = total {
                    let y = self.y - 1.5;
                    self.filet(MARGE_G, MARGE_G + COL, y, 0.9);
                    rang(self, l, v, Face::Gras);
                }
                self.y += 6.0;
            }
            Bloc::Signatures { lieu, gauche, droite } => {
                let h = T_CORPS * 1.42 * (gauche.len().max(droite.len()) as f32 + 2.0) + 14.0 * MM;
                self.besoin(h);
                let depart = self.y;
                if let Some(l) = lieu {
                    self.paragraphe(l, MARGE_G, COL, Face::Regulier, T_CORPS, NOIR);
                }
                let h = h - (self.y - depart);
                let y0 = self.y + 10.0;
                let demi = COL / 2.0;
                for (col, lignes) in [(0.0, gauche), (demi + 4.0 * MM, droite)] {
                    let mut y = y0;
                    for (i, l) in lignes.iter().enumerate() {
                        let face = if i == 0 { Face::Gras } else { Face::Italique };
                        let t = if i == 0 { T_CORPS } else { T_NOTE + 0.5 };
                        for ligne in self.lignes(l, face, t, demi - 6.0 * MM) {
                            y += t * 1.42;
                            self.ecrire(MARGE_G + col, y, &ligne, face, t, if i == 0 { NOIR } else { GRIS });
                        }
                    }
                }
                self.y = y0 + h;
            }
            Bloc::Espace(h) => self.y += h,
        }
    }
}

pub fn composer(docs: &[Document], p: &Polices) -> Vec<Vec<Dessin>> {
    let mut c = Compo { p, pages: Vec::new(), y: MARGE_H };
    let mut bornes = Vec::new(); // (première page, nombre de pages, nom)
    for d in docs {
        let premiere = c.pages.len();
        c.page_neuve();
        for b in &d.blocs {
            c.bloc(b);
        }
        bornes.push((premiere, c.pages.len() - premiere, d.nom.clone()));
    }

    // Filigrane EN FOND (inséré en tête de page) et pied de page.
    let large = p.largeur(Face::SansGras, FILIGRANE, T_FILIGRANE);
    let rad = ANGLE_FILIGRANE.to_radians();
    for (premiere, n, nom) in bornes {
        for i in 0..n {
            let page = &mut c.pages[premiere + i];
            page.insert(
                0,
                Dessin::Filigrane {
                    x: PAGE_L / 2.0 - large / 2.0 * rad.cos(),
                    y: PAGE_H / 2.0 + large / 2.0 * rad.sin(),
                    texte: FILIGRANE.into(),
                    face: Face::SansGras,
                    taille: T_FILIGRANE,
                    angle: ANGLE_FILIGRANE,
                    gris: GRIS_FILIGRANE,
                    alpha: 1.0,
                },
            );
            let pied = if n > 1 {
                format!("{nom} — document SPÉCIMEN produit par Xenna Paie — page {} / {n}", i + 1)
            } else {
                format!("{nom} — document SPÉCIMEN produit par Xenna Paie")
            };
            let l = p.largeur(Face::Italique, &pied, T_PIED);
            page.push(Dessin::Texte {
                x: MARGE_G + (COL - l) / 2.0,
                y: PAGE_H - 12.0 * MM,
                texte: pied,
                face: Face::Italique,
                taille: T_PIED,
                gris: GRIS,
            });
        }
    }
    c.pages
}

/// Exposé pour les tests : la colonne de texte.
pub fn colonne() -> (f32, f32) {
    (MARGE_G, MARGE_G + COL)
}

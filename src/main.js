import { trStatic, CAT_DICT, trCat, COUNTRY_DICT } from './lang.js';
import { renderDsnPanel } from './dsn.js';
import { poserGlossaire, activerGlossaire } from './glossaire.js';
import { tx, enClair } from './textes.js';
import { composerBulletinPdf, modeleApplicable, nomFichierBulletin, montantNetSocial, regrouperCotisations } from './bulletin_pdf.js';
import { demarrerLiens, delierDans, suspendreLiens } from './liens_loi.js';
import pkg from '../package.json';
import { amphInit, amphQuitter, amphVeille } from './amphipoolis.js';
import { potiInit, POSTE_CADRE } from './potiidee.js';
import { aargoInit } from './aargo.js';

// ── Couche API : Tauri invoke en desktop, HTTP POST en web ───────────────────
//
// Architecture duale : la même UI tourne à la fois dans l'app Tauri (desktop)
// et dans le serveur Axum (Railway/web).
//
// Détection Tauri v1 vs v2 :
//   - Tauri v1 injectait window.__TAURI__
//   - Tauri v2 injecte window.__TAURI_INTERNALS__ (window.__TAURI__ n'existe plus)
//   → toujours tester __TAURI_INTERNALS__ en v2, sinon on tombe dans la branche
//     web et fetch() appelle Vite qui répond 404 → body vide → erreur muette "".
//
// Nommage des arguments : Tauri convertit snake_case Rust → camelCase JS.
//   ex. date_paie (Rust) → datePaie (JS)
//       salaire_brut (Rust) → salaireBrut (JS)
async function api(command, args = {}) {
  if (window.__TAURI_INTERNALS__) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke(command, args);
  }
  const r = await fetch(`/api/${command}`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(args),
  });
  if (!r.ok) throw await r.text();
  return r.json();
}

// ── Sérialisation d'erreur ───────────────────────────────────────────────────
// Tauri v2 peut rejeter une Promise avec :
//   - une string  → erreur Rust propagée normalement (e.g. "Date invalide : …")
//   - une string vide ""  → panic Rust intercepté sans message (e.g. état non géré)
//   - un objet    → erreur interne Tauri (désérialisation d'args, commande inconnue…)
//   - null/undefined → cas rare, erreur silencieuse complète
// String(objet) donnerait "[object Object]" — on utilise JSON.stringify à la place.
function errToStr(e) {
  if (e === null || e === undefined) {
    return "(erreur nulle — redémarre l'app ou ouvre DevTools Ctrl+Shift+I)";
  }
  if (typeof e === "string") {
    // Chaîne vide = panic Rust sans message ou erreur interne Tauri muette
    return e || "(erreur muette — ouvre DevTools Ctrl+Shift+I et consulte la Console)";
  }
  if (e instanceof Error) {
    return e.message || e.toString();
  }
  // Objet Tauri interne : on sérialise en JSON pour voir la structure complète
  try { return JSON.stringify(e, null, 2); } catch { return String(e); }
}

// ── Ouverture URL externe (Tauri shell ou window.open en web) ────────────────
window.openExternal = async function(url) {
  if (window.__TAURI__) {
    const { open } = await import('@tauri-apps/plugin-shell');
    await open(url);
  } else {
    window.open(url, '_blank', 'noopener');
  }
};

// ── Aperçu d'un PDF dans un nouvel onglet ────────────────────────────────────
// Règle : RIEN ne se télécharge sans un geste explicite de l'utilisateur. Un PDF
// engendré (bulletin, contrat) s'ouvre dans un onglet d'aperçu, surmonté d'un
// bouton « Télécharger » qui porte le bon nom de fichier ; c'est l'utilisateur
// qui décide de l'enregistrer.
//
// L'onglet s'ouvre AU CLIC, avant le moindre await : ouvert après la réponse du
// serveur, le navigateur le prendrait pour un popup et le bloquerait. Il n'est
// pas ouvert en noopener, puisqu'on doit y écrire ; le lien est coupé ensuite.
function ouvrirOngletApercu() {
  const fen = window.open('', '_blank');
  if (fen) {
    fen.document.title = 'Composition du PDF…';
    fen.document.body.textContent = 'Composition du PDF en cours…';
  }
  return fen;
}

function pdfOctets(base64) {
  const bin = atob(base64);
  const u8  = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) u8[i] = bin.charCodeAt(i);
  return u8;
}

function afficherApercuPdf(fen, u8, nom) {
  // Le blob naît DANS l'onglet d'aperçu : son adresse vit aussi longtemps que
  // lui, et « Télécharger » marche encore si l'onglet d'origine a été fermé.
  const url = fen.URL.createObjectURL(new fen.Blob([u8], { type: 'application/pdf' }));
  const d = fen.document;
  d.title = nom;
  const style = d.createElement('style');
  style.textContent = `
    html, body { margin: 0; height: 100%; background: #1d1d1d; }
    body { display: flex; flex-direction: column; font: 14px system-ui, sans-serif; color: #eee; }
    .barre { display: flex; align-items: center; gap: 16px; padding: 8px 14px; background: #2a2a2a; border-bottom: 1px solid #000; }
    .nom { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .dl { padding: 7px 16px; background: #eee; color: #111; text-decoration: none; font-weight: 600; border-radius: 3px; }
    .dl:hover { background: #fff; }
    iframe { flex: 1; width: 100%; border: 0; background: #525659; }`;
  const barre = d.createElement('div');
  barre.className = 'barre';
  const libelle = d.createElement('span');
  libelle.className = 'nom';
  libelle.textContent = 'Aperçu — ' + nom;
  const dl = d.createElement('a');
  dl.className = 'dl';
  dl.href = url;
  dl.download = nom;
  dl.textContent = '⇩ Télécharger';
  barre.append(libelle, dl);
  const cadre = d.createElement('iframe');
  cadre.src = url;
  cadre.title = nom;
  d.head.replaceChildren(style);
  d.body.replaceChildren(barre, cadre);
  fen.opener = null;
}

// Onglet bloqué (bloqueur de popups, ou appli de bureau qui n'ouvre pas de
// fenêtre) : on ne télécharge pas pour autant. Un lien s'ajoute au message
// d'état, et c'est encore à l'utilisateur de cliquer. L'adresse précédente est
// libérée à la génération suivante : un seul PDF de secours en mémoire.
let _pdfUrlSecours = null;
function lienPdfSecours(el, u8, nom) {
  if (!el) return;
  if (_pdfUrlSecours) URL.revokeObjectURL(_pdfUrlSecours);
  _pdfUrlSecours = URL.createObjectURL(new Blob([u8], { type: 'application/pdf' }));
  const a = document.createElement('a');
  a.href = _pdfUrlSecours;
  a.download = nom;
  a.textContent = 'télécharger le PDF';
  el.append(a);
}

// ── État global ──────────────────────────────────────────────────────────────
let lastBulletin = null;
// Paramètres figés au dernier CALCULER — voir « Paramètres appliqués ».
const PARAMS_DEFAUT = { statut: 'non_cadre', etp: 100, hMois: 151.67, effectif: '10', ccn: '', ccnClasse: '', anciennete: 1, tauxPas: null, tauxAt: null, tauxVm: null, mutuelle: null, prevoyance: null, pasZone: 'metropole', contratCourt: false, caisseCp: false, cdd: null, hsStruct: null };
let _params = { ...PARAMS_DEFAUT };
let _etpPrev = 100; // ETP de référence pour le recalcul brut proportionnel

function _fmLastDay(year, month) {           // month 1-indexed
  return new Date(Date.UTC(year, month, 0)); // day=0 → dernier jour du mois précédent
}
const _now   = new Date();
const _year  = _now.getFullYear();
const _month = _now.getMonth() + 1;           // 1-indexed

const DATE_MIN   = '2015-01-01';
const DATE_TODAY = _fmLastDay(_year, _month).toISOString().slice(0, 10);
const _nextYear  = _month === 12 ? _year + 1 : _year;
const _nextMonth = _month === 12 ? 1 : _month + 1;
const DATE_MAX   = _fmLastDay(_nextYear, _nextMonth).toISOString().slice(0, 10);
const TODAY      = DATE_TODAY;  // alias rétrocompatible

// ── Pays et régimes : la seule déclaration côté front ────────────────────────
// `id` : suffixe des cases à cocher (d-<id>, m-<id>) et clé des liens partagés ;
// `back` : valeur de `pays` attendue par le moteur (enum Pays, snake_case) ;
// `nom` : libellé (veille, Chakrram) ; `devise` : devise de saisie quand ce
// n'est pas l'euro (src-tauri/src/change.rs convertit) ; `extra` : masqué
// derrière « + autres pays » (seuls les frontaliers et l'Angleterre sont
// visibles d'emblée). Ajouter un pays côté front, c'est ajouter une ligne ici,
// plus ses cases dans index.html.
const PAYS = [
  { id: 'france',          back: 'france',            nom: '🇫🇷 France' },
  { id: 'suisse',          back: 'suisse',            nom: '🇨🇭 Suisse',            devise: 'CHF' },
  { id: 'luxembourg',      back: 'luxembourg',        nom: '🇱🇺 Luxembourg' },
  { id: 'fpt',             back: 'fonction_publique', nom: '🇫🇷 Fonction publique territoriale' },
  { id: 'italie',          back: 'italia',            nom: '🇮🇹 Italie' },
  { id: 'espagne',         back: 'espagne',           nom: '🇪🇸 Espagne' },
  { id: 'portugal',        back: 'portugal',          nom: '🇵🇹 Portugal',          extra: true },
  { id: 'belgique',        back: 'belgique',          nom: '🇧🇪 Belgique' },
  { id: 'allemagne',       back: 'allemagne',         nom: '🇩🇪 Allemagne' },
  { id: 'canada',          back: 'canada',            nom: '🇨🇦 Canada (Ontario)',  devise: 'CAD', extra: true },
  { id: 'quebec',          back: 'quebec',            nom: '🇨🇦 Québec',            devise: 'CAD', extra: true },
  { id: 'angleterre',      back: 'angleterre',        nom: '🇬🇧 Angleterre',        devise: 'GBP' },
  { id: 'japon',           back: 'japon',             nom: '🇯🇵 Japon',             devise: 'JPY', extra: true },
  { id: 'chine',           back: 'chine',             nom: '🇨🇳 Chine',             devise: 'CNY', extra: true },
  { id: 'paysbas',         back: 'pays_bas',          nom: '🇳🇱 Pays-Bas',          extra: true },
  { id: 'australie',       back: 'australie',         nom: '🇦🇺 Australie',         devise: 'AUD', extra: true },
  { id: 'nouvellezelande', back: 'nouvelle_zelande',  nom: '🇳🇿 Nouvelle-Zélande',  devise: 'NZD', extra: true },
  { id: 'pologne',         back: 'pologne',           nom: '🇵🇱 Pologne',           devise: 'PLN', extra: true },
  { id: 'coree',           back: 'coree_du_sud',      nom: '🇰🇷 Corée du Sud',      devise: 'KRW', extra: true },
  { id: 'andorre',         back: 'andorre',           nom: '🇦🇩 Andorre' },
  { id: 'monaco',          back: 'monaco',            nom: '🇲🇨 Monaco' },
  { id: 'danemark',        back: 'danemark',          nom: '🇩🇰 Danemark',          devise: 'DKK', extra: true },
  { id: 'finlande',        back: 'finlande',          nom: '🇫🇮 Finlande',          extra: true },
  { id: 'suede',           back: 'suede',             nom: '🇸🇪 Suède',             devise: 'SEK', extra: true },
  { id: 'estonie',         back: 'estonie',           nom: '🇪🇪 Estonie',           extra: true },
  { id: 'lettonie',        back: 'lettonie',          nom: '🇱🇻 Lettonie',          extra: true },
  { id: 'lituanie',        back: 'lituanie',          nom: '🇱🇹 Lituanie',          extra: true },
  { id: 'autriche',        back: 'autriche',          nom: '🇦🇹 Autriche',          extra: true },
  { id: 'tchequie',        back: 'tchequie',          nom: '🇨🇿 Tchéquie',          devise: 'CZK', extra: true },
  { id: 'slovaquie',       back: 'slovaquie',         nom: '🇸🇰 Slovaquie',         extra: true },
  { id: 'hongrie',         back: 'hongrie',           nom: '🇭🇺 Hongrie',           devise: 'HUF', extra: true },
  { id: 'slovenie',        back: 'slovenie',          nom: '🇸🇮 Slovénie',          extra: true },
  { id: 'grece',           back: 'grece',             nom: '🇬🇷 Grèce',             extra: true },
  { id: 'chypre',          back: 'chypre',            nom: '🇨🇾 Chypre',            extra: true },
  { id: 'malte',           back: 'malte',             nom: '🇲🇹 Malte',             extra: true },
  { id: 'croatie',         back: 'croatie',           nom: '🇭🇷 Croatie',           extra: true },
  { id: 'irlande',         back: 'irlande',           nom: '🇮🇪 Irlande',           extra: true },
  { id: 'roumanie',        back: 'roumanie',          nom: '🇷🇴 Roumanie',          devise: 'RON', extra: true },
  // Bulgarie : lev pour une paie 2025, euro dès 2026 — cf. _deviseSaisie.
  { id: 'bulgarie',        back: 'bulgarie',          nom: '🇧🇬 Bulgarie',          extra: true },
  { id: 'etatsunis',       back: 'etats_unis',        nom: '🇺🇸 États-Unis',        devise: 'USD', extra: true },
  { id: 'mexique',         back: 'mexique',           nom: '🇲🇽 Mexique',           devise: 'MXN', extra: true },
  { id: 'bresil',          back: 'bresil',            nom: '🇧🇷 Brésil',            devise: 'BRL', extra: true },
  { id: 'emirats',         back: 'emirats',           nom: '🇦🇪 Émirats arabes unis', devise: 'AED', extra: true },
  { id: 'inde',            back: 'inde',              nom: '🇮🇳 Inde',              devise: 'INR', extra: true },
];
// Régimes de paie française (privé, fonction publique) : tout le reste est étranger.
const PAYS_FRANCAIS = ['france', 'fpt'];
// Tous les régimes cochables (suffixe des ids d-/m-) — relu aussi par le partage par lien.
const TOUS_PAYS  = PAYS.map(p => p.id);
const PAYS_EXTRA = PAYS.filter(p => p.extra).map(p => p.id);
// Bulletin d'un régime étranger (code du back) : ni PAS, ni droits, ni DSN.
const _estEtranger = b => !['france', 'fonction_publique'].includes(b?.salarie?.pays);
// Régime coché dans le formulaire bureau (« d ») ou mobile (« m ») ; France à défaut.
const _paysCoche = prefixe => PAYS.find(p => document.getElementById(`${prefixe}-${p.id}`)?.checked) || PAYS[0];

// Tague (classe pays-extra) les pays non frontaliers + les groupes Amérique/Asie/Océanie.
function _setupPaysExtra() {
  ['d', 'm'].forEach(p => {
    const panel = document.getElementById(`${p}-params`);
    if (!panel) return;
    PAYS_EXTRA.forEach(id => {
      const item = document.getElementById(`${p}-${id}`)?.closest('label.param-item');
      if (item) item.classList.add('pays-extra');
    });
    panel.querySelectorAll('.param-group-title').forEach(t => {
      if (['Amérique', 'Asie', 'Océanie'].includes(t.textContent.trim())) t.classList.add('pays-extra');
    });
  });
}

let _paysAllShown = false;
window.togglePaysExtra = function() {
  _paysAllShown = !_paysAllShown;
  ['d', 'm'].forEach(p => {
    document.getElementById(`${p}-params`)?.classList.toggle('pays-all', _paysAllShown);
    const lk = document.getElementById(`${p}-pays-more`);
    if (lk) lk.textContent = _paysAllShown ? '− masquer les autres pays' : '+ autres pays';
  });
};

document.addEventListener("DOMContentLoaded", () => {
  // Amphipoolis : un modérateur déjà connecté voit sa file d'attente dans le
  // titre de l'onglet, où qu'il soit sur le site.
  amphVeille();
  // Articles et textes cités → Légifrance (liens_loi.js). Tout contenu
  // affiché ensuite est lié à son insertion.
  demarrerLiens();
  ["d-date", "m-date"].forEach(id => {
    const el = document.getElementById(id);
    if (el) { el.value = DATE_TODAY; el.min = DATE_MIN; el.max = DATE_MAX; }
  });
  _setupPaysExtra();
  const yearEl = document.getElementById('a-annee');
  if (yearEl) {
    yearEl.max = String(_nextYear);
    if (parseInt(yearEl.value, 10) > _nextYear) yearEl.value = String(_nextYear);
  }
  document.addEventListener("keydown", e => { if (e.key === "Escape") closeFmModal(); });

  // Tirage unique à l'arrivée — héros + sexe initial (H : 49 %, F : 51 %)
  window._heroH = Math.random() < 0.015 ? { prenom: 'Jean-Noël', nom: 'Favari' } : _heroRandom(HEROS_H);
  window._heroF = _heroRandom(HEROS_F);

  // Amorce la mémoire par sexe avec le tirage au sort
  _noms.H = { prenom: window._heroH.prenom, nom: window._heroH.nom };
  _noms.F = { prenom: window._heroF.prenom, nom: window._heroF.nom };

  if (Math.random() < 0.51) {
    _genre = 'F';
    _applyNoms('F');
    _syncToggleUI('F');
  } else {
    _applyNoms('H');
    _syncToggleUI('H');
  }

  // « Soutenir le projet » ne figure au menu qu'une visite sur dix, tirée au
  // sort à chaque chargement : rappeler sans harceler.
  if (Math.random() < 0.1) document.getElementById('burger-mecenat')?.style.removeProperty('display');

  // Quand l'utilisateur tape manuellement, le toggle est désactivé
  ['d-prenom', 'm-prenom', 'd-nom', 'm-nom'].forEach(id => {
    document.getElementById(id)?.addEventListener('input', () => {
      const prefix = id.startsWith('d-') ? 'd' : 'm';
      _captureNoms(_genre, prefix);   // saisie permanente, mémorisée pour le sexe courant
      const prenom = (_noms[_genre].prenom || '').trim();
      const isLeeloo = prenom.toLowerCase() === 'leeloo';
      const bAdmin = document.getElementById('burger-admin');
      if (bAdmin) {
        bAdmin.style.display = isLeeloo ? '' : 'none';
        // URL admin encodée : un scraper qui greppe les chemins dans le
        // bundle ne la voit pas en clair (le préfixe vit dans admin/routes.rs).
        bAdmin.onclick = () => { window.location.href = atob('L2FyY2hpdmVzLWJhcmVtZS0xOTk3'); window.closeBurger(); };
      }
    });
  });

  // Détection automatique mobile / bureau — breakpoint identique au media query CSS
  const mq = window.matchMedia("(max-width: 680px)");
  const applyView = e => {
    const body = document.body;
    if (!body.classList.contains("is-annuel")     &&
        !body.classList.contains("is-apropos")    &&
        !body.classList.contains("is-gaabrielle") &&
        !body.classList.contains("is-hercule")    &&
        !body.classList.contains("is-quizz")      &&
        !body.classList.contains("is-ecart")      &&
        !body.classList.contains("is-amphipoolis") &&
        !body.classList.contains("is-mecenat"))
      setView(e.matches ? "mobile" : "desktop");
  };
  mq.addEventListener("change", applyView);
  applyView(mq);

  // Restaure les préférences d'accessibilité
  if (localStorage.getItem('xenna-hv')) {
    document.body.classList.add('hv-mode');
    document.getElementById('hv-switch')?.classList.add('on');
  }
  if (localStorage.getItem('xenna-zoom')) {
    document.body.classList.add('zoom-mode');
    document.getElementById('zoom-switch')?.classList.add('on');
    document.getElementById('a11y-magnifier')?.classList.add('active');
  }
  if (localStorage.getItem('xenna-dyslexia')) {
    document.body.classList.add('dyslexia-mode');
    document.getElementById('dyslexia-switch')?.classList.add('on');
  }

  if (localStorage.getItem('xenna-bw')) {
    document.body.classList.add('bw-mode');
    document.getElementById('bw-switch')?.classList.add('on');
    document.getElementById('a11y-bw-btn')?.classList.add('active');
  }
  if (localStorage.getItem('xenna-dactylo')) {
    _dactyloMode = true;
    document.getElementById('dactylo-switch')?.classList.add('on');
  }
  if (localStorage.getItem('xenna-minitel')) {
    document.body.classList.add('minitel-mode');
    document.getElementById('minitel-switch')?.classList.add('on');
  }

  // Animation wakeup des boutons flottants
  // La teinte part d'ici en style inline : aucune règle CSS de thème ne peut la
  // reprendre. C'est donc ici que le mode noir & blanc doit être respecté,
  // sinon huit couleurs saturées clignotent 3,5 s dans une page monochrome.
  const _wakeupColors = document.body.classList.contains('bw-mode')
    ? ['#000000']
    : ['#ff6b6b','#ffd93d','#6bcb77','#4d96ff','#ff922b','#cc5de8','#20c997','#f06595'];
  const _shuffled = [..._wakeupColors].sort(() => Math.random() - 0.5);
  document.querySelectorAll('.a11y-float-btn').forEach((btn, i) => {
    btn.style.setProperty('--wakeup-color', _shuffled[i % _shuffled.length]);
    btn.classList.add('wakeup');
    btn.addEventListener('animationend', () => btn.classList.remove('wakeup'), { once: true });
  });

  // Ferme le panel a11y au clic extérieur
  document.addEventListener('click', e => {
    if (!e.target.closest('#a11y-btn') && !e.target.closest('#a11y-panel')) {
      document.getElementById('a11y-panel')?.classList.remove('open');
      document.getElementById('a11y-btn')?.classList.remove('open');
    }
  });

  // Arrivée par un lien partagé (#pays=…&brut=…) : on rejoue la simulation.
  _remplirCasTypes();
  _restaurerDepuisLien();
});

// ── Bascule Brut / Net (paye inversée) ────────────────────────────────────────
// En mode « net », la valeur saisie est le NET souhaité AVANT impôt à la source ;
// le backend reconstitue le brut par dichotomie (netCible) et renvoie le bulletin
// complet calculé dessus.
let _modeSaisie = 'brut';   // 'brut' | 'net'
let _labelsSalaire = { brut: 'SALAIRE BRUT (€)', brutM: 'BRUT (€)' };

// Applique le libellé du champ salaire selon la devise (posée par onTogglePays)
// ET le mode de saisie (BRUT ↔ NET).
function _appliquerLabelSalaire() {
  const net  = _modeSaisie === 'net';
  const lab  = net ? _labelsSalaire.brut.replace('BRUT', 'NET')  : _labelsSalaire.brut;
  const labM = net ? _labelsSalaire.brutM.replace('BRUT', 'NET') : _labelsSalaire.brutM;
  const dBrut = document.getElementById('d-brut');
  if (dBrut) { const l = dBrut.closest('.field')?.querySelector('label'); if (l) l.textContent = lab; }
  const mBrut = document.getElementById('m-brut');
  if (mBrut) { const l = mBrut.closest('.field')?.querySelector('label'); if (l) l.textContent = labM; }
}

// Ligne « Brut reconstitué : X € » sous le champ (mode net uniquement).
function _afficherBrutReconstitue(bulletin) {
  ['d-brut-reconst', 'm-brut-reconst'].forEach(id => {
    const el = document.getElementById(id);
    if (!el) return;
    if (!bulletin || _modeSaisie !== 'net') { el.hidden = true; return; }
    const b = el.querySelector('b');
    // Brut de base trouvé par l'inversion (hors primes et heures supp.).
    const base = parseFloat(bulletin.salarie?.salaire_base) || parseFloat(bulletin.brut);
    if (b) b.textContent = `${base.toFixed(2)} ${bulletin.devise}`;
    el.hidden = false;
  });
}

function _syncBnUI() {
  const net = _modeSaisie === 'net';
  ['d-bn', 'm-bn'].forEach(id => {
    const el = document.getElementById(id);
    if (!el) return;
    el.classList.toggle('is-brut', !net);
    el.classList.toggle('is-net', net);
    el.setAttribute('aria-checked', net ? 'true' : 'false');
  });
  // Le seuil min (SMIC) du champ desktop n'a pas de sens pour une saisie de net.
  const dBrut = document.getElementById('d-brut');
  if (dBrut) {
    if (net) { dBrut.dataset.minBrut = dBrut.min || ''; dBrut.removeAttribute('min'); }
    else if (dBrut.dataset.minBrut) { dBrut.min = dBrut.dataset.minBrut; }
  }
  if (!net) _afficherBrutReconstitue(null);
  _appliquerLabelSalaire();
}

window.toggleBrutNet = function () {
  _modeSaisie = _modeSaisie === 'net' ? 'brut' : 'net';
  _syncBnUI();
};

// ── Accessibilité ────────────────────────────────────────────────────────────
// ── Traduction ────────────────────────────────────────────────────────────────
let _currentLang = 'fr';
const _tradCache  = {};     // { 'en': Map<original, translated> }
const _origTexts  = new Map(); // node → texte original
let _lastCalcReq  = null;   // dernière requête calculer_bulletin (pour re-calcul au changement de langue)

// Re-calcule le bulletin courant dans la langue demandée : les libellés et
// explications de cotisation sont traduits côté backend (crate::i18n) et
// reviennent déjà localisés. Sans bulletin affiché, no-op.
async function _recalcForLang(lang) {
  if (!_lastCalcReq || !lastBulletin) return;
  _lastCalcReq = { ..._lastCalcReq, lang };
  try {
    const b = await api("calculer_bulletin", _lastCalcReq);
    renderAll(_poserBulletin(b));
  } catch (e) {
    console.error('[recalc langue] échec :', e);
  }
}

function _getTranslatableNodes() {
  // .trad-skip + classes dédiées au contenu cotisation fourni (déjà traduit)
  // par le backend : on ne les repasse PAS par MyMemory, sinon double traduction
  // qui massacre le texte juridique. Voir crate::i18n côté Rust.
  const SKIP = 'script,style,input,select,textarea,.mob-val,.sb-val,.fm-val,.a11y-float,.trad-panel,#a11y-panel'
    + ',.trad-skip,.expl-txt,.expl-ref,.mob-exp-txt,.mob-exp-loi,.mob-cot-lbl,.fm-fillon,.fm-chiffres,#fm-title';
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT, {
    acceptNode(n) {
      const t = n.textContent.trim();
      if (!t || t.length < 2) return NodeFilter.FILTER_REJECT;
      if (/^[\d\s,.\-+%€×\/:()[\]]+$/.test(t)) return NodeFilter.FILTER_REJECT;
      if (n.parentElement?.closest(SKIP)) return NodeFilter.FILTER_REJECT;
      return NodeFilter.FILTER_ACCEPT;
    }
  });
  const nodes = [];
  while (walker.nextNode()) nodes.push(walker.currentNode);
  return nodes;
}

window.toggleTradPanel = function() {
  const panel = document.getElementById('trad-panel');
  const btn   = document.getElementById('trad-btn');
  const open  = panel.classList.toggle('open');
  btn.classList.toggle('open', open);
};

window.translateApp = async function(lang) {
  // Ferme le panel
  document.getElementById('trad-panel')?.classList.remove('open');
  document.getElementById('trad-btn')?.classList.remove('open');

  // Marque le bouton actif
  document.querySelectorAll('.trad-lang-btn').forEach(b => b.classList.remove('active'));
  document.querySelector(`.trad-lang-btn[onclick="translateApp('${lang}')"]`)?.classList.add('active');

  // Retour au français : re-calcule (cotisations en FR via backend) puis
  // restaure les textes statiques d'origine.
  if (lang === 'fr') {
    _currentLang = 'fr';
    await _recalcForLang('fr');
    _rendreNoteConversion();
    _origTexts.forEach((orig, node) => { if (node.isConnected) node.textContent = orig; });
    document.documentElement.lang = 'fr';
    return;
  }

  const btn = document.getElementById('trad-btn');
  btn.classList.add('loading');
  btn.textContent = '🌐 …';

  // Re-calcule d'abord pour que libellés/explications de cotisation reviennent
  // déjà traduits du backend (nœuds marqués .trad-skip → ignorés ci-dessous).
  _currentLang = lang;
  await _recalcForLang(lang);
  _rendreNoteConversion();

  const nodes = _getTranslatableNodes();

  // Sauvegarde les originaux (une seule fois)
  nodes.forEach(n => { if (!_origTexts.has(n)) _origTexts.set(n, n.textContent); });

  // Textes à traduire (originaux français)
  const texts = nodes.map(n => _origTexts.get(n));

  // Cache par langue
  if (!_tradCache[lang]) _tradCache[lang] = new Map();
  const cache = _tradCache[lang];

  // Dictionnaire statique — pré-remplit le cache sans appel réseau
  texts.forEach(orig => {
    const trimmed = orig.trim();
    const tr = trStatic(trimmed, lang);
    if (tr !== undefined && !cache.has(orig)) {
      cache.set(orig, tr);
    }
  });

  // Noms de pays / sous-régions — traductions curées (évite MyMemory).
  const _ci = { en: 0, de: 1, nl: 2, it: 3, es: 4 }[lang];
  if (_ci !== undefined) {
    texts.forEach(orig => {
      const trimmed = orig.trim();
      if (COUNTRY_DICT[trimmed] && !cache.has(orig)) {
        cache.set(orig, COUNTRY_DICT[trimmed][_ci]);
      }
    });
  }

  const toFetch   = [...new Set(texts)].filter(t => !cache.has(t));

  try {
    if (toFetch.length > 0) {
      // MyMemory API — gratuite, open, sans clé, ~1000 mots/jour
      // Utilisée uniquement pour les chaînes absentes du dictionnaire statique.
      // L'API refuse toute requête de plus de 500 caractères — et le dit en
      // HTTP 200, son message d'erreur à la place de la traduction. On forme
      // donc des paquets bornés en longueur ; un texte trop long à lui seul
      // reste en français, et toute réponse en erreur est ignorée (le texte
      // d'origine reste affiché, rien n'est mis en cache).
      const MAX = 450, SEP = '\n\n';
      const paquets = [];
      let cur = [], lg = 0;
      for (const t of toFetch) {
        if (t.length > MAX) continue;
        if (cur.length && lg + SEP.length + t.length > MAX) { paquets.push(cur); cur = []; lg = 0; }
        cur.push(t); lg += (cur.length > 1 ? SEP.length : 0) + t.length;
      }
      if (cur.length) paquets.push(cur);
      const ERREUR_API = /QUERY LENGTH LIMIT|MYMEMORY WARNING|INVALID LANGUAGE|PLEASE SELECT/i;
      // Quota épuisé (429) ou réseau absent : on arrête d'interroger l'API,
      // mais le dictionnaire statique et le cache s'appliquent quand même.
      for (const chunk of paquets) {
        const url = `https://api.mymemory.translated.net/get?q=${encodeURIComponent(chunk.join(SEP))}&langpair=fr|${lang}`;
        let data;
        try {
          const r = await fetch(url);
          if (!r.ok) throw new Error('HTTP ' + r.status);
          data = await r.json();
        } catch (e) {
          console.warn('[traduction] MyMemory indisponible, repli sur le dictionnaire seul :', e);
          break;
        }
        const texte = data?.responseData?.translatedText;
        if (Number(data?.responseStatus) !== 200 || typeof texte !== 'string' || ERREUR_API.test(texte)) {
          console.warn('[traduction] réponse MyMemory ignorée :', data?.responseStatus, texte);
          continue;
        }
        const translated = texte.split(SEP);
        // Un découpage qui ne retombe pas sur le nombre de textes envoyés
        // décalerait toutes les traductions : on n'en garde aucune.
        if (translated.length !== chunk.length) continue;
        chunk.forEach((orig, j) => cache.set(orig, translated[j]));
      }
    }

    // Applique
    nodes.forEach(n => {
      const orig = _origTexts.get(n);
      if (n.isConnected && cache.has(orig)) n.textContent = cache.get(orig);
    });

    document.documentElement.lang = lang;
    _currentLang = lang;
  } catch(e) {
    console.error('Traduction échouée :', e);
    btn.textContent = '🌐 ✗';
    setTimeout(() => { btn.textContent = '🌐 LANGUE'; btn.classList.remove('loading'); }, 2000);
    return;
  }

  btn.textContent = '🌐 LANGUE';
  btn.classList.remove('loading');
};

// Les liens vers Légifrance découpent les nœuds de texte : le dictionnaire
// statique (trStatic) ne reconnaîtrait plus ses phrases. On les retire avant
// de traduire, puis on les repose sur le texte traduit — les citations, elles,
// ne sont jamais traduites.
{
  const traduire = window.translateApp;
  window.translateApp = async function(lang) {
    suspendreLiens(true);
    delierDans(document.body);
    try {
      await traduire(lang);
    } finally {
      suspendreLiens(false);
    }
  };
}

// Ferme le panel traduction au clic extérieur
document.addEventListener('click', e => {
  if (!e.target.closest('#trad-btn') && !e.target.closest('#trad-panel')) {
    document.getElementById('trad-panel')?.classList.remove('open');
    document.getElementById('trad-btn')?.classList.remove('open');
  }
});

window.toggleA11yPanel = function() {
  const panel = document.getElementById('a11y-panel');
  const btn   = document.getElementById('a11y-btn');
  const open  = panel.classList.toggle('open');
  btn.classList.toggle('open', open);
};

window.toggleHVMode = function() {
  const active = document.body.classList.toggle('hv-mode');
  document.getElementById('hv-switch')?.classList.toggle('on', active);
  localStorage.setItem('xenna-hv', active ? '1' : '');
  if (active && document.body.classList.contains('minitel-mode')) window.toggleMinitel();
};

window.toggleZoom = function() {
  // Le grossissement lui-même est en CSS (body.zoom-mode), boutons flottants exclus.
  const active = document.body.classList.toggle('zoom-mode');
  document.getElementById('zoom-switch')?.classList.toggle('on', active);
  document.getElementById('a11y-magnifier')?.classList.toggle('active', active);
  localStorage.setItem('xenna-zoom', active ? '1' : '');
};

// ── Mode dyslexie — coloriage par caractère ───────────────────────────────────
const DYS_PALETTE = [
  '#ff6b6b', '#ff9f43', '#ffd43b', '#a9e34b',
  '#69db7c', '#38d9a9', '#4dabf7', '#748ffc',
  '#cc5de8', '#f783ac', '#ff8787', '#74c0fc',
];

let _dysIdx = 0;

function _dysEsc(ch) {
  if (ch === '&') return '&amp;';
  if (ch === '<') return '&lt;';
  if (ch === '>') return '&gt;';
  if (ch === '"') return '&quot;';
  return ch;
}

function _dysWrapTextNode(textNode) {
  const chars = [...textNode.textContent];
  let html = '';
  for (const ch of chars) {
    if (/\s/.test(ch)) { html += ch; continue; }
    const color = DYS_PALETTE[_dysIdx++ % DYS_PALETTE.length];
    html += `<span style="color:${color}">${_dysEsc(ch)}</span>`;
  }
  const wrapper = document.createElement('span');
  wrapper.className = 'dys-wrap';
  wrapper.innerHTML = html;
  textNode.parentNode.replaceChild(wrapper, textNode);
}

function applyDyslexiaColors() {
  if (!document.body.classList.contains('dyslexia-mode')) return;
  _dysIdx = 0;
  // Desktop : le libellé est dans le 3e span enfant de td:first-child
  // Mobile  : le texte est un nœud texte direct dans .mob-lbl
  const targets = [
    ...document.querySelectorAll('.ascii-tbl td:first-child > span:last-child'),
    ...document.querySelectorAll('.mob-lbl'),
  ];
  targets.forEach(el => {
    if (el.querySelector('.dys-wrap')) return;
    Array.from(el.childNodes)
      .filter(n => n.nodeType === Node.TEXT_NODE && n.textContent.trim())
      .forEach(_dysWrapTextNode);
  });
}

function removeDyslexiaColors() {
  document.querySelectorAll('.dys-wrap').forEach(w => {
    w.replaceWith(document.createTextNode(w.textContent));
  });
}

window.toggleDyslexia = function() {
  const active = document.body.classList.toggle('dyslexia-mode');
  document.getElementById('dyslexia-switch')?.classList.toggle('on', active);
  if (active) {
    applyDyslexiaColors();
    localStorage.setItem('xenna-dyslexia', '1');
  } else {
    removeDyslexiaColors();
    localStorage.removeItem('xenna-dyslexia');
  }
};

const _scan67clicks = [];
window.scan67 = function() {
  const now = Date.now();
  _scan67clicks.push(now);
  while (_scan67clicks.length && now - _scan67clicks[0] > 1500) _scan67clicks.shift();

  const easterEgg = _scan67clicks.length >= 3;
  if (easterEgg) _scan67clicks.length = 0;

  const pattern = easterEgg ? /42/ : /67/;
  const selectors = '.mob-val, .sb-val, .ascii-tbl td, .fm-val, .fm-result td';
  const found = Array.from(document.querySelectorAll(selectors))
    .filter(el => pattern.test(el.textContent.replace(/[\s ]/g, '')) && el.offsetParent !== null);

  if (found.length === 0) return;

  const btn = document.getElementById('a11y-67-btn');
  btn.classList.add('active');

  if (easterEgg) {
    const vividColors = ['#ff0055','#ff6600','#ffcc00','#00ff88','#00ccff','#aa00ff','#ff00cc','#39ff14','#ff4444','#44ffff','#ff69b4','#7fff00'];
    found.forEach((el, i) => {
      setTimeout(() => {
        const color = vividColors[Math.floor(Math.random() * vividColors.length)];
        Object.assign(el.style, { background: color, color: '#000', outline: `2px solid ${color}`, borderRadius: '2px', transition: 'all 0.15s' });
        setTimeout(() => Object.assign(el.style, { background: '', color: '', outline: '', borderRadius: '' }), 900);
      }, i * 250);
    });
    setTimeout(() => btn.classList.remove('active'), found.length * 250 + 1000);
  } else {
    found.forEach((el, i) => {
      setTimeout(() => {
        el.classList.remove('flash-67');
        void el.offsetWidth;
        el.classList.add('flash-67');
        el.addEventListener('animationend', () => el.classList.remove('flash-67'), { once: true });
      }, i * 500);
    });
    setTimeout(() => btn.classList.remove('active'), found.length * 500 + 200);
  }
};

window.toggleBWMode = function() {
  const active = document.body.classList.toggle('bw-mode');
  document.getElementById('bw-switch')?.classList.toggle('on', active);
  document.getElementById('a11y-bw-btn')?.classList.toggle('active', active);
  localStorage.setItem('xenna-bw', active ? '1' : '');
  if (active && document.body.classList.contains('minitel-mode')) window.toggleMinitel();
};

// ── Mode Minitel ─────────────────────────────────────────────────────────────
// Vert phosphore sur fond noir + police EF9345. Les deux autres thèmes
// repeignent le fond (N&B en blanc, haute visibilité en contrasté) : les trois
// sont donc mutuellement exclusifs, sinon les variables se marchent dessus.
window.toggleMinitel = function() {
  const active = document.body.classList.toggle('minitel-mode');
  document.getElementById('minitel-switch')?.classList.toggle('on', active);
  localStorage.setItem('xenna-minitel', active ? '1' : '');
  if (active) {
    if (document.body.classList.contains('bw-mode')) window.toggleBWMode();
    if (document.body.classList.contains('hv-mode')) window.toggleHVMode();
  }
};

// ── Mode dactylo (desktop uniquement) ────────────────────────────────────────
let _dactyloMode  = false;
let _dactyloRunId = 0;
const _sleep = ms => new Promise(r => setTimeout(r, ms));

window.toggleDactylo = function() {
  _dactyloMode = !_dactyloMode;
  document.getElementById('dactylo-switch')?.classList.toggle('on', _dactyloMode);
  localStorage.setItem('xenna-dactylo', _dactyloMode ? '1' : '');
};

async function typewriterDesktop(b) {
  const id = ++_dactyloRunId;
  const abort = () => id !== _dactyloRunId;

  const container = document.getElementById('res-desktop');
  const rows = container.querySelectorAll('tr.data-row');
  if (!rows.length) return;

  // Easter egg ë — vitesse ×2, flash néon aléatoire, flammes sur les totaux
  const nomComplet = ((b?.salarie?.prenom || '') + (b?.salarie?.nom || '')).toLowerCase();
  const ee = nomComplet.includes('ë');
  const msL = ee ? 2 : 4;
  const msV = ee ? 1 : 2;
  const NEONS = ['#ff00ff','#00ffff','#ff0066','#66ff00','#ff6600','#0066ff','#ff00cc','#00ff99','#ffff00','#ff3399'];
  const flashColor = () => ee ? NEONS[Math.floor(Math.random() * NEONS.length)] : '#ffe066';

  // Phase 1 — masquer la ligne TOTAUX
  // On ne vide que le nœud texte du montant, jamais la cellule entière : le
  // <span class="formula-star"> doit survivre à la frappe, sinon le f(x) est
  // retapé en texte brut et perd son survol bleu et son violet « visité ».
  const montantNode = cell => cell && [...cell.childNodes].find(n => n.nodeType === 3 && n.textContent.trim());
  const totalRow = container.querySelector('tr.tbl-total');
  let totalSalCell = null, totalPatCell = null;
  let totalSalNode = null, totalPatNode = null;
  let totalSalText = '', totalPatText = '';
  if (totalRow) {
    const cells = totalRow.querySelectorAll('td');
    totalSalCell = cells[1];
    totalPatCell = cells[3];
    totalSalNode = montantNode(totalSalCell);
    totalPatNode = montantNode(totalPatCell);
    if (totalSalNode) { totalSalText = totalSalNode.textContent; totalSalNode.textContent = ''; }
    if (totalPatNode) { totalPatText = totalPatNode.textContent; totalPatNode.textContent = ''; }
  }

  // Phase 2 — collecter et vider les cibles
  const queue = [];
  for (const row of rows) {
    const libelleSpan = row.querySelector('td:first-child > span:last-child');
    if (libelleSpan) {
      const text = libelleSpan.textContent;
      libelleSpan.textContent = '';
      queue.push({ target: libelleSpan, text, ms: msL });
    }
    const otherCells = [...row.querySelectorAll('td:not(:first-child)')];
    if (ee) {
      const parallelItems = [];
      otherCells.forEach((cell, i) => {
        const node = [...cell.childNodes].find(n => n.nodeType === 3 && n.textContent.trim());
        if (node) {
          const text = node.textContent;
          node.textContent = '';
          if (i === 0) queue.push({ target: node, text, ms: msV });
          else parallelItems.push({ target: node, text, ms: msV });
        }
      });
      if (parallelItems.length) queue.push({ parallel: parallelItems });
    } else {
      otherCells.forEach(cell => {
        const node = [...cell.childNodes].find(n => n.nodeType === 3 && n.textContent.trim());
        if (node) {
          const text = node.textContent;
          node.textContent = '';
          queue.push({ target: node, text, ms: msV });
        }
      });
    }
    queue.push({ pause: ee ? 4 : 8 });
  }

  // Phase 3 — frappe char par char
  for (const item of queue) {
    if (abort()) return;
    if (item.pause) { await _sleep(item.pause); continue; }
    if (item.parallel) {
      await Promise.all(item.parallel.map(async sub => {
        for (const char of sub.text) {
          if (abort()) return;
          sub.target.textContent += char;
          await _sleep(sub.ms);
        }
      }));
      continue;
    }
    for (const char of item.text) {
      if (abort()) return;
      item.target.textContent += char;
      await _sleep(item.ms);
    }
  }

  if (abort()) return;
  await _sleep(80);

  // Phase 4 — scan salarial
  for (const row of rows) {
    if (abort()) return;
    const cell = row.querySelectorAll('td')[3];
    if (cell?.classList.contains('c-sal')) {
      const c = flashColor();
      cell.style.background = c;
      cell.style.color = '#000';
      await _sleep(ee ? 65 : 110);
      cell.style.background = '';
      cell.style.color = '';
      await _sleep(ee ? 10 : 20);
    }
  }

  if (totalSalNode) {
    if (ee) { totalSalCell.style.fontWeight = 'bold'; totalSalCell.style.fontSize = '1.05em'; }
    for (const char of totalSalText) {
      if (abort()) return;
      totalSalNode.textContent += char;
      await _sleep(msV);
    }
    if (ee) spawnFlames(totalSalCell);
  }

  if (abort()) return;
  await _sleep(80);

  // Phase 5 — scan patronal
  for (const row of rows) {
    if (abort()) return;
    const cell = row.querySelectorAll('td')[5];
    if (cell?.classList.contains('c-pat')) {
      const c = flashColor();
      cell.style.background = c;
      cell.style.color = '#000';
      await _sleep(ee ? 65 : 110);
      cell.style.background = '';
      cell.style.color = '';
      await _sleep(ee ? 10 : 20);
    }
  }

  if (totalPatNode) {
    if (ee) { totalPatCell.style.fontWeight = 'bold'; totalPatCell.style.fontSize = '1.05em'; }
    for (const char of totalPatText) {
      if (abort()) return;
      totalPatNode.textContent += char;
      await _sleep(msV);
    }
    if (ee) spawnFlames(totalPatCell);
  }
}

let _flameStyleInjected = false;
function ensureFlameStyle() {
  if (_flameStyleInjected) return;
  _flameStyleInjected = true;
  const s = document.createElement('style');
  s.textContent = '@keyframes flameRise{0%{transform:translateY(0) scale(1);opacity:1}100%{transform:translateY(-42px) scale(0);opacity:0}}';
  document.head.appendChild(s);
}

function spawnFlames(cell) {
  ensureFlameStyle();
  const rect = cell.getBoundingClientRect();
  const wrap = document.createElement('div');
  wrap.style.cssText = 'position:fixed;pointer-events:none;z-index:9999;overflow:visible;'
    + `left:${rect.left}px;top:${rect.top}px;width:${rect.width}px;height:${rect.height}px`;
  document.body.appendChild(wrap);

  const FIRE = ['#ff8800','#ffdd00','#ff5500','#ffaa00','#ff3300','#ffcc00','#ff6600'];
  const iv = setInterval(() => {
    const p = document.createElement('div');
    const sz = Math.floor(Math.random() * 3) + 1;
    const dur = (0.5 + Math.random() * 1.2).toFixed(2);
    p.style.cssText = `position:absolute;pointer-events:none;`
      + `left:${(Math.random() * rect.width).toFixed(1)}px;bottom:0;`
      + `width:${sz}px;height:${sz}px;`
      + `background:${FIRE[Math.floor(Math.random() * FIRE.length)]};`
      + `animation:flameRise ${dur}s ease-out forwards`;
    wrap.appendChild(p);
    setTimeout(() => p.remove(), parseFloat(dur) * 1000 + 50);
  }, 35);

  setTimeout(() => {
    clearInterval(iv);
    setTimeout(() => wrap.remove(), 1400);
  }, 3000);
}

// ── Sécurité : neutralise tout HTML dans les entrées utilisateur ─────────────
function esc(str) {
  return String(str)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#039;");
}

// ── Vue active ───────────────────────────────────────────────────────────────
window.setView = function (v) {
  ['mobile', 'desktop', 'annuel', 'apropos', 'carnet', 'ccn', 'contact', 'contrat', 'gaabrielle', 'hercule', 'quizz', 'mecenat', 'meliinda', 'amphipoolis', 'potiidee', 'verifhash', 'aargo'].forEach(name =>
    document.body.classList.toggle('is-' + name, v === name)
  );
  // La bascule ne reflète que le couple bureau/mobile : dans la vue annuelle
  // elle conserve la vue de base vers laquelle on reviendra.
  if (v === 'desktop' || v === 'mobile') {
    const t = document.getElementById("btn-view-toggle");
    if (t) {
      t.classList.toggle("is-mob",  v === "mobile");
      t.classList.toggle("is-desk", v === "desktop");
      t.setAttribute("aria-checked", v === "mobile" ? "true" : "false");
    }
  }
  document.getElementById("btn-ann")?.classList.toggle("active", v === "annuel");
  if (lastBulletin && (v === 'desktop' || v === 'mobile')) renderAll(lastBulletin);
  if (v === 'desktop' || v === 'mobile') _applyNoms(_genre);
  if (v === 'quizz')      quizzInit();
  if (v === 'contrat')    contratInit();
  if (v === 'gaabrielle') gaabInit();
  if (v === 'hercule')    herculeInit();
  if (v === 'apropos')    _humanInputLoad();
  if (v === 'carnet')     _carnetLoad();
  if (v === 'ccn')        { _chakrramVeille(); ccnInit(); }
  if (v === 'meliinda')   meliindaInit();
  if (v === 'potiidee')   potiInit(GAAB_EMPLOYES, api, esc);
  if (v === 'aargo')      aargoInit(api, esc);
  // Amphipoolis relit le serveur toutes les quelques secondes : seulement
  // tant que la vue est affichée.
  if (v === 'amphipoolis') amphInit(); else amphQuitter();
};

// Le titre « paye ton bulletin » ramène au bulletin en vue bureau, sur grand
// écran seulement. Sur mobile il ne fait rien : le retour passe par la croix
// rouge fixée en bas à droite (.page-exit → retourBulletin).
window.titreAccueil = function () {
  if (window.matchMedia('(max-width: 680px)').matches) return;
  setView('desktop');
};

// Croix rouge des vues secondaires : retour à la vue du bulletin. Sur un écran
// étroit, ou si l'utilisateur avait choisi la vue mobile, c'est la vue mobile ;
// sinon la vue bureau. (Avant : toujours 'desktop', ce qui ne marchait sur
// mobile que grâce à la règle CSS qui y ré-affiche la vue mobile.)
window.retourBulletin = function () {
  const mobile = window.matchMedia('(max-width: 680px)').matches
    || document.getElementById('btn-view-toggle')?.classList.contains('is-mob');
  setView(mobile ? 'mobile' : 'desktop');
};

// Bascule bureau ⇄ mobile — s'appuie sur l'état porté par le toggle lui-même,
// pour revenir à la bonne vue de base depuis la vue annuelle.
window.toggleViewMode = function () {
  const t = document.getElementById('btn-view-toggle');
  setView(t?.classList.contains('is-mob') ? 'desktop' : 'mobile');
};

// ── Le Chakrram — grilles conventionnelles ───────────────────────────────────
// Page de consultation, refondue autour de trois choses seulement : les
// grilles de minima de l'IDCC 16, branche par branche et catégorie par
// catégorie, le maintien de salaire conventionnel en cas d'absence
// maladie, et les indemnités de déplacement des ouvriers. Rien d'autre.
//
// Chaque tableau est recopié du texte conventionnel — accord, avenant
// ou annexe — et porte sa source, sa date d'effet et la date à laquelle
// il a été lu. Une grille de salaires se périme en un an : afficher la
// date de consultation est le minimum vital, l'absence de date étant la
// meilleure façon de faire passer un barème mort pour un barème vivant.
//
// Contenu servi par /api/ccn/grilles/{idcc}. Aucun de ces chiffres
// n'entre dans un calcul de bulletin : le moteur garde ses barèmes en
// base de paie. Page en français quelle que soit la langue de
// l'interface — traduire « garantie annuelle de rémunération » n'aurait
// aucun destinataire.

const CCN_IDCC_DEFAUT = '0016';

// Les quatre catégories de la convention, dans l'ordre des annexes.
const CCN_CATEGORIES = [
  ['ouvriers', 'Ouvriers',                              'CCNA 1'],
  ['employes', 'Employés',                              'CCNA 2'],
  ['tam',      'Techniciens et agents de maîtrise',     'CCNA 3'],
  ['cadres',   'Ingénieurs et cadres',                  'CCNA 4'],
];

let _ccnData      = null;        // dossier chargé (convention + branches + grilles + maintien)
let _ccnBranche   = null;        // code de branche sélectionné
let _ccnCategorie = 'ouvriers';  // catégorie sélectionnée

async function ccnInit() {
  const box = document.getElementById('ccn-body');
  if (!box || _ccnData) return;             // déjà chargé : on ne rejoue rien
  box.innerHTML = '<div class="ccn-empty">Chargement…</div>';
  try {
    const res = await fetch('/api/ccn/grilles/' + CCN_IDCC_DEFAUT);
    if (!res.ok) throw new Error('Le serveur a répondu ' + res.status + '.');
    _ccnData = await res.json();
  } catch (e) {
    // Un « indisponible » sans cause fait perdre une demi-heure. En
    // développement, la panne est presque toujours la même : le front
    // tourne sur Vite (1420) mais le serveur Axum qu'il proxifie n'est
    // pas lancé. On le dit.
    const local = ['localhost', '127.0.0.1'].includes(location.hostname);
    box.innerHTML = `<div class="ccn-empty">
      Grilles conventionnelles indisponibles.<br>${esc(e.message || String(e))}
      ${local ? '<br><br>En local, le serveur Axum doit tourner sur le port 8080 :<br>'
              + '<code>cargo run --bin web</code>' : ''}
    </div>`;
    return;
  }

  _ccnBranche = (_ccnData.branches[0] || {}).code || null;
  _ccnRenderShell();
  _ccnRenderContenu();
}

// Coque figée : identité de la convention, avertissement, sélecteurs.
// Seul le bloc du bas est re-rendu au fil des choix.
function _ccnRenderShell() {
  const d = _ccnData, c = d.convention;
  const meta = [];
  if (c.brochureJo)    meta.push('Brochure JO n° ' + esc(c.brochureJo));
  if (c.dateSignature) meta.push('Signée le ' + _ccnDate(c.dateSignature));
  if (c.legifranceId)  meta.push('Légifrance ' + esc(c.legifranceId));

  const optBranches = d.branches.map(b =>
    `<option value="${esc(b.code)}"${b.code === _ccnBranche ? ' selected' : ''}>${esc(b.libelle)}</option>`
  ).join('');

  document.getElementById('ccn-body').innerHTML = `
    <div class="ccn-ident">
      <div class="ccn-ident-code">IDCC ${esc(c.idcc)} — ${esc(c.libelleCourt)}</div>
      <div class="ccn-ident-lib">${esc(c.libelle)}</div>
      <div class="ccn-ident-champ">${esc(c.champ)}</div>
      <div class="ccn-ident-meta">${meta.map(m => `<span>${m}</span>`).join('')}</div>
    </div>

    <div class="ccn-warn">
      Trois choses ici, et rien d'autre : les grilles de salaires minimaux
      conventionnels, recopiées du texte au centime, le maintien de salaire
      en cas d'absence maladie, et les frais de déplacement (barèmes
      forfaitaires des ouvriers, règles des autres catégories). Chaque tableau porte le texte dont il sort, sa
      date d'effet et la date à laquelle il a été lu. Un minimum conventionnel
      inférieur au SMIC est inapplicable : c'est le SMIC qui s'impose,
      coefficient par coefficient et mois par mois.
    </div>

    <div class="ccn-picks">
      <label class="ccn-pick">
        <span class="ccn-pick-lbl">Branche</span>
        <select id="ccn-sel-branche" class="ccn-select">${optBranches}</select>
      </label>
      <label class="ccn-pick">
        <span class="ccn-pick-lbl">Catégorie</span>
        <select id="ccn-sel-cat" class="ccn-select"></select>
      </label>
      <div class="ccn-pick-detail" id="ccn-branche-detail"></div>
    </div>

    <div id="ccn-contenu"></div>
  `;

  document.getElementById('ccn-sel-branche').addEventListener('change', e => {
    _ccnBranche = e.target.value;
    _ccnRenderContenu();
  });
  document.getElementById('ccn-sel-cat').addEventListener('change', e => {
    _ccnCategorie = e.target.value;
    _ccnRenderContenu();
  });
}

// Le menu des catégories se reconstruit à chaque changement de branche :
// toutes les branches n'ont pas les quatre annexes (le transport
// sanitaire n'a de grille que pour ses personnels ambulanciers). Une
// catégorie sans grille reste sélectionnable, mais le dit.
function _ccnSyncCategories() {
  const sel = document.getElementById('ccn-sel-cat');
  if (!sel) return;
  sel.innerHTML = CCN_CATEGORIES.map(([code, libelle, annexe]) => {
    const dispo = _ccnGrille(_ccnBranche, code) != null;
    const suffixe = dispo ? ` — ${annexe}` : ' — grille non publiée';
    return `<option value="${code}"${code === _ccnCategorie ? ' selected' : ''}>`
         + `${esc(libelle)}${suffixe}</option>`;
  }).join('');
}

function _ccnGrille(branche, categorie) {
  return _ccnData.grilles.find(g => g.branche === branche && g.categorie === categorie) || null;
}

function _ccnRenderContenu() {
  _ccnSyncCategories();

  const box = document.getElementById('ccn-contenu');
  if (!box) return;

  const branche  = _ccnData.branches.find(b => b.code === _ccnBranche);
  const detail   = document.getElementById('ccn-branche-detail');
  if (detail) detail.textContent = branche && branche.detail ? branche.detail : '';

  const grille   = _ccnGrille(_ccnBranche, _ccnCategorie);
  const maintien = _ccnData.maintien.find(m => m.categorie === _ccnCategorie) || null;
  const libCat   = (CCN_CATEGORIES.find(c => c[0] === _ccnCategorie) || [, _ccnCategorie])[1];

  const indemn   = (_ccnData.indemnites || []).find(i => i.categorie === _ccnCategorie
    && i.branches.split(',').includes(_ccnBranche)) || null;

  box.innerHTML = _ccnBlocGrille(grille, branche, libCat) + _ccnBlocMaintien(maintien)
    + _ccnBlocIndemnites(indemn, branche, libCat);
}

// Bloc 3 — les frais de déplacement. Ils dépendent de la catégorie ET de
// la branche : les ouvriers ont un barème forfaitaire (marchandises d'un
// côté, voyageurs et sanitaire de l'autre) ; employés, TAM et cadres n'en
// ont pas, le bloc dit alors ce que prévoit (ou non) leur annexe.
function _ccnBlocIndemnites(x, branche, libCat) {
  const titre = `<div class="ccn-sec-lbl">Frais et indemnités de déplacement</div>`;

  if (!x) {
    return titre + `<div class="ccn-vide">
        Rien de publié ici pour « ${esc(libCat)} »
        ${branche ? 'dans la branche « ' + esc(branche.libelle) + ' »' : ''} :
        le texte correspondant n'a pas été relu.
      </div>`;
  }

  const meta = [];
  meta.push(['Texte', esc(x.article)]);
  meta.push(['Source', esc(x.source)]);
  meta.push(['Source consultée le', _ccnDate(x.consulteLe)]);
  const url = /^https?:\/\//i.test(x.sourceUrl || '') ? x.sourceUrl : null;
  if (url) meta.push(['Texte intégral',
    `<a href="${esc(url)}" target="_blank" rel="noopener noreferrer">${esc(url)}</a>`]);

  return titre + `
    <div class="ccn-bloc">
      <div class="ccn-bloc-titre">${esc(x.intitule)}</div>
      <div class="ccn-corps">${esc(x.corps)}</div>
      ${_ccnTableaux(x.tableaux)}
      <dl class="ccn-meta">
        ${meta.map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`).join('')}
      </dl>
    </div>`;
}

// Bloc 1 — la grille de minima.
function _ccnBlocGrille(g, branche, libCat) {
  const titre = `<div class="ccn-sec-lbl">Grille des salaires minimaux conventionnels</div>`;

  if (!g) {
    return titre + `
      <div class="ccn-vide">
        Aucune grille publiée ici pour « ${esc(libCat)} »
        ${branche ? 'dans la branche « ' + esc(branche.libelle) + ' »' : ''}.
        <br><br>
        Cette page ne montre que des barèmes lus dans le texte conventionnel.
        Tant que celui-ci n'a pas été consulté ligne à ligne, rien ne s'affiche :
        un tableau reconstitué de mémoire vaut moins que pas de tableau du tout.
      </div>`;
  }

  const meta = [];
  meta.push(['Source', esc(g.source)]);
  if (g.extension) meta.push(['Extension', esc(g.extension)]);
  meta.push(['Applicable depuis', _ccnDate(g.dateEffet)]);
  meta.push(['Source consultée le', _ccnDate(g.consulteLe)]);
  // Le lien vient de la base. On n'accepte que http(s) : une URL
  // 'javascript:' saisie par erreur ou par malice ne doit pas devenir
  // un vecteur.
  const url = /^https?:\/\//i.test(g.sourceUrl || '') ? g.sourceUrl : null;
  if (url) meta.push(['Texte intégral',
    `<a href="${esc(url)}" target="_blank" rel="noopener noreferrer">${esc(url)}</a>`]);

  return titre + `
    <div class="ccn-bloc">
      <div class="ccn-bloc-titre">${esc(g.intitule)}</div>
      <div class="ccn-corps">${esc(g.corps)}</div>
      ${_ccnTableaux(g.tableaux)}
      <dl class="ccn-meta">
        ${meta.map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`).join('')}
      </dl>
    </div>`;
}

// Bloc 2 — le maintien de salaire en cas d'absence maladie. Il ne dépend
// que de la catégorie : les annexes I à IV traitent la maladie pour
// toutes les branches de la convention, sans distinguer marchandises,
// voyageurs ou déménagement.
function _ccnBlocMaintien(m) {
  const titre = `<div class="ccn-sec-lbl">Maintien de salaire en cas d'absence maladie</div>`;

  if (!m) {
    return titre + `<div class="ccn-vide">Aucun régime publié ici pour cette catégorie.</div>`;
  }

  const meta = [];
  meta.push(['Article', esc(m.article)]);
  meta.push(['Source', esc(m.source)]);
  meta.push(['Source consultée le', _ccnDate(m.consulteLe)]);
  const url = /^https?:\/\//i.test(m.sourceUrl || '') ? m.sourceUrl : null;
  if (url) meta.push(['Texte intégral',
    `<a href="${esc(url)}" target="_blank" rel="noopener noreferrer">${esc(url)}</a>`]);

  return titre + `
    <div class="ccn-bloc">
      <div class="ccn-bloc-titre">${esc(m.intitule)}</div>
      <div class="ccn-corps">${esc(m.corps)}</div>
      ${_ccnTableaux(m.tableaux)}
      <dl class="ccn-meta">
        ${meta.map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`).join('')}
      </dl>
    </div>`;
}

// Rend les barèmes chiffrés d'une grille ou d'un régime de maintien.
//
// Le JSON vient de la base : structure contrôlée à l'écriture, mais on
// ne parie pas dessus au rendu. Un JSON illisible fait disparaître les
// tableaux, pas le texte — celui-ci reste lisible sans eux.
//
// Alignement : une colonne dont toutes les cellules sont des montants
// est cadrée à droite, les autres à gauche. La règle « tout sauf la
// première colonne est un montant » ne tient plus depuis que les
// grilles portent des libellés d'emploi et que les tableaux de maintien
// disent « du 6e au 40e jour » — on regarde le contenu plutôt que le
// rang.
function _ccnTableaux(json) {
  if (!json) return '';
  let tableaux;
  try {
    tableaux = JSON.parse(json);
  } catch (e) {
    return '';
  }
  if (!Array.isArray(tableaux) || !tableaux.length) return '';

  // Chiffres, séparateurs de milliers, décimales, €, %, signes : tout
  // ce qui compose un montant et rien d'autre.
  const estMontant = v => /^[\d\s .,€%+±–—-]+$/.test(String(v ?? '').trim())
                       && /\d/.test(String(v ?? ''));

  return tableaux.map(t => {
    const cols   = Array.isArray(t.colonnes) ? t.colonnes : [];
    const lignes = Array.isArray(t.lignes)   ? t.lignes   : [];
    if (!cols.length || !lignes.length) return '';

    // Une colonne est numérique si aucune de ses cellules non vides ne
    // dément : une seule mention « Voir art. 6-3 » suffit à la recadrer
    // à gauche, et c'est bien ainsi.
    const num = cols.map((_, i) => {
      const vals = lignes
        .map(l => (Array.isArray(l) ? l[i] : ''))
        .filter(v => String(v ?? '').trim() !== '' && String(v).trim() !== '—');
      return vals.length > 0 && vals.every(estMontant);
    });

    const thead = cols.map((c, i) =>
      `<th${num[i] ? ' class="num"' : ''}>${esc(c)}</th>`).join('');

    const tbody = lignes.map(l => {
      const cells = Array.isArray(l) ? l : [];
      // On borne sur le nombre d'en-têtes : une ligne trop longue ne
      // doit pas déborder du tableau, une ligne trop courte se comble.
      return '<tr>' + cols.map((_, i) =>
        `<td${num[i] ? ' class="num"' : ''}>${esc(cells[i] ?? '')}</td>`).join('') + '</tr>';
    }).join('');

    return `
      <div class="ccn-bareme">
        ${t.titre ? `<div class="ccn-bareme-titre">${esc(t.titre)}</div>` : ''}
        <div class="ccn-bareme-scroll">
          <table class="ccn-table">
            <thead><tr>${thead}</tr></thead>
            <tbody>${tbody}</tbody>
          </table>
        </div>
        ${t.note ? `<div class="ccn-bareme-note">${esc(t.note)}</div>` : ''}
      </div>`;
  }).join('');
}

// '2003-12-22' → '22 décembre 2003'. Les dates viennent de SQLite en ISO.
function _ccnDate(iso) {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso || '');
  if (!m) return esc(iso || '');
  const mois = ['janvier', 'février', 'mars', 'avril', 'mai', 'juin',
                'juillet', 'août', 'septembre', 'octobre', 'novembre', 'décembre'];
  return `${+m[3]} ${mois[+m[2] - 1]} ${m[1]}`;
}

// ── Human input — posts publiés depuis Méliinda sur la page À propos ──────────
let _hiTimers = [];

function _hiStopReplay() { _hiTimers.forEach(clearTimeout); _hiTimers = []; }

function _hiBuildStates(evts) {
  const downs = evts.filter(e => e.type === 'down');
  let buffer = [], states = [];
  for (const ev of downs) {
    if (ev.key === 'Backspace') {
      for (let i = buffer.length - 1; i >= 0; i--) {
        // On horodate l'effacement : le caractère barré disparaîtra 3 s plus tard.
        if (!buffer[i].deleted) { buffer[i].deleted = true; buffer[i].deletedAt = ev.t; break; }
      }
    } else if (ev.key.length === 1 || ev.key === 'Enter') {
      buffer.push({ char: ev.key === 'Enter' ? '\n' : ev.key, deleted: false });
    }
    states.push({ t: ev.t, snapshot: buffer.map(c => ({ ...c })) });
  }
  return states;
}

// Vitesse de lecture, de ×1 à ×4, partagée par les curseurs d'À propos et du
// Carnet de bord. Le planning reste en temps d'enregistrement ; changer de
// vitesse en cours de lecture reprogramme la suite depuis l'instant atteint.
let _hiVitesse = 1;
let _hiPlanning = [];         // [{ t, base }] trié, en temps d'enregistrement
let _hiCible = null;          // scène du replay en cours
let _hiLectureT0 = 0, _hiLectureReel0 = 0;

function _hiProgrammer(depuis) {
  _hiStopReplay();
  _hiLectureT0 = depuis;
  _hiLectureReel0 = performance.now();
  const cible = _hiCible;
  for (const { t, base } of _hiPlanning) {
    if (t < depuis) continue;
    _hiTimers.push(setTimeout(() => mlRenderSnapshot(base, cible, t), (t - depuis) / _hiVitesse));
  }
}

function _hiSetVitesse(v) {
  const enCours = _hiTimers.length > 0;
  const position = enCours ? _hiLectureT0 + (performance.now() - _hiLectureReel0) * _hiVitesse : 0;
  _hiVitesse = parseFloat(v) || 1;
  const txt = '×' + String(_hiVitesse).replace('.', ',');
  document.querySelectorAll('.hi-vitesse input').forEach(inp => { inp.value = _hiVitesse; });
  document.querySelectorAll('.hi-vitesse b').forEach(b => { b.textContent = txt; });
  if (enCours) _hiProgrammer(position);
}

function _hiReplay(events, stage) {
  _hiStopReplay();
  _hiPlanning = [];
  _hiCible = stage;
  stage.style.display = 'block';
  stage.innerHTML = '<span class="ml-cursor"></span>';
  const states = _hiBuildStates(events);
  // Instants de rendu = chaque frappe + chaque échéance de disparition d'un ghost
  // (effacement + ML_GHOST_MS), pour faire disparaître le caractère barré même sans
  // frappe à cet instant.
  const times = new Set(states.map(s => s.t));
  const last = states[states.length - 1];
  if (last) for (const c of last.snapshot) if (c.deleted) times.add(c.deletedAt + ML_GHOST_MS);
  for (const t of [...times].sort((a, b) => a - b)) {
    // Base = état de la dernière frappe à ou avant t ; les ghosts expirés sont filtrés au rendu.
    let base = null;
    for (const s of states) { if (s.t <= t) base = s.snapshot; else break; }
    if (!base) continue;
    _hiPlanning.push({ t, base });
  }
  _hiProgrammer(0);
}

// Les posts « human input » de la page À propos (destination 'apropos').
async function _humanInputLoad() { await _hiLoadInto('apropos-human-input', 'apropos'); }

// Les posts du Carnet de bord (destination 'carnet').
async function _carnetLoad() { await _hiLoadInto('carnet-posts', 'carnet'); }

// Charge tous les posts publiés, ne garde que ceux de la destination voulue, et
// rend chacun avec DEUX boutons : « human input » (rejoue les frappes en temps réel)
// et « affiche » (montre le message complet d'un seul coup). Le message est masqué
// tant que le visiteur n'a pas choisi l'un des deux modes.
async function _hiLoadInto(boxId, destination) {
  const box = document.getElementById(boxId);
  if (!box) return;
  try {
    const res  = await fetch('/api/apropos/posts');
    const data = await res.json();
    const posts = data.filter(p => (p.destination || 'apropos') === destination);
    if (!posts.length) {
      box.innerHTML = '<div class="hi-empty">Aucun message pour le moment.</div>';
      return;
    }
    const vitesse = '×' + String(_hiVitesse).replace('.', ',');
    box.innerHTML = `
      <label class="hi-vitesse">
        Vitesse du replay
        <input type="range" min="1" max="4" step="0.25" value="${_hiVitesse}">
        <b>${vitesse}</b>
      </label>` + posts.map((p, i) => `
      <div class="hi-post">
        <div class="hi-post-date">${new Date(p.created_at).toLocaleDateString('fr-FR', { year:'numeric', month:'long', day:'numeric' })}</div>
        <div class="hi-post-actions">
          <button class="hi-replay-btn" data-i="${i}">▶ human input</button>
          <button class="hi-show-btn"   data-i="${i}">affiche</button>
        </div>
        <div class="hi-post-text" id="${boxId}-text-${i}" style="display:none">${esc(p.contenu)}</div>
        <div class="hi-stage" id="${boxId}-stage-${i}"></div>
      </div>`).join('');
    box.querySelector('.hi-vitesse input').addEventListener('input', e => _hiSetVitesse(e.target.value));
    // « human input » : rejoue les frappes en temps réel (avec effacements barrés).
    box.querySelectorAll('.hi-replay-btn').forEach(btn => {
      btn.addEventListener('click', () => {
        const i = btn.dataset.i;
        document.getElementById(`${boxId}-text-${i}`).style.display = 'none';
        _hiReplay(posts[i].events || [], document.getElementById(`${boxId}-stage-${i}`));
      });
    });
    // « affiche » : montre le message complet d'un coup, sans animation.
    box.querySelectorAll('.hi-show-btn').forEach(btn => {
      btn.addEventListener('click', () => {
        const i = btn.dataset.i;
        _hiStopReplay();
        const stage = document.getElementById(`${boxId}-stage-${i}`);
        stage.style.display = 'none';
        stage.innerHTML = '';
        document.getElementById(`${boxId}-text-${i}`).style.display = 'block';
      });
    });
  } catch {
    box.innerHTML = '<div class="hi-empty">Chargement impossible.</div>';
  }
}

// ── Devise courante (mise à jour à chaque renderAll) ─────────────────────────
let DEVISE = "EUR";

// ── Formatage ────────────────────────────────────────────────────────────────
function devSym() {
  if (DEVISE === "CHF") return " CHF";
  if (DEVISE === "CAD") return " CAD";
  if (DEVISE === "GBP") return " £";
  if (DEVISE === "JPY") return " ¥";
  if (DEVISE === "CNY") return " ¥";
  if (DEVISE === "KRW") return " ₩";
  if (DEVISE === "AUD") return " $";
  if (DEVISE === "NZD") return " $";
  if (DEVISE === "PLN") return " zł";
  if (DEVISE === "DKK") return " kr";
  if (DEVISE === "RON") return " lei";
  if (DEVISE === "BGN") return " лв";
  if (DEVISE === "USD") return " $";
  if (DEVISE === "MXN") return " $";
  if (DEVISE === "BRL") return " R$";
  if (DEVISE === "AED") return " AED";
  if (DEVISE === "INR") return " ₹";
  return " €";
}
const _DEVISE_0DP = ["JPY", "CNY", "KRW"];
function fmt(val) {
  const n = parseFloat(val);
  const dp = _DEVISE_0DP.includes(DEVISE) ? 0 : 2;
  return n.toLocaleString("fr-FR", { minimumFractionDigits: dp, maximumFractionDigits: dp }) + devSym();
}
function fmtS(val, sign = false) {
  const n = parseFloat(val);
  const dp = _DEVISE_0DP.includes(DEVISE) ? 0 : 2;
  const s = n.toLocaleString("fr-FR", { minimumFractionDigits: dp, maximumFractionDigits: dp }) + devSym();
  return sign && n > 0 ? "+" + s : s;
}
function fmtPct(val) {
  return (parseFloat(val) * 100).toFixed(2) + " %";
}

// Bulletin : un zéro (0 €, 0 %) s'affiche comme une case vide, à la manière
// d'un vrai bulletin. Les panneaux f(x), qui détaillent un calcul, gardent les
// leurs : là, un zéro est une information.
// Montants : nul en dessous du demi-centime. Taux : stockés en fraction
// (0,40 % = 0,004), donc un seuil à part, sans quoi un petit taux disparaîtrait.
const estZero = v => Math.abs(parseFloat(v) || 0) < 0.005;
const tauxNul = v => Math.abs(parseFloat(v) || 0) < 1e-7;
const pctOuVide = (v, signe = '') => tauxNul(v) ? '' : `${signe}${fmtPct(v)}`;
const montantOuVide = (v, signe = '') => estZero(v) ? '' : `${signe}${fmt(v)}`;
// Taux effectif (fraction) en « 1.3 % » ; vide si nul.
const tauxEffOuVide = t => tauxNul(t) ? '' : ` (${(t * 100).toFixed(1)} %)`;
// Lit la date de simulation depuis le formulaire actif (format ISO YYYY-MM-DD)
function getDatePaie() {
  const src   = document.body.classList.contains("is-mobile") ? "m-date" : "d-date";
  const other = src === "m-date" ? "d-date" : "m-date";
  return document.getElementById(src)?.value || document.getElementById(other)?.value || TODAY;
}

// Formate une date ISO en DD/MM/YYYY pour l'affichage
function formatDate(iso) {
  if (!iso) return "—";
  const [y, m, d] = iso.split("-");
  return `${d}/${m}/${y}`;
}

// ── Prélèvement à la source ──────────────────────────────────────────────────
// Calculé par le back (calculs/pas.rs) sur la grille de taux par défaut datée
// en base (migration 0140) ou sur le taux personnalisé saisi. Le front ne fait
// que lire `b.pas` : taux UNIQUE appliqué à toute la base (art. 204 H CGI).
// Absent hors France/FPT et avant 2019 → objet nul, `present: false`.
function _pas(b) {
  const p = b?.pas;
  if (!p) return { present: false, total: 0, taux_effectif: 0 };
  return {
    present: true,
    total: parseFloat(p.montant),
    taux_effectif: parseFloat(p.taux),
    base: parseFloat(p.base),
    origine: p.origine,
    grille: p.grille || [],
    source: p.source || '',
    zone: p.zone || 'METROPOLE',
    abattement: parseFloat(p.abattement) || 0,
    assiette: parseFloat(p.assiette ?? p.base),
  };
}

// Le montant net social n'existe que sur un bulletin français (privé ou FPT).
const _netSocialApplicable = b => ['france', 'fonction_publique'].includes(b?.salarie?.pays);

// Plage de la grille où tombe la base : borne_min ≤ base < borne_max.
function _pasPlage(grille, base) {
  return grille.findIndex(t => base >= parseFloat(t.borne_min)
    && (t.borne_max == null || base < parseFloat(t.borne_max)));
}

// ── Catégorie → classe CSS ────────────────────────────────────────────────────
const CAT_CLASS = {
  "Sécurité Sociale":       "cat-ss",
  "CSG/CRDS":               "cat-csg",
  "Retraite complémentaire":"cat-ret",
  "Prévoyance":             "cat-prev",
  "Chômage":                "cat-cho",
  "Allègement":             "cat-alleg",
  "Aide à l'emploi":        "cat-alleg",
  "Heures supplémentaires": "cat-alleg",
  "Ajout manuel":           "cat-perso",
  // Suisse
  "1er pilier":             "cat-ss",
  "Assurance chômage":      "cat-cho",
  "Assurance accidents":    "cat-acc",
  "Prévoyance maladie":     "cat-prev",
  "Prévoyance (LPP)":       "cat-ret",
  // Luxembourg
  "Assurance pension":          "cat-ret",
  "Assurance maladie":          "cat-ss",
  "Assurance dépendance":       "cat-prev",
  "Mutualité des employeurs":   "cat-ss",
  // Italie
  "Previdenza sociale":         "cat-ss",
  "Disoccupazione":             "cat-cho",
  "Assicurazione infortuni":    "cat-acc",
  "Fine rapporto":              "cat-prev",
  "Allegement":                 "cat-alleg",
  "Bonus IRPEF":                "cat-alleg",
  "Imposta":                    "cat-imp",
  "Imposta regionale":          "cat-imp",
  // Canada / Québec
  "Retraite fédérale":          "cat-ret",
  "Retraite Québec":            "cat-ret",
  "Chômage fédéral":            "cat-cho",
  "Parentalité Québec":         "cat-ss",
  "Santé Québec":               "cat-ss",
  "Impôt fédéral":              "cat-imp",
  "Impôt provincial":           "cat-imp",
  "Autres":                     "cat-prev",
};

// ── Registre formules ────────────────────────────────────────────────────────
// Alimenté à chaque render ; clé stable = code_cotisation + '_' + type.
const _fmStore = {};

// Assiette : formule de calcul selon le code de cotisation.
const BASE_FORMULES = {
  SS_VIEILLESSE_PLAF:   'min(Salaire brut, Plafond Mensuel Sécurité Sociale — PMSS)',
  CHOMAGE:              'min(Salaire brut, 4 × PMSS)',
  AGS:                  'min(Salaire brut, 4 × PMSS)',
  CSG_DEDUCTIBLE:       'Salaire brut × 98,25 % (abattement pour frais professionnels, limité à 4 PMSS)  +  prévoyance patronale  −  heures supp./compl. exonérées (CSS art. L136-1-1)',
  CSG_NON_DEDUCTIBLE:   'Salaire brut × 98,25 % (abattement limité à 4 PMSS)  +  prévoyance patronale  −  heures supp./compl. exonérées',
  CRDS:                 'Salaire brut × 98,25 % (abattement limité à 4 PMSS)  +  prévoyance patronale  −  heures supp./compl. exonérées',
  MUTUELLE:             'Forfait en euros, ou taux × PMSS, brut ou tranche 1, selon le contrat',
  PREVOYANCE_CONV:      'Taux × brut, tranche 1 ou tranche B (1 à 4 PMSS), ou forfait, selon le contrat',
  PREVOYANCE_CONV_T2:   'Taux de tranche B × (brut − PMSS), dans la limite de 3 PMSS',
  CSG_CRDS_HS:          'Heures supp./compl. exonérées d\'impôt × 98,25 %  — CSG et CRDS non déductibles (CGI art. 154 quinquies)',
  AGIRC_ARRCO_T1:       'min(Salaire brut, PMSS)  — Tranche 1 (entre 0 et 1 PMSS)',
  AGIRC_ARRCO_CEG_T1:   'min(Salaire brut, PMSS)  — Tranche 1',
  PREVOYANCE_CADRE_MIN: 'min(Salaire brut, PMSS)  — Tranche A',
  AGIRC_ARRCO_T2:       'Fraction du salaire entre 1 PMSS et 8 PMSS  — Tranche 2',
  AGIRC_ARRCO_CEG_T2:   'Fraction du salaire entre 1 PMSS et 8 PMSS  — Tranche 2',
  AGIRC_ARRCO_CET_T1:   'min(Salaire brut, PMSS)  — Tranche 1, due seulement si le salaire dépasse le PMSS',
  AGIRC_ARRCO_CET_T2:   'Fraction du salaire entre 1 PMSS et 8 PMSS  — Tranche 2',
  APEC:                 'min(Salaire brut, 4 × PMSS)  — cadres',
};

function buildFormulaStar(key, interactive = true) {
  const spans = ['f','(','x',')']
    .map((ch, i) => `<span style="animation-delay:${i * 45}ms">${ch}</span>`)
    .join('');
  if (!interactive) {
    return `<span class="formula-star" aria-hidden="true">${spans}</span>`;
  }
  return `<span class="formula-star" data-fmkey="${key}" onclick="event.stopPropagation();showFormula('${key}')">${spans}</span>`;
}

window.togglePasDetail = function(expandId) {
  const panel = document.getElementById(expandId);
  if (!panel) return;
  const isOpen = panel.style.display !== 'none';
  panel.style.display = isOpen ? 'none' : 'block';
  const arrow = document.getElementById(expandId + '-arrow');
  if (arrow) arrow.classList.toggle('open', !isOpen);
};

// Décompose un calcul dans l'encadré noir en 3 temps successifs, pour lever
// toute ambiguïté : (1) la formule avec le nom de chaque terme, (2) les mêmes
// termes remplacés par leurs valeurs, (3) le regroupement chiffré jusqu'au
// résultat. `steps` = [{ label, sym, num, grp }] : une ou plusieurs
// sous-formules empilées (ex. SJB puis IJ puis IJSS). Les `=` sont alignés.
function fmDecomp(steps) {
  const w = Math.max(...steps.map(s => s.label.length));
  const body = steps.map(s => {
    const pad = ' '.repeat(w);
    return `${s.label.padEnd(w)}  =  ${s.sym}\n${pad}  =  ${s.num}\n${pad}  =  ${s.grp}`;
  }).join('\n\n');
  return `<div class="fm-chiffres">${body}</div>`;
}

function buildAidePosteFormulaContent(d) {
  const forfaitAnnuel  = parseFloat(d.forfait_annuel);
  const forfaitMensuel = parseFloat(d.forfait_mensuel);
  const etp            = parseFloat(d.etp);
  const etpRatio       = parseFloat(d.etp_ratio);
  const frac           = parseFloat(d.absent_fraction);
  const partAbsente    = parseFloat(d.part_absente);   // 30 % SMIC × part absente (pour 1 ETP)
  const aide           = parseFloat(d.aide);

  // Base mensuelle pour 1 ETP avant proratisation du temps de travail.
  const partTravaillee = forfaitMensuel * (1 - frac);
  const baseAvantEtp   = partTravaillee + partAbsente;
  // Décote due au temps partiel (ETP < 100 %).
  const decoteTp       = baseAvantEtp - aide;

  const rows = [];
  rows.push(`<tr><td>Forfait annuel (${esc(d.tranche)})</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(forfaitAnnuel)}</td></tr>`);
  rows.push(`<tr><td>÷ 12 (versement mensuel)</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(forfaitMensuel)}</td></tr>`);

  if (frac > 0) {
    rows.push(`<tr><td>dont part travaillée (× ${fmtPct(1 - frac)})</td><td class="fm-op">=</td><td class="fm-val">${fmt(partTravaillee)}</td></tr>`);
    rows.push(`<tr><td>dont part en arrêt (30 % SMIC × ${fmtPct(frac)})</td><td class="fm-op">+</td><td class="fm-val">${fmt(partAbsente)}</td></tr>`);
    rows.push(`<tr><td>Base mensuelle (pour 1 ETP)</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(baseAvantEtp)}</td></tr>`);
  }

  rows.push(`<tr><td>Quotité de travail — ETP ${fmtPct(etp / 100)}</td><td class="fm-op">×</td><td class="fm-val c-taux">${etpRatio.toLocaleString('fr-FR')}</td></tr>`);
  if (Math.abs(decoteTp) >= 0.005) {
    rows.push(`<tr><td>Décote temps partiel (ETP &lt; 100 %)</td><td class="fm-op">−</td><td class="fm-val c-sal">${fmt(decoteTp)}</td></tr>`);
  }
  rows.push(`<tr class="fm-result fm-sep"><td>Aide au poste mensuelle</td><td class="fm-op">=</td><td class="fm-val c-alleg">${fmt(aide)}</td></tr>`);

  const steps = [{
    label: 'Forfait mensuel',
    sym: `Forfait annuel  ÷  12`,
    num: `${fmt(forfaitAnnuel)}  ÷  12`,
    grp: `${fmt(forfaitMensuel)}`,
  }];
  if (frac > 0) {
    steps.push({
      label: 'Base mensuelle',
      sym: `Part travaillée  +  Part en arrêt (30 % SMIC)`,
      num: `${fmt(partTravaillee)}  +  ${fmt(partAbsente)}`,
      grp: `${fmt(baseAvantEtp)}`,
    });
  }
  steps.push({
    label: 'Aide au poste',
    sym: `Base mensuelle  ×  Quotité ETP`,
    num: `${fmt(baseAvantEtp)}  ×  ${etpRatio.toLocaleString('fr-FR')}`,
    grp: `${fmt(aide)}`,
  });
  return `
    <div class="fm-generic">Forfait annuel  ÷ 12  ×  ETP</div>
    ${fmDecomp(steps)}
    <div class="fm-base-note">Aide forfaitaire de l'État (ASP) versée à l'employeur d'une entreprise adaptée
    au titre d'un travailleur RQTH. Elle ne touche ni le brut ni le net du salarié&nbsp;:
    elle <b>vient en déduction du coût employeur</b> (ligne patronale négative).</div>
    <table class="fm-calc">${rows.join('')}</table>`;
}

// Réduction de cotisations salariales sur heures supp/compl : gain majoré × taux
// (somme vieillesse + retraite compl., plafonné à 11,31 %).
function buildReducSalHsFormula(d) {
  const gain    = parseFloat(d.gain_total);
  const taux    = parseFloat(d.taux_reduc);
  const plafond = parseFloat(d.plafond_taux);
  const reduc   = parseFloat(d.reduction);
  const plafonne = Math.abs(taux - plafond) < 1e-6;
  const rows = [];
  rows.push(`<tr><td>Rémunération HS/HC majorée</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(gain)}</td></tr>`);
  rows.push(`<tr><td>Taux (vieillesse + retraite compl.${plafonne ? ', plafonné' : ''})</td><td class="fm-op">×</td><td class="fm-val c-taux">${fmtPct(taux)}</td></tr>`);
  rows.push(`<tr class="fm-result fm-sep"><td>Réduction salariale</td><td class="fm-op">=</td><td class="fm-val c-alleg">+ ${fmt(reduc)}</td></tr>`);
  return `
    <div class="fm-generic">Rémunération HS/HC  ×  min(taux vieillesse, ${fmtPct(plafond)})</div>
    ${fmDecomp([{
      label: 'Réduction',
      sym: `Rémunération HS/HC  ×  Taux${plafonne ? ' (plafonné)' : ''}`,
      num: `${fmt(gain)}  ×  ${fmtPct(taux)}`,
      grp: `${fmt(reduc)}`,
    }])}
    <div class="fm-base-note">Réduction des cotisations salariales d'assurance vieillesse sur les heures
    supplémentaires/complémentaires (loi du 24/12/2018). Elle <b>vient en déduction des cotisations
    salariales</b> : elle augmente le net à payer, sans changer le brut.</div>
    <table class="fm-calc">${rows.join('')}</table>`;
}

// Déduction forfaitaire patronale : nombre d'heures supp × tarif (€/h selon effectif).
function buildDfpHsFormula(d) {
  const heures = parseFloat(d.heures_supp);
  const tarif  = parseFloat(d.tarif);
  const ded    = parseFloat(d.deduction);
  const rows = [];
  rows.push(`<tr><td>Heures supplémentaires</td><td class="fm-op">=</td><td class="fm-val c-base">${heures.toLocaleString('fr-FR')} h</td></tr>`);
  rows.push(`<tr><td>Tarif forfaitaire (effectif)</td><td class="fm-op">×</td><td class="fm-val c-taux">${fmt(tarif)} / h</td></tr>`);
  rows.push(`<tr class="fm-result fm-sep"><td>Déduction patronale</td><td class="fm-op">=</td><td class="fm-val c-alleg">− ${fmt(ded)}</td></tr>`);
  return `
    <div class="fm-generic">Heures supp.  ×  tarif (€/h)</div>
    ${fmDecomp([{
      label: 'Déduction',
      sym: `Heures supplémentaires  ×  Tarif forfaitaire`,
      num: `${heures.toLocaleString('fr-FR')} h  ×  ${fmt(tarif)} €/h`,
      grp: `${fmt(ded)}`,
    }])}
    <div class="fm-base-note">Déduction forfaitaire de cotisations patronales par heure supplémentaire
    (1,50 € si &lt; 20 salariés, 0,50 € à partir de 20). Elle <b>réduit le coût employeur</b>,
    sans effet sur le net du salarié.</div>
    <table class="fm-calc">${rows.join('')}</table>`;
}

// ── Panneaux f(x) des TOTAUX du bulletin ──────────────────────────────────────
// Transparence des agrégats : chaque total (net à payer, coût employeur, totaux
// de cotisations, net imposable…) est recalculé et décomposé depuis le bulletin.
function buildTotalFormulaContent(which, b) {
  if (!b) return '';
  const n = v => parseFloat(v) || 0;
  const cots = b.cotisations || [];
  const nonAlleg = c => !['Allègement', "Aide à l'emploi", 'Heures supplémentaires'].includes(c.categorie);
  const cotMain = cots.filter(nonAlleg); // lignes du tableau COTISATIONS (hors allègements)
  const totalSal    = cots.reduce((s, c) => s + n(c.montant_sal), 0);     // toutes lignes
  const totalPat    = cots.reduce((s, c) => s + n(c.montant_pat), 0);     // net des allègements
  const totalSalCot = cotMain.reduce((s, c) => s + n(c.montant_sal), 0);  // = ligne TOTAUX sal.
  const totalPatCot = cotMain.reduce((s, c) => s + n(c.montant_pat), 0);  // = ligne TOTAUX pat.
  const brut       = n(b.brut);
  const coutTotal  = n(b.cout_total_employeur);
  const pas        = _pas(b);
  const pasApplies = pas.present;
  const ijssNet    = b.absence ? n(b.absence.ijss_net) : 0;
  const ijssImp    = b.absence ? n(b.absence.ijss_imposable) : 0;
  const csgCrds    = cots.filter(c => ['CSG_NON_DEDUCTIBLE', 'CRDS', 'CSG_CRDS_HS'].includes(c.code))
                         .reduce((s, c) => s + n(c.montant_sal), 0);
  const exoHs      = b.heures_sup ? n(b.heures_sup.exo_fiscale) : 0;
  const gainHs     = b.heures_sup ? n(b.heures_sup.gain_total) : 0;
  const netImposable  = n(b.net_imposable);
  const netAvantImpot = n(b.net_a_payer);      // brut − cot. sal + IJSS nettes + frais
  const fraisNet      = (b.frais_professionnels || []).reduce((s, l) => s + n(l.montant), 0);
  const anNet         = (b.avantages_nature || []).reduce((s, l) => s + n(l.montant), 0);
  // Lot I : part salariale des titres (déjà dans le net avant impôt), puis
  // retenues après l'impôt.
  const titresNet     = _apresLignes(b, false).reduce((s, l) => s + n(l.montant), 0);
  const apresLignes   = _apresLignes(b, true);
  const apresImpot    = apresLignes.reduce((s, l) => s + n(l.montant), 0);
  const netPayer      = netAvantImpot - pas.total - apresImpot;

  // Ligne détaillée d'une cotisation : « libellé (base × taux) − montant ». On
  // remonte d'un cran — aucun montant n'apparaît sans son calcul. Certaines
  // cotisations (bases plafonnées, forfaits) ont une base propre ≠ brut : on
  // affiche la base réellement utilisée par le backend (c.base).
  const detailRow = (c, isSal, cls) => {
    const taux    = isSal ? c.taux_sal   : c.taux_pat;
    const montant = isSal ? c.montant_sal : c.montant_pat;
    const det = n(taux) > 0 ? ` <span class="c-dim">(${fmt(c.base)} × ${fmtPct(taux)})</span>` : '';
    return `<tr><td>${esc(c.libelle)}${det}</td><td class="fm-op">−</td><td class="fm-val ${cls}">${fmt(montant)}</td></tr>`;
  };

  if (which === 'cot_sal' || which === 'cot_pat') {
    const isSal = which === 'cot_sal';
    const lignes = cotMain.filter(c => n(isSal ? c.montant_sal : c.montant_pat) > 0);
    const tot = isSal ? totalSalCot : totalPatCot;
    const cls = isSal ? 'c-sal' : 'c-pat';
    const titre = isSal ? 'Total cotisations salariales' : 'Total charges patronales';
    return `
      <div class="fm-generic">${titre}  =  Σ ( base × taux )  de chaque ligne</div>
      <div class="fm-base-note">Somme des ${isSal
        ? 'cotisations à la charge du salarié (retraite, maladie, CSG/CRDS, chômage…), déduites du brut pour obtenir le net'
        : 'cotisations patronales du tableau (avant allègements), qui s\'ajoutent au brut pour former le coût employeur'}.
        Chaque montant = base (assiette réelle, éventuellement plafonnée) × taux.</div>
      <table class="fm-calc">
        ${lignes.map(c => detailRow(c, isSal, cls)).join('')}
        <tr class="fm-result fm-sep"><td>${titre}</td><td class="fm-op">=</td><td class="fm-val ${cls}">− ${fmt(tot)}</td></tr>
      </table>`;
  }

  if (which === 'charges_pat') {
    const allegPat = cots.filter(c => !nonAlleg(c)).reduce((s, c) => s + n(c.montant_pat), 0); // ≤ 0
    const rows = cotMain.filter(c => n(c.montant_pat) > 0).map(c => detailRow(c, false, 'c-pat'));
    rows.push(`<tr class="fm-sep"><td>Cotisations patronales brutes</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(totalPatCot)}</td></tr>`);
    if (allegPat < 0) rows.push(`<tr><td>Allègements patronaux (Fillon, aides…)</td><td class="fm-op">−</td><td class="fm-val c-alleg">${fmt(Math.abs(allegPat))}</td></tr>`);
    rows.push(`<tr class="fm-result fm-sep"><td>Charges patronales (nettes)</td><td class="fm-op">=</td><td class="fm-val c-pat">${fmt(totalPat)}</td></tr>`);
    return `
      <div class="fm-generic">Charges patronales  =  Σ cotisations patronales brutes  −  Allègements</div>
      <div class="fm-base-note">Cotisations à la charge de l'employeur, déduction faite des allègements
      (réduction générale Fillon, aides…). Ajoutées au brut, elles forment le coût total employeur.</div>
      <table class="fm-calc">${rows.join('')}</table>`;
  }

  if (which === 'net') {
    const rows = [
      `<tr><td>Salaire brut</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(brut)}</td></tr>`,
      `<tr><td>Cotisations salariales</td><td class="fm-op">−</td><td class="fm-val c-sal">${fmt(totalSal)}</td></tr>`,
    ];
    if (ijssNet > 0) rows.push(`<tr><td>IJSS nettes réintégrées (subrogation)</td><td class="fm-op">+</td><td class="fm-val c-alleg">${fmt(ijssNet)}</td></tr>`);
    if (anNet > 0) rows.push(`<tr><td>Avantages en nature (fournis en nature)</td><td class="fm-op">−</td><td class="fm-val c-sal">${fmt(anNet)}</td></tr>`);
    if (fraisNet > 0) rows.push(`<tr><td>Frais professionnels versés en net</td><td class="fm-op">+</td><td class="fm-val c-alleg">${fmt(fraisNet)}</td></tr>`);
    if (titresNet > 0) rows.push(`<tr><td>Titres-restaurant (part salariale)</td><td class="fm-op">−</td><td class="fm-val c-sal">${fmt(titresNet)}</td></tr>`);
    rows.push(`<tr><td>Net à payer avant impôt</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(netAvantImpot)}</td></tr>`);
    if (pasApplies) rows.push(`<tr><td>Prélèvement à la source (${(pas.taux_effectif * 100).toFixed(1)} %)</td><td class="fm-op">−</td><td class="fm-val c-sal">${fmt(pas.total)}</td></tr>`);
    apresLignes.forEach(l => rows.push(`<tr><td>${esc(l.libelle)}</td><td class="fm-op">−</td><td class="fm-val c-sal">${fmt(l.montant)}</td></tr>`));
    rows.push(`<tr class="fm-result fm-sep"><td>Net à payer</td><td class="fm-op">=</td><td class="fm-val c-alleg">${fmt(netPayer)}</td></tr>`);
    return `
      <div class="fm-generic">Net à payer  =  Brut  −  Cotisations salariales${ijssNet > 0 ? '  +  IJSS nettes' : ''}${anNet > 0 ? '  −  Avantages en nature' : ''}${fraisNet > 0 ? '  +  Frais' : ''}${titresNet > 0 ? '  −  Titres-restaurant' : ''}${pasApplies ? '  −  PAS' : ''}${apresImpot > 0 ? '  −  Retenues après impôt' : ''}</div>
      ${fmDecomp([{ label: 'Net à payer', sym: `Brut  −  Cot. salariales${ijssNet > 0 ? '  +  IJSS nettes' : ''}${anNet > 0 ? '  −  AN' : ''}${fraisNet > 0 ? '  +  Frais' : ''}${titresNet > 0 ? '  −  Titres' : ''}${pasApplies ? '  −  PAS' : ''}${apresImpot > 0 ? '  −  Retenues' : ''}`,
        num: `${fmt(brut)}  −  ${fmt(totalSal)}${ijssNet > 0 ? `  +  ${fmt(ijssNet)}` : ''}${anNet > 0 ? `  −  ${fmt(anNet)}` : ''}${fraisNet > 0 ? `  +  ${fmt(fraisNet)}` : ''}${titresNet > 0 ? `  −  ${fmt(titresNet)}` : ''}${pasApplies ? `  −  ${fmt(pas.total)}` : ''}${apresImpot > 0 ? `  −  ${fmt(apresImpot)}` : ''}`,
        grp: `${fmt(netPayer)}` }])}
      <div class="fm-base-note">Ce que perçoit réellement le salarié : le brut moins les cotisations salariales${ijssNet > 0 ? ', plus les IJSS nettes versées par subrogation' : ''}${pasApplies ? ', moins l\'impôt prélevé à la source' : ''}${apresImpot > 0 ? ', moins les retenues qui suivent l\'impôt (saisie, pension alimentaire, acompte)' : ''}.</div>
      <table class="fm-calc">${rows.join('')}</table>`;
  }

  if (which === 'net_social') {
    const netSocial = montantNetSocial(b);
    return `
      <div class="fm-generic">Montant net social  =  Salaire brut  −  Cotisations et contributions salariales obligatoires</div>
      ${fmDecomp([{ label: 'Net social', sym: 'Brut  −  Cot. salariales (CSG/CRDS comprises)', num: `${fmt(brut)}  −  ${fmt(totalSal)}`, grp: fmt(netSocial) }])}
      <div class="fm-base-note">C'est le montant à déclarer chaque trimestre pour la <strong>prime d'activité</strong>
      et le <strong>RSA</strong> : inutile de le reconstituer, il est imprimé sur le bulletin depuis juillet 2023.
      Il diffère du net à payer avant impôt${anNet > 0 ? ' (les avantages en nature y restent : ce sont des revenus)' : ''}${fraisNet > 0 ? ', ne comprend pas les frais professionnels remboursés' : ''}${ijssNet > 0 ? ' et ne comprend pas les IJSS reversées par subrogation' : ''}.
      Sur un vrai bulletin, la part salariale de la mutuelle et de la prévoyance obligatoires s'en déduit aussi :
      le simulateur ne les modélise pas.</div>
      <table class="fm-calc">
        <tr><td>Salaire brut</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(brut)}</td></tr>
        <tr><td>Cotisations et contributions salariales</td><td class="fm-op">−</td><td class="fm-val c-sal">${fmt(totalSal)}</td></tr>
        <tr class="fm-result fm-sep"><td>Montant net social</td><td class="fm-op">=</td><td class="fm-val c-alleg">${fmt(netSocial)}</td></tr>
      </table>`;
  }

  if (which === 'super_brut') {
    const opPat = totalPat < 0 ? '−' : '+';
    const frais = _fraisTotal(b);
    const titres = _titresPatronal(b);
    return `
      <div class="fm-generic">Coût total employeur  =  Salaire brut  +  Charges patronales (nettes des allègements)${frais > 0 ? '  +  Frais versés en net' : ''}${titres > 0 ? '  +  Titres-restaurant' : ''}</div>
      ${fmDecomp([{ label: 'Coût employeur', sym: `Salaire brut  +  Charges patronales${frais > 0 ? '  +  Frais' : ''}${titres > 0 ? '  +  Titres' : ''}`, num: `${fmt(brut)}  ${opPat}  ${fmt(Math.abs(totalPat))}${frais > 0 ? `  +  ${fmt(frais)}` : ''}${titres > 0 ? `  +  ${fmt(titres)}` : ''}`, grp: `${fmt(coutTotal)}` }])}
      <div class="fm-base-note">Le coût total employeur (on dit parfois « super brut ») est le coût réel du salarié pour l'employeur : le brut versé
      plus l'ensemble des cotisations patronales, déduction faite des allègements (Fillon, aides…)${frais > 0 ? `,
      plus les frais versés en net (indemnités de repas, transport) : hors brut et hors cotisations, ils restent une dépense de l'employeur` : ''}${titres > 0 ? `,
      plus la part patronale exonérée des titres-restaurant` : ''}.</div>
      <table class="fm-calc">
        <tr><td>Salaire brut</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(brut)}</td></tr>
        <tr><td>Charges patronales (nettes des allègements)</td><td class="fm-op">${opPat}</td><td class="fm-val c-pat">${fmt(Math.abs(totalPat))}</td></tr>
        ${frais > 0 ? `<tr><td>Frais professionnels versés en net</td><td class="fm-op">+</td><td class="fm-val c-base">${fmt(frais)}</td></tr>` : ''}
        ${titres > 0 ? `<tr><td>Titres-restaurant (part patronale exonérée)</td><td class="fm-op">+</td><td class="fm-val c-base">${fmt(titres)}</td></tr>` : ''}
        <tr class="fm-result fm-sep"><td>Coût total employeur</td><td class="fm-op">=</td><td class="fm-val c-eblue">${fmt(coutTotal)}</td></tr>
      </table>`;
  }

  if (which === 'net_imposable') {
    const rows = [
      `<tr><td>Salaire brut</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(brut)}</td></tr>`,
      `<tr><td>Cotisations salariales</td><td class="fm-op">−</td><td class="fm-val c-sal">${fmt(totalSal)}</td></tr>`,
      `<tr><td>CSG/CRDS non déductibles (réintégrées)</td><td class="fm-op">+</td><td class="fm-val c-base">${fmt(csgCrds)}</td></tr>`,
    ];
    if (ijssImp > 0) rows.push(`<tr><td>IJSS imposables</td><td class="fm-op">+</td><td class="fm-val c-base">${fmt(ijssImp)}</td></tr>`);
    if (exoHs > 0)   rows.push(`<tr><td>Heures supp./compl. exonérées d'impôt</td><td class="fm-op">−</td><td class="fm-val c-alleg">${fmt(exoHs)}</td></tr>`);
    rows.push(`<tr class="fm-result fm-sep"><td>Net imposable (base PAS)</td><td class="fm-op">=</td><td class="fm-val c-green">${fmt(netImposable)}</td></tr>`);
    return `
      <div class="fm-generic">Net imposable  =  Brut  −  Cot. salariales  +  CSG/CRDS non déductibles${ijssImp > 0 ? '  +  IJSS imposables' : ''}${exoHs > 0 ? '  −  HS exonérées' : ''}</div>
      <div class="fm-base-note">Base du prélèvement à la source. Diffère du net à payer : la CSG/CRDS non
      déductible (2,90 %) reste imposable, et les IJSS imposables y sont intégrées.</div>
      <table class="fm-calc">${rows.join('')}</table>`;
  }

  if (which === 'brut') {
    if (b.absence) {
      const a = b.absence;
      const rows = [`<tr><td>Assiette de référence (salaire − retenue + maintien)</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(a.assiette_ref)}</td></tr>`];
      if (n(a.ijss_brut) > 0)      rows.push(`<tr><td>IJSS brutes déduites (subrogation)</td><td class="fm-op">−</td><td class="fm-val c-sal">${fmt(a.ijss_brut)}</td></tr>`);
      if (n(a.ajustement_net) > 0) rows.push(`<tr><td>Ajustement du net (garantie du net)</td><td class="fm-op">−</td><td class="fm-val c-sal">${fmt(a.ajustement_net)}</td></tr>`);
      rows.push(`<tr class="fm-result fm-sep"><td>Salaire brut (assiette des cotisations)</td><td class="fm-op">=</td><td class="fm-val c-gray">${fmt(brut)}</td></tr>`);
      return `
        <div class="fm-generic">Brut soumis à cotisations  =  Assiette de référence  −  IJSS brutes  −  Ajustement</div>
        <div class="fm-base-note">Avec une absence, l'assiette des cotisations part du salaire plein diminué de la
        retenue et augmenté du maintien, puis les IJSS brutes (subrogation) et l'ajustement de la garantie du net
        en sont retranchés.</div>
        <table class="fm-calc">${rows.join('')}</table>`;
    }
    const rows = [];
    if (gainHs > 0) {
      rows.push(`<tr><td>Salaire de base</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(brut - gainHs)}</td></tr>`);
      rows.push(`<tr><td>Heures supp./compl. (majorées)</td><td class="fm-op">+</td><td class="fm-val c-base">${fmt(gainHs)}</td></tr>`);
    }
    rows.push(`<tr class="fm-result fm-sep"><td>Salaire brut (assiette des cotisations)</td><td class="fm-op">=</td><td class="fm-val c-gray">${fmt(brut)}</td></tr>`);
    return `
      <div class="fm-generic">Salaire brut  =  rémunération soumise à cotisations sociales</div>
      <div class="fm-base-note">Assiette des cotisations : la rémunération avant toute déduction sociale${gainHs > 0 ? ', heures supplémentaires majorées incluses' : ''}.</div>
      <table class="fm-calc">${rows.join('')}</table>`;
  }

  if (which === 'perte_absence' && b.absence) {
    const netRef = n(b.absence.net_reference);
    const perte  = Math.max(0, netRef - netAvantImpot);
    return `
      <div class="fm-generic">Perte de salaire  =  Net sans absence  −  Net avec absence   (net avant impôt)</div>
      ${fmDecomp([{ label: 'Perte', sym: 'Net de référence  −  Net avant impôt', num: `${fmt(netRef)}  −  ${fmt(netAvantImpot)}`, grp: `${fmt(perte)}` }])}
      <div class="fm-base-note">Écart, sur le net avant impôt, entre un mois plein sans absence et ce bulletin —
      l'effet réel de l'arrêt sur la paie du salarié ce mois-ci.</div>
      <table class="fm-calc">
        <tr><td>Net avant impôt d'un mois plein (référence)</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(netRef)}</td></tr>
        <tr><td>Net avant impôt avec absence</td><td class="fm-op">−</td><td class="fm-val c-base">${fmt(netAvantImpot)}</td></tr>
        <tr class="fm-result fm-sep"><td>Perte de salaire</td><td class="fm-op">=</td><td class="fm-val c-sal">− ${fmt(perte)}</td></tr>
      </table>`;
  }

  // Coût employeur de la SEULE période d'arrêt tombant dans le mois — jamais le
  // mois entier : les jours travaillés n'y ont pas leur place, et ce chiffre
  // n'est donc comparable à aucun coût mensuel.
  if (which === 'cout_absence' && b.absence) {
    const ca = _coutAbsencePeriode(b);
    if (!ca) return '';
    const opPat  = ca.quotePat < 0 ? '−' : '+';
    const rows = [
      `<tr><td>Maintien de salaire (brut)</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(ca.maintien)}</td></tr>`,
    ];
    if (ca.ijssBrut > 0) rows.push(`<tr><td>IJSS brutes déduites du brut (subrogation)</td><td class="fm-op">−</td><td class="fm-val c-sal">${fmt(ca.ijssBrut)}</td></tr>`);
    if (ca.ajust > 0)    rows.push(`<tr><td>Ajustement (garantie du net)</td><td class="fm-op">−</td><td class="fm-val c-sal">${fmt(ca.ajust)}</td></tr>`);
    rows.push(`<tr class="fm-sep"><td>Brut porté par l'employeur pendant l'arrêt</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(ca.brutAbs)}</td></tr>`);
    rows.push(`<tr><td>Charges patronales afférentes <span class="c-dim">(taux moyen du mois : ${fmtPct(Math.abs(ca.tauxPat))})</span></td><td class="fm-op">${opPat}</td><td class="fm-val c-pat">${fmt(Math.abs(ca.quotePat))}</td></tr>`);
    if (ijssNet > 0) rows.push(`<tr><td class="c-dim">IJSS nettes avancées au salarié puis remboursées par la Sécurité sociale <span class="c-dim">(neutres)</span></td><td class="fm-op c-dim">±</td><td class="fm-val c-dim">${fmt(ijssNet)}</td></tr>`);
    rows.push(`<tr class="fm-result fm-sep"><td>Coût employeur de l'arrêt</td><td class="fm-op">=</td><td class="fm-val c-pat">${fmt(ca.cout)}</td></tr>`);
    return `
      <div class="fm-generic">Coût de l'arrêt  =  Brut porté pendant l'arrêt  ${opPat}  Charges patronales afférentes</div>
      ${fmDecomp([{ label: 'Coût de l\'arrêt', sym: `Brut porté pendant l'arrêt  ${opPat}  Charges patronales`, num: `${fmt(ca.brutAbs)}  ${opPat}  ${fmt(Math.abs(ca.quotePat))}`, grp: `${fmt(ca.cout)}` }])}
      <div class="fm-base-note">Coût des <b>seuls jours d'arrêt tombant sur ce bulletin</b> — les jours travaillés
      en sont exclus, ce montant n'est donc pas comparable au coût d'un mois. La retenue d'absence n'est pas un coût
      (ce salaire n'est pas dû) : l'employeur ne supporte que le maintien${ca.ijssBrut > 0 ? `, diminué des IJSS
      déduites du brut et de l'ajustement de garantie du net` : ''}, plus les charges patronales correspondantes
      (quote-part du brut du mois, allègements déduits).${ijssNet > 0 ? ` Les IJSS nettes avancées au salarié sont
      remboursées à l'employeur par la Sécurité sociale : elles ne lui coûtent rien.` : ''}
      ${ca.cout === 0 ? ' Ici, aucun maintien n\'est dû (carence) : l\'arrêt ne coûte rien à l\'employeur ce mois-ci.' : ''}</div>
      <table class="fm-calc">${rows.join('')}</table>`;
  }

  return '';
}

// Lignes d'absence rendues dans la grille du tableau des cotisations (desktop) :
// libellé sur les 3 premières colonnes, montant dans la 4e (PART SALARIÉ),
// colonnes patronales vides → alignement natif sur la colonne salariale.
const _ABS_COLGROUP = `<colgroup><col><col style="width:12%"><col style="width:12%"><col style="width:12%"><col style="width:12%"><col style="width:12%"></colgroup>`;

function _absenceRow(label, cls, sign, amount, fmkey) {
  return `<tr>
      <td colspan="3">${label}</td>
      <td class="r ${cls}" style="cursor:pointer" onclick="showFormula('${fmkey}')">${sign} ${fmt(amount)}${buildFormulaStar(fmkey)}</td>
      <td colspan="2"></td>
    </tr>`;
}

// Frais professionnels versés en net (indemnités de repas IDCC 0016) : une
// ligne par indemnité, « nombre × montant unitaire », formule = explication back.
function _fraisLignes(b) {
  const lignes = b?.salarie?.pays === 'france' ? (b.frais_professionnels || []) : [];
  lignes.forEach(l => { _fmStore['FRAIS_' + l.code] = { type: 'frais', l }; });
  return lignes;
}
const _fraisLibelle = l => `${esc(l.libelle)} <span class="c-dim">(${parseFloat(l.nombre).toLocaleString('fr-FR')} × ${
  l.montant_unitaire == null ? 'barème non intégré' : fmt(l.montant_unitaire)})</span>`;

// Avantages en nature retenus sur le net (ils sont déjà dans le brut).
function _anRetenue(b) {
  const lignes = b?.salarie?.pays === 'france' ? (b.avantages_nature || []) : [];
  lignes.forEach((l, i) => { _fmStore['AN_' + i] = { type: 'avantage', l }; });
  return lignes;
}
function _anSectionDesktop(b) {
  const lignes = _anRetenue(b);
  if (!lignes.length) return '';
  return `
    <div class="tbl-section-head"><span class="sh-fl">-&gt;</span> AVANTAGES EN NATURE — RETENUE SUR LE NET <span class="sh-fl">&lt;-</span></div>
    <div class="rem-section" style="padding:0.3rem 0.9rem 0.4rem">
      ${_absenceEmbedTable(lignes.map((l, i) => _absenceRow(`${esc(l.libelle)} <span class="c-dim">(fourni en nature)</span>`, 'c-red', '−', l.montant, 'AN_' + i)).join(''))}
    </div>`;
}
function _anRowsMobile(b) {
  return _anRetenue(b).map((l, i) => `<div class="mob-row">
        <span class="mob-lbl">${esc(l.libelle)} (retenue)</span>
        <span class="mob-val c-red" style="cursor:pointer" onclick="showFormula('AN_${i}')">− ${fmt(l.montant)}${buildFormulaStar('AN_' + i)}</span>
      </div>`).join('');
}

// Total des frais professionnels versés en net (indemnités IDCC 0016) : hors
// brut, mais dans le coût employeur (super brut).
function _fraisTotal(b) {
  return b?.salarie?.pays === 'france'
    ? (b.frais_professionnels || []).reduce((s, l) => s + (parseFloat(l.montant) || 0), 0) : 0;
}

function _fraisSectionDesktop(b) {
  const lignes = _fraisLignes(b);
  if (!lignes.length) return '';
  return `
    <div class="tbl-section-head"><span class="sh-fl">-&gt;</span> ${lignes.every(l => l.code === 'VERSEMENT_SANTE') ? 'VERSEMENT SANTÉ' : lignes.some(l => l.code === 'VERSEMENT_SANTE') ? 'FRAIS ET VERSEMENT SANTÉ' : 'FRAIS PROFESSIONNELS'} — VERSÉS EN NET <span class="sh-fl">&lt;-</span></div>
    <div class="rem-section" style="padding:0.3rem 0.9rem 0.4rem">
      ${_absenceEmbedTable(lignes.map(l => _absenceRow(_fraisLibelle(l), 'c-green', '+', l.montant, 'FRAIS_' + l.code)).join(''))}
    </div>`;
}

function _fraisRowsMobile(b) {
  return _fraisLignes(b).map(l => `<div class="mob-row">
        <span class="mob-lbl">${_fraisLibelle(l)}</span>
        <span class="mob-val c-green" style="cursor:pointer" onclick="showFormula('FRAIS_${l.code}')">+ ${fmt(l.montant)}${buildFormulaStar('FRAIS_' + l.code)}</span>
      </div>`).join('');
}

// Lot I — retenues réglées sur le net : part salariale des titres-restaurant
// (avant l'impôt, déjà dans net_a_payer), puis saisie, pension alimentaire et
// acompte (après l'impôt). Formule = calcul et explication du back.
function _apresLignes(b, apresImpot) {
  const lignes = b?.salarie?.pays === 'france'
    ? (b.apres_net || []).filter(l => !!l.apres_impot === apresImpot) : [];
  lignes.forEach(l => { _fmStore['APRES_' + l.code] = { type: 'apres', l }; });
  return lignes;
}
const _apresImpot = b => _apresLignes(b, true).reduce((s, l) => s + (parseFloat(l.montant) || 0), 0);
// Part patronale exonérée des titres-restaurant : hors brut, dans le coût employeur.
const _titresPatronal = b => b?.salarie?.pays === 'france'
  ? (b.apres_net || []).reduce((s, l) => s + (parseFloat(l.charge_employeur) || 0), 0) : 0;
const _apresLibelle = l => `${esc(l.libelle)}${l.calcul ? ` <span class="c-dim">(${esc(l.calcul)})</span>` : ''}${
  l.apres_impot ? ' <span class="c-dim">— après l\'impôt</span>' : ''}`;

function _apresSectionDesktop(b) {
  const lignes = [..._apresLignes(b, false), ..._apresLignes(b, true)];
  if (!lignes.length) return '';
  return `
    <div class="tbl-section-head"><span class="sh-fl">-&gt;</span> RETENUES SUR LE NET <span class="sh-fl">&lt;-</span></div>
    <div class="rem-section" style="padding:0.3rem 0.9rem 0.4rem">
      ${_absenceEmbedTable(lignes.map(l => _absenceRow(_apresLibelle(l), 'c-red', '−', l.montant, 'APRES_' + l.code)).join(''))}
    </div>`;
}

function _apresRowsMobile(b) {
  return [..._apresLignes(b, false), ..._apresLignes(b, true)].map(l => `<div class="mob-row">
        <span class="mob-lbl">${_apresLibelle(l)}</span>
        <span class="mob-val c-red" style="cursor:pointer" onclick="showFormula('APRES_${l.code}')">− ${fmt(l.montant)}${buildFormulaStar('APRES_' + l.code)}</span>
      </div>`).join('');
}

function _absenceEmbedTable(rows) {
  return `<table class="ascii-tbl abs-embed">${_ABS_COLGROUP}<tbody>${rows}</tbody></table>`;
}

// Méthode « heures réelles » : les unités rapportées au diviseur (151,67 h)
// sont des heures — jours comptés × 7 h (ouvrés) ou 35/6 h (ouvrables).
function _unitesRetenue(libelle, jours, div) {
  if (!/heures réelles/.test(libelle || '')) return { unites: jours, enHeures: false };
  const hJour = div * 12 / 52 / ((_absence?.joursType === 'ouvrables') ? 6 : 5);
  return { unites: Math.round(jours * hJour * 100) / 100, enHeures: true };
}

// ── Formules des lignes d'absence maladie (retenue, maintien, IJSS, garantie
// du net) — même squelette que les autres panneaux f(x). Toutes les valeurs
// intermédiaires viennent du backend (AbsenceResult) : raisonnement transparent.
function buildAbsenceFormulaContent(which, a, b) {
  const n = v => parseFloat(v) || 0;
  // Base des calculs d'absence = le brut mensuel plein réellement utilisé par
  // le backend : brut saisi, ou brut RECONSTITUÉ (« Brut ») si l'utilisateur a
  // saisi un net (mode paie inversée).
  const baseRef = n(a.brut_mensuel) || (n(a.retenue) * n(a.diviseur_retenue) / (a.jours_absence || 1));

  if (which === 'retenue') {
    const div = n(a.diviseur_retenue);
    const { unites, enHeures } = _unitesRetenue(a.libelle, a.jours_absence, div);
    const uniteLbl = enHeures ? "Heures d'absence" : "Jours d'absence";
    return `
      <div class="fm-generic">Retenue  =  Brut mensuel  ×  ${uniteLbl}  ÷  Diviseur mensuel</div>
      ${fmDecomp([{
        label: 'Retenue',
        sym: `Brut mensuel  ×  ${uniteLbl}  ÷  Diviseur`,
        num: `${fmt(baseRef)}  ×  ${unites}  ÷  ${div}`,
        grp: `${fmt(baseRef * unites)}  ÷  ${div}  =  ${fmt(a.retenue)}`,
      }])}
      <div class="fm-base-note">Base : Brut mensuel plein${_modeSaisie === 'net' ? ' (reconstitué à partir du net saisi)' : ''}.
      Méthode : ${esc(a.libelle)} — ${/forfait/.test(a.libelle || '')
        ? 'forfait jours : diviseur = jours payés de l\'année ÷ 12 (jours du forfait + 25 jours de congés + fériés en semaine), jours ouvrés d\'absence.'
        : 'le diviseur dépend de la méthode de décompte choisie (jours du mois, 26 ouvrables, 21,67 ouvrés ou 151,67 h).'}</div>
      <table class="fm-calc">
        <tr><td>Brut mensuel</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(baseRef)}</td></tr>
        <tr><td>${enHeures ? `Heures d'absence (${a.jours_absence} j)` : `Jours d'absence comptés`}</td><td class="fm-op">×</td><td class="fm-val c-taux">${unites}</td></tr>
        <tr><td>Diviseur mensuel</td><td class="fm-op">÷</td><td class="fm-val c-taux">${n(a.diviseur_retenue)}</td></tr>
        <tr class="fm-result fm-sep"><td>Retenue absence</td><td class="fm-op">=</td><td class="fm-val c-sal">− ${fmt(a.retenue)}</td></tr>
      </table>`;
  }

  if (which === 'maintien') {
    const perDay = n(a.per_day_maintien);
    const m1 = Math.round(a.jours_maintien_t1 * n(a.taux_maintien_t1) * perDay * 100) / 100;
    const m2 = Math.round((n(a.maintien) - m1) * 100) / 100;
    const t2 = a.jours_maintien_t2 > 0;
    return `
      <div class="fm-generic">Maintien  =  Σ  Jours indemnisés  ×  Taux  ×  Salaire journalier perdu</div>
      ${fmDecomp([{
        label: 'Maintien',
        sym: `( Jours T1 × Taux T1${t2 ? ' + Jours T2 × Taux T2' : ''} )  ×  Salaire journalier perdu`,
        num: `( ${a.jours_maintien_t1} × ${fmtPct(a.taux_maintien_t1)}${t2 ? ` + ${a.jours_maintien_t2} × ${fmtPct(a.taux_maintien_t2)}` : ''} )  ×  ${fmt(perDay)}`,
        grp: `${fmt(m1)}${t2 ? `  +  ${fmt(m2)}` : ''}  =  ${fmt(a.maintien)}`,
      }])}
      <div class="fm-base-note">Régime : ${esc(a.convention)} — carence de ${a.carence_maintien} jours d'arrêt.
      ${a.am_local
        ? `Alsace-Moselle (droit local, art. L1226-23 du Code du travail, ex-art. 616 du code civil local) :
           100 % du salaire dès le 1er jour, sans carence ni condition d'ancienneté, pendant 6 semaines (42 jours),
           puis relais du droit commun. IJSS déduites (l'employeur complète jusqu'à 100 %). Couvre toute absence
           sans faute du salarié — accident du travail inclus.`
        : a.type_arret === 'pro'
          ? `AT/MP : maintien SANS carence (art. D1226-3 du Code du travail), ancienneté ≥ 1 an requise.
             DROIT GÉNÉRAL — 90 % puis 66,66 % dès le 1er jour, durée légale 30 j/tranche + 10 j par 5 ans dès la
             6e année (max 90 j). CONVENTION IDCC 0016 (garantie de ressources) — ≥ 3 ans : 100 % puis 75 % dès le
             1er jour, périodes allongées à 5 et 10 ans.`
          : `&lt; 1 an : aucun maintien. DROIT GÉNÉRAL (mensualisation, CT D1226-1) — carence 7 j, 90 % puis 66,66 %,
             durée 30 j/tranche + 10 j par 5 ans dès la 6e année (max 90 j). CONVENTION IDCC 0016 (transport) —
             ≥ 3 ans : 100 % puis 75 % dès le 6e jour (carence 5 j) ; 1 à 3 ans : repli légal.`}</div>
      <table class="fm-calc">
        <tr><td>Salaire journalier perdu (retenue ÷ ${a.jours_absence} j)</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(perDay)}</td></tr>
        <tr><td>Tranche 1 : ${a.jours_maintien_t1} j × ${fmtPct(a.taux_maintien_t1)}</td><td class="fm-op">=</td><td class="fm-val c-taux">${fmt(m1)}</td></tr>
        ${a.jours_maintien_t2 > 0 ? `<tr><td>Tranche 2 : ${a.jours_maintien_t2} j × ${fmtPct(a.taux_maintien_t2)}</td><td class="fm-op">+</td><td class="fm-val c-taux">${fmt(m2)}</td></tr>` : ''}
        <tr class="fm-result fm-sep"><td>Maintien de salaire</td><td class="fm-op">=</td><td class="fm-val c-alleg">+ ${fmt(a.maintien)}</td></tr>
      </table>`;
  }

  if (which === 'ijss' && a.type_arret === 'pro') {
    const t1 = Math.round(n(a.ijss_jour) * a.jours_ijss_t1 * 100) / 100;
    const t2 = Math.round(n(a.ijss_jour_t2) * a.jours_ijss_t2 * 100) / 100;
    const aT2 = a.jours_ijss_t2 > 0;
    return `
      <div class="fm-generic">IJ  =  60 %  ×  SJR  (j1–j28)   puis   80 %  ×  SJR  (dès j29)      avec      SJR  =  Brut mensuel  ÷  30,42</div>
      ${fmDecomp([
        {
          label: 'SJR',
          sym: `min( Brut mensuel  ÷  30,42  ;  Plafond 0,834 % du PASS )`,
          num: `min( ${fmt(a.salaire_ref_ijss)}  ÷  30,42  ;  ${fmt(a.plafond_sjr_ijss)} )`,
          grp: `${fmt(a.sjb)}`,
        },
        {
          label: 'Tranche 1 (60 %)',
          sym: `IJ 60 %  ×  Jours (≤ 28)`,
          num: `${fmt(a.ijss_jour)}  ×  ${a.jours_ijss_t1}`,
          grp: `${fmt(t1)}`,
        },
        ...(aT2 ? [{
          label: 'Tranche 2 (80 %)',
          sym: `IJ 80 %  ×  Jours (dès j29)`,
          num: `${fmt(a.ijss_jour_t2)}  ×  ${a.jours_ijss_t2}`,
          grp: `${fmt(t2)}`,
        }] : []),
      ])}
      <div class="fm-base-note">AT/MP : AUCUNE carence — IJ versées par jour calendaire dès le 1er jour d'arrêt
      (le jour de l'accident lui-même est payé intégralement par l'employeur).
      SJR = brut du mois précédent ÷ 30,42, plafonné à 0,834 % du PASS annuel (${fmt(a.plafond_sjr_ijss)}).
      <b>Subrogation</b> : les IJSS figurent au bulletin de la carence Sécurité sociale jusqu'à la <b>fin du
      maintien</b> de salaire (la carence de maintien ne les suspend pas). Passé la fin du maintien (ou en son
      absence), la subrogation cesse et la CPAM verse les IJSS directement au salarié.</div>
      <table class="fm-calc">
        <tr><td>SJR (brut ÷ 30,42, plafonné)</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(a.sjb)}</td></tr>
        <tr><td>Tranche 1 : ${a.jours_ijss_t1} j × 60 % (${fmt(a.ijss_jour)}/j)</td><td class="fm-op">=</td><td class="fm-val c-taux">${fmt(t1)}</td></tr>
        ${aT2 ? `<tr><td>Tranche 2 : ${a.jours_ijss_t2} j × 80 % (${fmt(a.ijss_jour_t2)}/j)</td><td class="fm-op">+</td><td class="fm-val c-taux">${fmt(t2)}</td></tr>` : ''}
        <tr class="fm-result fm-sep"><td>IJSS brutes</td><td class="fm-op">=</td><td class="fm-val c-sal">− ${fmt(a.ijss_brut)}</td></tr>
      </table>
      <div class="fm-base-note">Déduites du brut soumis à cotisations (subrogation : l'employeur les perçoit de la CPAM).
      La CPAM précompte CSG 6,2 % + CRDS 0,5 % : le salarié reçoit en bas de bulletin les IJSS NETTES
      = ${fmt(a.ijss_brut)} × 0,933 = ${fmt(a.ijss_net)}.
      Volet fiscal : les IJ AT/MP sont imposables à 50 % de leur montant → ${fmt(a.ijss_imposable)} au net imposable.</div>`;
  }

  if (which === 'ijss') {
    return `
      <div class="fm-generic">IJ  =  50 %  ×  SJB      avec      SJB  =  Salaire de référence  ×  3  ÷  91,25</div>
      ${fmDecomp([
        {
          label: 'SJB',
          sym: `Salaire de référence  ×  3  ÷  91,25`,
          num: `${fmt(a.salaire_ref_ijss)}  ×  3  ÷  91,25`,
          grp: `${fmt(n(a.salaire_ref_ijss) * 3)}  ÷  91,25  =  ${fmt(a.sjb)}`,
        },
        {
          label: 'IJ journalière',
          sym: `50 %  ×  SJB`,
          num: `50 %  ×  ${fmt(a.sjb)}`,
          grp: `${fmt(a.ijss_jour)}`,
        },
        {
          label: 'IJSS brutes',
          sym: `IJ journalière  ×  Jours indemnisés`,
          num: `${fmt(a.ijss_jour)}  ×  ${a.jours_ijss}`,
          grp: `${fmt(a.ijss_brut)}`,
        },
      ])}
      <div class="fm-base-note">Salaire de référence plafonné à ${n(a.coeff_plafond_ijss)} × SMIC mensuel (CSS art. R323-4).
      Carence Sécurité sociale : 3 jours calendaires — IJ versée par jour calendaire dès le 4e jour.
      <b>Subrogation</b> : les IJSS figurent au bulletin de la carence Sécurité sociale jusqu'à la <b>fin du
      maintien</b> de salaire (la carence de maintien ne les suspend pas). Passé la fin du maintien (ou en son
      absence), la subrogation cesse et la CPAM verse les IJSS directement au salarié.</div>
      <table class="fm-calc">
        <tr><td>Salaire de référence (min(brut ; ${n(a.coeff_plafond_ijss)} × SMIC))</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(a.salaire_ref_ijss)}</td></tr>
        <tr><td>SJB (× 3 ÷ 91,25)</td><td class="fm-op">=</td><td class="fm-val c-taux">${fmt(a.sjb)}</td></tr>
        <tr><td>IJ journalière (50 %)</td><td class="fm-op">=</td><td class="fm-val c-taux">${fmt(a.ijss_jour)}</td></tr>
        <tr><td>Jours indemnisés dans le mois (carence de 3 j décomptée en début d'arrêt)</td><td class="fm-op">×</td><td class="fm-val c-taux">${a.jours_ijss}</td></tr>
        <tr class="fm-result fm-sep"><td>IJSS brutes</td><td class="fm-op">=</td><td class="fm-val c-sal">− ${fmt(a.ijss_brut)}</td></tr>
      </table>
      <div class="fm-base-note">Déduites du brut soumis à cotisations (subrogation : l'employeur les perçoit de la CPAM).
      La CPAM précompte CSG 6,2 % + CRDS 0,5 % : le salarié reçoit en bas de bulletin les IJSS NETTES
      = ${fmt(a.ijss_brut)} × 0,933 = ${fmt(a.ijss_net)}.</div>`;
  }

  if (which === 'ajustement') {
    const assiette = n(b?.brut);
    const netApresCotis = n(b?.net_a_payer) - n(a.ijss_net);
    return `
      <div class="fm-generic">Les IJSS brutes déduites du brut échappent aux cotisations salariales : sans correction,
      le net dépasserait celui du bulletin de référence. L'ajustement retenu en haut de bulletin est résolu
      par dichotomie (paie inversée, ≈ 60 itérations) pour que :  net(assiette)  +  IJSS nettes  =  Net de référence.</div>
      ${fmDecomp([{
        label: 'Ajustement',
        sym: `Assiette de référence  −  IJSS brutes  −  Assiette résolue`,
        num: `${fmt(a.assiette_ref)}  −  ${fmt(a.ijss_brut)}  −  ${fmt(assiette)}`,
        grp: `${fmt(n(a.assiette_ref) - n(a.ijss_brut))}  −  ${fmt(assiette)}  =  ${fmt(a.ajustement_net)}`,
      }])}
      <table class="fm-calc">
        <tr><td>Assiette de référence (salaire − retenue + maintien)</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(a.assiette_ref)}</td></tr>
        <tr><td>Net de référence = net(assiette de référence)</td><td class="fm-op">=</td><td class="fm-val c-taux">${fmt(a.net_cible)}</td></tr>
        <tr><td>Cible hors IJSS (net de référence − IJSS nettes)</td><td class="fm-op">=</td><td class="fm-val c-taux">${fmt(n(a.net_cible) - n(a.ijss_net))}</td></tr>
        <tr><td>Assiette résolue par dichotomie</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(assiette)}</td></tr>
        <tr class="fm-result fm-sep"><td>Ajustement (réf. − IJSS brutes − assiette)</td><td class="fm-op">=</td><td class="fm-val c-sal">− ${fmt(a.ajustement_net)}</td></tr>
      </table>
      <div class="fm-base-note">Vérification : net(assiette) ${fmt(netApresCotis)} + IJSS nettes ${fmt(a.ijss_net)} = ${fmt(n(b?.net_a_payer))} = net de référence — la subrogation est neutre pour le salarié.</div>`;
  }

  // which === 'reintegration' — IJSS NETTES réintégrées en bas de bulletin.
  const netApresCotis = n(b?.net_a_payer) - n(a.ijss_net);
  return `
    <div class="fm-generic">Subrogation : l'employeur perçoit les IJSS de la CPAM (nettes de CSG/CRDS déjà précomptées)
    et les reverse au salarié en bas de bulletin. En les ajoutant au net après cotisations, on obtient
    le NET À PAYER AVANT IMPÔT (le prélèvement à la source est ensuite retranché de ce montant).</div>
    ${fmDecomp([
      {
        label: 'IJSS nettes',
        sym: `IJSS brutes  ×  0,933   (− CSG 6,2 % − CRDS 0,5 %)`,
        num: `${fmt(a.ijss_brut)}  ×  0,933`,
        grp: `${fmt(a.ijss_net)}`,
      },
      {
        label: 'Net avant impôt',
        sym: `Net après cotisations  +  IJSS nettes`,
        num: `${fmt(netApresCotis)}  +  ${fmt(a.ijss_net)}`,
        grp: `${fmt(n(b?.net_a_payer))}`,
      },
    ])}
    <table class="fm-calc">
      <tr><td>IJSS brutes</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(a.ijss_brut)}</td></tr>
      <tr><td>Coefficient net (− CSG 6,2 % − CRDS 0,5 %)</td><td class="fm-op">×</td><td class="fm-val c-taux">0,933</td></tr>
      <tr><td>IJSS nettes reversées</td><td class="fm-op">=</td><td class="fm-val c-alleg">${fmt(a.ijss_net)}</td></tr>
      <tr><td>Net après cotisations (Brut − Cotisations)</td><td class="fm-op">+</td><td class="fm-val c-base">${fmt(netApresCotis)}</td></tr>
      <tr class="fm-result fm-sep"><td>Net à payer avant impôt</td><td class="fm-op">=</td><td class="fm-val c-alleg">${fmt(n(b?.net_a_payer))}</td></tr>
    </table>
    <div class="fm-base-note">Volet fiscal : ${a.type_arret === 'pro'
      ? `IJ AT/MP imposables à 50 % de leur montant`
      : `IJSS imposables sur les 60 premiers jours d'arrêt`} → ${fmt(a.ijss_imposable)}
    intégrées au net imposable (base du prélèvement à la source).</div>`;
}

// ── Formules des lignes de congés payés (retenue, indemnité = MAX maintien /
// dixième, art. L3141-24 C. trav.) — même squelette que les panneaux d'absence.
// Toutes les valeurs intermédiaires viennent du backend (CongesPayesResult).
function buildCongesFormulaContent(which, c) {
  const n = v => parseFloat(v) || 0;
  const baseRef = n(c.brut_mensuel);

  if (which === 'retenue') {
    const div = n(c.diviseur_retenue);
    const { unites, enHeures } = _unitesRetenue(c.libelle, c.jours_pris, div);
    const uniteLbl = enHeures ? "Heures de congé" : "Jours de congé pris";
    return `
      <div class="fm-generic">Retenue  =  Brut mensuel  ×  ${uniteLbl}  ÷  Diviseur mensuel</div>
      ${fmDecomp([{
        label: 'Retenue',
        sym: `Brut mensuel  ×  ${enHeures ? 'Heures prises' : 'Jours pris'}  ÷  Diviseur`,
        num: `${fmt(baseRef)}  ×  ${unites}  ÷  ${div}`,
        grp: `${fmt(baseRef * unites)}  ÷  ${div}  =  ${fmt(c.retenue)}`,
      }])}
      <div class="fm-base-note">Base : Brut mensuel plein${_modeSaisie === 'net' ? ' (reconstitué à partir du net saisi)' : ''}.
      Méthode : ${esc(c.libelle)} — le diviseur dépend de la méthode de décompte choisie (jours du mois, 26 ouvrables, 21,67 ouvrés ou 151,67 h).</div>
      <table class="fm-calc">
        <tr><td>Brut mensuel</td><td class="fm-op">=</td><td class="fm-val c-base">${fmt(baseRef)}</td></tr>
        <tr><td>${enHeures ? `Heures de congé (${c.jours_pris} j)` : `Jours de congé comptés`}</td><td class="fm-op">×</td><td class="fm-val c-taux">${unites}</td></tr>
        <tr><td>Diviseur mensuel</td><td class="fm-op">÷</td><td class="fm-val c-taux">${div}</td></tr>
        <tr class="fm-result fm-sep"><td>Retenue congés payés</td><td class="fm-op">=</td><td class="fm-val c-sal">− ${fmt(c.retenue)}</td></tr>
      </table>`;
  }

  // which === 'indemnite' — comparaison des deux méthodes légales.
  const gagnant = c.methode_indemnite === 'dixieme' ? 'règle du 1/10e' : 'maintien de salaire';
  const unite = c.unite_dixieme === 'ouvrables' ? 'ouvrables' : 'ouvrés';
  // Lot G : dixième par compteur, N-1 puis N, chacun sur sa référence.
  const k = c.compteurs;
  const nf = v => n(v).toLocaleString('fr-FR', { maximumFractionDigits: 2 });
  const parts = k ? [['N-1', k.n1], ['N', k.n]].filter(([, x]) => n(x.pris_mois) > 0) : [];
  const dixieme = k ? {
    label: 'Dixième',
    sym: `Σ compteurs ( Rémunération de référence  ÷  10  ×  Jours pris  ÷  Jours acquis )`,
    num: parts.map(([nom, x]) => `${nom} : ${fmt(x.reference)}  ÷  10  ×  ${nf(x.pris_mois)}  ÷  ${nf(x.acquis)}`).join('  +  ') || '—',
    grp: `${parts.map(([, x]) => fmt(x.dixieme)).join('  +  ') || fmt(0)}  =  ${fmt(c.montant_dixieme)}`,
  } : {
    label: 'Dixième',
    sym: `12 × Rémunération mensuelle admise  ÷  10  ×  Jours pris  ÷  Congés acquis`,
    num: `12 × ${fmt(c.mensuel_dixieme)}  ÷  10  ×  ${c.jours_pris_dixieme}  ÷  ${c.jours_acquis}`,
    grp: `${fmt(c.dixieme_total)}  ×  ${c.jours_pris_dixieme}  ÷  ${c.jours_acquis}  =  ${fmt(c.montant_dixieme)}`,
  };
  const ligneCompteur = (nom, x) => `<tr><td>Compteur ${nom} (jours ${unite}) — ${nf(x.acquis)} acquis, ${nf(x.pris_avant)} déjà pris,
      ${nf(x.pris_mois)} pris ce mois, solde ${nf(x.solde)}${x.estime ? ' <span class="c-dim">(estimé)</span>' : ''}</td>
      <td class="fm-op">=</td><td class="fm-val c-taux">${fmt(x.dixieme)}</td></tr>`;
  const estime = k && (k.n1.estime || k.n.estime);
  return `
    <div class="fm-generic">Indemnité  =  MAX( Maintien de salaire ; Méthode du dixième )</div>
    ${fmDecomp([
      {
        label: 'Maintien',
        sym: `Rémunération qu'aurait perçue le salarié  (=  la retenue${k && n(k.au_dela) > 0 ? ', jours dus seulement' : ''})`,
        num: `${fmt(baseRef)}  ×  ${_unitesRetenue(c.libelle, c.jours_pris, n(c.diviseur_retenue)).unites}  ÷  ${n(c.diviseur_retenue)}`,
        grp: `${fmt(c.montant_maintien)}`,
      },
      dixieme,
    ])}
    <table class="fm-calc">
      <tr><td>Maintien de salaire (L3141-24 II)</td><td class="fm-op">=</td><td class="fm-val c-taux">${fmt(c.montant_maintien)}</td></tr>
      ${k ? ligneCompteur('N-1', k.n1) + ligneCompteur('N', k.n)
          + (n(k.au_dela) > 0 ? `<tr><td>Jours pris au-delà des droits : ${nf(k.au_dela)} — congé non dû, retenu sans indemnité</td><td class="fm-op"></td><td class="fm-val"></td></tr>` : '')
          : ''}
      <tr><td>Méthode du dixième (L3141-24 I) — ${c.jours_pris_dixieme} j ${unite}</td><td class="fm-op">=</td><td class="fm-val c-taux">${fmt(c.montant_dixieme)}</td></tr>
      <tr class="fm-result fm-sep"><td>Indemnité congés payés — ${gagnant}</td><td class="fm-op">=</td><td class="fm-val c-alleg">+ ${fmt(c.indemnite)}</td></tr>
    </table>
    <div class="fm-base-note">Art. L3141-24 C. trav. — I : indemnité = 1/10 de la rémunération brute totale
    de la période de référence, proportionnellement au congé effectivement dû ; II : elle ne peut être
    inférieure à la rémunération qu'aurait perçue le salarié s'il avait continué à travailler (maintien) ;
    III : la règle la plus favorable s'applique.</div>
    ${k ? `<div class="fm-base-note">Compteurs : période de référence au 1er juin (R3141-4), N depuis le
    ${k.debut_periode_n.split('-').reverse().join('/')}. Les jours pris s'imputent d'abord sur N-1, puis sur N : c'est l'usage,
    aucun texte lu ne fixe cet ordre. Chaque compteur garde le dixième de sa propre rémunération de référence.</div>` : ''}
    ${!k || estime ? `<div class="fm-base-note">Valeurs estimées : N-1 complet (${c.unite_dixieme === 'ouvrables' ? 30 : 25} jours), rien pris ;
    N à ${c.unite_dixieme === 'ouvrables' ? '2,5 jours' : '25/12 de jour'} par mois depuis le 1er juin (L3141-3) ;
    référence = rémunération mensuelle admise (${fmt(c.mensuel_dixieme)}) × 12 pour N-1, × mois écoulés pour N :
    salaire de base, primes d'ancienneté et d'assiduité mensuelles, commissions, avantages en nature, heures
    supp. structurelles. Le 13e mois et les primes versées pour l'année, périodes de travail et de congés
    confondues, en sont exclus (Cass. soc. 8 juin 2011, n° 09-71056 ; service-public.gouv.fr F33359). Les
    heures supp. ponctuelles d'un mois isolé ne disent rien de l'année : écartées. Détail par prime dans
    « Composition de la rémunération ».</div>` : ''}`;
}

function buildFormulaContent(c, type) {
  // Fillon : l'explication contient déjà la formule complète avec valeurs substituées.
  if (c.code === 'REDUCTION_FILLON') {
    return `<pre class="fm-fillon">${esc(c.explication)}</pre>`;
  }

  // Aide au poste (entreprise adaptée) : forfait annuel ÷ 12, décote temps partiel
  // (ETP ≠ 100 %) et, le cas échéant, minoration des absences. L'aide est versée à
  // l'employeur et vient en déduction du coût employeur.
  if (c.code === 'AIDE_POSTE_EA' && c.aidePosteDetail) {
    return buildAidePosteFormulaContent(c.aidePosteDetail);
  }

  // Heures supplémentaires : réduction de cotisations salariales (gain × taux ≤ 11,31 %)
  // et déduction forfaitaire patronale (heures × tarif).
  if (c.code === 'REDUC_SAL_HS' && c.formulaDetail) {
    return buildReducSalHsFormula(c.formulaDetail);
  }
  if (c.code === 'DFP_HS' && c.formulaDetail) {
    return buildDfpHsFormula(c.formulaDetail);
  }

  const isSal     = type === 'sal';
  const taux      = isSal ? c.taux_sal : c.taux_pat;
  const base      = parseFloat(c.base);
  const montant   = isSal ? parseFloat(c.montant_sal) : Math.abs(parseFloat(c.montant_pat));
  const tauxLbl   = isSal ? 'Taux salarial' : 'Taux patronal';
  const montLbl   = isSal ? 'Montant salarial' : type === 'alleg' ? 'Montant allègement' : 'Montant patronal';
  const resCls    = isSal ? 'c-sal' : type === 'alleg' ? 'c-alleg' : 'c-pat';

  const baseNote = BASE_FORMULES[c.code]
    ? `<div class="fm-base-note">Assiette  =  ${esc(BASE_FORMULES[c.code])}</div>`
    : '';

  return `
    <div class="fm-generic">Montant  =  Assiette  ×  ${tauxLbl}</div>
    ${baseNote}
    <table class="fm-calc">
      <tr>
        <td>Assiette</td>
        <td class="fm-op">=</td>
        <td class="fm-val c-base">${fmt(base)}</td>
      </tr>
      <tr>
        <td>${tauxLbl}</td>
        <td class="fm-op">×</td>
        <td class="fm-val c-taux">${fmtPct(taux)}</td>
      </tr>
      <tr class="fm-result fm-sep">
        <td>${montLbl}</td>
        <td class="fm-op">=</td>
        <td class="fm-val ${resCls}">${fmt(montant)}</td>
      </tr>
    </table>`;
}

function buildPasFormulaContent(b) {
  const r = _pas(b);
  if (!r.present) return '';
  const pct = t => (t * 100).toFixed(1).replace('.', ',') + ' %';
  const ici = _pasPlage(r.grille, r.assiette);
  const ZONES = { METROPOLE: 'métropole et hors de France', GRM: 'Guadeloupe, Martinique, La Réunion', GM: 'Guyane, Mayotte' };
  const tauxDefaut = ici >= 0 ? parseFloat(r.grille[ici].taux) : 0;
  const perso = r.origine === 'personnalise';
  const rows = r.grille.map((t, i) => {
    const min = parseFloat(t.borne_min).toLocaleString('fr-FR') + ' €';
    const max = t.borne_max == null ? '∞' : parseFloat(t.borne_max).toLocaleString('fr-FR') + ' €';
    const actif = i === ici;
    return `<tr class="${actif ? 'pas-actif' : 'pas-zero'}">
        <td>${min} → ${max}</td>
        <td class="r ${actif ? 'c-purple' : 'c-dim'}">${pct(parseFloat(t.taux))}</td>
      </tr>`;
  }).join('');
  const lien = r.source
    ? `<a href="https://bofip.impots.gouv.fr/bofip/11255-PGP.html/identifiant=${esc(r.source)}" target="_blank" rel="noopener">${esc(r.source)}</a>`
    : 'BOFiP';

  return `
    <div class="fm-generic">PAS  =  ${r.abattement > 0 ? '(Net imposable  −  Abattement contrat court)' : 'Net imposable'}  ×  Taux</div>
    ${fmDecomp(r.abattement > 0
      ? [{ label: 'Assiette', sym: 'Net imposable  −  Abattement', num: `${fmt(r.base)}  −  ${fmt(r.abattement)}`, grp: fmt(r.assiette) },
         { label: 'PAS', sym: 'Assiette  ×  Taux', num: `${fmt(r.assiette)}  ×  ${pct(r.taux_effectif)}`, grp: fmt(r.total) }]
      : [{ label: 'PAS', sym: 'Net imposable  ×  Taux', num: `${fmt(r.base)}  ×  ${pct(r.taux_effectif)}`, grp: fmt(r.total) }])}
    <div class="fm-base-note">
      ${perso
        ? `Taux <strong>personnalisé</strong> saisi (celui de l'avis d'impôt, transmis à l'employeur par l'administration).
           Sans lui, la grille par défaut aurait appliqué ${pct(tauxDefaut)}, soit ${fmt(Math.round(r.base * tauxDefaut * 100) / 100)}.`
        : `Taux <strong>par défaut</strong> : faute de taux personnalisé transmis par l'administration, l'employeur
           applique la grille ci-dessous, celle du domicile du salarié. Le taux de la plage où tombe l'assiette
           s'applique à <strong>la totalité</strong> de l'assiette, ce n'est pas un calcul tranche par tranche.
           Saisissez votre taux personnalisé dans les Paramètres pour retrouver votre bulletin.`}<br>
      ${r.abattement > 0 && !perso ? `<br>Contrat court (CDD ou mission de deux mois au plus, deux premiers mois d'embauche) :
        un abattement de ${fmt(r.abattement)} — la moitié du SMIC mensuel net imposable — est retiré de l'assiette ;
        le taux se lit dans la grille sur l'assiette réduite et s'applique à elle.` : ''}<br>
      Art. 204 H, III du CGI — grille ${ZONES[r.zone] || r.zone} en vigueur à la date de paie : ${lien}.
    </div>
    <table class="pas-tbl">
      <thead><tr><th>Net imposable mensuel</th><th class="r">Taux par défaut</th></tr></thead>
      <tbody>${rows}</tbody>
    </table>`;
}

window.showFormula = function(key) {
  const entry = _fmStore[key];
  if (!entry) return;

  const fmBody = document.getElementById('fm-body');

  if (entry.type === 'pas') {
    document.getElementById('fm-title').textContent = 'Prélèvement à la Source (PAS)';
    document.getElementById('fm-badge').textContent = '── Taux unique sur tout le net imposable — art. 204 H CGI ──';
    fmBody.className = 'fm-body fm-type-pas';
    fmBody.innerHTML = buildPasFormulaContent(lastBulletin);
    document.getElementById('fm-modal').classList.add('open');
    document.querySelectorAll(`[data-fmkey="${key}"]`).forEach(el => el.classList.add('visited'));
    return;
  }

  if (entry.type === 'absence') {
    const meta = {
      retenue:       ['Retenue pour absence maladie',        '── Retenue sur salaire ──────────────────────', 'fm-type-sal'],
      maintien:      ['Maintien de salaire employeur',       '── Indemnité complémentaire employeur ───────', 'fm-type-alleg'],
      ijss:          ['IJSS brutes (Sécurité sociale)',      '── Indemnités journalières — subrogation ────', 'fm-type-sal'],
      ajustement:    ['Ajustement du net (garantie du net)', '── Neutralisation du gain de cotisations ────', 'fm-type-sal'],
      reintegration: ['IJSS nettes réintégrées',             '── Subrogation — bas de bulletin ────────────', 'fm-type-alleg'],
    }[entry.which];
    document.getElementById('fm-title').textContent = meta[0];
    document.getElementById('fm-badge').textContent = meta[1];
    fmBody.className = 'fm-body ' + meta[2];
    fmBody.innerHTML = buildAbsenceFormulaContent(entry.which, entry.a, lastBulletin);
    document.getElementById('fm-modal').classList.add('open');
    document.querySelectorAll(`[data-fmkey="${key}"]`).forEach(el => el.classList.add('visited'));
    return;
  }

  if (entry.type === 'avantage') {
    const l = entry.l;
    document.getElementById('fm-title').textContent = l.libelle;
    document.getElementById('fm-badge').textContent = '── Avantage en nature — soumis, puis retenu ──';
    fmBody.className = 'fm-body fm-type-sal';
    fmBody.innerHTML = `
      <div class="fm-generic">${esc(l.calcul)}</div>
      <table class="fm-calc">
        <tr><td>Ajouté au brut (cotisations, CSG, impôt)</td><td class="fm-op">+</td><td class="fm-val c-base">${fmt(l.montant)}</td></tr>
        <tr class="fm-result fm-sep"><td>Retenu sur le net (fourni en nature)</td><td class="fm-op">−</td><td class="fm-val c-sal">${fmt(l.montant)}</td></tr>
      </table>
      <div class="fm-base-note">${esc(l.explication)}</div>
      ${l.loi_ref ? `<div class="fm-base-note">§ ${esc(l.loi_ref)}</div>` : ''}`;
    document.getElementById('fm-modal').classList.add('open');
    document.querySelectorAll(`[data-fmkey="${key}"]`).forEach(el => el.classList.add('visited'));
    return;
  }

  if (entry.type === 'apres') {
    const l = entry.l;
    document.getElementById('fm-title').textContent = l.libelle;
    document.getElementById('fm-badge').textContent = l.apres_impot
      ? '── Retenue après l\'impôt à la source ──────' : '── Retenue sur le net avant impôt ──────';
    fmBody.className = 'fm-body fm-type-sal';
    fmBody.innerHTML = `
      ${l.calcul ? `<div class="fm-generic">${esc(l.calcul)}</div>` : ''}
      <table class="fm-calc">
        <tr class="fm-result fm-sep"><td>${esc(l.libelle)}</td><td class="fm-op">−</td><td class="fm-val c-sal">${fmt(l.montant)}</td></tr>
      </table>
      <div class="fm-base-note">${esc(l.explication)}</div>
      ${l.loi_ref ? `<div class="fm-base-note">§ ${esc(l.loi_ref)}</div>` : ''}`;
    document.getElementById('fm-modal').classList.add('open');
    document.querySelectorAll(`[data-fmkey="${key}"]`).forEach(el => el.classList.add('visited'));
    return;
  }

  if (entry.type === 'frais') {
    const l = entry.l;
    document.getElementById('fm-title').textContent = l.libelle;
    document.getElementById('fm-badge').textContent = '── Frais professionnels — versés en net ──────';
    fmBody.className = 'fm-body fm-type-alleg';
    fmBody.innerHTML = `
      <div class="fm-generic">${l.code === 'TRANSPORT_PUBLIC' ? 'Prise en charge  =  taux  ×  prix de l\'abonnement'
                                                       : 'Indemnité  =  nombre  ×  montant conventionnel'}</div>
      <table class="fm-calc">
        <tr><td>${l.code === 'TRANSPORT_PUBLIC' ? 'Taux' : 'Nombre'}</td><td class="fm-op">=</td><td class="fm-val c-base">${parseFloat(l.nombre).toLocaleString('fr-FR')}</td></tr>
        <tr><td>${l.code === 'TRANSPORT_PUBLIC' ? 'Prix de l\'abonnement' : 'Montant unitaire'}</td><td class="fm-op">×</td><td class="fm-val c-base">${l.montant_unitaire == null ? '—' : fmt(l.montant_unitaire)}</td></tr>
        <tr class="fm-result fm-sep"><td>${esc(l.libelle)}</td><td class="fm-op">=</td><td class="fm-val c-alleg">${fmt(l.montant)}</td></tr>
      </table>
      <div class="fm-base-note">${esc(l.explication)}</div>
      ${l.loi_ref ? `<div class="fm-base-note">§ ${esc(l.loi_ref)}</div>` : ''}`;
    document.getElementById('fm-modal').classList.add('open');
    document.querySelectorAll(`[data-fmkey="${key}"]`).forEach(el => el.classList.add('visited'));
    return;
  }

  if (entry.type === 'composition') {
    document.getElementById('fm-title').textContent = 'Composition de la rémunération';
    document.getElementById('fm-badge').textContent = '── SMIC · taux des heures supp. · dixième des congés ──';
    fmBody.className = 'fm-body fm-type-alleg';
    fmBody.innerHTML = buildCompositionContent(entry.a);
    document.getElementById('fm-modal').classList.add('open');
    document.querySelectorAll(`[data-fmkey="${key}"]`).forEach(el => el.classList.add('visited'));
    return;
  }

  if (entry.type === 'conges') {
    const meta = {
      retenue:   ['Retenue congés payés',      '── Retenue sur salaire ──────────────────────', 'fm-type-sal'],
      indemnite: ['Indemnité de congés payés', '── MAX(maintien ; dixième) — L3141-24 ───────', 'fm-type-alleg'],
    }[entry.which];
    document.getElementById('fm-title').textContent = meta[0];
    document.getElementById('fm-badge').textContent = meta[1];
    fmBody.className = 'fm-body ' + meta[2];
    fmBody.innerHTML = buildCongesFormulaContent(entry.which, entry.c);
    document.getElementById('fm-modal').classList.add('open');
    document.querySelectorAll(`[data-fmkey="${key}"]`).forEach(el => el.classList.add('visited'));
    return;
  }
  if (entry.type === 'total') {
    const meta = {
      brut:          ['Salaire brut',                 '── Assiette des cotisations ─────────────────', 'fm-type-pat'],
      cot_sal:       ['Total cotisations salariales',  '── Somme des parts salariales ───────────────', 'fm-type-sal'],
      cot_pat:       ['Total charges patronales',      '── Somme des parts patronales ───────────────', 'fm-type-pat'],
      charges_pat:   ['Charges patronales',            '── Cotisations patronales nettes ────────────', 'fm-type-pat'],
      net_imposable: ['Net imposable',                 '── Base du prélèvement à la source ──────────', 'fm-type-alleg'],
      net:           ['Net à payer',                   '── Ce que perçoit le salarié ────────────────', 'fm-type-alleg'],
      super_brut:    ['Coût total employeur',          '── Brut + charges patronales ────────────────', 'fm-type-pat'],
      net_social:    ['Montant net social',            '── Prime d\'activité, RSA ───────────────────', 'fm-type-alleg'],
      perte_absence: ['Perte de salaire (absence)',    '── Effet de l\'absence sur le net ────────────', 'fm-type-sal'],
      cout_absence:  ['Coût employeur de l\'absence',  '── Période d\'arrêt — hors jours travaillés ──', 'fm-type-pat'],
    }[entry.which];
    if (!meta) return;
    document.getElementById('fm-title').textContent = meta[0];
    document.getElementById('fm-badge').textContent = meta[1];
    fmBody.className = 'fm-body ' + meta[2];
    fmBody.innerHTML = buildTotalFormulaContent(entry.which, lastBulletin);
    document.getElementById('fm-modal').classList.add('open');
    document.querySelectorAll(`[data-fmkey="${key}"]`).forEach(el => el.classList.add('visited'));
    return;
  }

  const { c, type } = entry;
  const isSal = type === 'sal';
  const badge = c.code === 'REDUCTION_FILLON'
    ? '── Allègement patronal ──────────────────────'
    : (c.code === 'AIDE_POSTE_EA' || c.code === 'ESAT_AIDE_POSTE' || c.code === 'ESAT_COMPENSATION')
      ? '── Aide de l\'État (ASP) — coût employeur ────'
      : c.code === 'REDUC_SAL_HS'
        ? '── Exonération salariale — heures supp. ─────'
        : c.code === 'DFP_HS'
          ? '── Déduction patronale — heures supp. ───────'
          : isSal
            ? '── Part salariale ───────────────────────────'
            : '── Part patronale ───────────────────────────';
  document.getElementById('fm-title').textContent = c.libelle;
  document.getElementById('fm-badge').textContent = badge;
  fmBody.className = `fm-body fm-type-${type}`;
  fmBody.innerHTML = buildFormulaContent(c, type);
  document.getElementById('fm-modal').classList.add('open');
  document.querySelectorAll(`[data-fmkey="${key}"]`).forEach(el => el.classList.add('visited'));
};

// Le vocabulaire des f(x) (assiette, plafonnée, tranche…) reçoit aussi ses bulles.
{
  const _showFormula = window.showFormula;
  window.showFormula = function (key) {
    _showFormula(key);
    _glossaireBulletin(document.getElementById('fm-body'));
  };
}

window.openCommentFillon = function() {
  document.getElementById('fm-title').textContent = '± 0,01 € · Note';
  document.getElementById('fm-badge').textContent = '';
  document.getElementById('fm-body').innerHTML = `<div style="font-size:0.77rem;line-height:2;color:var(--text);font-style:italic;max-width:500px">
    Je le laisse parce que ça me fait un peu marrer.<br>
    Je me demande si quelqu'un leur a déjà envoyé des centimes en guise de protestation
    face à l'absurdité du calcul incroyable de la réduction Fillon…<br>
    et pour au final favoriser l'emploi au plus proche possible des minimas sociaux...<br>
    non sans une pointe de zèle ironique… je ne sais pas…
    <div style="margin-top:1.2rem;font-size:0.63rem;color:var(--dim-txt);font-style:normal;letter-spacing:0.08em">[2026/05/04] [JNF]</div>
  </div>`;
  document.getElementById('fm-modal').classList.add('open');
};

window.closeFmModal = function() {
  document.getElementById('fm-modal').classList.remove('open');
};

// ── TOGGLE EXPLICATION (bureau) ───────────────────────────────────────────────
window.toggleExpl = function (i) {
  const row  = document.getElementById(`row-${i}`);
  const expl = document.getElementById(`expl-${i}`);
  if (!row || !expl) return;
  const open = expl.style.display !== "none";
  expl.style.display = open ? "none" : "table-row";
  row.classList.toggle("open", !open);
};

// ═════════════════════════════════════════════════════════════════════════════
// RENDU VUE BUREAU
// ═════════════════════════════════════════════════════════════════════════════
// Intitulés officiels des conventions collectives proposées dans Paramètres
// (le menu n'affiche que le numéro IDCC, l'intitulé va en tête du bulletin).
const CCN_INTITULES = {
  '0016': 'Convention collective nationale des transports routiers et activités auxiliaires du transport',
};

// Bandeau « convention collective appliquée » en tête de bulletin, vide hors
// convention (régime légal, FPT, étranger : le backend ne reçoit alors rien).
function _ccnBanner(b, cls) {
  const idcc = b.salarie?.convention_idcc;
  if (!idcc) return '';
  return `<div class="${cls}"><span class="ccn-lbl">CONVENTION COLLECTIVE APPLIQUÉE :</span> <span class="ccn-idcc">IDCC ${esc(idcc)}</span> <span class="ccn-titre">${esc(CCN_INTITULES[idcc] || '')}</span></div>`;
}

// Bulletin français (privé ou FPT) : CSG déductible, CSG non déductible et
// CRDS en fin de cotisations, comme sur un bulletin réel. Ordre relatif
// conservé de part et d'autre.
// Lignes CSG/CRDS : leur part salariale s'affiche en rose, comme leur segment
// dans la jauge de la tête « Rémunération ».
const _estCsg = c => c.categorie === 'CSG/CRDS' || ['CSG_DEDUCTIBLE', 'CSG_NON_DEDUCTIBLE', 'CRDS', 'CSG_CRDS_HS'].includes(c.code);

function _csgEnFin(b, lignes) {
  if (!['france', 'fonction_publique'].includes(b.salarie?.pays)) return lignes;
  const csg = c => c.categorie === 'CSG/CRDS';
  return [...lignes.filter(c => !csg(c)), ...lignes.filter(csg)];
}

// ── Vue des cotisations : détail ligne à ligne, ou comme sur le bulletin ────
// Le salarié lit des cotisations regroupées par risque (Santé, Retraite,
// Famille…, arrêté du 25 février 2016) ; le simulateur les détaille ligne à
// ligne. La vue « bulletin » rétablit le pont : un groupe par risque, ses
// totaux, une phrase sur ce qu'il finance, et ses lignes dépliables (avec leurs
// f(x)). France et FPT seulement : les autres pays n'ont pas ce modèle.
// Préférence mémorisée par navigateur, sans conséquence si le stockage manque.
let _vueCot = (() => { try { return localStorage.getItem('xenna.vueCot') || 'detail'; } catch { return 'detail'; } })();

// Ce que finance chaque groupe, en une phrase et sans chiffre.
const GROUPE_EN_CLAIR = {
  'Santé': "Assurance maladie, maternité, invalidité et décès : remboursement des soins, indemnités journalières en arrêt, pension d'invalidité, capital décès.",
  'Accidents du travail & mal. professionnelles': "À la charge de l'employeur seul : couvre les accidents du travail et de trajet et les maladies professionnelles. Le taux dépend des risques de l'entreprise.",
  'Retraite': "Ouvre vos droits à la retraite : régime de base de la Sécurité sociale (trimestres) et retraite complémentaire (points).",
  'Famille': "Finance les prestations familiales. À la charge de l'employeur seul.",
  'Assurance chômage': "Finance l'assurance chômage et l'AGS, qui garantit le paiement des salaires si l'employeur fait faillite.",
  "Autres contributions dues par l'employeur": "Les autres lignes du bulletin, souvent à la charge de l'employeur seul.",
  "CSG déduct. de l'impôt sur le revenu": "Contribution sociale généralisée : finance la Sécurité sociale sans ouvrir de droits. Cette part est retirée de votre revenu imposable.",
  "CSG/CRDS non déduct. de l'impôt sur le revenu": "Part de CSG et CRDS (remboursement de la dette sociale) qui reste imposable : retenue sur votre salaire, elle entre pourtant dans le net imposable.",
};

const _vueCotDispo = b => ['france', 'fonction_publique'].includes(b?.salarie?.pays);

window.basculerVueCot = function (vue) {
  _vueCot = vue;
  try { localStorage.setItem('xenna.vueCot', vue); } catch {}
  if (lastBulletin) renderAll(lastBulletin);
};

// Déplie / replie les lignes d'un groupe (et referme leurs explications).
window.toggleGroupeCot = function (cle, el) {
  const ouvert = el.classList.toggle('open');
  document.querySelectorAll(`#res-desktop tr.data-row.${cle}`).forEach(tr => { tr.style.display = ouvert ? '' : 'none'; });
  if (!ouvert) document.querySelectorAll(`#res-desktop tr.expl-row.${cle}`).forEach(tr => { tr.style.display = 'none'; });
};

window.mobToggleGroupe = function (cle, el) {
  const box = document.getElementById('mob-grp-' + cle);
  if (!box) return;
  const ouvert = box.style.display === 'none';
  box.style.display = ouvert ? '' : 'none';
  el.querySelector('.rot-arrow')?.classList.toggle('open', ouvert);
};

function _vueCotBascule(b) {
  if (!_vueCotDispo(b)) return '';
  const btn = (v, lbl, titre) => `<button type="button" class="vc-btn${_vueCot === v ? ' on' : ''}" title="${titre}" onclick="basculerVueCot('${v}')">${lbl}</button>`;
  return `<span class="vc-bascule">${btn('bulletin', 'COMME SUR MON BULLETIN', 'Regroupées par risque, comme sur un bulletin de paie')}${btn('detail', 'DÉTAIL', 'Chaque cotisation sur sa ligne')}</span>`;
}

function renderDesktop(b) {
  const el = document.getElementById("res-desktop");
  const cots = b.cotisations;
  const skipPas  = _estEtranger(b);
  const isItalie = b.salarie?.pays === 'italia';
  const totalSal = cots.reduce((s, c) => s + parseFloat(c.montant_sal), 0);
  const totalPat = cots.reduce((s, c) => s + parseFloat(c.montant_pat), 0);
  const pas      = _pas(b);
  // IJSS NETTES réintégrées au net à payer (subrogation : la CPAM précompte
  // CSG/CRDS, l'employeur reverse le net) — déjà incluses dans net_a_payer côté
  // backend ; affichées ici à titre informatif.
  const ijssNet = b.absence && parseFloat(b.absence.ijss_net) > 0 ? parseFloat(b.absence.ijss_net) : 0;
  if (ijssNet > 0) _fmStore['ABS_IJSS_REINT'] = { type: 'absence', which: 'reintegration', a: b.absence };
  // Net payé : après l'impôt et les retenues qui le suivent (lot I).
  const apresImpot = _apresImpot(b);
  const netPayer = parseFloat(b.net_a_payer) - pas.total - apresImpot;
  if (pas.present) _fmStore['PAS'] = { type: 'pas' };

  // Section IJSS réintégrées — bas de bulletin, avant les allègements.
  const ijssReintSection = ijssNet > 0 ? `
    <div class="tbl-section-head"><span class="sh-fl">-&gt;</span> IJSS — SUBROGATION <span class="sh-fl">&lt;-</span></div>
    <div class="rem-section" style="padding:0.3rem 0.9rem 0.4rem">
      ${_absenceEmbedTable(_absenceRow('IJSS nettes (subrogation) — reversées au salarié', 'c-green', '+', ijssNet, 'ABS_IJSS_REINT'))}
    </div>` : '';

  // Frais professionnels (IDCC 0016) — versés en net, bas de bulletin.
  const fraisSection = _anSectionDesktop(b) + _fraisSectionDesktop(b) + _apresSectionDesktop(b);

  // IS suisse — extrait pour l'afficher séparément dans la barre récap
  const isChCot  = b.salarie?.pays === 'suisse' ? cots.find(c => c.code === 'CH_IS') : null;
  const isChAmt  = isChCot ? parseFloat(isChCot.montant_sal) : 0;
  const isChTaux = isChCot ? parseFloat(isChCot.taux_sal) : 0;
  if (isChCot) _fmStore['CH_IS'] = { c: isChCot, type: 'sal' };

  // IRPEF italienne — extraite pour la barre récap (comme IS suisse)
  const itIrpefCot  = isItalie ? cots.find(c => c.code === 'IT_IRPEF') : null;
  const itIrpefAmt  = itIrpefCot ? parseFloat(itIrpefCot.montant_sal) : 0;
  const itIrpefTaux = itIrpefCot ? parseFloat(itIrpefCot.taux_sal) : 0;
  // Bonus cuneo (montant négatif = avantage salarié)
  const itBonusCot  = isItalie ? cots.find(c => c.code === 'IT_BONUS_CUNEO') : null;
  const itBonusAmt  = itBonusCot ? parseFloat(itBonusCot.montant_sal) : 0;

  // Total sal affiché hors IS suisse et hors IRPEF/bonus italien
  const totalSalSansIS    = totalSal - isChAmt;
  const totalSalCotSeules = totalSal - isChAmt - itIrpefAmt - itBonusAmt;

  // Panneaux f(x) des totaux (transparence des agrégats). Recalculés depuis
  // lastBulletin au clic — on n'enregistre que le type et l'identifiant.
  ['brut', 'cot_sal', 'cot_pat', 'charges_pat', 'net_imposable', 'net', 'super_brut', 'net_social'].forEach(w => {
    _fmStore['TOT_' + w.toUpperCase()] = { type: 'total', which: w };
  });

  // ── Barre récap ──
  const summaryBar = `
    <div class="summary-bar">
      <div class="sb-cell">
        <div class="sb-lbl">▸ SALAIRE BRUT</div>
        <div class="sb-val c-gray" style="cursor:pointer" onclick="showFormula('TOT_BRUT')">${fmt(b.brut)}${buildFormulaStar('TOT_BRUT')}</div>
      </div>
      <div class="sb-cell">
        <div class="sb-lbl">▸ RETENUES</div>
        <div class="sb-ded">
          <div class="sb-ded-row">
            <span>Cot. salariales</span>
            <span style="color:var(--sal)">${montantOuVide(isItalie ? totalSalCotSeules : totalSalSansIS, '− ')}</span>
          </div>
          ${isChCot ? `<div class="sb-ded-row">
            <span>Impôt à la source (${(isChTaux * 100).toFixed(1)} %)</span>
            <span class="fm-val" style="color:var(--purple);cursor:pointer" onclick="showFormula('CH_IS')">− ${fmt(isChAmt)}${buildFormulaStar('CH_IS')}</span>
          </div>` : ''}
          ${itIrpefCot ? `<div class="sb-ded-row">
            <span>IRPEF (${(itIrpefTaux * 100).toFixed(1)} % eff.)</span>
            <span style="color:var(--purple)">− ${fmt(itIrpefAmt)}</span>
          </div>` : ''}
          ${itBonusCot ? `<div class="sb-ded-row">
            <span>Bonus cuneo fiscale</span>
            <span style="color:var(--green)">+ ${fmt(Math.abs(itBonusAmt))}</span>
          </div>` : ''}
          ${(b.heures_sup && parseFloat(b.heures_sup.exo_fiscale) > 0) ? `<div class="sb-ded-row" style="opacity:0.85" title="Heures supp/compl exonérées d'impôt sur le revenu — plafond ${fmt(b.heures_sup.exo_plafond)} / an">
            <span>Dont HS/HC exonérées d'impôt</span>
            <span style="color:var(--green)">base PAS − ${fmt(b.heures_sup.exo_fiscale)}</span>
          </div>` : ''}
          ${pas.present ? `<div class="sb-ded-row">
            <span>PAS${tauxEffOuVide(pas.taux_effectif)}</span>
            <span class="fm-val" style="color:var(--purple);cursor:pointer" onclick="showFormula('PAS')">${estZero(pas.total) ? '' : `− ${fmt(pas.total)}${buildFormulaStar('PAS')}`}</span>
          </div>` : ''}
          ${_apresLignes(b, true).map(l => `<div class="sb-ded-row">
            <span>${esc(l.libelle)}</span>
            <span class="fm-val" style="color:var(--sal);cursor:pointer" onclick="showFormula('APRES_${l.code}')">− ${fmt(l.montant)}${buildFormulaStar('APRES_' + l.code)}</span>
          </div>`).join('')}
          <div class="sb-ded-total">
            <span>Total retenues</span>
            <span style="color:var(--sal)">${montantOuVide(totalSal + pas.total + apresImpot, '− ')}</span>
          </div>
        </div>
      </div>
      <div class="sb-cell">
        <div class="sb-lbl">▸ NET À PAYER</div>
        <div class="sb-val c-green" style="cursor:pointer" onclick="showFormula('TOT_NET')">${fmt(netPayer)}${buildFormulaStar('TOT_NET')}</div>
        ${_netSocialApplicable(b) ? `<div class="sb-ded-row sb-net-social" title="À déclarer pour la prime d'activité et le RSA">
          <span>Montant net social</span>
          <span class="fm-val" style="cursor:pointer" onclick="showFormula('TOT_NET_SOCIAL')">${fmt(montantNetSocial(b))}${buildFormulaStar('TOT_NET_SOCIAL')}</span>
        </div>` : ''}
      </div>
      <div class="sb-cell">
        <div class="sb-lbl">▸ CHARGES PAT.</div>
        <div class="sb-val c-orange" style="cursor:pointer" onclick="showFormula('TOT_CHARGES_PAT')">${fmt(totalPat)}${buildFormulaStar('TOT_CHARGES_PAT')}</div>
      </div>
      <div class="sb-cell">
        <div class="sb-lbl">▸ COÛT TOTAL EMPLOYEUR</div>
        <div class="sb-val c-eblue" style="cursor:pointer" onclick="showFormula('TOT_SUPER_BRUT')">${fmt(parseFloat(b.brut) + totalPat + _fraisTotal(b) + _titresPatronal(b))}${buildFormulaStar('TOT_SUPER_BRUT')}</div>
      </div>
    </div>`;

  // ── Table cotisations salariales ──
  const cotAll      = _csgEnFin(b, cots.filter(c => !["Allègement", "Aide à l'emploi", "Heures supplémentaires"].includes(c.categorie) &&
    (parseFloat(c.montant_sal) > 0 || c.taux_sal !== "0" || parseFloat(c.montant_pat) > 0)));
  const cotAlleg    = cots.filter(c => ["Allègement", "Aide à l'emploi", "Heures supplémentaires"].includes(c.categorie));
  const totalPatBrut = cotAll.reduce((s, c) => s + parseFloat(c.montant_pat), 0);
  // Total salarial des seules cotisations affichées dans ce tableau (la réduction
  // salariale HS figure dans la section allègements, pas ici).
  const totalSalCot  = cotAll.reduce((s, c) => s + parseFloat(c.montant_sal), 0);

  function buildRows(list, offset) {
    return list.map((c, i) => {
      const idx    = offset + i;
      const catCls = CAT_CLASS[c.categorie] || "cat-ss";
      const salCls = parseFloat(c.montant_sal) > 0 ? (_estCsg(c) ? "c-csg" : "c-sal") : "c-dim";
      const patCls = parseFloat(c.montant_pat) > 0 ? "c-pat" : "c-dim";

      const keySal = `${c.code}_sal`;
      const keyPat = `${c.code}_pat`;
      const hasFmSal = parseFloat(c.montant_sal) > 0;
      const hasFmPat = parseFloat(c.montant_pat) > 0;
      if (hasFmSal) _fmStore[keySal] = { c, type: 'sal' };
      if (hasFmPat) _fmStore[keyPat] = { c, type: 'pat' };
      const starSal = buildFormulaStar(keySal, hasFmSal);
      const starPat = buildFormulaStar(keyPat, hasFmPat);

      return `
        <tr class="data-row${_sansMontant(c) ? ' sans-montant' : ''}" id="row-${idx}" onclick="toggleExpl(${idx})">
          <td>
            <span class="expand-icon">▶</span>
            <span class="cat trad-skip ${catCls}">[${trCat(c.categorie, _currentLang)}]</span>
            <span class="trad-skip">${c.libelle}</span>${_badgeEvolution(b, c)}${c.perso === 'ajout' ? ` <button class="perso-retirer" title="Retirer cette cotisation" onclick="event.stopPropagation();persoRetirer('${c.code}')">×</button>` : ''}
          </td>
          <td class="r${_persoCls(c, 'base')}" data-perso="${c.code}|base">${montantOuVide(c.base)}</td>
          <td class="r${_persoCls(c, 'taux_sal')}" data-perso="${c.code}|taux_sal">${pctOuVide(c.taux_sal, parseFloat(c.taux_sal) > 0 ? '− ' : '')}</td>
          <td class="r ${salCls}"${hasFmSal ? ` onclick="event.stopPropagation();showFormula('${keySal}')" style="cursor:pointer"` : ''}>${estZero(c.montant_sal) ? '' : `${hasFmSal ? '− ' : ''}${fmt(c.montant_sal)}${starSal}`}</td>
          <td class="r${_persoCls(c, 'taux_pat')}" data-perso="${c.code}|taux_pat">${pctOuVide(c.taux_pat, parseFloat(c.taux_pat) > 0 ? '− ' : '')}</td>
          <td class="r ${patCls}"${hasFmPat ? ` onclick="event.stopPropagation();showFormula('${keyPat}')" style="cursor:pointer"` : ''}>${estZero(c.montant_pat) ? '' : `${hasFmPat ? '− ' : ''}${fmt(c.montant_pat)}${starPat}`}</td>
        </tr>
        <tr class="expl-row" id="expl-${idx}" style="display:none">
          <td colspan="6">
            <div class="expl-box">
              ${_enClairHtml(c)}
              <div class="expl-txt trad-skip">▸ ${esc(c.explication)}${buildHistoire(c)}${c.loi_ref ? `<div class="expl-ref trad-skip">§ ${esc(c.loi_ref)}</div>` : ""}</div>
            </div>
          </td>
        </tr>`;
    }).join("");
  }

  const thead = `
    <colgroup>
      <col>
      <col style="width:12%">
      <col style="width:12%">
      <col style="width:12%">
      <col style="width:12%">
      <col style="width:12%">
    </colgroup>
    <thead>
      <tr>
        <th>COTISATION</th>
        <th class="r">BASE</th>
        <th class="r">TAUX SAL.</th>
        <th class="r">PART SALARIÉ</th>
        <th class="r">TAUX PAT.</th>
        <th class="r">PART PATRONALE</th>
      </tr>
    </thead>`;

  // Vue « comme sur mon bulletin » : un en-tête par groupe, ses lignes repliées
  // dessous. Les index de lignes restent uniques (toggleExpl, f(x)).
  const groupesHtml = () => {
    let offset = 0;
    return regrouperCotisations(cotAll, getDatePaie(), b.salarie?.pays).map(g => {
      const sal = g.lignes.reduce((t, c) => t + parseFloat(c.montant_sal), 0);
      const pat = g.lignes.reduce((t, c) => t + parseFloat(c.montant_pat), 0);
      const titre = g.autres ? 'Autres cotisations et contributions' : g.titre;
      const clair = GROUPE_EN_CLAIR[g.titre] || '';
      const rows = buildRows(g.lignes, offset)
        .replace(/class="data-row"/g, `class="data-row grp-ligne ${g.cle}" style="display:none"`)
        .replace(/class="expl-row"/g, `class="expl-row ${g.cle}"`);
      offset += g.lignes.length;
      return `<tr class="grp-tete" onclick="toggleGroupeCot('${g.cle}', this)">
          <td colspan="3"><span class="expand-icon">▶</span> <strong>${esc(titre)}</strong>
            ${clair ? `<span class="grp-clair">${esc(clair)}</span>` : ''}</td>
          <td class="r c-sal">${estZero(sal) ? '' : `− ${fmt(sal)}`}</td>
          <td></td>
          <td class="r c-pat">${estZero(pat) ? '' : `− ${fmt(pat)}`}</td>
        </tr>${rows}`;
    }).join('');
  };
  const vueGroupee = _vueCotDispo(b) && _vueCot === 'bulletin';

  const tableAll = `
    <div class="tbl-section-head sh-perso"><span><span class="sh-fl">-&gt;</span> COTISATIONS <span class="sh-fl">&lt;-</span></span>${_vueCotBascule(b)}${_persoControles()}</div>
    <table class="ascii-tbl">
      ${thead}
      <tbody>
        ${vueGroupee ? groupesHtml() : buildRows(cotAll, 0)}
        ${_persoLigneAjout(b)}
        <tr class="tbl-total">
          <td colspan="3">TOTAUX</td>
          <td class="r c-sal" style="cursor:pointer" onclick="showFormula('TOT_COT_SAL')">${estZero(totalSalCot) ? '' : `= − ${fmt(totalSalCot)}${buildFormulaStar('TOT_COT_SAL')}`}</td>
          <td></td>
          <td class="r c-pat" style="cursor:pointer" onclick="showFormula('TOT_COT_PAT')">${estZero(totalPatBrut) ? '' : `= − ${fmt(totalPatBrut)}${buildFormulaStar('TOT_COT_PAT')}`}</td>
        </tr>
      </tbody>
    </table>`;

  const simBanner = `<div class="sim-period">
    SIMULATION AU <span class="sp-accent">${formatDate(getDatePaie())}</span>
    &nbsp;·&nbsp; PMSS en vigueur calculé depuis la base de données sans le moindre état d'âme
  </div>
  ${_ccnBanner(b, 'sim-ccn')}
  <div class="veille-baremes" hidden></div>`;

  // Section allègements/exonérations — montants négatifs affichés en économie.
  // Une ligne peut être patronale (Fillon, EA, DFP) ou salariale (réduction HS).
  const totalAllegPat = cotAlleg.reduce((s, c) => s + parseFloat(c.montant_pat), 0); // négatif
  const totalAllegSal = cotAlleg.reduce((s, c) => s + parseFloat(c.montant_sal), 0); // négatif
  const tableAlleg = cotAlleg.length === 0 ? "" : `
    <div class="tbl-section-head"><span class="sh-fl">-&gt;</span> ALLÈGEMENTS & EXONÉRATIONS <span class="sh-fl">&lt;-</span></div>
    <table class="ascii-tbl">
      ${thead}
      <tbody>
        ${cotAlleg.map((c, i) => {
          const idx    = cotAll.length + i;
          const catCls = CAT_CLASS[c.categorie] || "cat-alleg";
          const isSalSide = Math.abs(parseFloat(c.montant_sal)) > 0; // réduction salariale
          const montant = Math.abs(parseFloat(isSalSide ? c.montant_sal : c.montant_pat));
          const taux    = Math.abs(parseFloat(isSalSide ? c.taux_sal : c.taux_pat));
          const keyAlleg = `${c.code}_alleg`;
          _fmStore[keyAlleg] = { c, type: 'alleg' };
          // Réduction Fillon en bleu comme le super brut : elle allège le coût
          // employeur, pas le net à payer (vert).
          const allegCls = c.code === 'REDUCTION_FILLON' ? 'c-eblue' : 'c-alleg';
          const cellMontant = `<td class="r ${allegCls}" onclick="event.stopPropagation();showFormula('${keyAlleg}')" style="cursor:pointer">${estZero(montant) ? '' : `− ${fmt(montant)}${buildFormulaStar(keyAlleg)}`}</td>`;
          const cellTaux = `<td class="r${c.code === 'REDUCTION_FILLON' ? '' : ' c-alleg'}">${pctOuVide(taux)}</td>`;
          return `
            <tr class="data-row" id="row-${idx}" onclick="toggleExpl(${idx})">
              <td>
                <span class="expand-icon">▶</span>
                <span class="cat trad-skip ${catCls}">[${trCat(c.categorie, _currentLang)}]</span>
                <span class="trad-skip">${c.libelle}</span>
              </td>
              <td class="r">${montantOuVide(c.base)}</td>
              ${isSalSide ? `${cellTaux}${cellMontant}<td class="r"></td><td class="r"></td>`
                          : `<td class="r"></td><td class="r"></td>${cellTaux}${cellMontant}`}
            </tr>
            <tr class="expl-row" id="expl-${idx}" style="display:none">
              <td colspan="6">
                <div class="expl-box">
                  ${_enClairHtml(c)}
                  <div class="expl-txt">▸ ${esc(c.explication)}${buildHistoire(c)}${c.loi_ref ? `<div class="expl-ref">§ ${esc(c.loi_ref)}</div>` : ""}</div>
                </div>
              </td>
            </tr>`;
        }).join("")}
        <tr class="tbl-total">
          <td colspan="3">TOTAL ALLÈGEMENTS & EXONÉRATIONS</td>
          <td class="r c-alleg">${totalAllegSal < 0 ? '+ ' + fmt(Math.abs(totalAllegSal)) : ''}</td>
          <td></td>
          <td class="r c-eblue">${totalAllegPat < 0 ? '− ' + fmt(Math.abs(totalAllegPat)) : ''}</td>
        </tr>
      </tbody>
    </table>`;

  // Répartition du coût employeur pour la jauge de la tête « Rémunération ».
  // L'impôt retenu à la source à l'étranger (IS suisse, IRPEF net du bonus)
  // rejoint le PAS : c'est de l'impôt, pas une cotisation.
  // La CSG et la CRDS se détachent des cotisations : elles n'ouvrent aucun droit.
  // Les charges patronales sont nettes des allègements et exonérations.
  const impot = pas.total + isChAmt + itIrpefAmt + itBonusAmt;
  const csgCrds = cots.filter(_estCsg).reduce((s, c) => s + parseFloat(c.montant_sal), 0);
  // Saisie, pension, acompte restent de la rémunération du salarié.
  _repartition = { net: netPayer + apresImpot, sal: totalSal - isChAmt - itIrpefAmt - itBonusAmt - csgCrds, csg: csgCrds, pas: impot, pat: totalPat };

  el.innerHTML = simBanner + buildAlertes(b) + summaryBar
    + buildDroits(b)
    + `<div id="rem-result-d">${buildRemSection()}</div>`
    + `<div class="tbl-wrap">${tableAll}${ijssReintSection}${fraisSection}${tableAlleg}</div>`
    + buildDsnSection(b, 'd', pas);
}

// Phrase à valeurs dans la langue d'affichage (src/textes.js), protégée du
// repli MyMemory : elle est déjà traduite, la retraduire depuis le « français »
// la massacrerait.
const _tx = (cle, vars) => `<span class="trad-skip">${tx(cle, _currentLang, vars)}</span>`;
// « En clair » d'une ligne de cotisation, avant l'explication technique.
// Seulement pour les codes qui en ont une (France, FPT) ; déjà traduit.
function _enClairHtml(c, cls = 'expl-clair') {
  const t = enClair(c.code, _currentLang);
  return t ? `<div class="${cls} trad-skip"><strong>${esc(enClair('titre', _currentLang))}</strong> — ${esc(t)}</div>` : '';
}

// Libellé fixe d'un panneau qui se redessine seul (comparateurs) : la passe de
// traduction de translateApp ne repasse pas sur lui, il lit donc le
// dictionnaire statique lui-même.
const _ts = fr => { const t = trStatic(fr, _currentLang); return t === undefined ? fr : t; };

// ── Pastille « nouveau taux » (b.evolutions, calculs/bulletin.rs) ───────────
// Une ligne dont le taux a changé dans les douze mois porte une pastille :
// date d'effet, ancien et nouveau taux. C'est ce que le salarié remarque d'un
// mois à l'autre sans savoir pourquoi.
// Ligne à taux mais sans montant à ce salaire (assiette nulle : seuil
// d'affiliation…) : grisée, l'alerte « sans_montant » (alertes.rs) l'explique.
const _sansMontant = c => (parseFloat(c.taux_sal) || parseFloat(c.taux_pat))
  && estZero(c.montant_sal) && estZero(c.montant_pat);

function _badgeEvolution(b, c) {
  const e = (b.evolutions || []).find(x => x.code === c.code);
  if (!e) return '';
  const pct = v => (parseFloat(v) * 100).toFixed(2).replace(/\.?0+$/, '').replace('.', ',') + ' %';
  const L = _currentLang, parts = [];
  if (e.ancien_sal !== e.nouveau_sal) parts.push(tx('ev.sal', L, { a: pct(e.ancien_sal), b: pct(e.nouveau_sal) }));
  if (e.ancien_pat !== e.nouveau_pat) parts.push(tx('ev.pat', L, { a: pct(e.ancien_pat), b: pct(e.nouveau_pat) }));
  const txt = tx('ev.titre', L, { date: formatDate(e.depuis), details: parts.join(', ') });
  return ` <span class="badge-evo trad-skip" title="${esc(txt)}" aria-label="${esc(txt)}">${esc(tx('ev.badge', L, { date: formatDate(e.depuis) }))}</span>`;
}

// Blocs pédagogiques repliés par défaut ; le choix du visiteur (ouvrir,
// refermer) survit aux recalculs et vaut pour le bureau comme le mobile.
const _plis = { alertes: false, droits: false };
window.plisBascule = (k, el) => { _plis[k] = el.open; };
const _pli = k => `${_plis[k] ? ' open' : ''} ontoggle="plisBascule('${k}', this)"`;

// ── Points de vigilance (b.alertes, calculs/alertes.rs) ──────────────────────
function buildAlertes(b) {
  const a = b.alertes || [];
  // Minimum conventionnel : contrôlé par le back (codes ccn_*) quand le
  // classement est choisi dans Paramètres ; sinon, renvoi vers la grille
  // recopiée du texte. La garantie annuelle ne se juge que sur l'année.
  const L = _currentLang;
  const ccn = b.salarie?.convention_idcc === '0016' && !a.some(x => x.code.startsWith('ccn_')) ? `<div class="alerte alerte-info">
      <div class="alerte-titre">ℹ ${_tx('al.ccn.titre')}</div>
      <div class="alerte-txt">${_tx('al.ccn.texte')} <button type="button" class="alerte-lien trad-skip" onclick="setView('ccn')">${esc(tx('al.ccn.lien', L))}</button></div>
    </div>` : '';
  if (!a.length && !ccn) return '';
  // Le back envoie code + valeurs : la phrase se compose dans la langue
  // d'affichage ; son texte français reste le repli d'un code inconnu.
  const cle = { smic_complement: 'al.smic_complement', smic_primes: 'al.smic_primes', temps_partiel: 'al.partiel', ccn_sous_minimum: 'al.ccn_bas',
    ccn_sous_smic: 'al.ccn_smic', ccn_conforme: 'al.ccn_ok', ccn_inconnu: 'al.ccn_inconnu',
    sans_montant: 'al.sans_montant', releve_tiers: 'al.rel_tiers', releve_dixieme: 'al.rel_dixieme',
    releve_duree_legale: 'al.rel_legale', releve_sous_horaire: 'al.rel_sous', releve_48h: 'al.rel_48h',
    ferie_date: 'al.ferie_date', ferie_sans_majoration: 'al.ferie_sans_maj',
    forfait_sans_jours: 'al.fj_sans_jours', forfait_218: 'al.fj_218', forfait_dates: 'al.fj_dates', forfait_hors_contrat: 'al.fj_hors', forfait_235: 'al.fj_235',
    forfait_majoration: 'al.fj_maj', forfait_majoration_defaut: 'al.fj_maj_defaut',
    forfait_valeur_jour: 'al.fj_valeur', forfait_heures: 'al.fj_heures',
    forfait_temps_partiel: 'al.fj_partiel', forfait_absence: 'al.fj_absence',
    astreinte_sans_contrepartie: 'al.ast_sans', astreinte_sans_releve: 'al.ast_releve',
    astreinte_forfait: 'al.ast_forfait', astreinte_non_placee: 'al.ast_non_placee',
    amen_forfait: 'al.amen_forfait', amen_temps_partiel: 'al.amen_partiel', amen_remplace: 'al.amen_remplace',
    amen_en_cours: 'al.amen_en_cours', amen_majoration: 'al.amen_maj', amen_limite_hebdo: 'al.amen_lim_hebdo',
    amen_limite_annuelle: 'al.amen_lim_an', amen_periode: 'al.amen_periode',
    solidarite_date: 'al.sol_date', solidarite_1er_mai: 'al.sol_mai', solidarite_forfait: 'al.sol_forfait',
    solidarite_deja: 'al.sol_deja', solidarite_releve: 'al.sol_releve', solidarite_amenagement: 'al.sol_amen',
    solidarite_sans_releve: 'al.sol_sans_releve', solidarite_semaine: 'al.sol_semaine',
    solidarite_ferie: 'al.sol_ferie', solidarite_au_dela: 'al.sol_au_dela',
    mutuelle_dispense: 'al.mut_dispense', commission_bareme_invalide: 'al.com_invalide',
    commission_hors_bareme: 'al.com_hors', caisse_cp_avant_2026: 'al.caisse_avant', caisse_cp_conge: 'al.caisse_conge',
    cdd_pro: 'al.cdd_pro', cdd_cpf_l1242_3: 'al.cdd_cpf_l1242_3', cdd_cpf_avant_2022: 'al.cdd_cpf_2022', cdd_fin_sans_cdd: 'al.cdd_sans', cdd_ifc_cdi: 'al.cdd_ifc_cdi', cdd_ifc_non_due: 'al.cdd_ifc_non', cdd_ifc: 'al.cdd_ifc', cdd_ifc_cumul: 'al.cdd_ifc_cumul', cdd_ifc_taux_reduit: 'al.cdd_ifc_six', cdd_iccp: 'al.cdd_iccp', cdd_iccp_dixieme: 'al.cdd_iccp_dix', cdd_iccp_arret: 'al.cdd_iccp_arret', cdd_iccp_cdi: 'al.cdd_iccp_cdi', cdd_iccp_caisse: 'al.cdd_iccp_caisse', cdd_iccp_solde: 'al.cdd_iccp_solde', cdd_iccp_acquis: 'al.cdd_iccp_acquis',
    mutuelle_regime_local: 'al.mut_rl', mutuelle_regime_local_tarif: 'al.mut_rl_tarif', mutuelle_part_employeur: 'al.mut_part_pat', mutuelle_motif_autre_emploi: 'al.mut_m_autre', mutuelle_motif_individuel: 'al.mut_m_indiv', mutuelle_motif_c2s: 'al.mut_m_c2s', mutuelle_motif_evin: 'al.mut_m_evin', mutuelle_motif_cdd_court: 'al.mut_m_cdd', mutuelle_motif_acte: 'al.mut_m_acte' };
  const phrase = (x, quoi) => {
    const k = cle[x.code];
    if (!k) return esc(quoi === 'titre' ? x.titre : x.texte);
    const vals = Object.fromEntries(Object.entries(x.valeurs || {}).map(([n, v]) => [n, esc(v)]));
    return tx(`${k}.${quoi}`, L, vals);
  };
  const n = a.length + (ccn ? 1 : 0);
  const grave = a.some(x => x.niveau === 'alerte');
  return `<details class="alertes-det"${_pli('alertes')}>
      <summary><span class="sh-fl">-&gt;</span> <span class="trad-skip">${esc(_ts('POINTS DE VIGILANCE'))}</span> <span class="sh-fl">&lt;-</span>
        <span class="cc-resume${grave ? ' al-grave' : ''}">${grave ? '⚠' : 'ℹ'} ${n}</span></summary>
      <div class="alertes">${a.map(x => `<div class="alerte alerte-${esc(x.niveau)}">
      <div class="alerte-titre trad-skip">${x.niveau === 'alerte' ? '⚠' : 'ℹ'} ${phrase(x, 'titre')}</div>
      <div class="alerte-txt"><span class="trad-skip">${phrase(x, 'texte')}</span> ${x.source ? `<span class="alerte-src trad-skip">§ ${esc(x.source)}</span>` : ''}</div>
    </div>`).join('')}${ccn}</div>
    </details>`;
}

// ── Ce que ce mois vous ouvre comme droits ───────────────────────────────────
// Ce que les cotisations rapportent, par risque : retraite, Sécurité sociale,
// chômage, congés payés, formation. Tout vient de b.droits (calculs/droits.rs,
// paramètres datés en base) ; le front ne fait qu'écrire les phrases. France,
// secteur privé, depuis 2019.
function buildDroits(b) {
  const d = b.droits;
  if (!d) return '';
  const n = v => parseFloat(v) || 0;
  const pts = v => n(v).toLocaleString('fr-FR', { minimumFractionDigits: 2, maximumFractionDigits: 2 });
  const nb = v => n(v).toLocaleString('fr-FR', { maximumFractionDigits: 2 });
  const L = _currentLang;
  const c = d.cpf;      // compte personnel de formation (migration 0147)
  const ss = d.ss, ch = d.chomage, cp = d.conges;   // migration 0148
  const groupes = [
    ['dr.g.retraite', [
      tx('dr.l.trim', L, { n: d.trimestres_an }),
      tx('dr.l.compte', L, { montant: fmt(d.salaire_porte_au_compte),
        plafond: n(d.salaire_porte_au_compte) < n(d.assiette_trimestres) ? tx('dr.l.plafond', L) : '' }),
      tx('dr.l.points', L, { pts: pts(d.points), rente: fmt(d.rente_annuelle) }),
    ]],
    ['dr.g.ss', ss ? [
      tx('dr.l.ss.ij', L, { ij: fmt(ss.ij_jour),
        plafond: ss.plafonne ? tx('dr.l.ss.plafond', L, { coeff: nb(ss.coeff_plafond) }) : '' }),
      tx(ss.ouvre ? 'dr.l.ss.ouvre' : 'dr.l.ss.ferme', L, { h: nb(ss.heures_mois), seuil: fmt(ss.salaire_requis_6mois) }),
      tx('dr.l.ss.at', L),
      tx('dr.l.ss.soins', L),
    ] : []],
    ['dr.g.chomage', ch ? [
      tx('dr.l.ch.aff', L, { h: nb(ch.heures_mois), req: nb(ch.heures_requises), jours: ch.jours_requis, mois: ch.mois_pour_ouvrir }),
      tx('dr.l.ch.duree', L, { j: nb(ch.jours_indemnises), n: ch.jours_mois, coeff: nb(ch.coeff_duree) }),
      ch.are_jour != null
        ? tx('dr.l.ch.are', L, { jour: fmt(ch.are_jour), mois: fmt(ch.are_mois), degr: ch.degressive ? tx('dr.l.ch.degr', L) : '' })
        : tx('dr.l.ch.nd', L),
    ] : []],
    ['dr.g.cp', cp ? [
      tx('dr.l.cp', L, { j: nb(cp.jours), reduit: cp.reduit_absence ? tx('dr.l.cp.reduit', L) : '' }),
      tx('dr.l.cp.dixieme', L, { montant: fmt(cp.dixieme) }),
    ] : []],
    ['dr.g.formation', c ? [
      tx('dr.l.cpf', L, { mois: fmt(c.mois), annuel: fmt(c.annuel), plafond: fmt(c.plafond),
        motif: c.regime === 'esat' ? tx('dr.l.esat', L) : c.regime === 'handicap' ? tx('dr.l.handicap', L)
             : c.prorata ? tx('dr.l.prorata', L) : '' }),
    ] : []],
  ].filter(([, l]) => l.length);
  return `<details class="droits"${_pli('droits')}>
      <summary><span class="sh-fl">-&gt;</span> CE QUE CE MOIS VOUS OUVRE COMME DROITS <span class="sh-fl">&lt;-</span>
        <span class="cc-resume">${_tx('dr.resume', { pts: pts(d.points) })}</span></summary>
      <div class="dr-body trad-skip">
        ${groupes.map(([g, l]) => `<div class="dr-groupe">${esc(tx(g, L))}</div>
        <ul class="dr-liste">${l.map(x => `<li>${x}</li>`).join('')}</ul>`).join('')}
        <div class="dr-note">${_tx('dr.l.note')}</div>
      </div>
    </details>`;
}

// ── Bas de bulletin : extrait de DSN et bulletin PDF ────────────────────────
//
// Deux traductions du même bulletin, deux périmètres différents :
//
//   - la DSN n'a de sens que pour la France du secteur PRIVÉ (la déclinaison
//     fonction publique parle un autre dialecte de la norme — rubriques [FP],
//     régimes CNRACL/SRE/RAFP, cotisations de la série 300) ;
//   - le bulletin PDF vaut aussi pour la fonction publique territoriale, dont
//     le simulateur calcule le traitement.
//
// Les deux boutons partagent la même ligne. Quand la DSN n'est pas offerte, le
// bouton PDF garde sa place dans une barre à lui : c'est la même ligne pour le
// lecteur, pas la même origine dans le code.
//
// Le PAS passe en paramètre déjà lu dans b.pas (_pas), comme pour la barre récap.
function buildDsnSection(b, id, pas) {
  const pays = b.salarie?.pays;
  const pdfBtn = (pays === 'france' || pays === 'fonction_publique')
    ? boutonBulletinPdf(id) + boutonConformite(id)
    : '';

  if (pays !== 'france') {
    return pdfBtn
      ? `<div class="dsn-wrap trad-skip"><div class="dsn-actions dsn-actions-seule">${pdfBtn}</div>
         <div class="bp-etat" id="bp-etat-${id}"></div>${zoneConformite(id)}</div>`
      : '';
  }

  return renderDsnPanel(b, {
    id,
    datePaie:        getDatePaie(),
    pasTotal:        pas?.total ?? 0,
    pasTaux:         pas?.taux_effectif ?? 0,
    pasPerso:        pas?.origine === 'personnalise',
    pasZone:         pas?.zone || 'METROPOLE',
    pasAssiette:     pas?.assiette,
    versionLogiciel: pkg.version,
    actions:         pdfBtn,
  }) + `<div class="bp-etat" id="bp-etat-${id}"></div>${zoneConformite(id)}`;
}

// ═════════════════════════════════════════════════════════════════════════════
// CODE DE CONFORMITÉ
// ═════════════════════════════════════════════════════════════════════════════
//
// Preuve qu'un bulletin a été produit par Xenna Paie, dans une version et à un
// instant donnés — pas qu'il soit juste. Le serveur RECALCULE le bulletin à
// partir de la dernière saisie (_lastCalcReq) et scelle son propre résultat :
// code chiffré et authentifié, autoportant, rien n'est stocké
// (src-tauri/src/conformite.rs). Le prototype Vérifhash l'ouvre.
//
// Web seulement : la clé de scellement est celle du serveur ; un code fait par
// l'application de bureau ne serait vérifiable nulle part.
const _CF_WEB = !window.__TAURI_INTERNALS__;
let _cfDernier = null;   // { code, produit_le, version, req } — dernier code, réutilisé par le PDF

function boutonConformite(id) {
  if (!_CF_WEB) return '';
  return `<button class="dsn-btn cf-btn" id="cf-btn-${id}" onclick="cfGenerer('${id}')"
    title="Code qui atteste que ce bulletin a été produit par Xenna Paie ${esc(pkg.version)}">⎔ CODE DE CONFORMITÉ</button>`;
}

function zoneConformite(id) {
  return _CF_WEB ? `<div class="cf-zone" id="cf-zone-${id}" hidden></div>` : '';
}

/** Code découpé en groupes de 16 : lisible, et coupable en lignes dans le PDF. */
function cfGroupes(code) {
  return (code.match(/.{1,16}/g) || []).join(' ');
}

/** Scelle la dernière saisie. Réutilise le code tant que la saisie n'a pas changé. */
async function cfSceller() {
  if (!_lastCalcReq) throw new Error('aucun bulletin calculé');
  const cle = JSON.stringify(_lastCalcReq);
  if (_cfDernier && _cfDernier.req === cle) return _cfDernier;
  const r = await api('conformite_sceller', _lastCalcReq);
  _cfDernier = { ...r, req: cle };
  return _cfDernier;
}

window.cfGenerer = async function (id) {
  const zone = document.getElementById('cf-zone-' + id);
  const btn  = document.getElementById('cf-btn-' + id);
  if (!zone) return;
  if (btn) btn.disabled = true;
  zone.hidden = false;
  zone.textContent = 'scellement en cours…';
  try {
    const r = await cfSceller();
    const quand = new Date(r.produit_le).toLocaleString('fr-FR', { dateStyle: 'long', timeStyle: 'medium' });
    zone.innerHTML = `
      <div class="cf-titre">CODE DE CONFORMITÉ — Xenna Paie ${esc(r.version)} · produit le ${esc(quand)}</div>
      <textarea class="cf-code" readonly rows="4" aria-label="Code de conformité">${esc(cfGroupes(r.code))}</textarea>
      <div class="cf-actions">
        <button type="button" class="dsn-btn" onclick="cfCopier('${id}')">COPIER</button>
        <button type="button" class="dsn-btn" onclick="setView('verifhash')">VÉRIFIER DANS VÉRIFHASH</button>
        <span class="cf-etat" id="cf-etat-${id}"></span>
      </div>
      ${cfQrHtml(r.qr)}
      <div class="cf-note">Ce code atteste que ce bulletin a été calculé par Xenna Paie ${esc(r.version)}, avec ces paramètres, à cet instant. Il n'atteste pas que le bulletin soit juste. Il contient le bulletin, chiffré : rien n'est conservé sur le serveur. Le même code figure en annexe du PDF.</div>`;
  } catch (e) {
    zone.textContent = 'échec du scellement : ' + errToStr(e);
  } finally {
    if (btn) btn.disabled = false;
  }
};

/** QR codes du code de conformité : combien, de quelle taille (plan calculé
 *  par le serveur, src-tauri/src/qr.rs). Les SVG viennent du serveur. */
function cfQrHtml(qr) {
  if (!qr || !qr.dessin?.length) return '';
  // Taille imprimée : 0,5 mm par module, ordre de grandeur courant pour une
  // lecture au téléphone — pas une norme. Marge de 4 modules comprise.
  const cm = m => ((m + 8) * 0.05).toLocaleString('fr-FR', { maximumFractionDigits: 1 });
  const lignes = qr.niveaux.map(n => `<tr><td>${esc(n.niveau)} (${esc(n.restauration)})</td><td>${n.symboles}</td>
      <td>version ${n.version}, ${n.modules} × ${n.modules} modules</td><td>≈ ${cm(n.modules)} cm</td></tr>`).join('');
  const d = qr.dessin;
  const symboles = d.map((q, i) => `<figure class="cf-qr-fig">${q.svg}
      <figcaption>${d.length > 1 ? `${i + 1}/${d.length} · ` : ''}${q.octets} octets · version ${q.version} · ${q.modules} modules</figcaption></figure>`).join('');
  return `<div class="cf-qr">
      <div class="cf-titre">EN QR CODE — ${qr.octets} octets</div>
      <div class="cf-qr-symboles">${symboles}</div>
      <table class="cf-qr-tab"><thead><tr><th>Correction d'erreur</th><th>QR codes</th><th>Le plus grand</th><th>Côté imprimé</th></tr></thead>
      <tbody>${lignes}</tbody></table>
      <div class="cf-note">Un QR code porte au plus 2 953 octets (version 40, correction L). Au-delà, le code est coupé en parts égales, un QR par part, à relire dans l'ordre. Dessin en correction L, la plus compacte. Côté imprimé à 0,5 mm par module, marge comprise : ordre de grandeur pour une lecture au téléphone, pas une norme. Ces QR ne sont pas encore lus par Vérifhash.</div>
    </div>`;
}

window.cfCopier = async function (id) {
  const zone = document.getElementById('cf-zone-' + id);
  const etat = document.getElementById('cf-etat-' + id);
  const code = zone?.querySelector('.cf-code')?.value || '';
  try {
    await navigator.clipboard.writeText(code);
    if (etat) etat.textContent = '✓ copié';
  } catch {
    zone?.querySelector('.cf-code')?.select();
    if (etat) etat.textContent = 'sélectionné — Ctrl+C pour copier';
  }
};

// ── Prototype Vérifhash : ouvrir un code ──────────────────────────────────────
function _cfMontant(v, devise) {
  const n = parseFloat(v);
  return Number.isFinite(n)
    ? n.toLocaleString('fr-FR', { minimumFractionDigits: 2, maximumFractionDigits: 2 }) + ' ' + (devise === 'EUR' ? '€' : esc(devise || ''))
    : esc(String(v ?? ''));
}
function _cfTaux(v) {
  const n = parseFloat(v);
  if (!Number.isFinite(n) || n === 0) return '—';
  return (n * 100).toLocaleString('fr-FR', { minimumFractionDigits: 2, maximumFractionDigits: 4 }) + ' %';
}

window.verifhashOuvrir = async function () {
  const champ = document.getElementById('vh-code');
  const sortie = document.getElementById('vh-resultat');
  if (!champ || !sortie) return;
  const code = champ.value.trim();
  if (!code) { sortie.innerHTML = '<div class="vh-err">Collez un code de conformité.</div>'; return; }
  sortie.textContent = 'vérification…';
  try {
    const s = await api('conformite_verifier', { code });
    const quand = new Date(s.produit_le).toLocaleString('fr-FR', { dateStyle: 'full', timeStyle: 'long' });
    const sal = s.saisie?.salarie || {};
    const d = s.devise;
    const ligneSaisie = (l, v) => (v === undefined || v === null || v === '') ? ''
      : `<tr><td>${esc(l)}</td><td>${esc(typeof v === 'object' ? JSON.stringify(v) : String(v))}</td></tr>`;
    const saisie = [
      ligneSaisie('Date de paie', s.saisie?.datePaie),
      ligneSaisie('Régime', sal.pays),
      ligneSaisie('Statut', sal.statut),
      ligneSaisie('Salaire brut saisi', sal.salaire_brut),
      ligneSaisie('Net visé (paye inversée)', s.saisie?.netCible),
      ...Object.entries(sal)
        .filter(([k]) => !['pays', 'statut', 'salaire_brut', 'nom', 'prenom'].includes(k))
        .map(([k, v]) => ligneSaisie(k, v)),
      ligneSaisie('Absence', s.saisie?.absence),
    ].join('');
    const lignes = (s.lignes || []).map(l => `<tr>
        <td>${esc(l.libelle)}<div class="vh-code-cot">${esc(l.code)}</div></td>
        <td class="r">${_cfMontant(l.base, d)}</td>
        <td class="r">${_cfTaux(l.taux_sal)}</td><td class="r">${parseFloat(l.montant_sal) ? _cfMontant(l.montant_sal, d) : '—'}</td>
        <td class="r">${_cfTaux(l.taux_pat)}</td><td class="r">${parseFloat(l.montant_pat) ? _cfMontant(l.montant_pat, d) : '—'}</td>
      </tr>`).join('');
    const pas = s.pas ? `<tr><td>Prélèvement à la source (taux ${_cfTaux(s.pas.taux)})</td><td class="r">${_cfMontant(s.pas.montant, d)}</td></tr>` : '';
    sortie.innerHTML = `
      <div class="vh-ok">✓ Code authentique : ce bulletin a été produit par ${esc(s.logiciel)} ${esc(s.version)}.</div>
      <table class="vh-tbl"><tbody>
        <tr><td>Produit le</td><td>${esc(quand)}</td></tr>
        <tr><td>Logiciel</td><td>${esc(s.logiciel)} ${esc(s.version)}</td></tr>
        <tr><td>Format du code</td><td>${esc(String(s.format))}</td></tr>
      </tbody></table>
      <h3 class="vh-h">Totaux</h3>
      <table class="vh-tbl"><tbody>
        <tr><td>Salaire brut</td><td class="r">${_cfMontant(s.brut, d)}</td></tr>
        <tr><td>Net imposable</td><td class="r">${_cfMontant(s.net_imposable, d)}</td></tr>
        <tr><td>Net à payer avant impôt</td><td class="r">${_cfMontant(s.net_a_payer, d)}</td></tr>
        ${pas}
        <tr><td>Coût total employeur</td><td class="r">${_cfMontant(s.cout_total_employeur, d)}</td></tr>
      </tbody></table>
      <h3 class="vh-h">Cotisations et contributions</h3>
      <div class="vh-scroll"><table class="vh-tbl vh-cot">
        <thead><tr><th>Ligne</th><th class="r">Base</th><th class="r">Taux sal.</th><th class="r">Part salarié</th><th class="r">Taux pat.</th><th class="r">Part employeur</th></tr></thead>
        <tbody>${lignes}</tbody>
      </table></div>
      <h3 class="vh-h">Paramètres de la saisie</h3>
      <table class="vh-tbl"><tbody>${saisie}</tbody></table>
      <div class="cf-note">Le code atteste l'origine du bulletin (Xenna Paie, version et instant indiqués), pas son exactitude : c'est un simulateur.</div>`;
  } catch (e) {
    sortie.innerHTML = `<div class="vh-err">✗ ${esc(errToStr(e))}</div>`;
  }
};

// ═════════════════════════════════════════════════════════════════════════════
// BULLETIN DE PAIE PDF
// ═════════════════════════════════════════════════════════════════════════════
//
// Le regroupement réglementaire et la composition du document vivent dans
// src/bulletin_pdf.js, à côté de la DSN et pour la même raison : ce n'est pas un
// calcul, c'est une traduction. Ici on ne fait que trois choses — tirer au sort
// l'employeur que le simulateur ne connaît pas, rassembler le contexte de la
// page, et ouvrir le PDF en aperçu dans un nouvel onglet (jamais de
// téléchargement direct : voir afficherApercuPdf).

// L'identité fictive est tirée UNE FOIS par session et conservée : deux PDF
// engendrés à la suite doivent sortir du même employeur, sinon le document
// change de tête à chaque clic et on ne sait plus ce qu'on compare.
let _bpIdent = null;

const BP_COLLECTIVITES = [
  'Commune de Lud-en-Brume', "Communauté d'agglomération du Vieux Royaume",
  'Département des Marches du Nord', 'Commune de Gormenghast',
  "Syndicat intercommunal des Brumes de l'Extrême-Amont",
  'Centre communal d’action sociale de Ciudalia',
];

const BP_GRADES = [
  'Adjoint administratif territorial', 'Rédacteur territorial',
  'Attaché territorial', 'Technicien territorial',
  'Agent de maîtrise territorial', 'Adjoint technique territorial',
  'Assistant territorial socio-éducatif',
];

// Le tirage réutilise _ctAleatoire() du module contrat : raison sociale, SIRET,
// code APE, URSSAF, convention collective, matricule, emploi et classification y
// sont déjà déclarés et cohérents entre eux. Ce qui manque au bulletin — la
// collectivité, le grade et l'échelon de la fonction publique — s'y ajoute.
function bpIdentite() {
  if (!_bpIdent) {
    _bpIdent = {
      ..._ctAleatoire(),
      fpt_collectivite: _ctPick(BP_COLLECTIVITES),
      fpt_grade:        _ctPick(BP_GRADES),
      fpt_echelon:      `${_ctEntre(1, 12)}ᵉ échelon`,
    };
  }
  return _bpIdent;
}

function boutonBulletinPdf(id) {
  const modele = modeleApplicable(getDatePaie()) === 'renove' ? 'rénové' : 'adapté';
  return `<button class="dsn-btn bp-btn" id="bp-btn-${id}" onclick="bpGenererPdf('${id}')"
    title="Modèle ${modele} — document SPÉCIMEN, employeur tiré au sort">⇩ BULLETIN DE PAIE PDF</button>`;
}

// Les deux formulaires (bureau et mobile) portent les mêmes champs sous deux
// préfixes, et rien ne les synchronise : on lit celui de la vue affichée, avec
// l'autre en repli — même convention que getDatePaie().
function _bpChampDuree(champ, defaut) {
  const vue   = document.body.classList.contains('is-mobile') ? 'm' : 'd';
  const autre = vue === 'm' ? 'd' : 'm';
  const v = parseFloat(document.getElementById(`${vue}-${champ}`)?.value);
  if (Number.isFinite(v) && v > 0) return v;
  const w = parseFloat(document.getElementById(`${autre}-${champ}`)?.value);
  return Number.isFinite(w) && w > 0 ? w : defaut;
}

function _bpEtat(id, msg, cls) {
  const el = document.getElementById('bp-etat-' + id);
  if (!el) return;
  el.className = 'bp-etat' + (cls ? ' ' + cls : '');
  el.textContent = msg;
}

window.bpGenererPdf = async function (id) {
  const b = lastBulletin;
  if (!b) { _bpEtat(id, 'aucun bulletin calculé', 'err'); return; }

  const btn = document.getElementById('bp-btn-' + id);
  const libelle = btn ? btn.textContent : '';
  if (btn) { btn.disabled = true; btn.textContent = '… COMPOSITION'; }
  _bpEtat(id, 'composition en cours…', '');
  // Avant tout await, sinon le navigateur bloque l'onglet : voir ouvrirOngletApercu().
  const fen = ouvrirOngletApercu();

  try {
    const datePaie = getDatePaie();
    // Plafond de la Sécurité sociale du mois, pour le pied du bulletin. Son
    // absence n'empêche pas l'impression : la case reste vide.
    const pmss = await api('plafond_ss', { datePaie }).catch(() => null);
    // Code de conformité en annexe (web). Son échec n'empêche pas le PDF.
    const conformite = _CF_WEB ? await cfSceller().catch(() => null) : null;
    const doc = composerBulletinPdf(b, {
      datePaie,
      pas:             _pas(b),
      identite:        bpIdentite(),
      remBase:         _remBase,
      // Primes : le libellé de leur nature (lot D), imprimé tel quel.
      remLignes:       _remLines.map(l => _estPrime(l.type) ? { ...l, libelle: _libellePrime(l.type) } : l),
      // L'ETP vient du bulletin, pas du formulaire : c'est celui avec lequel le
      // calcul a tourné, et le formulaire a pu bouger depuis.
      etp:             b.salarie?.etp ?? _bpChampDuree('etp', 100),
      heuresMois:      _bpChampDuree('h-mois', 151.67),
      pmss,
      // Paramètres figés au dernier calcul : ceux avec lesquels le bulletin a tourné.
      anciennete:      _params.anciennete,
      ccn:             _idcc16Active() ? 'Transports routiers et activités auxiliaires du transport (IDCC 0016)' : '',
      versionLogiciel: pkg.version,
      conformite:      conformite && { code: cfGroupes(conformite.code), produitLe: conformite.produit_le, version: conformite.version },
    });

    const r   = await api('generer_bulletin_pdf', { bulletin: doc });
    const u8  = pdfOctets(r.pdf_base64);
    const nom = nomFichierBulletin(b, datePaie);
    const taille = `${r.pages} page${r.pages > 1 ? 's' : ''}, `
      + `${Math.max(1, Math.round(u8.length / 1024))} Ko — SPÉCIMEN, employeur fictif`;

    if (fen && !fen.closed) {
      afficherApercuPdf(fen, u8, nom);
      _bpEtat(id, `✓ aperçu ouvert dans un nouvel onglet — ${nom}, ${taille}`, 'ok');
    } else {
      _bpEtat(id, `✓ ${nom}, ${taille} — l'onglet d'aperçu n'a pas pu s'ouvrir : `, 'ok');
      lienPdfSecours(document.getElementById('bp-etat-' + id), u8, nom);
    }
  } catch (e) {
    fen?.close();
    _bpEtat(id, 'échec de la génération : ' + errToStr(e), 'err');
  } finally {
    if (btn) { btn.disabled = false; btn.textContent = libelle; }
  }
};

// ─── Accordéon mobile ───────────────────────────────────────────────────────
// panel : 'why' (explication + loi) | 'how' (formule de calcul)
window.mobToggle = function(id, panel) {
  const wrap = document.getElementById('mob-expand-' + id);
  if (!wrap) return;
  const ALL_PANELS = ['why', 'how', 'sal', 'pat'];
  const isOpen = wrap.style.display !== 'none';
  const cur    = wrap.dataset.panel;
  const show = p => {
    const el = document.getElementById(`mob-expand-${id}-${p}`);
    if (el) el.style.display = p === panel ? 'block' : 'none';
  };
  if (!isOpen) {
    wrap.style.display = 'block';
    wrap.dataset.panel = panel;
    ALL_PANELS.forEach(show);
  } else if (cur === panel) {
    wrap.style.display = 'none';
  } else {
    wrap.dataset.panel = panel;
    ALL_PANELS.forEach(show);
  }
};

function buildMobCotRow(c, id, montantHtml, valCls, type, idx = 0) {
  const formulaHtml = c.code === 'REDUCTION_FILLON'
    ? `<pre class="fm-fillon">${esc(c.explication)}</pre>`
    : `<div class="fm-type-${type}">${buildFormulaContent(c, type)}</div>`;
  const whyHtml = `
    ${_enClairHtml(c, 'mob-exp-clair')}
    <div class="mob-exp-txt">${esc(c.explication)}</div>
    ${buildHistoire(c, 'mob-histoire')}
    ${c.loi_ref ? `<div class="mob-exp-loi">§ ${esc(c.loi_ref)}</div>` : ''}`;
  const stripeCls = `mob-stripe-${type}-${idx % 2 === 0 ? 'a' : 'b'}`;
  return `
    <div class="${stripeCls}">
      <div class="mob-row">
        <span class="mob-lbl mob-cot-lbl"
              title="Explication et référence légale"
              onclick="mobToggle('${id}','why')">${esc(c.libelle)}</span>
        <span class="mob-val ${valCls} mob-cot-amt"
              title="Formule de calcul"
              onclick="mobToggle('${id}','how')">${montantHtml}</span>
      </div>
      <div class="mob-expand" id="mob-expand-${id}" style="display:none">
        <div id="mob-expand-${id}-why">${whyHtml}</div>
        <div id="mob-expand-${id}-how" style="display:none">${formulaHtml}</div>
      </div>
    </div>`;
}

// ═════════════════════════════════════════════════════════════════════════════
// RENDU VUE MOBILE
// ═════════════════════════════════════════════════════════════════════════════
function renderMobile(b) {
  const el  = document.getElementById("res-mobile");
  const nom = document.getElementById("m-nom")?.value || document.getElementById("d-nom")?.value || "";
  const prn = document.getElementById("m-prenom")?.value || document.getElementById("d-prenom")?.value || "";
  const cots = b.cotisations;
  ['cot_sal', 'cot_pat', 'net_imposable', 'net', 'super_brut', 'net_social'].forEach(w => {
    _fmStore['TOT_' + w.toUpperCase()] = { type: 'total', which: w };
  });

  const skipPas  = _estEtranger(b);
  const isItalieMob = b.salarie?.pays === 'italia';
  const totalSal  = cots.reduce((s, c) => s + parseFloat(c.montant_sal), 0);
  const totalPat  = cots.reduce((s, c) => s + parseFloat(c.montant_pat), 0);
  const pas       = _pas(b);
  // IJSS NETTES réintégrées au net à payer (subrogation : CSG/CRDS précomptées
  // par la CPAM) — déjà incluses dans net_a_payer côté backend ; informatif.
  const ijssNet   = b.absence && parseFloat(b.absence.ijss_net) > 0 ? parseFloat(b.absence.ijss_net) : 0;
  if (ijssNet > 0) _fmStore['ABS_IJSS_REINT'] = { type: 'absence', which: 'reintegration', a: b.absence };
  const netPayer  = parseFloat(b.net_a_payer) - pas.total - _apresImpot(b);
  const superBrut = parseFloat(b.brut) + totalPat + _fraisTotal(b) + _titresPatronal(b);

  // IS suisse — extrait pour l'afficher en accordéon dédié (comme PAS pour la France)
  const isChCot  = b.salarie?.pays === 'suisse' ? cots.find(c => c.code === 'CH_IS') : null;
  const isChAmt  = isChCot ? parseFloat(isChCot.montant_sal) : 0;
  const isChTaux = isChCot ? parseFloat(isChCot.taux_sal) : 0;

  // IRPEF italienne — extraite pour accordéon dédié
  const itIrpefCotMob = isItalieMob ? cots.find(c => c.code === 'IT_IRPEF') : null;
  const itIrpefAmtMob = itIrpefCotMob ? parseFloat(itIrpefCotMob.montant_sal) : 0;
  const itIrpefTauxMob = itIrpefCotMob ? parseFloat(itIrpefCotMob.taux_sal) : 0;
  const itBonusCotMob = isItalieMob ? cots.find(c => c.code === 'IT_BONUS_CUNEO') : null;
  const itBonusAmtMob = itBonusCotMob ? parseFloat(itBonusCotMob.montant_sal) : 0;

  const totalSalSansIS = totalSal - isChAmt - itIrpefAmtMob - itBonusAmtMob;

  // CH_IS, IT_IRPEF, IT_BONUS_CUNEO retirés de la liste — affichés séparément
  const cotAllMob    = _csgEnFin(b, cots.filter(c => !["Allègement", "Aide à l'emploi", "Heures supplémentaires"].includes(c.categorie) && c.code !== 'CH_IS'
    && c.code !== 'IT_IRPEF' && c.code !== 'IT_BONUS_CUNEO' &&
    (parseFloat(c.montant_sal) > 0 || c.taux_sal !== "0" || parseFloat(c.montant_pat) > 0)));
  const cotAllegMob  = cots.filter(c => ["Allègement", "Aide à l'emploi", "Heures supplémentaires"].includes(c.categorie));
  const totalPatBrutMob = cotAllMob.reduce((s, c) => s + parseFloat(c.montant_pat), 0);
  // Total salarial des seules lignes affichées (la réduction HS est en allègements).
  const totalSalCotMob  = cotAllMob.reduce((s, c) => s + parseFloat(c.montant_sal), 0);
  const totalAlleg      = cotAllegMob.reduce((s, c) => s + parseFloat(c.montant_pat), 0); // négatif
  const totalAllegSalMob = cotAllegMob.reduce((s, c) => s + parseFloat(c.montant_sal), 0); // négatif

  const ligneMob = (c, i) => {
    const hasSal   = parseFloat(c.montant_sal) > 0;
    const hasPat   = parseFloat(c.montant_pat) > 0;
    const expandId = `${c.code}_u`;
    const isFillon = c.code === 'REDUCTION_FILLON';
    const salFormula = hasSal
      ? (isFillon ? `<pre class="fm-fillon">${esc(c.explication)}</pre>` : `<div class="fm-type-sal">${buildFormulaContent(c, 'sal')}</div>`)
      : '';
    const patFormula = hasPat
      ? (isFillon ? `<pre class="fm-fillon">${esc(c.explication)}</pre>` : `<div class="fm-type-pat">${buildFormulaContent(c, 'pat')}</div>`)
      : '';
    const whyHtml = `
      ${_enClairHtml(c, 'mob-exp-clair')}
      <div class="mob-exp-txt">${esc(c.explication)}</div>
      ${buildHistoire(c, 'mob-histoire')}
      ${c.loi_ref ? `<div class="mob-exp-loi">§ ${esc(c.loi_ref)}</div>` : ''}`;
    const stripeCls = `mob-stripe-sal-${i % 2 === 0 ? 'a' : 'b'}`;
    const amtsSal = hasSal
      ? `<span class="mob-val mob-cot-amt" style="color:var(${_estCsg(c) ? '--pink' : '--sal'})" onclick="mobToggle('${expandId}','sal')">− ${fmt(c.montant_sal)}</span>`
      : '<span class="mob-val">&nbsp;</span>'; // vide, mais garde sa ligne
    const amtsPat = hasPat
      ? `<span class="mob-val c-orange mob-cot-amt" onclick="mobToggle('${expandId}','pat')">− ${fmt(c.montant_pat)}</span>`
      : '<span class="mob-val">&nbsp;</span>';
    return `
      <div class="${stripeCls}">
        <div class="mob-row">
          <span class="mob-lbl mob-cot-lbl" onclick="mobToggle('${expandId}','why')">${esc(c.libelle)}${_badgeEvolution(b, c)}</span>
          <span style="display:flex;flex-direction:column;align-items:flex-end;gap:0.1rem">${amtsSal}${amtsPat}</span>
        </div>
        <div class="mob-expand" id="mob-expand-${expandId}" style="display:none">
          <div id="mob-expand-${expandId}-why">${whyHtml}</div>
          ${salFormula ? `<div id="mob-expand-${expandId}-sal" style="display:none">${salFormula}</div>` : ''}
          ${patFormula ? `<div id="mob-expand-${expandId}-pat" style="display:none">${patFormula}</div>` : ''}
        </div>
      </div>`;
  };
  // Vue « comme sur mon bulletin » : un en-tête par risque, ses lignes repliées.
  const cotLines = (_vueCotDispo(b) && _vueCot === 'bulletin')
    ? regrouperCotisations(cotAllMob, getDatePaie(), b.salarie?.pays).map(g => {
        const sal = g.lignes.reduce((t, c) => t + parseFloat(c.montant_sal), 0);
        const pat = g.lignes.reduce((t, c) => t + parseFloat(c.montant_pat), 0);
        const titre = g.autres ? 'Autres cotisations et contributions' : g.titre;
        const clair = GROUPE_EN_CLAIR[g.titre] || '';
        return `<div class="mob-grp-tete" onclick="mobToggleGroupe('${g.cle}', this)">
            <div class="mob-row">
              <span class="mob-lbl"><span class="rot-arrow">▶</span> <strong>${esc(titre)}</strong></span>
              <span style="display:flex;flex-direction:column;align-items:flex-end;gap:0.1rem">
                <span class="mob-val" style="color:var(--sal)">${estZero(sal) ? '&nbsp;' : `− ${fmt(sal)}`}</span>
                <span class="mob-val c-orange">${estZero(pat) ? '&nbsp;' : `− ${fmt(pat)}`}</span>
              </span>
            </div>
            ${clair ? `<div class="mob-grp-clair">${esc(clair)}</div>` : ''}
          </div>
          <div class="mob-grp-lignes" id="mob-grp-${g.cle}" style="display:none">${g.lignes.map(ligneMob).join('')}</div>`;
      }).join('')
    : cotAllMob.map(ligneMob).join('');

  const cotAllegLines = cotAllegMob
    .map((c, i) => {
      // Réduction salariale (HS) = crédit côté salarié (+) ; autres = économie patronale (−).
      const isSalSide = Math.abs(parseFloat(c.montant_sal)) > 0;
      const montant = Math.abs(parseFloat(isSalSide ? c.montant_sal : c.montant_pat));
      const mHtml = estZero(montant) ? '' : `${isSalSide ? '+' : '−'} ${fmt(montant)}`;
      const allegCls = c.code === 'REDUCTION_FILLON' ? 'c-eblue' : 'c-alleg'; // Fillon : coût employeur (bleu)
      return buildMobCotRow(c, `${c.code}_alleg`, mHtml, allegCls, isSalSide ? 'sal' : 'alleg', i);
    })
    .join('');

  el.innerHTML = `
    <div class="mob-bulletin">

      <!-- En-tête bulletin -->
      <div class="mob-head">
        <span class="mob-head-title">BULLETIN DE PAYE</span>
        <div style="text-align:right">
          <div class="mob-head-name">${esc(prn)} ${esc(nom).toUpperCase()}</div>
          <div class="mob-head-date">simulation au ${formatDate(getDatePaie())}</div>
        </div>
      </div>
      ${_ccnBanner(b, 'mob-ccn')}
      <div class="veille-baremes" hidden></div>
      ${buildAlertes(b)}

      ${buildDroits(b)}

      <!-- Rémunération -->
      <div id="rem-result-m">${buildRemSectionMobile()}</div>

      <!-- Cotisations unifiées (salariales + patronales sur une ligne) -->
      <div class="mob-row section"><span class="mob-lbl">── COTISATIONS ──</span><span style="display:flex;gap:0.75rem"><span class="mob-badge mob-badge-sal">Sal.</span><span class="mob-badge mob-badge-pat">Pat.</span></span></div>
      ${_vueCotDispo(b) ? `<div class="mob-vc">${_vueCotBascule(b)}</div>` : ''}
      ${cotLines}
      <div class="mob-row subtot">
        <span class="mob-lbl">TOTAL cotisations salariales</span>
        <span class="mob-val c-yellow" style="cursor:pointer" onclick="showFormula('TOT_COT_SAL')">${estZero(totalSalCotMob) ? '' : `− ${fmt(totalSalCotMob)}${buildFormulaStar('TOT_COT_SAL')}`}</span>
      </div>
      <div class="mob-row subtot">
        <span class="mob-lbl">TOTAL charges patronales</span>
        <span class="mob-val c-orange" style="cursor:pointer" onclick="showFormula('TOT_COT_PAT')">${estZero(totalPatBrutMob) ? '' : `− ${fmt(totalPatBrutMob)}${buildFormulaStar('TOT_COT_PAT')}`}</span>
      </div>

      <!-- Impôt à la source suisse — accordéon dédié -->
      ${isChCot ? `<div class="mob-row pas-row" style="cursor:pointer" onclick="togglePasDetail('is-detail-mob')">
        <span class="mob-lbl">Impôt à la source (${(isChTaux * 100).toFixed(1)} %) <span id="is-detail-mob-arrow" class="rot-arrow" style="font-size:0.65em">▶</span></span>
        <span class="mob-val c-purple">− ${fmt(isChAmt)}</span>
      </div>
      <div id="is-detail-mob" style="display:none;padding:0.7rem 1rem 0.6rem">
        <div class="fm-type-sal">${buildFormulaContent(isChCot, 'sal')}</div>
        <div class="mob-exp-txt" style="margin-top:0.5rem">${esc(isChCot.explication)}</div>${buildHistoire(isChCot, 'mob-histoire')}
        ${isChCot.loi_ref ? `<div class="mob-exp-loi">§ ${esc(isChCot.loi_ref)}</div>` : ''}
      </div>` : ''}

      <!-- Montant net social (France / FPT) -->
      ${_netSocialApplicable(b) ? `<div class="mob-row net-row">
        <span class="mob-lbl">MONTANT NET SOCIAL</span>
        <span class="mob-val c-green" style="cursor:pointer" onclick="showFormula('TOT_NET_SOCIAL')">${fmt(montantNetSocial(b))}${buildFormulaStar('TOT_NET_SOCIAL')}</span>
      </div>` : ''}

      <!-- Net imposable (France / FPT) -->
      ${!skipPas ? `<div class="mob-row net-row">
        <span class="mob-lbl">NET IMPOSABLE</span>
        <span class="mob-val c-green" style="cursor:pointer" onclick="showFormula('TOT_NET_IMPOSABLE')">${fmt(b.net_imposable)}${buildFormulaStar('TOT_NET_IMPOSABLE')}</span>
      </div>` : ''}
      ${(b.heures_sup && parseFloat(b.heures_sup.exo_fiscale) > 0) ? `<div class="mob-row" style="opacity:0.85">
        <span class="mob-lbl">dont HS/HC exonérées d'impôt (plafond ${fmt(b.heures_sup.exo_plafond)}/an)</span>
        <span class="mob-val c-green">− ${fmt(b.heures_sup.exo_fiscale)}</span>
      </div>` : ''}

      <!-- PAS (France / FPT) -->
      ${pas.present ? `<div class="mob-row pas-row" style="cursor:pointer" onclick="togglePasDetail('pas-detail-mob')">
        <span class="mob-lbl"><span>Prélèvement à la source</span>${tauxEffOuVide(pas.taux_effectif)} <span id="pas-detail-mob-arrow" class="rot-arrow" style="font-size:0.65em">▶</span></span>
        <span class="mob-val c-purple">${montantOuVide(pas.total, '− ')}</span>
      </div>
      <div id="pas-detail-mob" class="fm-type-pas" style="display:none;padding:0.7rem 1rem 0.6rem">
        ${buildPasFormulaContent(b)}
      </div>` : ''}

      <!-- IRPEF italienne -->
      ${itIrpefCotMob ? `<div class="mob-row pas-row" style="cursor:pointer" onclick="togglePasDetail('irpef-detail-mob')">
        <span class="mob-lbl">IRPEF (${(itIrpefTauxMob * 100).toFixed(1)} % eff.) <span id="irpef-detail-mob-arrow" class="rot-arrow" style="font-size:0.65em">▶</span></span>
        <span class="mob-val c-purple">− ${fmt(itIrpefAmtMob)}</span>
      </div>
      <div id="irpef-detail-mob" style="display:none;padding:0.7rem 1rem 0.6rem">
        <div class="mob-exp-txt">${esc(itIrpefCotMob.explication)}</div>${buildHistoire(itIrpefCotMob, 'mob-histoire')}
        ${itIrpefCotMob.loi_ref ? `<div class="mob-exp-loi">§ ${esc(itIrpefCotMob.loi_ref)}</div>` : ''}
      </div>` : ''}

      <!-- Bonus cuneo fiscale -->
      ${itBonusCotMob ? `<div class="mob-row" style="cursor:pointer" onclick="togglePasDetail('bonus-cuneo-mob')">
        <span class="mob-lbl">Bonus cuneo fiscale <span id="bonus-cuneo-mob-arrow" class="rot-arrow" style="font-size:0.65em">▶</span></span>
        <span class="mob-val c-green">+ ${fmt(Math.abs(itBonusAmtMob))}</span>
      </div>
      <div id="bonus-cuneo-mob" style="display:none;padding:0.7rem 1rem 0.6rem">
        <div class="mob-exp-txt">${esc(itBonusCotMob.explication)}</div>${buildHistoire(itBonusCotMob, 'mob-histoire')}
        ${itBonusCotMob.loi_ref ? `<div class="mob-exp-loi">§ ${esc(itBonusCotMob.loi_ref)}</div>` : ''}
      </div>` : ''}

      <!-- IJSS nettes (subrogation) -->
      ${ijssNet > 0 ? `<div class="mob-row">
        <span class="mob-lbl">IJSS nettes (subrogation)</span>
        <span class="mob-val c-green" style="cursor:pointer" onclick="showFormula('ABS_IJSS_REINT')">+ ${fmt(ijssNet)}${buildFormulaStar('ABS_IJSS_REINT')}</span>
      </div>` : ''}

      <!-- Avantages en nature retenus, frais professionnels (IDCC 0016) versés en net -->
      ${_anRowsMobile(b)}
      ${_fraisRowsMobile(b)}
      ${_apresRowsMobile(b)}

      <!-- Net à payer -->
      <div class="mob-row final-row">
        <span class="mob-lbl">NET À PAYER</span>
        <span class="mob-val c-green" style="cursor:pointer" onclick="showFormula('TOT_NET')">${fmt(netPayer)}${buildFormulaStar('TOT_NET')}</span>
      </div>

      <!-- Allègements & exonérations -->
      ${cotAllegLines.length ? `
      <div class="mob-row section"><span class="mob-lbl">── ALLÈGEMENTS & EXONÉRATIONS ──</span><span></span></div>
      ${cotAllegLines}
      ${totalAllegSalMob < 0 ? `<div class="mob-row subtot">
        <span class="mob-lbl">dont réduction salariale (→ net)</span>
        <span class="mob-val c-alleg">+ ${fmt(Math.abs(totalAllegSalMob))}</span>
      </div>` : ''}
      ${totalAlleg < 0 ? `<div class="mob-row subtot">
        <span class="mob-lbl">TOTAL allègements patronaux</span>
        <span class="mob-val c-eblue">− ${fmt(Math.abs(totalAlleg))}</span>
      </div>` : ''}` : ""}

      <!-- Coût total employeur -->
      <div class="mob-row superbrut">
        <span class="mob-lbl">COÛT TOTAL EMPLOYEUR</span>
        <span class="mob-val c-eblue" style="cursor:pointer" onclick="showFormula('TOT_SUPER_BRUT')">${fmt(superBrut)}${buildFormulaStar('TOT_SUPER_BRUT')}</span>
      </div>

    </div>
    ${buildDsnSection(b, 'm', pas)}`;
}

// ═════════════════════════════════════════════════════════════════════════════
// RENDU GLOBAL (les deux vues)
// ═════════════════════════════════════════════════════════════════════════════
// Détache le bloc de détail « aide au poste » (préfixé par U+0001 côté backend)
// du texte d'explication : `c.explication` redevient propre pour l'affichage,
// et `c.aidePosteDetail` porte les valeurs chiffrées pour le modal de formule.
function extractAidePosteDetail(b) {
  (b.cotisations || []).forEach(c => {
    // L'histoire de la cotisation (anecdotes.rs) ferme l'explication derrière
    // U+0002 : on la détache EN PREMIER, sinon elle se collerait au JSON du
    // détail aide au poste ci-dessous.
    const h = typeof c.explication === "string" ? c.explication.indexOf("\u0002") : -1;
    if (h !== -1) {
      c.anecdote   = c.explication.slice(h + 1);
      c.explication = c.explication.slice(0, h).trim();
    }
    const i = typeof c.explication === "string" ? c.explication.indexOf("\u0001") : -1;
    if (i === -1) return;
    const raw = c.explication.slice(i + 1);
    c.explication = c.explication.slice(0, i).trim();
    let parsed = null;
    try { parsed = JSON.parse(raw); } catch { /* bloc illisible : on l'ignore */ }
    if (!parsed) return;
    if (c.code === 'AIDE_POSTE_EA') c.aidePosteDetail = parsed;
    else c.formulaDetail = parsed; // réduction salariale HS, DFP…
  });
}

// Bloc « histoire » d'une ligne (anecdote détachée par extractAidePosteDetail).
function buildHistoire(c, cls = 'expl-histoire') {
  // Déjà traduite par le back (anecdotes/<lang>.rs) : trad-skip, pas de MyMemory.
  const tag = trStatic('HISTOIRE', _currentLang) || 'HISTOIRE';
  return c.anecdote ? `<div class="${cls} trad-skip"><span class="histoire-tag">${tag}</span> ${esc(c.anecdote)}</div>` : '';
}

// ── Retouches manuelles du bulletin ─────────────────────────────────────────
// L'utilisateur corrige à la volée une base ou un taux, ou ajoute une
// cotisation de son cru. Tout se joue côté front, sur une COPIE du bulletin
// renvoyé par le back : seules la ligne touchée, les totaux, le net, le net
// imposable et le coût employeur bougent. Rien d'autre n'est recalculé
// (réduction générale, CSG, paye inversée, projection annuelle). Les retouches
// sont indexées par code de cotisation et survivent à un nouveau calcul.
//
// Édition d'une case : case « modifier » cochée, puis clic, et second clic
// maintenu 1,5 s sur la base ou un taux.
let _bulletinBack = null;            // bulletin tel que renvoyé par le back
const _perso = { modifs: {}, ajouts: [], seq: 0 };
let _persoEcoute = false;
let _persoCote = 'sal';              // côté de la cotisation ajoutée : 'sal' | 'pat'
let _persoFormOuvert = false;
const PERSO_DELAI_DOUBLE = 400;      // ms entre le 1er clic et le 2e appui
const PERSO_DUREE_APPUI  = 1500;     // ms de maintien du 2e appui
const PERSO_NON_DEDUCTIBLES = ['CSG_NON_DEDUCTIBLE', 'CRDS', 'CSG_CRDS_HS'];

function _poserBulletin(b) {
  _bulletinBack = b;
  lastBulletin = _appliquerPerso(b);
  return lastBulletin;
}

function _persoActif() {
  return Object.keys(_perso.modifs).length > 0 || _perso.ajouts.length > 0;
}

function _appliquerPerso(src) {
  if (!_persoActif()) return src;
  const b = structuredClone(src);
  const r2 = x => (Math.round(x * 100) / 100).toFixed(2);
  for (const a of _perso.ajouts) {
    b.cotisations.push({
      code: a.code, libelle: a.libelle, base: String(a.base),
      taux_sal: a.cote === 'sal' ? String(a.taux) : '0', montant_sal: '0',
      taux_pat: a.cote === 'pat' ? String(a.taux) : '0', montant_pat: '0',
      categorie: 'Ajout manuel',
      explication: `Cotisation ajoutée à la main (${a.cote === 'sal' ? 'salariale' : 'patronale'}) : ` +
        'montant = base × taux. Elle est retenue sur le net (et le net imposable) si elle est salariale, ' +
        'ajoutée au coût employeur si elle est patronale ; aucune autre ligne n\'est recalculée.',
      loi_ref: null,
      perso: 'ajout',
    });
  }
  let dSal = 0, dPat = 0, dImp = 0;
  for (const c of b.cotisations) {
    const m = _perso.modifs[c.code];
    const ajout = c.perso === 'ajout';
    if (!m && !ajout) continue;
    const avantSal = parseFloat(c.montant_sal) || 0;
    const avantPat = parseFloat(c.montant_pat) || 0;
    const avant = { base: c.base, taux_sal: c.taux_sal, taux_pat: c.taux_pat };
    if (m) {
      for (const champ of Object.keys(m)) c[champ] = String(m[champ]);
      c.perso_champs = Object.keys(m);
    }
    const base = parseFloat(c.base) || 0;
    // Un côté n'est recalculé que si sa base ou son taux a bougé : les autres
    // montants du back (plafonds, arrondis) restent intacts.
    const touche = champ => ajout || (m && (champ in m || 'base' in m));
    if (touche('taux_sal')) c.montant_sal = r2(base * (parseFloat(c.taux_sal) || 0));
    if (touche('taux_pat')) c.montant_pat = r2(base * (parseFloat(c.taux_pat) || 0));
    const ds = (parseFloat(c.montant_sal) || 0) - avantSal;
    dSal += ds;
    dPat += (parseFloat(c.montant_pat) || 0) - avantPat;
    if (!PERSO_NON_DEDUCTIBLES.includes(c.code)) dImp += ds;
    if (m && !ajout) {
      const lib = { base: 'base', taux_sal: 'taux salarial', taux_pat: 'taux patronal' };
      const val = (champ, v) => champ === 'base' ? fmt(v) : fmtPct(v);
      const note = '\n✎ Retouché à la main : ' + Object.keys(m)
        .map(champ => `${lib[champ]} ${val(champ, avant[champ])} → ${val(champ, m[champ])}`).join(', ') +
        '. Montant = base × taux ; les autres lignes ne sont pas recalculées.';
      // Avant le détail aide au poste (U+0001) et l'anecdote (U+0002).
      const k = c.explication.search(/[\u0001\u0002]/);
      c.explication = k < 0 ? c.explication + note : c.explication.slice(0, k) + note + c.explication.slice(k);
    }
  }
  b.net_a_payer          = r2(parseFloat(b.net_a_payer) - dSal);
  b.net_imposable        = r2(parseFloat(b.net_imposable) - dImp);
  b.cout_total_employeur = r2(parseFloat(b.cout_total_employeur) + dPat);
  return b;
}

function _persoRendre() {
  if (!_bulletinBack) return;
  lastBulletin = _appliquerPerso(_bulletinBack);
  renderAll(lastBulletin);
}

function _persoCls(c, champ) {
  return c.perso_champs?.includes(champ) ? ' perso-mod' : '';
}

function _persoNombre(s) {
  const n = parseFloat(String(s).replace(/[\s €%]/g, '').replace(',', '.'));
  return Number.isFinite(n) ? n : null;
}

function _persoControles() {
  return `<span class="perso-ctrl">
    <label class="perso-ecoute" title="Clic, puis second clic maintenu 1,5 seconde sur une base ou un taux pour le modifier">
      <input type="checkbox" ${_persoEcoute ? 'checked' : ''} onchange="persoEcoute(this.checked)"> MODIFIER ✎
    </label>
    ${_persoActif() ? '<button class="perso-raz" onclick="persoToutRetirer()">↺ annuler mes retouches</button>' : ''}
  </span>`;
}

function _persoLigneAjout(b) {
  if (!_persoFormOuvert) {
    return `<tr class="perso-plus-row"><td colspan="6">
      <button class="perso-plus" title="Ajouter une cotisation à la simulation" onclick="event.stopPropagation();persoOuvrir(true)">+</button>
    </td></tr>`;
  }
  const sal = _persoCote === 'sal';
  return `<tr class="perso-plus-row perso-form"><td colspan="6" onclick="event.stopPropagation()">
    <button type="button" class="perso-cote ${sal ? 'is-sal' : 'is-pat'}" onclick="persoBasculer()"
      title="Basculer salariale / patronale">${sal ? 'SALARIALE' : 'PATRONALE'} ⇄</button>
    <input id="perso-lib" type="text" placeholder="libellé" maxlength="80">
    <input id="perso-base" type="text" inputmode="decimal" placeholder="base" value="${String(b.brut).replace('.', ',')}" title="Base (€)">
    <input id="perso-taux" type="text" inputmode="decimal" placeholder="taux %" title="Taux (%)">
    <button type="button" class="perso-ok" onclick="persoAjouter()">AJOUTER</button>
    <button type="button" class="perso-retirer" onclick="persoOuvrir(false)" title="Fermer">×</button>
  </td></tr>`;
}

window.persoEcoute = function (on) {
  _persoEcoute = on;
  document.body.classList.toggle('perso-ecoute-on', on);
};
window.persoOuvrir = function (on) {
  _persoFormOuvert = on;
  _persoRendre();
  if (on) document.getElementById('perso-lib')?.focus();
};
window.persoBasculer = function () {
  // Garde la saisie en cours : on ne fait que repeindre le bouton.
  _persoCote = _persoCote === 'sal' ? 'pat' : 'sal';
  const btn = document.querySelector('.perso-cote');
  if (btn) {
    btn.textContent = (_persoCote === 'sal' ? 'SALARIALE' : 'PATRONALE') + ' ⇄';
    btn.classList.toggle('is-sal', _persoCote === 'sal');
    btn.classList.toggle('is-pat', _persoCote === 'pat');
  }
};
window.persoAjouter = function () {
  const champ = id => document.getElementById(id);
  // Le libellé s'affiche tel quel dans le tableau : on retire tout balisage.
  const libelle = (champ('perso-lib')?.value || '').replace(/[<>&"'`]/g, '').trim() || 'Cotisation ajoutée';
  const base = _persoNombre(champ('perso-base')?.value);
  const taux = _persoNombre(champ('perso-taux')?.value);
  let ok = true;
  for (const [id, v] of [['perso-base', base], ['perso-taux', taux]]) {
    champ(id)?.classList.toggle('perso-invalide', v === null);
    if (v === null) ok = false;
  }
  if (!ok) return;
  _perso.ajouts.push({ code: `PERSO_${++_perso.seq}`, libelle, cote: _persoCote, base, taux: taux / 100 });
  _persoFormOuvert = false;
  _persoRendre();
};
window.persoRetirer = function (code) {
  _perso.ajouts = _perso.ajouts.filter(a => a.code !== code);
  delete _perso.modifs[code];
  _persoRendre();
};
window.persoToutRetirer = function () {
  _perso.modifs = {};
  _perso.ajouts = [];
  _persoRendre();
};

function _persoEditer(cell) {
  const [code, champ] = cell.dataset.perso.split('|');
  const c = lastBulletin?.cotisations.find(x => x.code === code);
  if (!c) return;
  const estTaux = champ !== 'base';
  const v = parseFloat(c[champ]) || 0;
  const init = estTaux ? String(+(v * 100).toFixed(4)) : v.toFixed(2);
  cell.innerHTML = `<input class="perso-input" type="text" inputmode="decimal" value="${init.replace('.', ',')}"
    title="${estTaux ? 'Taux en %' : 'Base en €'} — Entrée pour valider, Échap pour annuler">`;
  const inp = cell.querySelector('input');
  inp.focus();
  inp.select();
  let fini = false;
  const finir = valider => {
    if (fini) return;
    fini = true;
    const n = valider ? _persoNombre(inp.value) : null;
    if (n !== null) (_perso.modifs[code] ??= {})[champ] = estTaux ? n / 100 : n;
    _persoRendre();
  };
  inp.addEventListener('keydown', e => {
    if (e.key === 'Enter') finir(true);
    else if (e.key === 'Escape') finir(false);
  });
  inp.addEventListener('blur', () => finir(true));
  inp.addEventListener('click', e => e.stopPropagation());
}

// Geste d'édition : clic, puis second appui maintenu PERSO_DUREE_APPUI ms sur
// la même case. Relâcher trop tôt annule.
{
  const g = { cell: null, finClic: -Infinity, timer: null };
  const annuler = () => {
    if (g.timer) clearTimeout(g.timer);
    g.timer = null;
    g.cell?.classList.remove('perso-appui');
  };
  document.addEventListener('pointerdown', e => {
    if (!_persoEcoute || e.button !== 0) return;
    const cell = e.target.closest('[data-perso]');
    if (!cell || cell.querySelector('input')) { g.cell = null; return; }
    if (g.cell === cell && performance.now() - g.finClic < PERSO_DELAI_DOUBLE) {
      cell.classList.add('perso-appui');
      g.timer = setTimeout(() => {
        g.timer = null;
        cell.classList.remove('perso-appui');
        g.cell = null;
        _persoEditer(cell);
      }, PERSO_DUREE_APPUI);
    } else {
      g.cell = cell;
      g.finClic = -Infinity;
    }
  });
  document.addEventListener('pointerup', e => {
    if (g.timer) { annuler(); g.cell = null; return; }
    if (g.cell && e.target.closest('[data-perso]') === g.cell) g.finClic = performance.now();
  });
  document.addEventListener('pointercancel', () => { annuler(); g.cell = null; });
  // Case « modifier » cochée, cliquer une case éditable ne déplie pas l'explication de la ligne.
  document.addEventListener('click', e => {
    if (_persoEcoute && e.target.closest('[data-perso]') && !e.target.closest('input')) e.stopPropagation();
  }, true);
}

// Bulles de vocabulaire sur le bulletin (français seulement, cf. glossaire.js ;
// pas en mode dactylo, qui réécrit le texte lettre à lettre).
function _glossaireBulletin(...zones) {
  if (_currentLang !== 'fr' || _dactyloMode) return;
  activerGlossaire();
  (zones.length ? zones : ['res-desktop', 'res-mobile'])
    .forEach(id => poserGlossaire(typeof id === 'string' ? document.getElementById(id) : id));
}

function renderAll(b) {
  DEVISE = b.devise || "EUR";
  extractAidePosteDetail(b);
  renderDesktop(b);
  renderMobile(b);
  _jaugeSurveiller();
  _glossaireBulletin();
  _afficherVeille(b);
  if (_dactyloMode) {
    typewriterDesktop(b).then(() => applyDyslexiaColors());
  } else {
    applyDyslexiaColors();
  }
}

// ── Fraîcheur des barèmes ────────────────────────────────────────────────────
// Au-delà des barèmes intégrés, le calcul ne lève aucune erreur : il prolonge
// les dernières valeurs connues. Le back déclare pays par pays jusqu'où ses
// barèmes vont (veille.rs, relevé daté) ; ce bandeau le dit sous l'en-tête du
// résultat. Table statique : une requête par pays et par session suffit.
const _veilleCache = new Map();   // pays → Promise<{ integre_jusqu_a, lacunes, audit_du, derniere_maj }>
let _journalCache = null;         // Promise<MiseAJour[]> — journal de la veille, tous régimes

async function _afficherVeille(b) {
  const pays = b.salarie?.pays;
  if (!pays) return;
  if (!_veilleCache.has(pays)) {
    // Un échec ne doit ni bloquer le bulletin ni rester en cache.
    _veilleCache.set(pays, api('veille_baremes', { pays })
      .catch(e => { _veilleCache.delete(pays); throw e; }));
  }
  // Le journal (même source que la veille du Chakrram) donne l'objet de la
  // dernière modification ; son échec ne prive que de l'objet, pas de la date.
  if (!_journalCache) {
    _journalCache = api('journal_baremes', {})
      .catch(e => { _journalCache = null; console.warn('[journal_baremes] indisponible :', e); return []; });
  }
  let v, journal;
  try { [v, journal] = await Promise.all([_veilleCache.get(pays), _journalCache]); }
  catch (e) { console.warn('[veille_baremes] indisponible :', e); return; }
  if (lastBulletin && lastBulletin !== b) return; // un calcul plus récent a pris la main

  const annee = parseInt(getDatePaie().slice(0, 4), 10);
  // Dernière ÉVOLUTION DE TAUX journalisée par la veille réglementaire
  // (JOURNAL de veille.rs, trié du plus récent au plus ancien, entrées
  // `taux: true`) : l'ajout d'un dispositif ou un relevé « inchangé » n'en est
  // pas une. Un régime sans évolution journalisée le dit, plutôt que de se voir
  // prêter une date qu'il n'a pas.
  const derniere = journal.find(m => m.pays === pays && !m.specificite && m.taux && m.date === v.derniere_maj);
  const releve = v.derniere_maj
    ? `dernière évolution des taux le ${formatDate(v.derniere_maj)}` +
      (derniere ? ` : ${_vbObjet(derniere.objet)}` : '')
    : 'aucune évolution de taux journalisée par la veille';
  // Spécificité cochée (Alsace-Moselle, ESAT) : sa propre date, journalisée à part.
  const specifs = [
    ...(b.salarie?.alsace_moselle ? [['alsace_moselle', VEILLE_SPECIFICITES.alsace_moselle]] : []),
    ...(b.salarie?.esat ? [['esat', VEILLE_SPECIFICITES.esat]] : []),
    ...(b.salarie?.convention_idcc === '0016' ? [['idcc0016', VEILLE_SPECIFICITES.idcc0016]] : []),
  ];
  const releveSpecifs = specifs.map(([cle, lib]) => {
    const m = journal.find(e => e.pays === pays && e.specificite === cle && e.taux);
    return m
      ? ` · ${lib} : taux modifiés le ${formatDate(m.date)} : ${_vbObjet(m.objet)}`
      : ` · ${lib} : aucune évolution de taux journalisée`;
  }).join('');
  const aJour = annee <= v.integre_jusqu_a;
  const html = aJour
    ? `✓ Barèmes ${annee} intégrés <span class="vb-releve">· ${releve}${releveSpecifs}</span>`
    : `<div class="vb-titre">⚠ Barèmes ${annee} incomplets pour ce régime</div>
       <ul>${v.lacunes.map(l => `<li>${esc(l)}</li>`).join('')}</ul>
       <div class="vb-releve">Barèmes intégrés jusqu'en ${v.integre_jusqu_a} · ${releve}${releveSpecifs}</div>`;
  document.querySelectorAll('.veille-baremes').forEach(el => {
    el.classList.toggle('is-lacune', !aJour);
    el.innerHTML = html;
    el.hidden = false;
    // Triangle inutile quand l'objet tient sur la ligne. Un bandeau masqué (vue
    // bureau ↔ mobile) ne se mesure pas : il garde le bouton, par prudence.
    el.querySelectorAll('.vb-objet').forEach(o => {
      if (o.clientWidth > 0 && o.scrollWidth <= o.clientWidth) o.nextElementSibling?.remove();
    });
  });
}

// Objet d'une modification : une ligne tronquée, suivie d'un triangle qui
// déplie l'intitulé complet (▶ tronqué, pivote en ▼ déplié) et le replie.
function _vbObjet(objet) {
  return `<span class="vb-objet" title="${esc(objet)}">${esc(objet)}</span>` +
    `<button type="button" class="vb-plus" onclick="vbDeplier(this)" aria-expanded="false" title="Afficher tout l'intitulé"><span class="vb-tri">▶</span></button>`;
}
window.vbDeplier = function(btn) {
  const ouvert = btn.previousElementSibling?.classList.toggle('vb-ouvert') ?? false;
  btn.classList.toggle('open', ouvert);
  btn.setAttribute('aria-expanded', String(ouvert));
  btn.title = ouvert ? "Replier l'intitulé" : "Afficher tout l'intitulé";
};

// Noms des régimes pour la veille du Chakrram.
// Les clés sont celles de l'enum `Pays` (snake_case) ; un régime sans nom ici
// s'affiche sous sa clé plutôt que de disparaître.
const VEILLE_NOMS = Object.fromEntries(PAYS.map(p => [p.back, p.nom]));
// Spécificités journalisées à part (enum `Specificite` de veille.rs).
const VEILLE_SPECIFICITES = { alsace_moselle: 'Alsace-Moselle', esat: 'ESAT', idcc0016: 'IDCC 0016' };

// ── Le Chakrram — veille réglementaire et législative ────────────────────────
// Données de veille_baremes_tous + journal_baremes, une fiche par régime — année intégrée,
// dernière évolution des taux, lacunes, et son propre journal daté et sourcé,
// spécificités (Alsace-Moselle, ESAT, IDCC 0016) comprises. Régimes en retard
// d'abord, puis à jour ; un champ filtre par nom de pays.
let _chakrramVeilleCharge = false;

async function _chakrramVeille() {
  const el = document.getElementById('chakrram-veille');
  if (!el || _chakrramVeilleCharge) return;
  el.innerHTML = '<div class="ckv-vide">Chargement…</div>';
  let liste, journal = [];
  try { liste = await api('veille_baremes_tous', {}); }
  catch (e) {
    console.warn('[veille_baremes_tous] indisponible :', e);
    el.innerHTML = `<div class="ckv-vide">Veille indisponible. ${esc(e.message || String(e))}</div>`;
    return;
  }
  try { journal = await api('journal_baremes', {}); }
  catch (e) { console.warn('[journal_baremes] indisponible :', e); }
  _chakrramVeilleCharge = true;

  // « À jour » s'entend de l'année du relevé, comme dans tests/fiabilite.rs.
  const audit = liste[0]?.audit_du || '';
  const annee = parseInt(audit.slice(0, 4), 10);
  const ok = v => v.integre_jusqu_a >= annee;
  const nomPays = p => VEILLE_NOMS[p] || p;
  const aJour = liste.filter(ok).sort((a, b) => nomPays(a.pays).localeCompare(nomPays(b.pays), 'fr'));
  const enRetard = liste.filter(v => !ok(v))
    .sort((a, b) => a.integre_jusqu_a - b.integre_jusqu_a);
  const domaine = u => { try { return new URL(u).hostname.replace(/^www\./, ''); } catch { return u; } };

  const entree = m => `<li><span class="vj-date">${formatDate(m.date)}</span>
      ${m.specificite ? `<span class="ckv-tag">${esc(VEILLE_SPECIFICITES[m.specificite] || m.specificite)}</span>` : ''}${m.taux ? '' : '<span class="ckv-tag">info</span>'}${esc(m.objet)}
      <span class="vj-src">${m.sources.map(u => `<a href="${esc(u)}" target="_blank" rel="noopener">${esc(domaine(u))}</a>`).join(' · ')}</span></li>`;

  const fiche = v => {
    const bon = ok(v);
    const entrees = journal.filter(m => m.pays === v.pays);
    return `<div class="ckv-fiche${bon ? '' : ' ko'}" data-nom="${esc(nomPays(v.pays).toLowerCase())}">
      <div class="ckv-tete">
        <span class="ckv-nom">${esc(nomPays(v.pays))}</span>
        <span class="ckv-annee">${bon ? '✓' : '⚠'} intégré jusqu'en ${v.integre_jusqu_a}</span>
      </div>
      <div class="ckv-maj">Dernière évolution des taux : ${v.derniere_maj ? formatDate(v.derniere_maj) : 'aucune journalisée'}</div>
      ${bon ? '' : `<ul class="ckv-lacunes">${v.lacunes.map(l => `<li>${esc(l)}</li>`).join('')}</ul>`}
      ${entrees.length ? `<details>
        <summary>Journal — ${entrees.length} mise${entrees.length > 1 ? 's' : ''} à jour</summary>
        <ul class="veille-journal">${entrees.map(entree).join('')}</ul>
      </details>` : ''}
    </div>`;
  };

  el.innerHTML = `
    <div class="ccn-warn">
      Au-delà de ses barèmes, un calculateur ne lève aucune erreur : il prolonge les
      dernières valeurs connues. Chaque fiche dit la dernière année dont tous les
      barèmes du régime sont intégrés, ce qui manque au-delà, et le journal daté et
      sourcé de ce qui a été intégré. Relevé du ${formatDate(audit)}.
    </div>
    <div class="ckv-resume">
      <div class="ckv-stat"><b>${liste.length}</b>régimes suivis</div>
      <div class="ckv-stat ok"><b>${aJour.length}</b>à jour (${annee})</div>
      <div class="ckv-stat ko"><b>${enRetard.length}</b>à compléter</div>
      <div class="ckv-stat"><b>${journal.length}</b>entrées au journal</div>
    </div>
    <div class="ckv-outils">
      <input type="search" class="ckv-filtre" id="ckv-filtre" placeholder="Filtrer par pays…" aria-label="Filtrer par pays">
    </div>
    ${enRetard.length ? `<div class="ckv-grp">À compléter — du plus ancien au plus récent</div>
    <div class="ckv-grille">${enRetard.map(fiche).join('')}</div>` : ''}
    <div class="ckv-grp">À jour</div>
    <div class="ckv-grille">${aJour.map(fiche).join('')}</div>`;

  document.getElementById('ckv-filtre').addEventListener('input', e => {
    const q = e.target.value.trim().toLowerCase();
    el.querySelectorAll('.ckv-fiche').forEach(f => { f.hidden = !!q && !f.dataset.nom.includes(q); });
  });
}

// ── Affichage d'erreur de saisie (avant l'appel API) ─────────────────────────
// Utilisé pour les validations côté JS — évite d'envoyer des args invalides à
// Rust, ce qui provoque des erreurs opaques de désérialisation dans Tauri.
function showInputError(msg) {
  const errHtml = `<div style="padding:1.5rem;color:var(--red);font-size:0.8rem">⚠ ${esc(msg)}</div>`;
  document.getElementById("res-desktop").innerHTML = errHtml;
  document.getElementById("res-mobile").innerHTML  = errHtml;
}

// ═════════════════════════════════════════════════════════════════════════════
// CALCUL
// ═════════════════════════════════════════════════════════════════════════════
async function calculate(source) {
  _params = _paramsSaisis();
  _appliquerCCN();
  _basculerHeures();
  const isM = source === "mobile";
  const brut         = document.getElementById(isM ? "m-brut"   : "d-brut").value;
  const statut       = _params.statut; // menu Paramètres, soumis à APPLIQUER
  const nom          = document.getElementById(isM ? "m-nom"    : "d-nom").value   || "Dupont";
  const prenom       = document.getElementById(isM ? "m-prenom" : "d-prenom").value || "Marie";
  let date           = document.getElementById(isM ? "m-date"   : "d-date").value  || TODAY;
  const alsaceMoselle  = document.getElementById(isM ? "m-alsace-moselle" : "d-alsace-moselle")?.checked ?? false;
  // Régime coché (table PAYS) ; quelques régimes ont leurs propres options.
  const pays           = _paysCoche(isM ? "m" : "d");
  const isFPT          = pays.id === 'fpt';
  const isSuisse       = pays.id === 'suisse';
  const isBelgique     = pays.id === 'belgique';
  const isAllemagne    = pays.id === 'allemagne';
  const isCanada       = pays.id === 'canada';
  const isEtatsUnis    = pays.id === 'etatsunis';
  const isEmirats      = pays.id === 'emirats';
  const isInde         = pays.id === 'inde';
  const isEA           = document.getElementById(isM ? "m-ea"          : "d-ea")?.checked ?? false;
  const eaTranche      = document.getElementById(isM ? "m-ea-tranche"  : "d-ea-tranche")?.value || "m50";
  const isESAT         = document.getElementById(isM ? "m-esat"        : "d-esat")?.checked ?? false;
  const beRegion       = document.getElementById(isM ? "m-be-region"   : "d-be-region")?.value || "bruxelles";
  const caProvince     = document.getElementById(isM ? "m-ca-province" : "d-ca-province")?.value || "ON";
  const emiratiNational= document.getElementById(isM ? "m-emirati-national" : "d-emirati-national")?.checked ?? false;
  const indeRegime     = document.getElementById(isM ? "m-inde-regime" : "d-inde-regime")?.value || "nouveau";
  const usState        = document.getElementById(isM ? "m-us-state"    : "d-us-state")?.value || "TX";
  const steuerklasse   = document.getElementById(isM ? "m-steuerklasse"    : "d-steuerklasse")?.value || "1";
  const kinderlos      = document.getElementById(isM ? "m-kinderlos"       : "d-kinderlos")?.checked ?? false;
  const kirchenmitglied= document.getElementById(isM ? "m-kirchenmitglied" : "d-kirchenmitglied")?.checked ?? false;
  const deLand         = document.getElementById(isM ? "m-land"            : "d-land")?.value || "NW";
  const assujettiIS    = document.getElementById(isM ? "m-assujetti-is" : "d-assujetti-is")?.checked ?? false;
  const canton         = document.getElementById(isM ? "m-canton"       : "d-canton")?.value || null;
  const tarifIs        = document.getElementById(isM ? "m-tarif-is"     : "d-tarif-is")?.value || null;
  // Paramètres figés en tête de calculate (défauts si APPLIQUER décochée).
  const effectif       = _params.effectif;
  // Ancienneté (années entières 0-100) — conditionne le maintien de salaire maladie.
  const anciennete     = _params.anciennete;
  const remHeures      = getRemHeures();

  // ── Validation côté JS ────────────────────────────────────────────────────
  // Si brut est vide ou non numérique, input[type="number"] retourne "".
  // Envoyer "" à Rust provoque une erreur de désérialisation Tauri muette.
  const brutVal  = parseFloat(brut);
  _remBase = brutVal || 0;
  const totalBrut = getRemTotal();
  if (!brut || isNaN(brutVal) || brutVal <= 0) {
    showInputError(_modeSaisie === 'net'
      ? "Salaire net invalide — saisir un montant positif."
      : "Salaire brut invalide — saisir un montant positif.");
    return;
  }
  // La date est forcée à TODAY si vide, mais on vérifie le format ISO au cas où.
  if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) {
    showInputError(`Date invalide : '${date}' (format attendu : YYYY-MM-DD).`);
    return;
  }
  if (date > DATE_MAX) {
    date = DATE_MAX;
    ["d-date", "m-date"].forEach(id => { const e = document.getElementById(id); if (e) e.value = DATE_MAX; });
  }

  // Sync les deux formulaires
  ["d-brut","m-brut"].forEach(id => { const e = document.getElementById(id); if(e) e.value = brut; });
  ["d-nom","m-nom"].forEach(id => { const e = document.getElementById(id); if(e) e.value = nom; });
  ["d-prenom","m-prenom"].forEach(id => { const e = document.getElementById(id); if(e) e.value = prenom; });
  ["d-date","m-date"].forEach(id => { const e = document.getElementById(id); if(e) e.value = date; });

  const paysEtranger = PAYS_FRANCAIS.includes(pays.id) ? null : pays.back;
  const datePaie = date;

  try {
    // Mémorisé pour pouvoir re-calculer à l'identique au changement de langue
    // (translateApp) sans relire les formulaires.
    _lastCalcReq = {
      salarie: {
        nom, prenom, salaire_brut: totalBrut.toString(), statut,
        etp: _params.etp,
        alsace_moselle: alsaceMoselle,
        pays: paysEtranger ?? (isFPT ? "fonction_publique" : "france"),
        // Entreprise adaptée : France privé uniquement (jamais FPT ni étranger).
        entreprise_adaptee: isEA && !paysEtranger && !isFPT,
        tranche_age_ea: (isEA && !paysEtranger && !isFPT) ? eaTranche : null,
        // ESAT : France privé uniquement, exclusif de l'entreprise adaptée.
        esat: isESAT && !isEA && !paysEtranger && !isFPT,
        // Convention collective (France privé) et indemnités de repas IDCC 0016.
        convention_idcc: (!paysEtranger && !isFPT && _params.ccn) || null,
        // Classement conventionnel : contrôle du minimum de la grille (alertes.rs).
        ...(() => {
          const [ccn_branche, ccn_categorie, ccn_coefficient] =
            (!paysEtranger && !isFPT && _params.ccnClasse) ? _params.ccnClasse.split('|') : [];
          return { ccn_branche: ccn_branche || null, ccn_categorie: ccn_categorie || null,
                   ccn_coefficient: ccn_coefficient || null };
        })(),
        // Taux PAS personnalisé : France et FPT (le back ignore ailleurs).
        taux_pas: paysEtranger ? null : _params.tauxPas,
        taux_at: paysEtranger ? null : _params.tauxAt,
        taux_vm: paysEtranger ? null : _params.tauxVm,
        mutuelle: paysEtranger ? null : _params.mutuelle,
        prevoyance: paysEtranger ? null : _params.prevoyance,
        pas_zone: paysEtranger ? null : _params.pasZone,
        contrat_court: !paysEtranger && _params.contratCourt,
        // Caisse de congés payés (France privé) : indemnité versée par la caisse, RGDU × 100/90.
        caisse_conges: !paysEtranger && !isFPT && !!_params.caisseCp,
        // CDD (France privé) : contribution CPF-CDD ; fin du contrat (menu « + ») : indemnité.
        cdd: (!paysEtranger && !isFPT) ? _params.cdd : null,
        fin_cdd: (!paysEtranger && !isFPT) ? getFinCdd() : null,
        indemnites_repas: (!paysEtranger && !isFPT) ? getIndemnitesRepas() : null,
        // Avantages en nature (France privé) : ajoutés au brut, retenus sur le net.
        avantages_nature: (!paysEtranger && !isFPT) ? getAvantagesNature() : [],
        // Lot I (France privé) : titres-restaurant, transport, saisie, acompte.
        apres_net: (!paysEtranger && !isFPT) ? getApresNet() : null,
        releve_heures: (!paysEtranger && !isFPT) ? getReleveHeures() : null,
        feries_travailles: (!paysEtranger && !isFPT) ? getFeriesTravailles() : [],
        forfait_jours: (!paysEtranger && !isFPT) ? getForfaitJours() : null,
        astreinte: (!paysEtranger && !isFPT) ? getAstreinte() : null,
        amenagement: (!paysEtranger && !isFPT) ? getAmenagement() : null,
        solidarite: (!paysEtranger && !isFPT) ? getSolidarite() : null,
        commission_bareme: (!paysEtranger && !isFPT) ? getCommissionBareme() : null,
        // Heures supplémentaires/complémentaires : France privé uniquement. Le brut
        // de base (salaire_base) sert à dériver le taux horaire côté backend.
        salaire_base: _remBase.toString(),
        // Primes typées (lot D), France privé : le moteur les trie par nature.
        elements: (!paysEtranger && !isFPT) ? getRemElements() : [],
        ...Object.fromEntries(Object.entries(remHeures)
          .map(([champ, h]) => [champ, (!paysEtranger && !isFPT) ? h : 0])),
        effectif,
        assujetti_is: assujettiIS,
        canton:   (isSuisse && assujettiIS && canton)  ? canton  : null,
        tarif_is: (isSuisse && assujettiIS && tarifIs) ? tarifIs : null,
        regione: null,
        contratto_termine: false,
        province: isCanada ? caProvince : null,
        us_state: isEtatsUnis ? usState : null,
        emirati_national: isEmirats ? emiratiNational : null,
        inde_regime: isInde ? indeRegime : null,
        steuerklasse: isAllemagne ? parseInt(steuerklasse, 10) : null,
        kinderlos:    isAllemagne ? kinderlos : null,
        kirchenmitglied: isAllemagne ? kirchenmitglied : null,
        land:         isAllemagne ? deLand : null,
        region_be:    isBelgique ? beRegion : null,
        anciennete,
      },
      datePaie,
      lang: _currentLang,
      absence: getAbsencePayload(),
      // Paye inversée : la saisie devient la cible de net (avant impôt à la
      // source) ; le backend ignore alors salaire_brut et reconstitue le brut.
      ...(_modeSaisie === 'net' ? { netCible: brutVal.toString() } : {}),
    };
    const bulletin = await api("calculer_bulletin", _lastCalcReq);
    _poserBulletin(bulletin);
    // Mode net : la ligne « Salaire de base » (section RÉMUNÉRATION) et l'aperçu
    // de retenue d'absence doivent reposer sur le BRUT RECONSTITUÉ plein, pas
    // sur le net saisi. Le back renvoie ce salaire de base seul (hors primes et
    // heures supp., exclues de l'inversion) dans salarie.salaire_base.
    if (_modeSaisie === 'net') {
      const baseInv = parseFloat(bulletin.salarie?.salaire_base);
      if (baseInv > 0) {
        _remBase = baseInv;
      } else if (bulletin.absence) {
        _remBase = parseFloat(bulletin.absence.brut_mensuel) || 0;
      } else {
        const gainHs = bulletin.heures_sup
          ? (parseFloat(bulletin.heures_sup.gain_hs) || 0) + (parseFloat(bulletin.heures_sup.gain_hc) || 0)
            + (parseFloat(bulletin.heures_sup.gain_hs_struct) || 0)
          : 0;
        _remBase = Math.max(0, (parseFloat(bulletin.brut) || 0) - gainHs);
      }
    }
    renderAll(lastBulletin);
    _afficherBrutReconstitue(bulletin);
    _updateAnnuelBtn();
    _ecrireLien();
  } catch (e) {
    // console.error permet de voir l'objet brut dans DevTools (F12 → Console)
    // même quand l'affichage UI est tronqué.
    console.error("[calculer_bulletin] erreur brute :", e);
    const msg     = errToStr(e);
    const errHtml = `<div style="padding:1.5rem;color:var(--red);font-size:0.8rem">ERREUR : ${esc(msg)}</div>`;
    document.getElementById("res-desktop").innerHTML = errHtml;
    document.getElementById("res-mobile").innerHTML  = errHtml;
  }
}

// ═════════════════════════════════════════════════════════════════════════════
// PARTAGE PAR LIEN
// ═════════════════════════════════════════════════════════════════════════════
// La saisie vit dans le FRAGMENT de l'URL (#pays=…&brut=…) : un navigateur ne
// transmet jamais le fragment au serveur. Partager une simulation ne stocke donc
// rien, nulle part — le lien EST la simulation. Nom et prénom n'y figurent pas :
// on partage un cas de paie, pas une personne.
//
// Le fragment décrit le FORMULAIRE (ids des champs), pas la requête envoyée à
// Rust : il se relit en rejouant les handlers de l'interface, qui restent seuls
// juges de l'exclusion des pays, des sous-menus et de la synchro bureau/mobile.

// Paramètres repris tels quels du formulaire bureau, dans l'ordre de relecture :
// une case à cocher précède les listes qu'elle dévoile (IS → canton, Kirchensteuer → Land).
const LIEN_CHAMPS = ['statut', 'alsace-moselle', 'ea', 'ea-tranche', 'esat', 'ccn', 'ccn-classe', 'be-region',
  'ca-province', 'us-state', 'emirati-national', 'inde-regime', 'steuerklasse',
  'kinderlos', 'kirchenmitglied', 'land', 'assujetti-is', 'canton', 'tarif-is',
  'effectif', 'taux-at', 'taux-vm', 'mut-assiette', 'mut-motif', 'mut-sal', 'mut-pat', 'prev-assiette', 'prev-sal', 'prev-pat', 'prev-sal2', 'prev-pat2', 'anciennete', 'taux-pas', 'pas-zone', 'contrat-court', 'caisse-cp', 'contrat', 'cdd-motif'];
// Le bureau ne sert pas de lien partageable : on renvoie vers le site public.
const LIEN_BASE_BUREAU = 'https://www.payetonbulletin.fr/';
// Types d'éléments de rémunération admis à la relecture (le reste est ignoré).
// Fonction et non constante : HEURE_TYPES est déclaré plus bas dans le module.
const _lienRemTypeValide = t => _estPrime(t) || _estHeure(t) || _estFrais(t) || _estAN(t) || _estApres(t)
  || _estReleve(t) || _estFerie(t) || _estForfait(t) || _estAstreinte(t) || _estAmenagement(t) || _estSolidarite(t) || _estCommissionBareme(t) || _estFinCdd(t);

// Options d'une ligne du menu « + » (semaines d'un relevé, date d'un férié,
// jours d'un forfait…) : « type:montant:clé=valeur;clé=valeur ». Dans une
// valeur, les séparateurs sont échappés (%XX) ; vrai/faux s'écrivent ~t/~f.
// Bornes : 30 options par ligne, 60 caractères par valeur.
const _LIEN_OPT_CLE = /^\w{1,12}$/;
const _lienOptEnc = v => String(v).slice(0, 60).replace(/[%,:;=&#+\s]/g,
  c => '%' + c.charCodeAt(0).toString(16).toUpperCase().padStart(2, '0'));
function _lienOpts(opt) {
  return Object.entries(opt || {})
    .filter(([k, v]) => _LIEN_OPT_CLE.test(k) && v !== '' && v != null && typeof v !== 'object')
    .slice(0, 30)
    .map(([k, v]) => `${k}=${v === true ? '~t' : v === false ? '~f' : _lienOptEnc(v)}`)
    .join(';');
}
function _lienLireOpts(txt) {
  const opt = {};
  for (const paire of (txt || '').split(';').slice(0, 30)) {
    const i = paire.indexOf('=');
    if (i < 1) continue;
    const k = paire.slice(0, i), brut = paire.slice(i + 1);
    if (!_LIEN_OPT_CLE.test(k)) continue;
    if (brut === '~t' || brut === '~f') { opt[k] = brut === '~t'; continue; }
    try { opt[k] = decodeURIComponent(brut).slice(0, 60); } catch { /* valeur abîmée : ignorée */ }
  }
  return opt;
}

// Valeur par défaut d'un champ, lue dans le HTML : seul ce qui s'en écarte part
// dans le lien, pour qu'il reste court et lisible.
function _lienDefaut(el) {
  if (el.type === 'checkbox') return el.defaultChecked;
  if (el.tagName === 'SELECT') {
    return ([...el.options].find(o => o.defaultSelected) || el.options[0])?.value ?? '';
  }
  return el.defaultValue;
}

// Un paramètre resté dans un sous-menu replié (Steuerklasse d'une Allemagne
// décochée…) ne décrit pas la simulation affichée : il ne part pas.
function _lienVisible(el) {
  for (let n = el.parentElement; n && n.id !== 'd-params' && n.id !== 'd-duree'; n = n.parentElement) {
    if (n.style.display === 'none') return false;
  }
  return true;
}

function _lienPaysActif() {
  return TOUS_PAYS.find(p => p !== 'france' && document.getElementById(`d-${p}`)?.checked) || 'france';
}

// Le fragment admet « : » et « , » sans échappement (RFC 3986) : on les garde
// lisibles dans les listes (rem=prime:150,hs25:4), ainsi que « ; » et « = »
// des options de ligne (rem=releve::s0=38h30;s1=40).
const _lienEnc = v => encodeURIComponent(v).replace(/%3A/gi, ':').replace(/%2C/gi, ',')
  .replace(/%3B/gi, ';').replace(/%3D/gi, '=');

function _construireFragment() {
  const p = [];
  const pays = _lienPaysActif();
  if (pays !== 'france') p.push(['pays', pays]);
  p.push(['brut', document.getElementById('d-brut')?.value || '']);
  if (_modeSaisie === 'net') p.push(['mode', 'net']);
  // La date part toujours : sans elle, le lien changerait de sens avec le calendrier.
  p.push(['date', document.getElementById('d-date')?.value || '']);
  LIEN_CHAMPS.forEach(cle => {
    const el = document.getElementById(`d-${cle}`);
    if (!el || !_lienVisible(el)) return;
    const v = el.type === 'checkbox' ? el.checked : el.value;
    if (v === _lienDefaut(el)) return;
    p.push([cle, el.type === 'checkbox' ? '1' : v]);
  });
  const etp = document.getElementById('d-etp')?.value;
  if (etp && parseFloat(etp) !== 100) p.push(['etp', etp]);
  if (document.getElementById('d-apply-brut-chk')?.checked) p.push(['ap', '1']);
  // Une ligne part si elle a un montant ou des options (relevé, férié,
  // forfait jours, astreinte, aménagement n'ont pas de montant).
  const rem = _remLines.map(l => {
    const m = parseFloat(l.amount) > 0 ? String(l.amount) : '';
    const o = _lienOpts(l.opt);
    return m || o ? `${l.type}:${m}${o ? ':' + o : ''}` : null;
  }).filter(Boolean);
  if (rem.length) p.push(['rem', rem.join(',')]);
  if (_absence?.active) {
    const a = _absence;
    p.push(['abs', [a.type, a.dateDebut, a.dateFin, a.methode, a.joursType].join(',')]);
    // Compteurs de congés payés saisis (lot G), même écriture que les options.
    const cp = a.type === 'conge' ? _lienOpts(a.cp) : '';
    if (cp) p.push(['cp', cp]);
  }
  return p.map(([k, v]) => `${k}=${_lienEnc(v)}`).join('&');
}

function _lienComplet() {
  const base = window.__TAURI__ ? LIEN_BASE_BUREAU : location.origin + location.pathname;
  return `${base}#${_construireFragment()}`;
}

// Tient l'adresse du navigateur à jour après chaque calcul réussi (sans entrée
// d'historique : « précédent » ne doit pas rejouer chaque frappe).
function _ecrireLien() {
  try { history.replaceState(null, '', `#${_construireFragment()}`); } catch { /* bureau : sans objet */ }
  ['d-lien', 'm-lien'].forEach(id => { const b = document.getElementById(id); if (b) b.hidden = false; });
}

window.copierLien = async function(btn) {
  const libelle = btn.textContent;
  try {
    await navigator.clipboard.writeText(_lienComplet());
    btn.textContent = '✓ lien copié';
  } catch {
    btn.textContent = '✗ presse-papier refusé';
  }
  setTimeout(() => { btn.textContent = libelle; }, 2000);
};

// Pose une valeur sur le champ bureau puis rejoue son handler : syncParam
// recopie sur le mobile, et les sous-menus s'ouvrent comme au clic.
// Une valeur inconnue ou illisible cède la place à la valeur par défaut.
function _lienPoser(el, valeur) {
  if (el.id === 'd-effectif' && EFFECTIF_TRANCHES[valeur]) valeur = EFFECTIF_TRANCHES[valeur];
  if (el.type === 'checkbox') {
    el.checked = valeur === '1';
  } else if (el.tagName === 'SELECT') {
    el.value = [...el.options].some(o => o.value === valeur) ? valeur : _lienDefaut(el);
  } else {
    el.value = Number.isFinite(parseFloat(valeur)) ? valeur : _lienDefaut(el);
  }
  el.dispatchEvent(new Event('change'));
}

// Relit le fragment et relance le calcul. Tout ce qui est mal formé est ignoré
// champ par champ : un lien abîmé donne une simulation partielle, pas une erreur.
function _restaurerDepuisLien() {
  const h = location.hash.slice(1);
  if (!h.includes('brut=')) return false;
  const q = new URLSearchParams(h);

  const pays = q.get('pays') || 'france';
  if (TOUS_PAYS.includes(pays)) {
    ['d', 'm'].forEach(p => { const el = document.getElementById(`${p}-${pays}`); if (el) el.checked = true; });
    window.onTogglePays(pays, true);
    if (PAYS_EXTRA.includes(pays) && !_paysAllShown) window.togglePaysExtra();
    if (pays !== 'france') {
      ['d', 'm'].forEach(p => {
        if (document.getElementById(`${p}-params`)?.style.display === 'none') window.toggleParams(p);
      });
    }
  }

  const brut = parseFloat(q.get('brut'));
  if (Number.isFinite(brut) && brut > 0) {
    ['d-brut', 'm-brut'].forEach(id => { const e = document.getElementById(id); if (e) e.value = q.get('brut'); });
  }
  if ((q.get('mode') === 'net') !== (_modeSaisie === 'net')) window.toggleBrutNet();
  const date = q.get('date');
  if (/^\d{4}-\d{2}-\d{2}$/.test(date || '') && date >= DATE_MIN) {
    ['d-date', 'm-date'].forEach(id => { const e = document.getElementById(id); if (e) e.value = date; });
  }
  // Le brut du lien est déjà dans la devise de son pays et de sa date : on pose
  // cette devise sans rien convertir (et la conversion lancée par la case pays
  // ci-dessus, devenue périmée, n'écrira rien).
  _majDeviseSaisie({ convertir: false });

  // Un champ absent du lien reprend sa valeur par défaut : collé dans un onglet
  // déjà ouvert, le lien ne doit rien hériter de la simulation précédente.
  // Le brut du lien fait foi : la case ESAT rejouée ne le remplace pas.
  _esatRestauration = true;
  LIEN_CHAMPS.forEach(cle => {
    const el = document.getElementById(`d-${cle}`);
    if (!el) return;
    const defaut = _lienDefaut(el);
    _lienPoser(el, q.has(cle) ? q.get(cle) : (el.type === 'checkbox' ? (defaut ? '1' : '') : defaut));
  });
  // Cases dévoilées par un choix (prévoyance à deux taux, mutuelle dispensée).
  ['prev-assiette', 'mut-assiette'].forEach(k => syncParam(k, document.getElementById(`d-${k}`)?.value || ''));
  _esatRestauration = false;

  // APPLIQUER décochée le temps de poser l'ETP : le brut du lien fait foi, il
  // ne doit pas être reproratisé. Un lien antérieur au drapeau `ap` appliquait
  // toujours ses paramètres : on coche si l'un d'eux y figure.
  const ap = q.has('ap') ? q.get('ap') === '1'
    : ['statut', 'etp', 'effectif', 'anciennete', 'ccn', 'ccn-classe'].some(k => q.has(k));
  ['d', 'm'].forEach(p => { const c = document.getElementById(`${p}-apply-brut-chk`); if (c) c.checked = false; });
  const etp = parseFloat(q.get('etp'));
  document.getElementById('d-etp').value = Number.isFinite(etp) && etp > 0 && etp <= 200 ? etp : 100;
  window.onDureeChange('d', 'etp');
  ['d', 'm'].forEach(p => {
    const c = document.getElementById(`${p}-apply-brut-chk`);
    if (c && !c.disabled) c.checked = ap;
  });
  _etpPrev = parseFloat(document.getElementById('d-etp').value) || 100;

  _remLines = (q.get('rem') || '').split(',').slice(0, 40).map((s, i) => {
    const [type, montant, opts] = s.split(':');
    if (!_lienRemTypeValide(type)) return null;
    const m = parseFloat(montant);
    const opt = _lienLireOpts(opts);
    const aMontant = Number.isFinite(m) && m > 0;
    if (!aMontant && !Object.keys(opt).length) return null;
    const l = { id: `rl-lien-${i}`, type, amount: aMontant ? String(m) : '' };
    if (Object.keys(opt).length) l.opt = opt;
    return l;
  }).filter(Boolean);

  const abs = (q.get('abs') || '').split(',');
  // 6e champ (ancien régime de maintien propre à l'absence) toléré et ignoré :
  // la convention vient désormais du seul menu Paramètres (champ `ccn`).
  if ((abs.length === 5 || abs.length === 6) && abs.every(v => /^[\w-]+$/.test(v))) {
    const [type, dateDebut, dateFin, methode, joursType] = abs;
    _absence = { active: true, type, dateDebut, dateFin, methode, joursType };
    const cp = Object.fromEntries(Object.entries(_lienLireOpts(q.get('cp')))
      .filter(([k, v]) => CP_CHAMPS.includes(k) && typeof v === 'string'));
    if (type === 'conge' && Object.keys(cp).length) _absence.cp = cp;
  } else {
    _absence = null;
  }

  // Les handlers rejoués ont pu programmer un recalcul différé : un seul suffit.
  clearTimeout(_recalcTimer);
  _dernierCalcul = calculate('desktop');
  return true;
}

// Un lien collé dans l'onglet déjà ouvert ne recharge pas la page.
window.addEventListener('hashchange', _restaurerDepuisLien);

// ── Cas types ────────────────────────────────────────────────────────────────
// Situations prêtes à l'emploi, pour montrer (ou se faire montrer) un point
// précis du bulletin en un clic. Chacune est un lien partageable comme un
// autre — date figée pour rester reproductible —, plus éventuellement une
// action une fois le bulletin calculé (ouvrir le comparateur, une vue…).
// Les montants du SMIC sont ceux de la base à la date indiquée.
let _dernierCalcul = null;
const CAS_TYPES = [
  { cle: 'smic', lbl: 'Payé au SMIC, temps plein',
    lien: 'brut=1823.03&date=2026-05-31' },
  { cle: 'median', lbl: 'Salaire courant (3 200 €), non-cadre',
    lien: 'brut=3200&date=2026-05-31' },
  { cle: 'cadre', lbl: 'Cadre au-dessus du plafond (6 000 €)',
    lien: 'brut=6000&date=2026-05-31&statut=cadre&ap=1' },
  { cle: 'partiel', lbl: 'Mi-temps (17 h 30) à 1 000 €',
    lien: 'brut=1000&date=2026-05-31&etp=50&ap=1' },
  { cle: 'hs', lbl: 'Heures supplémentaires (8 h à 25 %)',
    lien: 'brut=2500&date=2026-05-31&rem=hs25:8' },
  { cle: 'maladie', lbl: 'Arrêt maladie de 10 jours (5 ans d\'ancienneté)',
    lien: 'brut=2500&date=2026-05-31&anciennete=5&ap=1&abs=maladie,2026-05-11,2026-05-20,heures,ouvres' },
  { cle: 'pas', lbl: 'Taux de PAS personnalisé (7,4 %)',
    lien: 'brut=3200&date=2026-05-31&taux-pas=7.4&ap=1' },
];

window.casType = async function (cle) {
  const c = CAS_TYPES.find(x => x.cle === cle);
  if (!c) return;
  history.replaceState(null, '', '#' + c.lien);
  _restaurerDepuisLien();
  try { await _dernierCalcul; } catch { return; }
  if (c.apres) await c.apres();
  document.getElementById(document.body.classList.contains('is-mobile') ? 'res-mobile' : 'res-desktop')
    ?.scrollIntoView({ behavior: 'smooth', block: 'start' });
};

function _remplirCasTypes() {
  ['d', 'm'].forEach(p => {
    const sel = document.getElementById(`${p}-cas-type`);
    if (!sel || sel.options.length > 1) return;
    CAS_TYPES.forEach(c => sel.add(new Option(c.lbl, c.cle)));
  });
}

// ═════════════════════════════════════════════════════════════════════════════
// VUE ANNUELLE
// ═════════════════════════════════════════════════════════════════════════════
// ── Simulation annuelle : grille des 12 mois (lot E) ─────────────────────────
// Chaque mois porte son salaire de base, une prime typée (natures du lot D) et
// ses heures supplémentaires. Le moteur enchaîne les bulletins et régularise
// réduction générale et tranches sur les cumuls (calculs/annee.rs).
const ANN_MOIS = ['Janvier', 'Février', 'Mars', 'Avril', 'Mai', 'Juin',
  'Juillet', 'Août', 'Septembre', 'Octobre', 'Novembre', 'Décembre'];
// Natures proposées pour la prime du mois : celles du bulletin, sans les
// coupures. Lu à l'appel : PRIME_TYPES est déclaré plus bas dans le module.
const _annPrimes = () => Object.keys(PRIME_TYPES).filter(k => k !== 'coupure_50');

function _annGrilleInit() {
  const tb = document.getElementById('a-grille');
  if (!tb || tb.children.length) return;
  const brut = document.getElementById('a-brut')?.value || '0';
  const natures = _annPrimes().map(k =>
    `<option value="${k}"${k === 'p_exception' ? ' selected' : ''}>${esc(PRIME_TYPES[k].label)}</option>`).join('');
  tb.innerHTML = ANN_MOIS.map((m, i) => `<tr data-mois="${i}">
      <td>${m}</td>
      <td><input type="number" class="ann-base" min="0" step="50" value="${esc(brut)}" aria-label="Salaire de base ${m}" /></td>
      <td><input type="number" class="ann-prime" min="0" step="50" placeholder="0" aria-label="Prime ${m}" /></td>
      <td><select class="ann-nature" aria-label="Nature de la prime ${m}">${natures}</select></td>
      <td><input type="number" class="ann-h ann-h25" min="0" max="300" step="0.5" placeholder="0" aria-label="Heures supp. 25 % ${m}" /></td>
      <td><input type="number" class="ann-h ann-h50" min="0" max="300" step="0.5" placeholder="0" aria-label="Heures supp. 50 % ${m}" /></td>
    </tr>`).join('');
  // Un salaire de base retouché ne suit plus le brut du formulaire.
  tb.querySelectorAll('.ann-base').forEach(inp => inp.addEventListener('input', () => {
    inp.dataset.modifie = '1';
    _annMarquerHorsContrat();
  }));
  document.getElementById('a-brut')?.addEventListener('input', _annSuivreBrut);
  document.getElementById('a-grille-raz')?.addEventListener('click', _annRaz);
}

function _annSuivreBrut() {
  const brut = document.getElementById('a-brut')?.value || '0';
  document.querySelectorAll('#a-grille .ann-base').forEach(inp => {
    if (!inp.dataset.modifie) inp.value = brut;
  });
  _annMarquerHorsContrat();
}

function _annRaz() {
  document.querySelectorAll('#a-grille .ann-base').forEach(inp => delete inp.dataset.modifie);
  document.querySelectorAll('#a-grille .ann-prime, #a-grille .ann-h').forEach(inp => { inp.value = ''; });
  _annSuivreBrut();
}

function _annMarquerHorsContrat() {
  document.querySelectorAll('#a-grille tr').forEach(tr => {
    const base = parseFloat(tr.querySelector('.ann-base').value) || 0;
    const prime = parseFloat(tr.querySelector('.ann-prime').value) || 0;
    tr.classList.toggle('ann-hc', base + prime <= 0);
  });
}

// Les 12 mois envoyés au moteur (MoisAnnee). Le 13e mois coché s'ajoute en
// décembre, du montant du salaire de base de décembre.
function getAnnMois() {
  _annGrilleInit();
  const treizieme = document.getElementById('a-13e')?.checked;
  return [...document.querySelectorAll('#a-grille tr')].map((tr, i) => {
    const base = Math.max(0, parseFloat(tr.querySelector('.ann-base').value) || 0);
    const prime = Math.max(0, parseFloat(tr.querySelector('.ann-prime').value) || 0);
    const type = tr.querySelector('.ann-nature').value;
    const elements = [];
    if (prime > 0) {
      const t = PRIME_TYPES[type];
      elements.push({ code: t.code, libelle: _libellePrime(type), montant: String(prime), nature: t.nature });
    }
    if (treizieme && i === 11 && base > 0) {
      elements.push({ code: 'TREIZIEME_MOIS', libelle: '13e mois', montant: String(base), nature: 'treizieme' });
    }
    return {
      salaire_base: String(base),
      elements,
      heures_supp_25: Math.max(0, parseFloat(tr.querySelector('.ann-h25').value) || 0),
      heures_supp_50: Math.max(0, parseFloat(tr.querySelector('.ann-h50').value) || 0),
    };
  });
}

// Réduction générale : positive, elle se déduit ; négative (reprise d'une
// réduction trop appliquée), elle s'ajoute aux charges.
function _annReduction(v) {
  const n = parseFloat(v);
  if (Math.abs(n) < 0.005) return `<td class="c-alleg">—</td>`;
  return n > 0
    ? `<td class="c-alleg">− ${fmt(n)}</td>`
    : `<td class="ann-reprise" title="Reprise : la réduction appliquée les mois précédents dépasse celle due sur les cumuls">+ ${fmt(-n)}</td>`;
}

function _annDetail(r, sim, i) {
  const c = r.cumuls;
  const deja = parseFloat(c.reduction) - parseFloat(r.fillon_regularise);
  const dernierPaye = sim.lignes.reduce((d, l, k) => l.hors_contrat ? d : k, -1);
  const regularise = sim.regularisation !== 'annuelle' || i === dernierPaye;
  const rg = regularise
    ? `Réduction générale due sur les cumuls depuis janvier : <b>${fmt(c.reduction)}</b> ;
       déjà appliquée : <b>${fmt(deja.toFixed(2))}</b> ; ce mois : <b>${fmtS(r.fillon_regularise, true)}</b>
       (calcul du mois seul : ${fmt(r.fillon_simple)}).`
    : `Régularisation annuelle : ce mois garde son calcul seul (${fmt(r.fillon_simple)}) ; l'écart sera porté au dernier mois payé.`;
  const regs = r.regularisations || [];
  const tbl = regs.length ? `
    <table class="ann-regul-tbl">
      <thead><tr><th>COTISATION</th><th>ASSIETTE DU MOIS</th><th>ÉCART D'ASSIETTE</th>
        <th>TAUX SAL.</th><th>PART SAL.</th><th>TAUX PAT.</th><th>PART PAT.</th></tr></thead>
      <tbody>${regs.map(g => `<tr>
        <td>${esc(g.libelle)}</td>
        <td>${fmt(g.base_mois)}</td>
        <td>${fmtS(g.base, true)}</td>
        <td>${fmtPct(g.taux_sal)}</td><td>${fmtS(g.montant_sal, true)}</td>
        <td>${fmtPct(g.taux_pat)}</td><td>${fmtS(g.montant_pat, true)}</td>
      </tr>`).join('')}</tbody>
    </table>` : `<div class="ann-cumuls">Aucune assiette plafonnée à régulariser ce mois.</div>`;
  return `<tr class="ann-detail" data-detail="${i}"><td colspan="10">
    <div class="ann-cumuls">
      Cumuls à fin ${r.mois_libelle.toLowerCase()} : brut <b>${fmt(c.brut)}</b> · plafond <b>${fmt(c.plafond)}</b>
      · SMIC de référence <b>${fmt(c.smic_rg)}</b> · tranche 1 <b>${fmt(c.tranche_1)}</b> · tranche 2 <b>${fmt(c.tranche_2)}</b><br>
      ${rg}
    </div>
    ${tbl}
  </td></tr>`;
}

function renderAnnuel(sim, opt = {}) {
  const el   = document.getElementById("res-annuel");
  const rows = sim.lignes;

  // Détecte les changements de SMIC pour les mettre en évidence
  const smics = rows.map(r => r.smic);

  const thead = `
    <thead><tr>
      <th style="text-align:left">MOIS</th>
      <th>SMIC</th>
      <th>BRUT</th>
      <th>RETENUES SAL.</th>
      <th>CHARGES PAT.</th>
      <th>FILLON</th>
      <th title="Différence Fillon régularisé − Fillon mensuel simple">Δ RÉGUL.</th>
      <th title="Régularisation des assiettes plafonnées (tranches) : part salariale / part patronale">TRANCHES</th>
      <th>NET</th>
      <th>COÛT EMPL.</th>
    </tr></thead>`;

  // Tirage unique : un seul (i) parmi toutes les lignes ±0,01
  const _centIdx = rows.reduce((acc, r, i) => {
    if (parseFloat(Math.abs(parseFloat(r.fillon_regularise) - parseFloat(r.fillon_simple)).toFixed(2)) === 0.01) acc.push(i);
    return acc;
  }, []);
  const _centElu = _centIdx.length ? _centIdx[Math.floor(Math.random() * _centIdx.length)] : -1;

  const somme = (regs, k) => (regs || []).reduce((t, g) => t + parseFloat(g[k]), 0);

  const tbody = rows.map((r, i) => {
    if (r.hors_contrat) {
      return `<tr class="ann-hc"><td>${r.mois_libelle}</td><td>${fmt(r.smic)}</td>
        <td colspan="8" style="text-align:left">hors contrat</td></tr>`;
    }
    const smicChange  = i > 0 && r.smic !== smics[i - 1];
    const is13e       = opt.treizieme && r.mois === 12;
    const delta       = parseFloat(r.fillon_regularise) - parseFloat(r.fillon_simple);
    const infoBtn     = i === _centElu ? ` <button class="delta-info-btn" onclick="event.stopPropagation();openCommentFillon()" title="Note JNF">(i)</button>` : '';
    const deltaTxt    = Math.abs(delta) < 0.005
      ? `<span style="color:var(--dim-txt)">—</span>`
      : `<span class="delta-nonzero">${delta > 0 ? "+" : ""}${fmtS(delta.toFixed(2))}</span>${infoBtn}`;
    const regs = r.regularisations || [];
    const tranches = regs.length
      ? `<span class="delta-nonzero ann-tranches">${fmtS(somme(regs, 'montant_sal').toFixed(2), true)} / ${fmtS(somme(regs, 'montant_pat').toFixed(2), true)}</span>`
      : `<span style="color:var(--dim-txt)">—</span>`;
    const rowCls = ["ann-clic", smicChange ? "smic-change" : "", is13e ? "treizieme-mois" : ""].filter(Boolean).join(" ");

    return `<tr class="${rowCls}" data-ligne="${i}" title="Cumuls et régularisations du mois">
      <td>${r.mois_libelle}</td>
      <td>${fmt(r.smic)}</td>
      <td>${fmt(r.brut)}</td>
      <td class="c-sal">− ${fmt(r.total_sal)}</td>
      <td class="c-pat">+ ${fmt(r.total_pat_brut)}</td>
      ${_annReduction(r.fillon_regularise)}
      <td>${deltaTxt}</td>
      <td>${tranches}</td>
      <td class="c-green">${fmt(r.net_a_payer)}</td>
      <td class="c-eblue">${fmt(r.cout_employeur)}</td>
    </tr>${_annDetail(r, sim, i)}`;
  }).join("");

  const tousRegs = rows.flatMap(r => r.regularisations || []);
  const tfoot = `
    <tr class="ann-total">
      <td>TOTAL ${sim.annee}</td>
      <td></td>
      <td>${fmt(sim.total_brut)}</td>
      <td class="c-sal">− ${fmt(sim.total_sal)}</td>
      <td class="c-pat">+ ${fmt(sim.total_pat_brut)}</td>
      ${_annReduction(sim.total_fillon)}
      <td></td>
      <td>${tousRegs.length ? `<span class="ann-tranches">${fmtS(somme(tousRegs, 'montant_sal').toFixed(2), true)} / ${fmtS(somme(tousRegs, 'montant_pat').toFixed(2), true)}</span>` : ''}</td>
      <td class="c-green">${fmt(sim.total_net)}</td>
      <td class="c-eblue">${fmt(sim.total_cout)}</td>
    </tr>`;

  // Récap pédagogique
  const totalPat = parseFloat(sim.total_pat_brut);
  const fillon   = parseFloat(sim.total_fillon);
  const recap = `
    <div style="display:flex;gap:1rem;flex-wrap:wrap;margin-top:0.75rem;font-size:0.72rem">
      <div style="border:1px solid var(--border);padding:0.5rem 0.9rem;background:var(--bg3)">
        <div style="color:var(--muted-txt)">ÉCONOMIE FILLON (annuelle)</div>
        <div style="color:var(--green);font-size:1.1rem;font-weight:bold">− ${fmt(sim.total_fillon)}</div>
      </div>
      <div style="border:1px solid var(--border);padding:0.5rem 0.9rem;background:var(--bg3)">
        <div style="color:var(--muted-txt)">TAUX FILLON MOYEN</div>
        <div style="color:var(--blue);font-size:1.1rem;font-weight:bold">
          ${totalPat > 0 ? ((fillon / parseFloat(sim.total_brut)) * 100).toFixed(2) + " %" : "—"}
        </div>
      </div>
      <div style="border:1px solid var(--border);padding:0.5rem 0.9rem;background:var(--bg3)">
        <div style="color:var(--muted-txt)">COÛT EMPLOYEUR ANNUEL</div>
        <div style="color:var(--electric-blue);font-size:1.1rem;font-weight:bold">${fmt(sim.total_cout)}</div>
      </div>
    </div>`;

  // Revalorisations du SMIC en cours d'année (en jaune dans la colonne SMIC) et
  // leur sort pour la réduction générale : depuis 2025 elle garde le SMIC du
  // 1er janvier, que le back renvoie à part (smic_fillon).
  const hausses = rows.filter((r, i) => i > 0 && r.smic !== smics[i - 1])
    .map(r => `1<sup>er</sup> ${CT_MOIS[r.mois - 1]} : ${fmt(r.smic)}`);
  const fillonGele = rows.every(r => r.smic_fillon === rows[0].smic_fillon)
    && rows.some(r => r.smic !== r.smic_fillon);
  const noteSmic = hausses.length ? `
    <div style="font-size:0.70rem;color:var(--yellow);margin-bottom:0.4rem">
      SMIC mensuel revalorisé en cours d'année — ${hausses.join(' ; ')} (au lieu de ${fmt(rows[0].smic)} en janvier).
      ${fillonGele
        ? `La réduction Fillon n'en tient pas compte : elle reste calculée toute l'année sur le SMIC du 1<sup>er</sup> janvier (${fmt(rows[0].smic_fillon)}).`
        : `La réduction Fillon suit le SMIC revalorisé.`}
    </div>` : '';

  const methode = sim.regularisation === 'annuelle'
    ? `Régularisation annuelle : chaque mois est calculé seul ; l'écart de réduction générale et d'assiettes plafonnées est porté au dernier mois payé.`
    : `Régularisation progressive : chaque mois, la réduction générale et les assiettes plafonnées (tranches) sont recalculées sur les cumuls depuis janvier ; l'écart avec ce qui a déjà été appliqué est porté au mois, en plus ou en moins.`;

  el.innerHTML = `
    <div class="tbl-section-head"><span class="sh-fl">-&gt;</span> SIMULATION ANNUELLE ${sim.annee} <span class="sh-fl">&lt;-</span></div>
    <div style="font-size:0.70rem;color:var(--muted-txt);margin-bottom:0.4rem">
      ${opt.treizieme ? 'Décembre inclut un 13e mois. ' : ''}${methode}
      Cliquer sur un mois pour voir ses cumuls et ses régularisations.
    </div>
    <div style="font-size:0.68rem;color:var(--orange);margin-bottom:0.4rem">
      ⚠ À relire : les textes qui fixent les modalités de régularisation (BOSS, Agirc-Arrco) n'ont pas encore pu être lus ;
      juger la CET sur la rémunération cumulée plutôt que mois par mois est une hypothèse.
    </div>${noteSmic}
    <table class="ann-tbl">
      ${thead}
      <tbody>${tbody}</tbody>
      ${tfoot}
    </table>
    ${recap}`;

  el.querySelectorAll('tr.ann-clic').forEach(tr => tr.addEventListener('click', () => {
    const d = el.querySelector(`tr.ann-detail[data-detail="${tr.dataset.ligne}"]`);
    tr.classList.toggle('ouvert');
    d?.classList.toggle('ouvert');
  }));
}

async function calculerAnnee() {
  const annee  = parseInt(document.getElementById("a-annee").value);
  const brut   = document.getElementById("a-brut").value;
  const statut = document.getElementById("a-statut").value;

  const el = document.getElementById("res-annuel");

  // ── Validation côté JS ────────────────────────────────────────────────────
  // parseInt("") → NaN ; JSON.stringify({annee: NaN}) → {"annee":null}
  // Tauri ne peut pas désérialiser null en i32 → erreur muette.
  if (isNaN(annee) || annee < 1900 || annee > 2100) {
    el.innerHTML = `<div style="padding:1rem;color:var(--red);font-size:0.8rem">⚠ Année invalide.</div>`;
    return;
  }
  const brutVal = parseFloat(brut);
  if (!brut || isNaN(brutVal) || brutVal <= 0) {
    el.innerHTML = `<div style="padding:1rem;color:var(--red);font-size:0.8rem">⚠ Salaire brut invalide — saisir un montant positif.</div>`;
    return;
  }
  const mois = getAnnMois();
  if (!mois.some(m => parseFloat(m.salaire_base) > 0 || m.elements.length)) {
    el.innerHTML = `<div style="padding:1rem;color:var(--red);font-size:0.8rem">⚠ Aucun mois rémunéré dans la grille.</div>`;
    return;
  }
  const treizieme = !!document.getElementById('a-13e')?.checked;

  el.innerHTML = `<div style="color:var(--muted-txt);padding:1rem;font-size:0.78rem">Calcul en cours…</div>`;

  try {
    const sim = await api("simuler_annee", {
      annee,
      salaireBrut: brut.toString(),
      statut,
      etp: parseFloat(document.getElementById('a-etp')?.value ?? '100') || 100,
      effectif: _effectifSaisi(document.getElementById('a-effectif')?.value),
      mois,
      regularisation: document.getElementById('a-regul')?.value || 'progressive',
    });
    renderAnnuel(sim, { treizieme });
  } catch (e) {
    console.error("[simuler_annee] erreur brute :", e);
    el.innerHTML = `<div style="padding:1rem;color:var(--red);font-size:0.8rem">ERREUR : ${esc(errToStr(e))}</div>`;
  }
}

// ── Devise de saisie et conversion au changement de pays ─────────────────────
// Chaque régime calcule dans sa devise : le montant saisi doit donc suivre le
// pays. Le visiteur saisit un salaire une fois, dans la devise du pays coché ;
// en changeant de pays, ce montant D'ORIGINE est reconverti au cours BCE du jour
// (commande `taux_change`, src-tauri/src/change.rs). On reconvertit toujours
// depuis l'origine, jamais depuis la dernière conversion : revenir au pays de
// départ rend exactement le montant saisi, sans dérive d'arrondi.
//
// Devise du formulaire par régime cochable (suffixe des ids d-/m-) ; absent =
// euro. Elle doit coïncider avec la devise que le back pose sur le bulletin.
const DEVISE_SAISIE = Object.fromEntries(PAYS.filter(p => p.devise).map(p => [p.id, p.devise]));

// Bulgarie : lev jusqu'au 31/12/2025, euro dès le 1er janvier 2026
// (bg_bulletin.rs) — la devise suit alors la date de paie.
function _deviseSaisie() {
  const pays = TOUS_PAYS.find(p => document.getElementById(`d-${p}`)?.checked) || 'france';
  if (pays === 'bulgarie') return getDatePaie() < '2026-01-01' ? 'BGN' : 'EUR';
  return DEVISE_SAISIE[pays] || 'EUR';
}
const _symDevise = d => d === 'EUR' ? '€' : d;

let _deviseChamp = 'EUR';   // devise du montant actuellement dans le champ
let _convGen     = 0;       // une conversion périmée (pays rechangé, lien) n'écrit rien
// Origine de chaque montant converti : { ecrit, montant, devise }. `ecrit` est la
// valeur posée par la conversion ; un champ qui ne la porte plus a été ressaisi
// (à la main, par un lien, par l'ESAT…) et sa valeur devient la nouvelle origine.
const _origineChamp = {};

// Cours BCE, gardés six heures par onglet (le back les garde autant).
let _cours = null;
function _coursDuJour() {
  if (!_cours || Date.now() - _cours.t > 6 * 3600e3) {
    const promesse = api('taux_change');
    _cours = { t: Date.now(), promesse };
    promesse.catch(() => { if (_cours?.promesse === promesse) _cours = null; });
  }
  return _cours.promesse;
}

// Les salaires convertis sont arrondis à l'unité : la conversion donne un ordre
// de grandeur, pas un montant au centime près.
function _convertir(montant, de, vers, taux) {
  if (de === vers) return montant;
  return Math.round(montant / taux[de] * taux[vers]);
}

// Note sous le champ : gabarit de textes.js (`cle`) et ses valeurs, gardés pour
// la recomposer dans la langue choisie ensuite (translateApp). `null` l'efface.
let _noteConv = null;
function _noteConversion(cle, vars = {}, erreur = false) {
  _noteConv = cle ? { cle, vars, erreur } : null;
  _rendreNoteConversion();
}
function _rendreNoteConversion() {
  const n = _noteConv;
  ['d-brut-conv', 'm-brut-conv'].forEach(id => {
    const el = document.getElementById(id);
    if (!el) return;
    el.hidden = !n;
    el.classList.toggle('err', !!n?.erreur);
    el.textContent = n ? tx(n.cle, _currentLang, n.vars) : '';
  });
}

// Pose devise et libellés du champ salaire ; reconvertit le montant saisi (et
// les primes en montant) si la devise change. `convertir: false` : le montant
// en place est déjà dans la nouvelle devise (restauration d'un lien).
async function _majDeviseSaisie({ convertir = true } = {}) {
  const vers = _deviseSaisie();
  const sym  = _symDevise(vers);
  _labelsSalaire = { brut: `SALAIRE BRUT (${sym})`, brutM: `BRUT (${sym})` };
  _appliquerLabelSalaire();

  if (!convertir) {
    // Périme aussi une conversion lancée juste avant vers cette même devise.
    _deviseChamp = vers;
    ++_convGen;
    _noteConversion(null);
    return;
  }
  const de = _deviseChamp;
  if (de === vers) return;
  _deviseChamp = vers;
  const gen = ++_convGen;

  // Origines relevées AVANT l'attente : ce qui change pendant l'appel n'est
  // plus le montant qu'on convertit, et n'est pas touché.
  const champs = ['d-brut', 'm-brut'].map(id => {
    const el = document.getElementById(id);
    if (!el) return null;
    const v = el.value, o = _origineChamp[id];
    const origine = o && o.ecrit === v ? o : { montant: parseFloat(v), devise: de };
    return Number.isFinite(origine.montant) ? { el, id, v, origine } : null;
  }).filter(Boolean);
  const lignes = _remLines
    .filter(l => !_estHeure(l.type) && !_estFrais(l.type) && !_estAN(l.type) && !_estApres(l.type) && l.amount)
    .map(l => ({ l, v: l.amount,
      origine: l._origine && l._origine.ecrit === l.amount ? l._origine : { montant: l.amount, devise: de } }));

  let cours;
  try {
    cours = await _coursDuJour();
  } catch (e) {
    console.error('[taux_change]', e);
    if (gen === _convGen) _noteConversion('cv.indispo', { devise: sym }, true);
    return;
  }
  if (gen !== _convGen) return;
  const t = cours.taux;
  const manque = [...champs, ...lignes].map(c => c.origine.devise).concat(vers).find(d => !t[d]);
  if (manque) {
    _noteConversion('cv.manque', { manque, devise: sym }, true);
    return;
  }

  champs.forEach(({ el, id, v, origine }) => {
    if (el.value !== v) return;
    el.value = String(_convertir(origine.montant, origine.devise, vers, t));
    _origineChamp[id] = { ecrit: el.value, montant: origine.montant, devise: origine.devise };
  });
  let lignesConverties = false;
  lignes.forEach(({ l, v, origine }) => {
    if (l.amount !== v || !_remLines.includes(l)) return;
    l.amount = _convertir(origine.montant, origine.devise, vers, t);
    l._origine = { ecrit: l.amount, montant: origine.montant, devise: origine.devise };
    lignesConverties = true;
  });
  if (lignesConverties) _reRenderRemInPlace();

  // Note sous le champ : de quel montant et de quel cours vient la valeur.
  const ref = champs[0]?.origine;
  if (!ref || ref.devise === vers) { _noteConversion(null); return; }
  const montantRef = ref.montant.toLocaleString('fr-FR', { maximumFractionDigits: 2 });
  _noteConversion('cv.note', { montant: montantRef, devise: _symDevise(ref.devise), date: formatDate(cours.date) });
}

// Ressaisir le montant en fait la nouvelle origine : la note ne vaut plus.
// La date bascule la devise de la Bulgarie (lev en 2025, euro en 2026).
document.addEventListener('DOMContentLoaded', () => {
  ['d-brut', 'm-brut'].forEach(id => document.getElementById(id)
    ?.addEventListener('input', () => _noteConversion(null)));
  ['d-date', 'm-date'].forEach(id => document.getElementById(id)
    ?.addEventListener('change', () => _majDeviseSaisie()));
});

// ── Gestion multi-pays (Suisse / Luxembourg / FPT) ───────────────────────────
// Appelé depuis chaque checkbox pays ; gère l'exclusion mutuelle et l'UI commune.
// FPT est France (EUR, date libre, Alsace-Moselle compatible).
// Suisse/Luxembourg sont étrangers (date figée 2026, masque Alsace-Moselle).
window.onTogglePays = function(pays, checked) {
  const PAYS_ETR     = TOUS_PAYS.filter(p => !PAYS_FRANCAIS.includes(p));
  const AUTRES_PAYS  = TOUS_PAYS.filter(p => p !== pays);

  // Si on coche un régime, décocher tous les autres (exclusion mutuelle)
  if (checked) {
    AUTRES_PAYS.forEach(autre => {
      ['d', 'm'].forEach(p => {
        const el = document.getElementById(`${p}-${autre}`);
        if (el && el.checked) { el.checked = false; }
      });
    });
  }

  // France sous-menu (Alsace-Moselle + FPT) : visible quand France OU FPT est coché
  const isFranceEco = document.getElementById('d-france')?.checked || document.getElementById('d-fpt')?.checked;
  ['d', 'm'].forEach(p => {
    const subWrap = document.getElementById(`${p}-france-sub-wrap`);
    if (!subWrap) return;
    subWrap.style.display = isFranceEco ? '' : 'none';
    if (!isFranceEco) {
      const am = document.getElementById(`${p}-alsace-moselle`);
      if (am) am.checked = false;
    }
  });

  // Entreprise adaptée : France privé uniquement (incompatible FPT/étranger).
  // On décoche EA dès que France privé n'est plus le régime actif.
  const isFrancePrive = document.getElementById('d-france')?.checked
    && !document.getElementById('d-fpt')?.checked;
  ['d', 'm'].forEach(p => {
    const ea = document.getElementById(`${p}-ea`);
    if (ea && !isFrancePrive) ea.checked = false;
    const wrap = document.getElementById(`${p}-ea-tranche-wrap`);
    if (wrap) wrap.style.display = (ea && ea.checked) ? '' : 'none';
  });
  // Convention collective (menu Paramètres) : France privé seulement.
  ['d', 'm'].forEach(p => {
    const row = document.getElementById(`${p}-ccn-row`);
    if (row) row.style.display = isFrancePrive ? '' : 'none';
  });
  // Case APPLIQUER (menu Paramètres) : paie française seulement (privé ou FPT).
  // Grisée et décochée sur un autre pays, sinon un changement d'ETP y
  // recalculerait le brut.
  ['d', 'm'].forEach(p => {
    const chk = document.getElementById(`${p}-apply-brut-chk`);
    if (!chk) return;
    chk.disabled = !isFranceEco;
    if (!isFranceEco) chk.checked = false;
    const lbl = chk.closest('.chk-apply-brut');
    if (lbl) {
      lbl.classList.toggle('disabled', !isFranceEco);
      lbl.title = isFranceEco ? '' : 'Réservé à la paie française';
    }
  });
  // Indemnités IDCC 0016 : France privé seulement.
  if (!isFrancePrive) _remLines = _remLines.filter(l => !_estFrais(l.type) && !_estAN(l.type) && !_estApres(l.type) && !_estReleve(l.type) && !_estFerie(l.type) && !_estForfait(l.type) && !_estAstreinte(l.type) && !_estAmenagement(l.type) && !_estSolidarite(l.type) && !_estCommissionBareme(l.type) && !_estFinCdd(l.type));
  // ESAT : même périmètre ; en sortir rend le brut saisi avant.
  if (!isFrancePrive && document.getElementById('d-esat')?.checked) window.onToggleESAT('d', false);
  ['d-date', 'm-date'].forEach(id => {
    const el = document.getElementById(id);
    if (!el) return;
    el.disabled = false;
  });

  const isSuisse      = document.getElementById('d-suisse')?.checked;

  // Affiche/masque le bloc IS Suisse (et réinitialise si on décoche Suisse)
  ['d', 'm'].forEach(p => {
    const isWrap = document.getElementById(`${p}-ch-is-wrap`);
    if (!isWrap) return;
    if (isSuisse) {
      isWrap.style.display = '';
    } else {
      isWrap.style.display = 'none';
      // Réinitialiser les champs IS quand on décoche Suisse
      const cbIS = document.getElementById(`${p}-assujetti-is`);
      if (cbIS) cbIS.checked = false;
      const detail = document.getElementById(`${p}-ch-is-detail`);
      if (detail) detail.style.display = 'none';
    }
  });

  // Canada sous-menu (province + Québec) : visible quand Canada OU Québec est coché
  const isCanadaEco = document.getElementById('d-canada')?.checked || document.getElementById('d-quebec')?.checked;
  ['d', 'm'].forEach(p => {
    const subWrap = document.getElementById(`${p}-ca-sub-wrap`);
    if (subWrap) subWrap.style.display = isCanadaEco ? 'flex' : 'none';
  });

  // Province Canada : visible uniquement quand Canada est coché (pas Québec seul)
  const isCanadaChecked = document.getElementById('d-canada')?.checked;
  ['d', 'm'].forEach(p => {
    const wrap = document.getElementById(`${p}-ca-province-wrap`);
    if (wrap) wrap.style.display = isCanadaChecked ? '' : 'none';
  });

  // Sélecteur d'État américain : visible quand États-Unis est coché
  const isUsChecked = document.getElementById('d-etatsunis')?.checked;
  ['d', 'm'].forEach(p => {
    const wrap = document.getElementById(`${p}-us-state-wrap`);
    if (wrap) wrap.style.display = isUsChecked ? '' : 'none';
  });

  // Option « national émirati » (GPSSA) : visible quand Émirats est coché
  const isEmiratsChecked = document.getElementById('d-emirats')?.checked;
  ['d', 'm'].forEach(p => {
    const wrap = document.getElementById(`${p}-ae-sub-wrap`);
    if (wrap) wrap.style.display = isEmiratsChecked ? '' : 'none';
    if (!isEmiratsChecked) { const cb = document.getElementById(`${p}-emirati-national`); if (cb) cb.checked = false; }
  });

  // Sélecteur de régime d'impôt indien : visible quand Inde est cochée
  const isIndeChecked = document.getElementById('d-inde')?.checked;
  ['d', 'm'].forEach(p => {
    const wrap = document.getElementById(`${p}-in-regime-wrap`);
    if (wrap) wrap.style.display = isIndeChecked ? '' : 'none';
  });

  // Région Belgique : visible quand Belgique est coché
  const isBelgiqueChecked = document.getElementById('d-belgique')?.checked;
  ['d', 'm'].forEach(p => {
    const wrap = document.getElementById(`${p}-be-region-wrap`);
    if (wrap) wrap.style.display = isBelgiqueChecked ? '' : 'none';
  });

  // Affiche/masque le panneau Allemagne (Steuerklasse, Kinderlos, Kirchensteuer)
  const isAllemagneChecked = document.getElementById('d-allemagne')?.checked;
  ['d', 'm'].forEach(p => {
    const wrap = document.getElementById(`${p}-de-wrap`);
    if (!wrap) return;
    wrap.style.display = isAllemagneChecked ? 'flex' : 'none';
    if (!isAllemagneChecked) {
      const cbK = document.getElementById(`${p}-kirchenmitglied`);
      if (cbK) cbK.checked = false;
      const kirche = document.getElementById(`${p}-de-kirche-detail`);
      if (kirche) kirche.style.display = 'none';
    }
  });

  // France cochée par défaut si aucun autre régime actif
  const aucunActif = TOUS_PAYS.filter(p => p !== 'france')
    .every(p => !document.getElementById(`d-${p}`)?.checked);
  ['d', 'm'].forEach(p => {
    const fr = document.getElementById(`${p}-france`);
    if (fr) fr.checked = aucunActif;
  });

  // Devise du régime retenu : libellé du champ, et montant saisi reconverti.
  _majDeviseSaisie();
};

// Entreprise adaptée (aide au poste) : régime France privé.
// Incompatible avec la Fonction publique et tout pays étranger ;
// cumulable avec Alsace-Moselle. Affiche le sélecteur de tranche d'âge.
window.onToggleEA = function(prefix, checked) {
  if (checked) {
    // EA = France privé : décocher FPT et basculer sur France via onTogglePays
    // (qui décoche aussi tout pays étranger et réaffiche le sous-menu France).
    ['d', 'm'].forEach(p => {
      const fpt = document.getElementById(`${p}-fpt`);
      if (fpt) fpt.checked = false;
      const fr = document.getElementById(`${p}-france`);
      if (fr) fr.checked = true;
    });
    window.onTogglePays('france', true);
    // EA et ESAT s'excluent : un travailleur d'ESAT n'est pas salarié d'une EA.
    if (document.getElementById('d-esat')?.checked) window.onToggleESAT('d', false);
    // onTogglePays ne touche pas EA en France privé : on garde la case cochée.
    ['d', 'm'].forEach(p => {
      const ea = document.getElementById(`${p}-ea`);
      if (ea) ea.checked = true;
    });
  }
  // Sélecteur de tranche d'âge visible uniquement quand EA est coché.
  ['d', 'm'].forEach(p => {
    const ea = document.getElementById(`${p}-ea`);
    const wrap = document.getElementById(`${p}-ea-tranche-wrap`);
    if (wrap) wrap.style.display = (ea && ea.checked) ? '' : 'none';
  });
};

// ESAT (établissement ou service d'accompagnement par le travail) : régime France
// privé, exclusif de l'entreprise adaptée. Cocher remplace le brut saisi par la
// rémunération garantie minimale (55,7 % du SMIC × ETP, calculée par le back à
// la date de paie) ; décocher remet ce qui était écrit avant.
let _esatBrutAvant = null;      // { d, m } : brut saisi avant de cocher ESAT
let _esatRestauration = false;  // relecture d'un lien : son brut fait foi

window.onToggleESAT = async function(prefix, checked) {
  ['d', 'm'].forEach(p => {
    const el = document.getElementById(`${p}-esat`);
    if (el) el.checked = checked;
  });
  if (checked) {
    ['d', 'm'].forEach(p => {
      const fpt = document.getElementById(`${p}-fpt`);
      if (fpt) fpt.checked = false;
      const fr = document.getElementById(`${p}-france`);
      if (fr) fr.checked = true;
      const ea = document.getElementById(`${p}-ea`);
      if (ea) ea.checked = false;
    });
    window.onTogglePays('france', true);
    ['d', 'm'].forEach(p => {
      const el = document.getElementById(`${p}-esat`);
      if (el) el.checked = true;
    });
    window.onToggleEA(prefix, false);
    if (_esatRestauration) return;

    // La rémunération garantie est un brut : on quitte la saisie du net.
    if (_modeSaisie === 'net') window.toggleBrutNet();
    if (_esatBrutAvant === null) {
      _esatBrutAvant = {
        d: document.getElementById('d-brut')?.value ?? '',
        m: document.getElementById('m-brut')?.value ?? '',
      };
    }
    try {
      const datePaie = document.getElementById(`${prefix}-date`)?.value || TODAY;
      const etp = _paramsSaisis().etp;
      const min = await api('esat_minimum', { datePaie, etp });
      // Décoché pendant l'appel : ne rien écraser.
      if (!document.getElementById('d-esat')?.checked) return;
      ['d-brut', 'm-brut'].forEach(id => {
        const e = document.getElementById(id);
        if (e) e.value = min;
      });
    } catch (e) {
      console.error('[esat_minimum]', e);
    }
  } else if (_esatBrutAvant !== null) {
    ['d', 'm'].forEach(p => {
      const e = document.getElementById(`${p}-brut`);
      if (e) e.value = _esatBrutAvant[p];
    });
    _esatBrutAvant = null;
  }
  _triggerRecalculate();
};

// Convention collective : l'IDCC 0016 débloque ses indemnités de repas dans le
// « + » et règle le maintien de salaire d'une absence (getAbsencePayload). En
// sortir retire les indemnités saisies. Rien ne bouge au changement du menu :
// la bascule n'est prise en compte qu'au clic sur CALCULER (appel en tête de
// calculate), et seulement si l'état a changé depuis le dernier calcul.
let _idcc16Applique = false;
function _appliquerCCN() {
  const idcc16 = _idcc16Active();
  if (idcc16 === _idcc16Applique) return;
  _idcc16Applique = idcc16;
  if (!idcc16) _remLines = _remLines.filter(l => !_estFrais(l.type));
}

window.toggleDeKircheDetail = function(prefix, checked) {
  const detail = document.getElementById(`${prefix}-de-kirche-detail`);
  if (detail) detail.style.display = checked ? '' : 'none';
  // Sync l'autre formulaire
  const other = prefix === 'd' ? 'm' : 'd';
  const cbOther = document.getElementById(`${other}-kirchenmitglied`);
  if (cbOther) cbOther.checked = checked;
  const detailOther = document.getElementById(`${other}-de-kirche-detail`);
  if (detailOther) detailOther.style.display = checked ? '' : 'none';
};

// ── Paramètres avancés ───────────────────────────────────────────────────────
window.toggleParams = function(prefix) {
  const panel  = document.getElementById(`${prefix}-params`);
  const toggle = document.getElementById(`${prefix}-params-toggle`);
  if (!panel) return;
  const open = panel.style.display !== 'none';
  panel.style.display  = open ? 'none' : 'block';
  toggle.classList.toggle('open', !open);
};

window.toggleDuree = function(prefix) {
  const panel  = document.getElementById(`${prefix}-duree`);
  const toggle = document.getElementById(`${prefix}-duree-toggle`);
  if (!panel) return;
  const open = panel.style.display !== 'none';
  panel.style.display = open ? 'none' : 'block';
  toggle.classList.toggle('open', !open);
};

// Aligne le <select> fraction sur la valeur ETP calculée (ou "" si hors preset).
function _syncEtpSel(prefix, etpVal) {
  const sel = document.getElementById(`${prefix}-etp-sel`);
  if (!sel) return;
  const opt = [...sel.options].find(o => o.value !== '' && Math.abs(Number(o.value) - etpVal) < 0.01);
  sel.value = opt ? opt.value : '';
}

window.onEtpSelChange = function(prefix) {
  const sel = document.getElementById(`${prefix}-etp-sel`);
  const inp = document.getElementById(`${prefix}-etp`);
  if (sel.value !== '') {
    inp.value = sel.value;
    onDureeChange(prefix, 'etp');
  }
};

window.onDureeChange = function(prefix, field) {
  const etpEl  = document.getElementById(`${prefix}-etp`);
  const semEl  = document.getElementById(`${prefix}-h-semaine`);
  const moisEl = document.getElementById(`${prefix}-h-mois`);
  const BASE   = 35;
  const r2     = v => Math.round(v * 100) / 100;

  let etp  = parseFloat(etpEl.value);
  let sem  = parseFloat(semEl.value);
  let mois = parseFloat(moisEl.value);

  if (field === 'etp' && !isNaN(etp)) {
    sem  = r2(etp / 100 * BASE);
    mois = r2(sem * 52 / 12);
    semEl.value  = sem;
    moisEl.value = mois;
    _syncEtpSel(prefix, etp);
  } else if (field === 'semaine' && !isNaN(sem)) {
    etp  = r2(sem / BASE * 100);
    mois = r2(sem * 52 / 12);
    etpEl.value  = etp;
    moisEl.value = mois;
    _syncEtpSel(prefix, etp);
  } else if (field === 'mois' && !isNaN(mois)) {
    sem  = r2(mois * 12 / 52);
    etp  = r2(sem / BASE * 100);
    etpEl.value = etp;
    semEl.value = sem;
    _syncEtpSel(prefix, etp);
  }

  const other = prefix === 'd' ? 'm' : 'd';
  [['etp', etpEl], ['h-semaine', semEl], ['h-mois', moisEl]].forEach(([id, src]) => {
    const dst = document.getElementById(`${other}-${id}`);
    if (dst) dst.value = src.value;
  });
  _syncEtpSel(other, parseFloat(etpEl.value));

  const isChecked = document.getElementById('d-apply-brut-chk')?.checked;
  // Au-delà de 100 %, le salaire de base reste celui de 35 h : le surplus est
  // payé en heures supp. structurelles, pas par proratisation du brut.
  const plaf = v => _francePriveActif() ? Math.min(v, 100) : v;
  if (isChecked && !isNaN(etp) && _etpPrev > 0 && Math.abs(plaf(etp) - plaf(_etpPrev)) > 0.001) {
    const factor = plaf(etp) / plaf(_etpPrev);
    ['d-brut', 'm-brut'].forEach(id => {
      const el = document.getElementById(id);
      if (!el) return;
      const v = parseFloat(el.value);
      if (!isNaN(v) && v > 0) el.value = Math.round(v * factor * 100) / 100;
    });
    _etpPrev = etp;
  }

  // Rien d'autre : l'ETP saisi ne compte qu'au prochain CALCULER (_params).
};

// Les heures supp (temps plein) et complémentaires (temps partiel) sont
// mutuellement exclusives : au calcul, on bascule le type des lignes selon
// l'ETP appliqué (tranche basse ↔ tranche basse, haute ↔ haute).
function _basculerHeures() {
  const isFullTime = _estTempsPlein(_params.etp);
  _remLines.forEach(l => {
    if (!_estHeure(l.type) || l.type.startsWith(isFullTime ? 'hs' : 'hc')) return;
    l.type = HEURE_TYPES[l.type].pendant;
  });
}

window.onApplyBrutChk = function(prefix) {
  const other = prefix === 'd' ? 'm' : 'd';
  const src = document.getElementById(`${prefix}-apply-brut-chk`);
  const dst = document.getElementById(`${other}-apply-brut-chk`);
  if (src && dst) dst.checked = src.checked;
  if (src?.checked) {
    _etpPrev = parseFloat(document.getElementById(`${prefix}-etp`)?.value) || 100;
  }
};

// ── Section Rémunération (état persisté, rendu dans le résultat) ─────────────

let _remLines = []; // [{ id, type, amount }]
let _remBase  = 0;  // salaire de base saisi dans le formulaire

// Types de ligne saisis en HEURES (et non en euros), un type par taux de
// majoration. La tranche est CHOISIE par l'utilisateur : le seuil légal (8 h/sem.
// pour les HS, 1/10 du contrat pour les HC) ne se reconstitue pas sur un mois.
// `champ` = nom du compteur envoyé au backend ; `pendant` = type équivalent de
// l'autre régime, pour la bascule temps plein ↔ temps partiel.
const HEURE_TYPES = {
  hs25: { label: 'Heures supp. 25 %',  maj: 1.25, champ: 'heures_supp_25', pendant: 'hc10' },
  hs50: { label: 'Heures supp. 50 %',  maj: 1.50, champ: 'heures_supp_50', pendant: 'hc25' },
  hc10: { label: 'Heures compl. 10 %', maj: 1.10, champ: 'heures_comp_10', pendant: 'hs25' },
  hc25: { label: 'Heures compl. 25 %', maj: 1.25, champ: 'heures_comp_25', pendant: 'hs50' },
};
const _estHeure = type => Object.hasOwn(HEURE_TYPES, type);

// Lot F — relevé d'heures : une durée par semaine civile payée ce mois-ci
// (« 38h30 », « 38,5 »). Le moteur (calculs/temps_travail.rs) convertit en
// centièmes, découpe +25/+50 % ou +10/+25 % et REMPLACE les heures saisies
// par taux. Les durées vivent dans l'option de la ligne (s0 … s5).
const RELEVE_TYPE = 'releve';
const RELEVE_SEMAINES = 6;
const _estReleve = type => type === RELEVE_TYPE;
// Lot F2 — jour férié travaillé : date, heures, majoration d'accord (%).
// Le moteur (calculs/feries.rs) reconnaît le férié, paie l'indemnité du
// 1er mai (L3133-6) ou la majoration saisie, et pose un élément « FERIE_<date> ».
const FERIE_TYPE = 'ferie';
const _estFerie = type => type === FERIE_TYPE;
function getFeriesTravailles() {
  return _remLines.filter(l => _estFerie(l.type)).map(l => {
    const o = l.opt || {};
    return { date: o.date || '', heures: String(o.heures ?? '').trim(), majoration: String(o.maj ?? '').trim() || null };
  }).filter(f => f.date && f.heures);
}
// Lot F3 — convention de forfait en jours : nombre de jours, jours de repos
// rachetés ce mois, majoration de l'avenant, valeur d'une journée. Le moteur
// (calculs/forfait_jours.rs) écarte heures et relevé (L3121-62) et paie le rachat.
const FORFAIT_TYPE = 'forfait_jours';
const _estForfait = type => type === FORFAIT_TYPE;
function getForfaitJours() {
  const l = _remLines.find(x => _estForfait(x.type));
  if (!l) return null;
  const o = l.opt || {};
  const v = k => String(o[k] ?? '').trim();
  return { jours: v('jours'), rachetes: v('rachetes'), majoration: v('maj') || null, valeur_jour: v('valeur') || null,
           entree: v('entree') || null, sortie: v('sortie') || null };
}
// Lot F4 — astreintes : heures d'astreinte, contrepartie financière (€) ou en
// repos (h), interventions par semaine (i0 … i5). Le moteur
// (calculs/astreintes.rs) verse les interventions au relevé (travail effectif,
// L3121-9) et pose l'indemnité « ASTREINTE ».
const ASTREINTE_TYPE = 'astreinte';
const _estAstreinte = type => type === ASTREINTE_TYPE;
function getAstreinte() {
  const l = _remLines.find(x => _estAstreinte(x.type));
  if (!l) return null;
  const o = l.opt || {};
  const v = k => String(o[k] ?? '').trim();
  return { heures: v('heures'), compensation: v('comp') || null, repos: v('repos') || null,
    interventions: Array.from({ length: RELEVE_SEMAINES }, (_, i) => v('i' + i)) };
}
// Lot F5 — aménagement sur plusieurs semaines (cycle ou annualisation). Le
// moteur (calculs/amenagement.rs) décompte les heures supp. en fin de période
// (L3121-41) et celles au-delà d'une limite hebdomadaire d'accord (L3121-44).
const AMENAGEMENT_TYPE = 'amenagement';
const AMENAGEMENT_SEMAINES = 12;
const _estAmenagement = type => type === AMENAGEMENT_TYPE;
function getAmenagement() {
  const l = _remLines.find(x => _estAmenagement(x.type));
  if (!l) return null;
  const o = l.opt || {};
  const v = k => String(o[k] ?? '').trim();
  const annuel = o.mode === 'annuel';
  return { mode: annuel ? 'annuel' : 'semaines',
    semaines: Array.from({ length: annuel ? RELEVE_SEMAINES : AMENAGEMENT_SEMAINES }, (_, i) => v('w' + i)),
    premiere_semaine_mois: v('premiere') || null, fin_periode: o.fin !== false,
    limite_hebdo: v('limite') || null, total_annuel: v('total') || null,
    limite_annuelle: v('limAn') || null, deja_payees: v('deja') || null };
}
// Lot F7 — journée de solidarité : date, heures faites ce jour, semaine du
// relevé, déjà accomplie ailleurs (L3133-10). Le moteur (calculs/solidarite.rs)
// retire les heures non payées (7 h × quotité, L3133-8) du relevé et de la
// majoration d'un férié, et rend la mention du bulletin.
const SOLIDARITE_TYPE = 'solidarite';
const _estSolidarite = type => type === SOLIDARITE_TYPE;
function getSolidarite() {
  const l = _remLines.find(x => _estSolidarite(x.type));
  if (!l) return null;
  const o = l.opt || {};
  const v = k => String(o[k] ?? '').trim();
  return { date: v('date'), heures: v('heures') || null, semaine: v('semaine') || null, deja_accomplie: o.deja === true };
}
// Lot D — commission à barème progressif : chiffre d'affaires du mois et
// tranches du contrat (borne haute jN, taux tN en %). Le moteur
// (calculs/commission.rs) commissionne chaque part du chiffre à son taux et
// pose l'élément « COMMISSION_BAREME » de nature commission.
const COMMISSION_BAREME_TYPE = 'commission_bareme';
const COMMISSION_TRANCHES = 6;
const _estCommissionBareme = type => type === COMMISSION_BAREME_TYPE;
function getCommissionBareme() {
  const l = _remLines.find(x => _estCommissionBareme(x.type));
  if (!l) return null;
  const o = l.opt || {};
  const v = k => String(o[k] ?? '').trim();
  return { ca: v('ca'), tranches: Array.from({ length: COMMISSION_TRANCHES }, (_, i) => ({ jusqua: v('j' + i), taux: v('t' + i) })) };
}
function getReleveHeures() {
  const l = _remLines.find(x => _estReleve(x.type));
  if (!l) return null;
  const o = l.opt || {};
  const semaines = Array.from({ length: RELEVE_SEMAINES }, (_, i) => String(o['s' + i] ?? '').trim());
  while (semaines.length && !semaines[semaines.length - 1]) semaines.pop();
  return semaines.length ? { semaines } : null;
}

// Primes typées (lot D) : la nature décide, côté moteur (calculs/elements.rs),
// de leur entrée dans l'assiette du SMIC, du taux horaire des heures supp. et
// du dixième des congés payés. `prime` = l'ancienne ligne non typée (liens
// partagés d'avant le lot D, régimes étrangers) ; `coupure_50` = majoration
// conventionnelle, rangée avec les conditions de travail. `bulletin` = libellé
// imprimé quand il diffère de celui du menu.
const PRIME_TYPES = {
  p_rendement:  { label: 'Prime de rendement / productivité', nature: 'rendement',      code: 'PRIME_RENDEMENT' },
  p_commission: { label: 'Commissions',                       nature: 'commission',     code: 'COMMISSIONS' },
  p_anciennete: { label: 'Prime d\'ancienneté',              nature: 'anciennete',     code: 'PRIME_ANCIENNETE' },
  p_assiduite:  { label: 'Prime d\'assiduité',               nature: 'assiduite',      code: 'PRIME_ASSIDUITE' },
  p_conditions: { label: 'Prime de conditions de travail (insalubrité, salissure…)', nature: 'conditions', code: 'PRIME_CONDITIONS', bulletin: 'Prime de conditions de travail' },
  p_13e:        { label: '13e mois / prime de fin d\'année', nature: 'treizieme',      code: 'TREIZIEME_MOIS' },
  p_exception:  { label: 'Prime exceptionnelle',              nature: 'exceptionnelle', code: 'PRIME_EXCEPTIONNELLE' },
  prime:        { label: 'Prime (autre)',                     nature: 'autre',          code: 'PRIME', bulletin: 'Prime' },
  coupure_50:   { label: 'Coupures 50%',                      nature: 'conditions',     code: 'MAJ_COUPURE_50', bulletin: 'Majoration pour coupure (50 %)' },
};
const _estPrime = type => Object.hasOwn(PRIME_TYPES, type);
const _libellePrime = type => PRIME_TYPES[type]?.bulletin || PRIME_TYPES[type]?.label || 'Prime';

// Indemnités de repas de l'IDCC 0016, saisies en NOMBRE. Ce sont des frais
// professionnels : hors brut, versés en net en bas de bulletin (le backend
// porte les montants unitaires datés). `champ` = clé de indemnites_repas.
const FRAIS_TYPES = {
  idcc16_repas_unique:      { label: 'Indemnité repas unique',          champ: 'repas_unique',      code: 'IDCC16_REPAS_UNIQUE' },
  idcc16_repas_unique_nuit: { label: 'Indemnité repas unique de nuit',  champ: 'repas_unique_nuit', code: 'IDCC16_REPAS_UNIQUE_NUIT' },
  idcc16_speciale:          { label: 'Indemnité repas spéciale',        champ: 'speciale',          code: 'IDCC16_INDEMNITE_SPECIALE' },
  idcc16_casse_croute:      { label: 'Indemnité casse-croûte',          champ: 'casse_croute',      code: 'IDCC16_CASSE_CROUTE' },
};
const _estFrais = type => Object.hasOwn(FRAIS_TYPES, type);

// Avantages en nature (arrêté du 25/02/2025) : ajoutés au brut soumis, puis
// retenus sur le net. Le champ montant change de sens selon la nature ;
// `opt` porte le reste de la saisie (participation, cantine, véhicule…).
// Le backend évalue (barèmes datés), le front ne fait que saisir et afficher.
const AN_TYPES = {
  an_repas:    { label: 'Avantage en nature — repas',     nature: 'repas',    unite: 'repas', ph: 'nombre de repas', step: 1 },
  an_logement: { label: 'Avantage en nature — logement',  nature: 'logement', unite: 'pièces', ph: 'pièces principales', step: 1 },
  an_vehicule: { label: 'Avantage en nature — véhicule',  nature: 'vehicule', unite: '€ TTC', ph: 'coût d\'achat TTC', step: 100 },
  an_ntic:     { label: 'Avantage en nature — outils numériques', nature: 'ntic', unite: '€ TTC', ph: 'coût TTC', step: 10 },
  an_autre:    { label: 'Avantage en nature — autre',     nature: 'autre',    unite: '€', ph: 'valeur du mois', step: 5 },
};
const _estAN = type => Object.hasOwn(AN_TYPES, type);

// Lot I — ce qui se règle après le net (France privé). Le montant saisi est
// le nombre de titres, le prix de l'abonnement, le reste dû de la saisie, la
// pension ou l'acompte du mois ; `opt` porte le reste. Le backend calcule tout
// (calculs/apres_net.rs) ; `code` = ligne du bulletin qui en rend compte.
const APRES_TYPES = {
  titres_restaurant:   { label: 'Titres-restaurant',                     ph: 'nombre de titres', unite: 'titres', step: 1,  code: 'TITRES_RESTAURANT' },
  transport_public:    { label: 'Transport en commun (abonnement)',      ph: 'prix mensuel',     unite: '€',      step: 1,  code: 'TRANSPORT_PUBLIC' },
  saisie_salaire:      { label: 'Saisie sur salaire',                    ph: 'reste dû',         unite: '€',      step: 10, code: 'SAISIE_SALAIRE' },
  pension_alimentaire: { label: 'Pension alimentaire (sur salaire)',     ph: 'pension du mois',  unite: '€',      step: 10, code: 'PENSION_ALIMENTAIRE' },
  acompte:             { label: 'Acompte',                               ph: 'montant versé',    unite: '€',      step: 10, code: 'ACOMPTE' },
};
const _estApres = type => Object.hasOwn(APRES_TYPES, type);

// France privé : ni fonction publique ni pays étranger.
function _francePriveActif() {
  return !!document.getElementById('d-france')?.checked && !document.getElementById('d-fpt')?.checked;
}

// ── Paramètres appliqués ─────────────────────────────────────────────────────
// Le menu Paramètres (statut, ETP/heures, ancienneté, effectif, convention) ne pèse sur
// le bulletin qu'à deux conditions : la case APPLIQUER est cochée ET on clique
// sur CALCULER. Case décochée, le calcul retient les valeurs par défaut quelles
// que soient les saisies. Modifier un paramètre ne déclenche rien : calculate()
// fige _params (déclaré en tête de module) à chaque clic, et tout ce qui dépend d'un paramètre
// (bulletin, aperçus de la rémunération, panneau absence) lit cet état figé.
// Ce que le prochain clic sur CALCULER appliquera.
function _paramsSaisis() {
  if (!document.getElementById('d-apply-brut-chk')?.checked) return { ...PARAMS_DEFAUT };
  const val = id => document.getElementById(`d-${id}`)?.value;
  const anc = parseInt(val('anciennete') ?? '1', 10);
  const etp = parseFloat(val('etp')) || 100;
  // Au-delà de 35 h (France privé), le salaire de base reste celui de 35 h et
  // les heures au-delà deviennent des heures supp. structurelles mensualisées.
  const hsStruct = _francePriveActif() ? _hsStructurelles(etp) : null;
  return {
    statut:     val('statut') === 'cadre' ? 'cadre' : 'non_cadre',
    etp:        hsStruct ? 100 : etp,
    hMois:      parseFloat(val('h-mois')) || 151.67,
    effectif:   _effectifSaisi(val('effectif')),
    ccn:        val('ccn') || '',
    // « branche|categorie|coefficient » (table ccn_minima) ; vide = non classé.
    ccnClasse:  val('ccn') === '0016' ? (val('ccn-classe') || '') : '',
    anciennete: isNaN(anc) ? 1 : Math.min(100, Math.max(0, anc)),
    // Taux PAS personnalisé, saisi en % ; vide = grille par défaut (null).
    tauxPas:    _tauxPasSaisi(val('taux-pas')),
    // Taux de l'entreprise, saisis en % ; vide = défaut (AT) ou absent (VM).
    tauxAt:     _tauxEntrepriseSaisi(val('taux-at'), 30),
    tauxVm:     _tauxEntrepriseSaisi(val('taux-vm'), 5),
    mutuelle:   val('mut-assiette') === 'dispense'
      ? { assiette: 'dispense', motif: val('mut-motif') || '' }
      : _contratSaisi(val('mut-assiette'), val('mut-sal'), val('mut-pat')),
    prevoyance: _contratSaisi(val('prev-assiette'), val('prev-sal'), val('prev-pat'), val('prev-sal2'), val('prev-pat2')),
    pasZone:    ['grm', 'gm'].includes(val('pas-zone')) ? val('pas-zone') : 'metropole',
    contratCourt: !!document.getElementById('d-contrat-court')?.checked,
    caisseCp:   !!document.getElementById('d-caisse-cp')?.checked,
    // Contrat à durée déterminée (France privé) : cas de recours ; null = CDI.
    cdd:        val('contrat') === 'cdd' ? { motif: val('cdd-motif') || '' } : null,
    hsStruct,
  };
}

// Effectif saisi → nombre entier de salariés, en chaîne (le back lit aussi les
// anciennes tranches, mais on ne lui envoie plus qu'un nombre). Vide ou absurde :
// la petite entreprise par défaut, sous tous les seuils.
function _effectifSaisi(v) {
  const n = Math.floor(parseFloat(String(v ?? '').replace(',', '.')));
  return Number.isFinite(n) && n >= 1 ? String(Math.min(n, 999999)) : PARAMS_DEFAUT.effectif;
}

// Liens partagés d'avant décembre 2026 : l'effectif y était une tranche.
const EFFECTIF_TRANCHES = { moins20: '10', '20_249': '20', '250p': '250' };

// « 7,4 » ou « 7.4 » → "0.0740" (fraction, chaîne : le back la lit en Decimal).
// Arrondi au millième de point : un float brut enverrait 0.07400000000000001.
// Contrat collectif (mutuelle, prévoyance) : forfait en euros, sinon taux saisi
// en % et envoyé en fraction. Rien de saisi : null.
// « dispense » (mutuelle) : dispense d'adhésion, aucune cotisation. « t1_t2 »
// (prévoyance) : un taux sur la tranche 1, un autre sur la tranche B.
function _contratSaisi(assiette, sal, pat, sal2, pat2) {
  if (!assiette) return null;
  if (assiette === 'dispense') return { assiette };
  const n = v => { const x = parseFloat(String(v ?? '').replace(',', '.')); return Number.isFinite(x) && x >= 0 ? x : 0; };
  const conv = x => assiette === 'forfait' ? x.toFixed(2) : (Math.round(x * 1000) / 100000).toFixed(5);
  const s = n(sal), p = n(pat);
  if (assiette === 't1_t2') {
    const s2 = n(sal2), p2 = n(pat2);
    return s + p + s2 + p2 > 0 ? { assiette, sal: conv(s), pat: conv(p), sal_t2: conv(s2), pat_t2: conv(p2) } : null;
  }
  return s + p > 0 ? { assiette, sal: conv(s), pat: conv(p) } : null;
}

function _tauxEntrepriseSaisi(v, max) {
  const pct = parseFloat(String(v ?? '').replace(',', '.'));
  if (!Number.isFinite(pct) || pct < 0 || pct > max) return null;
  return (Math.round(pct * 1000) / 100000).toFixed(5);
}

function _tauxPasSaisi(v) {
  const pct = parseFloat(String(v ?? '').replace(',', '.'));
  if (!Number.isFinite(pct) || pct < 0 || pct > 100) return null;
  return (Math.round(pct * 1000) / 100000).toFixed(5);
}

// Heures supplémentaires structurelles : horaire collectif ou contractuel
// au-delà de 35 h, payé chaque mois sur une base lissée (heures hebdo au-delà
// de 35 × 52/12). Majoration légale à défaut d'accord (C. trav. L3121-36) :
// +25 % de la 36e à la 43e heure, +50 % dès la 44e. Ce sont des heures supp.
// ordinaires : réduction salariale, déduction patronale et exonération d'impôt
// leur s'appliquent (heures_sup.rs). Null à 35 h ou moins.
function _hsStructurelles(etp) {
  const hebdo = Math.round(35 * etp / 100 * 100) / 100;
  if (!(hebdo > 35)) return null;
  const r2 = v => Math.round(v * 100) / 100;
  const sem25 = Math.min(hebdo - 35, 8);
  const sem50 = Math.max(hebdo - 43, 0);
  return { hebdo, h25: r2(sem25 * 52 / 12), h50: r2(sem50 * 52 / 12) };
}

// IDCC 0016 appliquée : convention figée au dernier calcul ET régime France privé.
function _idcc16Active() {
  return _params.ccn === '0016'
    && !!document.getElementById('d-france')?.checked
    && !document.getElementById('d-fpt')?.checked;
}
const _estTempsPlein = etp => Math.abs(parseFloat(etp) - 100) < 0.01;
const HEURES_TEMPS_PLEIN = 151.67;

function getRemOptions(etp) {
  // France privé : primes typées (lot D). Ailleurs, la nature ne pèse sur
  // aucun calcul : une prime reste une prime.
  const typees = _francePriveActif() && (!lastBulletin || lastBulletin.salarie?.pays === 'france');
  const common = typees
    ? Object.entries(PRIME_TYPES).map(([v, t]) => ({ value: v, label: t.label }))
    : [{ value: 'prime', label: 'Prime' }, { value: 'coupure_50', label: 'Coupures 50%' }];
  // Heures supp (temps plein) / complémentaires (temps partiel) : saisie EN HEURES.
  const heures = _estTempsPlein(etp) ? ['hs25', 'hs50'] : ['hc10', 'hc25'];
  // Indemnités de repas : bulletin français calculé avec l'IDCC 0016 seulement.
  const frais = (_idcc16Active() && (!lastBulletin || lastBulletin.salarie?.pays === 'france'))
    ? Object.entries(FRAIS_TYPES).map(([v, t]) => ({ value: v, label: t.label })) : [];
  const francePrive = _francePriveActif() && (!lastBulletin || lastBulletin.salarie?.pays === 'france');
  const avantages = francePrive
    ? Object.entries(AN_TYPES).map(([v, t]) => ({ value: v, label: t.label })) : [];
  const apres = francePrive
    ? Object.entries(APRES_TYPES).map(([v, t]) => ({ value: v, label: t.label })) : [];
  // Lot F — relevé hebdomadaire : le moteur découpe les heures lui-même.
  const releve = francePrive ? [{ value: RELEVE_TYPE, label: 'Relevé d\'heures (par semaine)' },
    { value: FERIE_TYPE, label: 'Jour férié travaillé' },
    { value: FORFAIT_TYPE, label: 'Forfait jours (convention annuelle)' },
    { value: ASTREINTE_TYPE, label: 'Astreinte' },
    { value: AMENAGEMENT_TYPE, label: 'Aménagement sur plusieurs semaines (cycle, annualisation)' },
    { value: SOLIDARITE_TYPE, label: 'Journée de solidarité' },
    { value: COMMISSION_BAREME_TYPE, label: 'Commission sur chiffre d\'affaires (barème progressif)' },
    { value: FIN_CDD_TYPE, label: 'Fin de CDD (indemnité de fin de contrat)' }] : [];
  return [ ...heures.map(v => ({ value: v, label: HEURE_TYPES[v].label })), ...releve, ...common, ...avantages, ...frais, ...apres ];
}

// Taux horaire dérivé du salaire de base : base / (151,67 × ETP/100), arrondi à
// 4 décimales comme le backend (heures_sup.rs).
function _tauxHoraire(base, etp) {
  const h = HEURES_TEMPS_PLEIN * (parseFloat(etp) / 100);
  return h > 0 ? Math.round(base / h * 1e4) / 1e4 : 0;
}
// Taux horaire affiché à 4 décimales, comme sur un bulletin : à 2 décimales,
// « heures × taux » ne retombe pas sur le montant.
const _fmtTauxH = v => v.toLocaleString('fr-FR', { minimumFractionDigits: 4, maximumFractionDigits: 4 }) + devSym();
// Gain brut majoré (preview live ; le backend reste autoritaire) :
// heures × taux horaire de base × (1 + majoration).
function _gainHeures(type, hours, etp) {
  if (!_estHeure(type)) return 0;
  return (parseFloat(hours) || 0) * _tauxHoraire(_remBase, etp) * HEURE_TYPES[type].maj;
}

function getRemTotal() {
  // Brut de base envoyé au backend = salaire de base + éléments variables EN EUROS
  // (primes, coupures). Les heures supp/compl partent en heures via getRemHeures()
  // et leur majoration est ajoutée au brut côté backend.
  return _remBase + _remLines
    .filter(l => !_estHeure(l.type) && !_estFrais(l.type) && !_estAN(l.type) && !_estApres(l.type))
    .reduce((s, l) => s + (parseFloat(l.amount) || 0), 0);
}

// Primes saisies, au format du moteur (ElementRemuneration) : la nature y
// décide des assiettes (SMIC, taux des heures supp., dixième des congés).
// Elles restent comprises dans salaire_brut (getRemTotal).
function getRemElements() {
  return _remLines
    .filter(l => _estPrime(l.type) && (parseFloat(l.amount) || 0) > 0)
    .map(l => {
      const t = PRIME_TYPES[l.type];
      return { code: t.code, libelle: _libellePrime(l.type), montant: String(parseFloat(l.amount)), nature: t.nature };
    });
}

// Heures supplémentaires/complémentaires saisies, sommées par compteur backend :
// { heures_supp_25, heures_supp_50, heures_comp_10, heures_comp_25 }.
function getRemHeures() {
  const h = Object.fromEntries(Object.values(HEURE_TYPES).map(t => [t.champ, 0]));
  _remLines.forEach(l => {
    if (_estHeure(l.type)) h[HEURE_TYPES[l.type].champ] += parseFloat(l.amount) || 0;
  });
  // Heures supp. structurelles : compteurs à part des heures ponctuelles.
  const st = _params.hsStruct;
  h.heures_struct_25 = st ? st.h25 : 0;
  h.heures_struct_50 = st ? st.h50 : 0;
  return h;
}

// Indemnités de repas IDCC 0016 saisies, en nombre : { repas_unique, … }, ou
// null hors IDCC 0016 / sans saisie.
function getIndemnitesRepas() {
  if (!_idcc16Active()) return null;
  const n = Object.fromEntries(Object.values(FRAIS_TYPES).map(t => [t.champ, 0]));
  let total = 0;
  _remLines.forEach(l => {
    if (!_estFrais(l.type)) return;
    const v = parseFloat(l.amount) || 0;
    n[FRAIS_TYPES[l.type].champ] += v;
    total += v;
  });
  return total > 0 ? n : null;
}

// Avantages en nature saisis, au format du backend (AvantageNatureInput).
function getAvantagesNature() {
  if (!_francePriveActif()) return [];
  return _remLines.filter(l => _estAN(l.type)).map(l => {
    const o = l.opt || {};
    const t = AN_TYPES[l.type];
    const v = parseFloat(l.amount) || 0;
    const reel = t.nature === 'logement' && o.methode === 'reel';
    return {
      nature: t.nature,
      nombre: (t.nature === 'repas' || (t.nature === 'logement' && !reel)) ? v : 0,
      montant: (t.nature === 'autre' || reel) ? v : 0,
      cout: (t.nature === 'vehicule' || t.nature === 'ntic') ? v : 0,
      participation: parseFloat(o.participation) || 0,
      cantine: !!o.cantine,
      methode: t.nature === 'logement' ? (o.methode || 'forfait') : null,
      mode: t.nature === 'vehicule' ? (o.mode || 'achat') : null,
      plus_de_5_ans: !!o.plus5,
      carburant: !!o.carburant,
      electrique: !!o.electrique,
      eco_score: !!o.eco,
      mise_a_disposition: t.nature === 'vehicule' ? (o.mad || null) : null,
      libelle: t.nature === 'autre' ? (o.libelle || null) : null,
    };
  });
}

// Lot I : saisie « après le net », au format du backend (ApresNetInput), ou
// null si aucune ligne. Les personnes à charge valent pour la saisie et la
// pension (même barème) : lues là où le champ s'affiche (_remApresLineHtml),
// sur la ligne de saisie, à défaut sur celle de pension.
function getApresNet() {
  if (!_francePriveActif()) return null;
  const lignes = _remLines.filter(l => _estApres(l.type));
  if (!lignes.length) return null;
  const r = { titres_nombre: 0, titres_valeur: 0, titres_part_patronale: 0, transport_abonnement: 0,
              acompte: 0, saisie: false, saisie_creance: 0, pension: 0, personnes_a_charge: 0 };
  const nb = v => { const x = parseFloat(String(v ?? '').replace(',', '.')); return Number.isFinite(x) && x > 0 ? x : 0; };
  const porteur = lignes.find(l => l.type === 'saisie_salaire') || lignes.find(l => l.type === 'pension_alimentaire');
  r.personnes_a_charge = porteur ? Math.min(20, Math.floor(nb(porteur.opt?.pac))) : 0;
  for (const l of lignes) {
    const v = nb(l.amount), o = l.opt || {};
    if (l.type === 'titres_restaurant') {
      r.titres_nombre += v; r.titres_valeur = nb(o.valeur); r.titres_part_patronale = nb(o.part);
    } else if (l.type === 'transport_public') r.transport_abonnement += v;
    else if (l.type === 'acompte') r.acompte += v;
    else if (l.type === 'saisie_salaire') {
      r.saisie = true; r.saisie_creance += v;
    } else if (l.type === 'pension_alimentaire') r.pension += v;
  }
  return r;
}

// Total brut affiché (base + euros + majoration estimée des heures), pour le live.
function getRemDisplayTotal(etp) {
  const e = parseFloat(etp ?? _params.etp) || 100;
  const extra = _remLines.reduce((s, l) =>
    _estHeure(l.type) ? s + _gainHeures(l.type, l.amount, e) : s, 0);
  return getRemTotal() + extra + _hsStructLignes(e).reduce((s, l) => s + _gainHeures(l.type, l.amount, e), 0);
}

// Spec d'absence envoyée au backend (snake_case, comme les champs de salarie).
function getAbsencePayload() {
  if (!_absence?.active) return null;
  return {
    type_arret:      _absence.type || 'maladie',
    date_debut:      _absence.dateDebut || '',
    date_fin:        _absence.dateFin || '',
    methode:         _absence.methode || 'moyens',
    jours_type:      _absence.joursType || 'ouvres',
    heures_mois:     _params.hMois,
    // Une seule saisie de la convention : le menu Paramètres.
    convention_idcc: _idcc16Active() ? '0016' : 'general',
    // Lot G : compteurs N-1 / N saisis (congé payé seulement), sinon estimés.
    compteurs:       _absence.type === 'conge' ? _cpCompteursPayload() : null,
  };
}

// Détail d'une ligne d'heures : nombre d'heures × taux horaire majoré = montant,
// avec le taux de base et la majoration en rappel (preview ; le backend reste autoritaire).
function _remHeureDetail(l, etp) {
  const { maj } = HEURE_TYPES[l.type];
  const base  = _tauxHoraire(_remBase, etp);
  const h     = parseFloat(l.amount) || 0;
  const hTxt  = h.toLocaleString('fr-FR', { maximumFractionDigits: 2 });
  return `<b>${hTxt} h</b> × <b>${_fmtTauxH(base * maj)}</b>/h`
    + ` <span class="rem-h-base">(taux de base ${_fmtTauxH(base)} + ${Math.round((maj - 1) * 100)} %)</span>`
    + ` = <b>${fmt(_gainHeures(l.type, h, etp))}</b>`;
}

// Rendu d'une ligne de rémunération. Pour les types « heures » la saisie est en
// heures (pas de 0,5 h), le détail du calcul s'affiche sous la ligne. Les
// montants en euros avancent de 5 € en 5 € aux flèches, mais la saisie reste
// libre au centime : le pas ne sert qu'à l'incrément, pas à la validation.
// Ligne saisie de la rémunération : [×] type, quantité, unité — puis sa part
// du brut en euros, dans la colonne du « Total brut » (alignée au-dessous
// comme au-dessus : salaire de base, absences, total).
function _remLineRow(id, saisie, val) {
  return `
      <div class="rem-line">
        <div class="rem-line-saisie">
        <button class="btn-rm-rem" type="button" onclick="removeRemLineResult('${id}')" title="Retirer la ligne">×</button>${saisie}
        </div>
        <span class="rem-line-val" data-rlv="${id}">${val}</span>
      </div>`;
}
// Part du brut d'une ligne en euros (heures : estimation, le back fait foi).
function _remLineGain(l, etp) {
  const v = _estHeure(l.type) ? _gainHeures(l.type, l.amount, etp) : parseFloat(l.amount) || 0;
  return v > 0 ? fmt(v) : '';
}

// Lignes des heures supp. structurelles (Paramètres > 35 h) : non modifiables,
// elles suivent l'horaire hebdomadaire appliqué.
function _hsStructLignes() {
  const st = _params.hsStruct;
  if (!st) return [];
  return [['hs25', st.h25, '25'], ['hs50', st.h50, '50']]
    .filter(([, h]) => h > 0)
    .map(([type, amount, pct]) => ({ id: `hs-struct-${pct}`, type, amount, pct }));
}
function _hsStructHtml(etp) {
  const st = _params.hsStruct;
  return _hsStructLignes().map(l => `
      <div class="rem-line rem-line-struct" title="Horaire de ${st.hebdo.toLocaleString('fr-FR')} h/semaine appliqué dans les Paramètres : (heures au-delà de 35) × 52/12 par mois — C. trav. L3121-36">
        <div class="rem-line-saisie"><span class="rem-struct-lbl">Heures supp. structurelles ${l.pct} %</span></div>
        <span class="rem-line-val">${fmt(_gainHeures(l.type, l.amount, etp))}</span>
      </div>
      <div class="rem-h-detail">${_remHeureDetail(l, etp)}</div>`).join('');
}

function _remLineHtml(l, opts, etp) {
  const selOpts = opts.map(o =>
    `<option value="${o.value}"${o.value === l.type ? ' selected' : ''}>${o.label}</option>`
  ).join('');
  const isHour = _estHeure(l.type);
  if (_estAN(l.type)) return _remAnLineHtml(l, selOpts);
  if (_estApres(l.type)) return _remApresLineHtml(l, selOpts);
  if (_estReleve(l.type)) return _remReleveLineHtml(l, selOpts);
  if (_estFerie(l.type)) return _remFerieLineHtml(l, selOpts);
  if (_estForfait(l.type)) return _remForfaitLineHtml(l, selOpts);
  if (_estAstreinte(l.type)) return _remAstreinteLineHtml(l, selOpts);
  if (_estAmenagement(l.type)) return _remAmenagementLineHtml(l, selOpts);
  if (_estSolidarite(l.type)) return _remSolidariteLineHtml(l, selOpts);
  if (_estCommissionBareme(l.type)) return _remCommissionLineHtml(l, selOpts);
  if (_estFinCdd(l.type)) return _remFinCddLineHtml(l, selOpts);
  if (_estFrais(l.type)) {
    // Montant unitaire daté : celui du dernier bulletin calculé (backend).
    const lf = (lastBulletin?.frais_professionnels || []).find(f => f.code === FRAIS_TYPES[l.type].code);
    const nb = parseFloat(l.amount) || 0;
    const detail = !lf ? ''
      : lf.montant_unitaire == null ? 'aucun barème intégré à cette date (montants depuis le 01/12/2022)'
      : `<b>${nb.toLocaleString('fr-FR')}</b> × <b>${fmt(lf.montant_unitaire)}</b> = <b>${fmt(lf.montant)}</b> <span class="rem-h-base">(versé en net, hors brut)</span>`;
    // Versées en net, hors brut : rien dans la colonne du total brut.
    return _remLineRow(l.id, `
        <select class="rem-type-sel" onchange="onRemTypeChange('${l.id}',this.value)">${selOpts}</select>
        <input type="number" class="rem-amt-inp" value="${l.amount || ''}" placeholder="nombre" min="0" step="1" inputmode="numeric"
               oninput="onRemAmountChange('${l.id}',this.value)" />
        <span class="rem-h-unit">×</span>`, '') + (detail ? `
      <div class="rem-h-detail" data-rl="${l.id}">${detail}</div>` : '');
  }
  return _remLineRow(l.id, `
        <select class="rem-type-sel" onchange="onRemTypeChange('${l.id}',this.value)">${selOpts}</select>
        <input type="number" class="rem-amt-inp" value="${l.amount || ''}" placeholder="${isHour ? 'heures' : '0.00'}" min="0" step="${isHour ? '0.5' : '5'}" inputmode="decimal"
               oninput="onRemAmountChange('${l.id}',this.value)" />
        <span class="rem-h-unit">${isHour ? 'h' : '€'}</span>`, _remLineGain(l, etp)) + (isHour ? `
      <div class="rem-h-detail" data-rl="${l.id}">${_remHeureDetail(l, etp)}</div>` : '');
}

// Jauge fine, à droite de « -> RÉMUNÉRATION <- » : où part chaque euro du coût
// employeur, aux couleurs des totaux du bandeau récap. Vide avant tout calcul
// ou si le bulletin affiché n'a pas été rendu par renderDesktop.
let _repartition = null;
function _partsRepartition() {
  const r = _repartition;
  if (!r || !lastBulletin) return null;
  const parts = [
    ['net', 'Net à payer',            r.net, 'var(--green)'],
    ['sal', 'Cotisations salariales', r.sal, 'var(--yellow)'],
    ['csg', 'CSG et CRDS',            r.csg, 'var(--pink)'],
    ['pas', 'Impôt à la source',      r.pas, 'var(--purple)'],
    ['pat', 'Charges patronales, exonérations déduites', r.pat, 'var(--orange)'],
  ].map(([k, lbl, v, c]) => [k, lbl, Math.max(0, v), c]).filter(p => p[2] > 0);
  const total = parts.reduce((s, p) => s + p[2], 0);
  if (total <= 0) return null;
  const pct = v => (v / total * 100).toLocaleString('fr-FR', { maximumFractionDigits: 1 });
  return { parts, pct };
}

// Mobile : pas de survol sur un écran tactile, la jauge devient un bouton qui
// déplie la légende chiffrée (_jaugeLegende) sous la tête de section.
let _jaugeOuverte = false;
window.jaugeBascule = function () {
  _jaugeOuverte = !_jaugeOuverte;
  document.querySelectorAll('.jauge-leg').forEach(el => { el.hidden = !_jaugeOuverte; });
  document.querySelectorAll('.jauge-rep[aria-expanded]').forEach(el => el.setAttribute('aria-expanded', _jaugeOuverte));
};

function _jaugeRepartition(cliquable = false) {
  const R = _partsRepartition();
  if (!R) return '';
  const { parts, pct } = R;
  const segs = parts.map(([k, lbl, v, c]) =>
    `<span class="jauge-seg" style="flex-grow:${v};background:${c}" title="${lbl} : ${fmt(v)} (${pct(v)} %)"></span>`).join('');
  // Repères verticaux aux frontières des segments : le net s'arrête après le
  // vert, le brut après les retenues du salarié (cotisations, CSG/CRDS, PAS),
  // le super brut au bout de la barre. Position lue sur la barre elle-même ;
  // le montant affiché est celui du bulletin.
  const total = parts.reduce((t, p) => t + p[2], 0);
  const cumul = keys => parts.filter(p => keys.includes(p[0])).reduce((t, p) => t + p[2], 0) / total * 100;
  const b = lastBulletin;
  // Chaque repère porte son nom en petit, calé à gauche du trait.
  const reperes = [
    ['jg.net',   cumul(['net']),                      _repartition.net,                   'var(--green)'],
    ['jg.brut',  cumul(['net', 'sal', 'csg', 'pas']), parseFloat(b.brut),                 'var(--yellow)'],
    ['jg.super', 100,                                 parseFloat(b.cout_total_employeur), 'var(--blue)'],
  ].map(([cle, x, v, c]) => {
    const lbl = esc(tx(cle, _currentLang));
    return `<span class="jauge-tick${x >= 100 ? ' jauge-tick-fin' : ''}" style="left:${x.toFixed(2)}%;background:${c}" title="${lbl} : ${fmt(v)}"></span>`
      + `<span class="jauge-lbl jauge-lbl-${cle.slice(3)} trad-skip" data-x="${x.toFixed(2)}" style="right:calc(${(100 - x).toFixed(2)}% + 3px);color:${c}" aria-hidden="true">${lbl}</span>`;
  }).join('');
  const resume = parts.map(([, lbl, v]) => `${lbl} ${pct(v)} %`).join(', ');
  const barre = `<span class="jauge-barre">${segs}</span>${reperes}`;
  return cliquable
    ? `<button type="button" class="jauge-rep jauge-btn" onclick="jaugeBascule()" aria-expanded="${_jaugeOuverte}" aria-label="Répartition du coût employeur : ${resume}">${barre}</button>`
    : `<span class="jauge-rep" role="img" aria-label="Répartition du coût employeur : ${resume}">${barre}</span>`;
}

function _jaugeLegende() {
  const R = _partsRepartition();
  if (!R) return '';
  const { parts, pct } = R;
  const lignes = parts.map(([, lbl, v, c]) =>
    `<div class="jauge-leg-l"><span class="jauge-leg-c" style="background:${c}"></span><span class="jauge-leg-lbl">${lbl}</span><span class="jauge-leg-v">${fmt(v)} <span class="jauge-leg-p">${pct(v)} %</span></span></div>`).join('');
  return `<div class="jauge-leg"${_jaugeOuverte ? '' : ' hidden'}>${lignes}</div>`;
}

// ── Libellés de la jauge : jamais l'un sur l'autre ──────────────────────────
// Chaque nom (Net, Brut, Super brut) est calé à gauche de son trait. Quand deux
// traits se rapprochent — net ≈ brut faute de retenues, brut ≈ super brut faute
// de charges patronales, ou les trois confondus — les noms se recouvraient et
// devenaient illisibles. On les mesure, puis, de droite à gauche et ligne par
// ligne (sur mobile « Brut » passe sous la barre), on repousse chacun à gauche
// de son voisin. Si la barre est trop étroite pour tous, le nom qui ne tient
// plus est masqué : son trait garde son infobulle avec le montant.
//
// La largeur dépend de la fenêtre, de la vue (une vue masquée mesure 0) et de
// la police (dyslexie, Minitel, traduction) : un ResizeObserver sur la barre ET
// sur chaque libellé refait le placement à chaque changement, premier affichage
// compris.
const _JAUGE_ECART = 4;   // px entre deux libellés voisins
const _JAUGE_RETRAIT = 3; // px entre un libellé et son trait (cf. calc(… + 3px))

function _jaugePlacer(rep) {
  const W = rep.clientWidth;
  if (!W) return;
  const lbls = [...rep.querySelectorAll('.jauge-lbl')];
  // Position naturelle d'abord : c'est elle qui dit sur quelle ligne est chacun.
  lbls.forEach(l => { l.hidden = false; l.style.right = `calc(${(100 - parseFloat(l.dataset.x)).toFixed(2)}% + ${_JAUGE_RETRAIT}px)`; });
  const lignes = new Map();
  lbls.forEach(l => {
    const y = Math.round(l.offsetTop);
    if (!lignes.has(y)) lignes.set(y, []);
    lignes.get(y).push(l);
  });
  lignes.forEach(ligne => {
    // Ordre des traits, de gauche à droite (net ≤ brut ≤ super brut).
    ligne.sort((a, b) => parseFloat(a.dataset.x) - parseFloat(b.dataset.x));
    let bordGauche = Infinity;          // bord gauche du voisin de droite déjà placé
    for (let i = ligne.length - 1; i >= 0; i--) {
      const l = ligne[i];
      const w = l.offsetWidth;
      let droite = Math.min(W * parseFloat(l.dataset.x) / 100 - _JAUGE_RETRAIT, W, bordGauche - _JAUGE_ECART);
      if (droite - w < 0) {
        // Plus de place à gauche du trait : on cale le nom au bord gauche de la
        // barre s'il y tient sans toucher son voisin, sinon on le masque.
        if (w > bordGauche - _JAUGE_ECART) { l.hidden = true; continue; }
        droite = w;
      }
      l.style.right = `${(W - droite).toFixed(1)}px`;
      bordGauche = droite - w;
    }
  });
}

let _jaugeRO = null;
function _jaugeSurveiller() {
  const reps = document.querySelectorAll('.jauge-rep');
  if (!('ResizeObserver' in window)) { reps.forEach(_jaugePlacer); return; }
  if (!_jaugeRO) {
    _jaugeRO = new ResizeObserver(entrees => {
      new Set(entrees.map(e => e.target.closest('.jauge-rep')).filter(Boolean)).forEach(_jaugePlacer);
    });
  }
  // Les anciennes jauges ont quitté le DOM à chaque rendu : on repart de zéro.
  _jaugeRO.disconnect();
  reps.forEach(rep => {
    _jaugeRO.observe(rep);
    rep.querySelectorAll('.jauge-lbl').forEach(l => _jaugeRO.observe(l));
  });
}

// ── Lot D : complément différentiel SMIC et composition de la rémunération ──
// Le moteur (calculs/elements.rs) renvoie, pour le salaire de base et chaque
// prime, son sort dans les trois assiettes et la clé du motif. Le front ne
// décide de rien : il range ces verdicts dans un tableau.
const COMP_MOTIFS = {
  'smic.base': 'Salaire de base : toujours compté (service-public F2300).',
  'smic.productivite': 'Prime liée à la productivité : comptée dans la comparaison au SMIC (F2300).',
  'smic.anciennete': 'Prime d\'ancienneté : exclue de la comparaison au SMIC (F2300).',
  'smic.assiduite': 'Prime d\'assiduité : exclue de la comparaison au SMIC (F2300).',
  'smic.conditions': 'Prime liée à des conditions particulières de travail (insalubrité…) : exclue (F2300).',
  'smic.annuelle': 'Prime de fin d\'année ou de vacances : exclue, sauf versée par acomptes mensuels (F2300).',
  'smic.exceptionnelle': 'Prime ponctuelle : F2300 ne la cite pas ; traitée comme les primes non mensuelles (hypothèse du simulateur).',
  'smic.autre': 'Nature non précisée : écartée par prudence (hypothèse). Typer la prime pour trancher.',
  'smic.complement': 'Complément différentiel : il porte la rémunération au SMIC.',
  'smic.avantages': 'Avantages en nature : comptés (F2300).',
  'hs.base': 'Salaire de base : base du taux horaire.',
  'hs.contrepartie': 'Contrepartie directe du travail fourni : retenue (Cass. soc. 22 juin 2017, n° 16-16.113).',
  'hs.anciennete': 'Ne dépend pas du travail fourni : écartée (Cass. soc. 22 juin 2017).',
  'hs.assiduite': 'Dépend de la présence, non du travail fourni : écartée (même critère, déduction du simulateur).',
  'hs.nature_travail': 'Inhérente à la nature du travail : retenue (Cass. soc. 22 juin 2017).',
  'hs.treizieme': '13e mois : écarté (Cass. soc. 22 juin 2017).',
  'hs.exceptionnelle': 'Prime ponctuelle, sans lien avec le travail fourni : écartée (hypothèse).',
  'hs.autre': 'Nature non précisée : écartée, comme avant le typage des primes.',
  'hs.complement': 'Complément SMIC : le taux horaire ne descend pas sous le SMIC horaire.',
  'hs.avantages': 'Avantages en nature : non retenus, aucune source lue ne le prévoit (hypothèse).',
  'cp.base': 'Salaire de base : compté (service-public F33359).',
  'cp.salaire': 'Somme ayant le caractère de salaire : comptée (service-public F2258).',
  'cp.commission': 'Commissions : comptées (F33359).',
  'cp.anciennete': 'Prime d\'ancienneté mensuelle : comptée (F33359).',
  'cp.assiduite': 'Prime d\'assiduité mensuelle : comptée (F33359).',
  'cp.annuelle': 'Versée pour l\'année, travail et congés confondus : exclue (F33359 ; Cass. soc. 8 juin 2011, n° 09-71056).',
  'cp.exceptionnelle': 'Prime ponctuelle : F33359 ne la cite pas ; traitée comme la prime de bilan, exclue (hypothèse).',
  'cp.autre': 'Nature non précisée : comptée, comme avant le typage des primes.',
  'cp.complement': 'Complément SMIC : partie du salaire, compté.',
  'cp.avantages': 'Avantages en nature : comptés (F33359).',
};

function _assiettesFrance() {
  const b = lastBulletin;
  return (b && b.salarie?.pays === 'france' && b.assiettes) ? b.assiettes : null;
}

// Ligne « Complément différentiel SMIC » (s'il y a lieu) et accès au tableau de
// composition, dès qu'il y a autre chose que le salaire de base.
function _compRemRows(mobile) {
  const a = _assiettesFrance();
  if (!a) return '';
  const compl = parseFloat(a.complement_smic) || 0;
  if (compl <= 0 && (a.lignes || []).length < 2) return '';
  _fmStore['COMPOSITION'] = { type: 'composition', a };
  const lblC = 'Complément différentiel SMIC';
  const lblK = 'Composition de la rémunération <span class="c-dim">(SMIC · heures supp. · congés payés)</span>';
  if (!mobile) {
    return _absenceEmbedTable(
      (compl > 0 ? _absenceRow(lblC, 'c-green', '+', compl, 'COMPOSITION') : '')
      + `<tr style="cursor:pointer" onclick="showFormula('COMPOSITION')"><td colspan="3">${lblK}</td><td class="r c-dim">détail${buildFormulaStar('COMPOSITION')}</td><td colspan="2"></td></tr>`);
  }
  return (compl > 0 ? `
    <div class="rem-absence-line"><span style="flex:1">${lblC}</span><span class="c-green" style="cursor:pointer" onclick="showFormula('COMPOSITION')">+ ${fmt(compl)}${buildFormulaStar('COMPOSITION')}</span></div>` : '') + `
    <div class="rem-absence-line" style="cursor:pointer" onclick="showFormula('COMPOSITION')"><span style="flex:1">${lblK}</span><span class="c-dim">détail${buildFormulaStar('COMPOSITION')}</span></div>`;
}

// Contenu de la fenêtre f(x) : un élément par ligne, trois verdicts, chaque
// motif en note numérotée (une note par motif distinct).
function buildCompositionContent(a) {
  const n = v => parseFloat(v) || 0;
  const notes = [];
  const renvoi = v => {
    let i = notes.indexOf(v.motif);
    if (i < 0) { notes.push(v.motif); i = notes.length - 1; }
    return `<span class="${v.retenu ? 'c-green' : 'c-red'}" title="${esc(COMP_MOTIFS[v.motif] || v.motif)}">${v.retenu ? '✓' : '✗'}<sup>${i + 1}</sup></span>`;
  };
  const lignes = (a.lignes || []).map(l => `<tr>
      <td>${esc(l.libelle)}</td><td class="fm-val c-base">${fmt(l.montant)}</td>
      <td class="comp-v">${renvoi(l.smic)}</td><td class="comp-v">${renvoi(l.taux_hs)}</td><td class="comp-v">${renvoi(l.dixieme)}</td>
    </tr>`).join('');
  const compl = n(a.complement_smic);
  const heures = HEURES_TEMPS_PLEIN * (parseFloat(_params.etp) || 100) / 100;
  const taux = heures > 0 ? Math.round(n(a.taux_hs) / heures * 1e4) / 1e4 : 0;
  return `
    <div class="fm-generic">Une prime n'est pas qu'un montant : sa nature décide de chaque assiette</div>
    <table class="fm-calc comp-tbl">
      <tr class="comp-tete"><td>Élément</td><td class="fm-val">Montant</td><td class="comp-v">SMIC</td><td class="comp-v">Taux HS</td><td class="comp-v">Dixième CP</td></tr>
      ${lignes}
      <tr class="fm-result fm-sep"><td>Assiette du mois</td><td></td>
        <td class="comp-v">${fmt(a.smic)}</td><td class="comp-v">${fmt(a.taux_hs)}</td><td class="comp-v">${fmt(a.dixieme)}</td></tr>
    </table>
    <table class="fm-calc">
      <tr><td>SMIC : rémunération comparée / minimum du mois</td><td class="fm-op"></td><td class="fm-val c-taux">${fmt(n(a.smic) - compl)} / ${fmt(a.smic_minimum)}</td></tr>
      ${compl > 0 ? `<tr><td>Complément différentiel ajouté au brut</td><td class="fm-op">=</td><td class="fm-val c-alleg">+ ${fmt(compl)}</td></tr>` : ''}
      <tr><td>Taux horaire des heures supp. : ${fmt(a.taux_hs)} ÷ ${heures.toLocaleString('fr-FR', { maximumFractionDigits: 2 })} h</td><td class="fm-op">=</td><td class="fm-val c-taux">${_fmtTauxH(taux)}</td></tr>
      <tr><td>Dixième des congés payés : 12 × ${fmt(a.dixieme)} (+ heures supp. structurelles)</td><td class="fm-op">=</td><td class="fm-val c-taux">${fmt(12 * n(a.dixieme))}</td></tr>
    </table>
    <ol class="comp-notes">${notes.map(k => `<li>${esc(COMP_MOTIFS[k] || k)}</li>`).join('')}</ol>
    <div class="fm-base-note">Sources : service-public.gouv.fr F2300 (SMIC, vérifiée le 1er décembre 2026) ;
    F33359 et F2258 (congés payés) ; C. trav. D3231-6, L3141-24. Taux des heures supp. : critère tiré du sommaire
    de Cass. soc. 22 juin 2017, n° 16-16.113 — l'attendu n'a pas pu être relu (Légifrance refuse les robots).
    Une prime de nature « autre » garde le traitement d'avant le typage : la typer dans le « + ».</div>`;
}

function buildRemSection() {
  const etp  = _params.etp;
  const opts = getRemOptions(etp);
  const lines = _hsStructHtml(etp) + _remLines.map(l => _remLineHtml(l, opts, etp)).join('');
  const isFrance = !lastBulletin || lastBulletin.salarie?.pays === 'france';
  const addBtn = isFrance
    ? `<button class="btn-add-rem" type="button" onclick="addRemLineResult()" title="Ajouter un élément">+</button>`
    : '';
  const absenceBtn = isFrance
    ? `<button class="btn-absence-toggle${_absence ? ' active' : ''}" id="btn-absence-d" type="button" title="Retenue pour absence" onclick="toggleAbsencePanel('d')">−</button>`
    : '';
  const absencePanel = (_absence !== null && isFrance) ? _buildAbsencePanel(false) : '';
  const absInfo = (_absence?.active && lastBulletin?.absence) ? lastBulletin.absence : null;
  if (absInfo) {
    _fmStore['ABS_RETENUE']  = { type: 'absence', which: 'retenue',    a: absInfo };
    _fmStore['ABS_MAINTIEN'] = { type: 'absence', which: 'maintien',   a: absInfo };
    _fmStore['ABS_IJSS']     = { type: 'absence', which: 'ijss',       a: absInfo };
    _fmStore['ABS_AJUST']    = { type: 'absence', which: 'ajustement', a: absInfo };
  }
  const absRows = absInfo ? [
    _absenceRow(`Retenue absence (${esc(absInfo.libelle)})`, 'c-red', '−', absInfo.retenue, 'ABS_RETENUE'),
    parseFloat(absInfo.maintien) > 0 ? _absenceRow(`Maintien de salaire (${esc(absInfo.convention)})`, 'c-green', '+', absInfo.maintien, 'ABS_MAINTIEN') : '',
    parseFloat(absInfo.ijss_brut) > 0 ? _absenceRow('IJSS brutes (subrogation)', 'c-red', '−', absInfo.ijss_brut, 'ABS_IJSS') : '',
    parseFloat(absInfo.ajustement_net) > 0 ? _absenceRow('Ajustement du net (garantie du net)', 'c-red', '−', absInfo.ajustement_net, 'ABS_AJUST') : '',
  ].join('') : '';
  const cpInfo = (_absence?.active && lastBulletin?.conges) ? lastBulletin.conges : null;
  if (cpInfo) {
    _fmStore['CP_RETENUE']   = { type: 'conges', which: 'retenue',   c: cpInfo };
    _fmStore['CP_INDEMNITE'] = { type: 'conges', which: 'indemnite', c: cpInfo };
  }
  const cpRows = cpInfo ? [
    _absenceRow(`Retenue absence (${esc(cpInfo.libelle)})`, 'c-red', '−', cpInfo.retenue, 'CP_RETENUE'),
    cpInfo.methode_indemnite === 'caisse' ? '' : _absenceRow(`Indemnité congés payés (${cpInfo.methode_indemnite === 'dixieme' ? 'règle du 1/10e' : 'maintien de salaire'})`, 'c-green', '+', cpInfo.indemnite, 'CP_INDEMNITE'),
  ].join('') : '';
  const absenceLine = (absRows || cpRows) ? _absenceEmbedTable(absRows + cpRows) : '';
  const total = lastBulletin ? parseFloat(lastBulletin.brut) : getRemDisplayTotal(etp);
  // Salaire de base et Total brut rendus en tableau embed (même colgroup que
  // .ascii-tbl) : leurs montants tombent dans la 4ᵉ colonne, alignés sur la
  // colonne PART SALARIÉ du tableau des cotisations ci-dessous.
  const baseRow = `<table class="ascii-tbl abs-embed rem-embed">${_ABS_COLGROUP}<tbody>
      <tr>
        <td colspan="3"><div class="rem-embed-head">${addBtn}${absenceBtn}<span class="rem-base-lbl">Salaire de base</span></div></td>
        <td class="r rem-embed-val">${fmt(_remBase)}</td>
        <td colspan="2"></td>
      </tr>
    </tbody></table>`;
  const totalRow = (_remLines.length > 0 || _absence?.active || _params.hsStruct || parseFloat(_assiettesFrance()?.complement_smic) > 0) ? `<table class="ascii-tbl abs-embed rem-embed rem-embed-total">${_ABS_COLGROUP}<tbody>
      <tr>
        <td colspan="3"><span class="rem-total-lbl">Total brut</span></td>
        <td class="r rem-total-val">${fmt(total)}</td>
        <td colspan="2"></td>
      </tr>
    </tbody></table>` : '';
  return `
    <div class="tbl-section-head sh-rem"><span><span class="sh-fl">-&gt;</span> RÉMUNÉRATION <span class="sh-fl">&lt;-</span></span>${_jaugeRepartition()}</div>
    <div class="rem-section">
      ${baseRow}
      ${absencePanel}${lines}${_compRemRows(false)}${absInfo ? _buildAbsenceViz(absInfo, _absence) : ''}${absenceLine}${totalRow}
    </div>`;
}

function buildRemSectionMobile() {
  const etp  = _params.etp;
  const opts = getRemOptions(etp);
  const lines = _hsStructHtml(etp) + _remLines.map(l => _remLineHtml(l, opts, etp)).join('');
  const isFrance = !lastBulletin || lastBulletin.salarie?.pays === 'france';
  const addBtn = isFrance
    ? `<button class="btn-add-rem" type="button" onclick="addRemLineResult()" title="Ajouter">+</button>`
    : '';
  const absenceBtn = isFrance
    ? `<button class="btn-absence-toggle${_absence ? ' active' : ''}" id="btn-absence-m" type="button" title="Retenue pour absence" onclick="toggleAbsencePanel('m')">−</button>`
    : '';
  const absencePanel = (_absence !== null && isFrance) ? _buildAbsencePanel(true) : '';
  const absInfo = (_absence?.active && lastBulletin?.absence) ? lastBulletin.absence : null;
  if (absInfo) {
    _fmStore['ABS_RETENUE']  = { type: 'absence', which: 'retenue',    a: absInfo };
    _fmStore['ABS_MAINTIEN'] = { type: 'absence', which: 'maintien',   a: absInfo };
    _fmStore['ABS_IJSS']     = { type: 'absence', which: 'ijss',       a: absInfo };
    _fmStore['ABS_AJUST']    = { type: 'absence', which: 'ajustement', a: absInfo };
  }
  const cpInfo = (_absence?.active && lastBulletin?.conges) ? lastBulletin.conges : null;
  if (cpInfo) {
    _fmStore['CP_RETENUE']   = { type: 'conges', which: 'retenue',   c: cpInfo };
    _fmStore['CP_INDEMNITE'] = { type: 'conges', which: 'indemnite', c: cpInfo };
  }
  const cpLine = cpInfo ? `
    <div class="rem-absence-line"><span style="flex:1">Retenue absence (${esc(cpInfo.libelle)})</span><span class="c-red" style="cursor:pointer" onclick="showFormula('CP_RETENUE')">− ${fmt(cpInfo.retenue)}${buildFormulaStar('CP_RETENUE')}</span></div>
    ${cpInfo.methode_indemnite === 'caisse' ? '' : `<div class="rem-absence-line"><span style="flex:1">Indemnité congés payés (${cpInfo.methode_indemnite === 'dixieme' ? 'règle du 1/10e' : 'maintien de salaire'})</span><span class="c-green" style="cursor:pointer" onclick="showFormula('CP_INDEMNITE')">+ ${fmt(cpInfo.indemnite)}${buildFormulaStar('CP_INDEMNITE')}</span></div>`}` : '';
  const absenceLine = (absInfo ? `
    <div class="rem-absence-line"><span style="flex:1">Retenue absence (${esc(absInfo.libelle)})</span><span class="c-red" style="cursor:pointer" onclick="showFormula('ABS_RETENUE')">− ${fmt(absInfo.retenue)}${buildFormulaStar('ABS_RETENUE')}</span></div>
    ${parseFloat(absInfo.maintien) > 0 ? `<div class="rem-absence-line"><span style="flex:1">Maintien de salaire (${esc(absInfo.convention)})</span><span class="c-green" style="cursor:pointer" onclick="showFormula('ABS_MAINTIEN')">+ ${fmt(absInfo.maintien)}${buildFormulaStar('ABS_MAINTIEN')}</span></div>` : ''}
    ${parseFloat(absInfo.ijss_brut) > 0 ? `<div class="rem-absence-line"><span style="flex:1">IJSS brutes (subrogation)</span><span class="c-red" style="cursor:pointer" onclick="showFormula('ABS_IJSS')">− ${fmt(absInfo.ijss_brut)}${buildFormulaStar('ABS_IJSS')}</span></div>` : ''}
    ${parseFloat(absInfo.ajustement_net) > 0 ? `<div class="rem-absence-line"><span style="flex:1">Ajustement du net (garantie du net)</span><span class="c-red" style="cursor:pointer" onclick="showFormula('ABS_AJUST')">− ${fmt(absInfo.ajustement_net)}${buildFormulaStar('ABS_AJUST')}</span></div>` : ''}` : '') + cpLine;
  const total = lastBulletin ? parseFloat(lastBulletin.brut) : getRemDisplayTotal(etp);
  const totalRow = (_remLines.length > 0 || _absence?.active || _params.hsStruct || parseFloat(_assiettesFrance()?.complement_smic) > 0) ? `
    <div class="rem-total-row" style="display:flex;margin-left:0">
      <span class="rem-total-lbl">Total brut</span>
      <span class="rem-total-val">${fmt(total)}</span>
    </div>` : '';
  return `
    <div class="mob-row section mob-rem-head"><span class="mob-lbl">── RÉMUNÉRATION ──</span>${_jaugeRepartition(true)}</div>
    ${_jaugeLegende()}
    <div class="rem-section" style="padding:0.3rem 0.9rem 0.4rem">
      <div class="rem-base-row">
        ${addBtn}
        ${absenceBtn}
        <span class="rem-base-lbl">Salaire de base</span>
        <span style="font-size:0.68rem;color:var(--fg)">${fmt(_remBase)}</span>
      </div>
      ${absencePanel}${lines}${_compRemRows(true)}${absInfo ? _buildAbsenceViz(absInfo, _absence) : ''}${absenceLine}${totalRow}
    </div>`;
}

window.addRemLineResult = function() {
  const etp  = _params.etp;
  const opts = getRemOptions(etp);
  _remLines.push({ id: `rl-${Date.now()}`, type: opts[0].value, amount: 0 });
  _reRenderRemInPlace();
};

window.removeRemLineResult = function(id) {
  _remLines = _remLines.filter(l => l.id !== id);
  if (_remLines.every(l => !l.amount)) {
    _reRenderRemInPlace();
  } else {
    _triggerRecalculate();
  }
};

// Ligne d'avantage en nature : saisie principale + options propres à la
// nature (participation, cantine, méthode, véhicule…) + calcul du backend.
function _remAnLineHtml(l, selOpts) {
  const t = AN_TYPES[l.type];
  const o = l.opt || {};
  const id = l.id;
  const chk = (k, lbl) => `<label class="rem-an-chk"><input type="checkbox" ${o[k] ? 'checked' : ''}
      onchange="onRemAnOpt('${id}','${k}',this.checked)"> ${lbl}</label>`;
  const num = (k, lbl, step = 1) => `<label class="rem-an-fld">${lbl}
      <input type="number" min="0" step="${step}" value="${o[k] ?? ''}" placeholder="0.00"
      oninput="onRemAnOpt('${id}','${k}',this.value)"></label>`;
  const sel = (k, choix, def) => `<select class="rem-an-sel" onchange="onRemAnOpt('${id}','${k}',this.value,true)">${
      choix.map(([v, lbl]) => `<option value="${v}"${(o[k] || def) === v ? ' selected' : ''}>${lbl}</option>`).join('')}</select>`;
  const participation = num('participation', 'Participation du salarié (€/mois)', 0.5);
  let opts = '', ph = t.ph, unite = t.unite;
  if (t.nature === 'repas') {
    opts = chk('cantine', 'Cantine / restaurant d\'entreprise') + participation;
  } else if (t.nature === 'logement') {
    const reel = o.methode === 'reel';
    if (reel) { ph = 'valeur locative + charges du mois'; unite = '€'; }
    opts = sel('methode', [['forfait', 'Forfait (barème)'], ['reel', 'Valeur réelle']], 'forfait') + participation;
  } else if (t.nature === 'vehicule') {
    const loc = o.mode === 'location';
    if (loc) ph = 'coût global annuel TTC';
    opts = sel('mode', [['achat', 'Acheté'], ['location', 'Loué']], 'achat')
      + (loc ? '' : chk('plus5', 'Plus de 5 ans'))
      + chk('carburant', 'Carburant pris en charge')
      + chk('electrique', '100 % électrique')
      + (o.electrique ? chk('eco', 'Éco-score (bonus écologique)') : '')
      + `<label class="rem-an-fld">Mis à disposition le
          <input type="date" value="${o.mad || ''}" onchange="onRemAnOpt('${id}','mad',this.value,true)"></label>`
      + participation;
  } else if (t.nature === 'ntic') {
    ph = 'achat ou abonnement annuel TTC';
    opts = participation;
  } else {
    opts = `<label class="rem-an-fld">Nature
        <input type="text" maxlength="60" value="${esc(o.libelle || '')}" placeholder="ex. place de parking"
        oninput="onRemAnOpt('${id}','libelle',this.value)"></label>` + participation;
  }
  // Montant évalué par le backend : les lignes d'avantage gardent leur ordre.
  const rang = _remLines.filter(x => _estAN(x.type)).indexOf(l);
  const la = (lastBulletin?.avantages_nature || [])[rang];
  const detail = la ? `${esc(la.calcul)} <span class="rem-h-base">(ajouté au brut, retenu sur le net)</span>` : '';
  return _remLineRow(id, `
        <select class="rem-type-sel" onchange="onRemTypeChange('${id}',this.value)">${selOpts}</select>
        <input type="number" class="rem-amt-inp" value="${l.amount || ''}" placeholder="${ph}" min="0" step="${t.step}" inputmode="decimal"
               oninput="onRemAmountChange('${id}',this.value)" />
        <span class="rem-h-unit">${unite}</span>`, la ? fmt(la.montant) : '') + `
      <div class="rem-an-opts">${opts}</div>${detail ? `
      <div class="rem-h-detail" data-rl="${id}">${detail}</div>` : ''}`;
}

// Ligne « relevé d'heures » (lot F) : six semaines au plus, en heures et
// minutes. Le découpage affiché est celui du dernier bulletin calculé.
function _remReleveLineHtml(l, selOpts) {
  const o = l.opt || {};
  const id = l.id;
  const champs = Array.from({ length: RELEVE_SEMAINES }, (_, i) => `<label class="rem-an-fld">Sem. ${i + 1}
      <input type="text" inputmode="decimal" maxlength="8" size="6" value="${esc(String(o['s' + i] ?? ''))}" placeholder="35h00"
      oninput="onRemAnOpt('${id}','s${i}',this.value)"></label>`).join('');
  const r = lastBulletin?.heures_sup?.releve;
  const h = v => (parseFloat(v) || 0).toLocaleString('fr-FR', { minimumFractionDigits: 2, maximumFractionDigits: 2 });
  const parts = x => r.temps_plein
    ? [[x.h_supp_25, '+25 %'], [x.h_supp_50, '+50 %']]
    : [[x.h_comp_10, '+10 %'], [x.h_comp_25, '+25 %']];
  const decoupe = x => parts(x).filter(([v]) => parseFloat(v) > 0).map(([v, t]) => `${h(v)} h à ${t}`).join(', ') || 'aucune heure en plus';
  const detail = !r ? '' : `Horaire du contrat : ${h(r.horaire_contrat)} h par semaine (${r.temps_plein ? 'heures supplémentaires au-delà de 35 h, C. trav. L3121-36' : 'heures complémentaires, C. trav. L3123-29'}).<br>`
    + r.semaines.map((x, i) => parseFloat(x.heures) > 0
      ? `Sem. ${i + 1} : ${esc(x.saisie)} = <b>${h(x.heures)} h</b> → ${decoupe(x)}` : '').filter(Boolean).join('<br>')
    + (_remLines.some(x => _estHeure(x.type)) ? '<br><span class="rem-h-base">Les heures saisies par taux sont ignorées tant que le relevé est là.</span>' : '');
  return _remLineRow(id, `
        <select class="rem-type-sel" onchange="onRemTypeChange('${id}',this.value)">${selOpts}</select>
        <span class="rem-h-unit">heures de travail effectif, semaine par semaine</span>`, '') + `
      <div class="rem-an-opts">${champs}</div>${detail ? `
      <div class="rem-h-detail" data-rl="${id}">${detail}</div>` : ''}`;
}

// Ligne « jour férié travaillé » (lot F2). Le montant et son libellé viennent
// de l'élément posé par le moteur dans le dernier bulletin calculé.
function _remFerieLineHtml(l, selOpts) {
  const o = l.opt || {};
  const id = l.id;
  const datePaie = document.getElementById('d-date')?.value || '';
  const mois = datePaie.slice(0, 7);
  const borne = mois ? `min="${mois}-01" max="${datePaie}"` : '';
  const premierMai = (o.date || '').slice(5) === '05-01';
  const champs = `<label class="rem-an-fld">Date
      <input type="date" ${borne} value="${esc(o.date || '')}" onchange="onRemAnOpt('${id}','date',this.value,true)"></label>
    <label class="rem-an-fld">Heures travaillées
      <input type="text" inputmode="decimal" maxlength="6" size="5" value="${esc(String(o.heures ?? ''))}" placeholder="7h00"
      oninput="onRemAnOpt('${id}','heures',this.value)"></label>`
    + (premierMai ? '' : `<label class="rem-an-fld">Majoration prévue par accord (%)
      <input type="number" min="0" step="5" value="${esc(String(o.maj ?? ''))}" placeholder="0"
      oninput="onRemAnOpt('${id}','maj',this.value)"></label>`);
  const el = (lastBulletin?.salarie?.elements || []).find(e => e.code === 'FERIE_' + (o.date || ''));
  const detail = el ? `${esc(el.libelle)} = <b>${fmt(el.montant)}</b> <span class="rem-h-base">(${premierMai
      ? 'en plus du salaire du jour, C. trav. L3133-6' : 'majoration d\'accord, en plus du salaire du jour'})</span>`
    : premierMai ? '<span class="rem-h-base">1er mai travaillé : indemnité égale au salaire du jour (C. trav. L3133-6).</span>'
    : '<span class="rem-h-base">Aucune majoration légale hors 1er mai ; le salaire mensuel couvre déjà ces heures.</span>';
  return _remLineRow(id, `
        <select class="rem-type-sel" onchange="onRemTypeChange('${id}',this.value)">${selOpts}</select>`, el ? fmt(el.montant) : '') + `
      <div class="rem-an-opts">${champs}</div>
      <div class="rem-h-detail" data-rl="${id}">${detail}</div>`;
}

// Ligne « Aménagement sur plusieurs semaines » (lot F5). Le découpage vient
// du dernier bulletin (heures_sup.amenagement).
function _remAmenagementLineHtml(l, selOpts) {
  const o = l.opt || {};
  const id = l.id;
  const annuel = o.mode === 'annuel';
  const fld = (k, lbl, ph) => `<label class="rem-an-fld">${lbl}
      <input type="text" inputmode="decimal" maxlength="8" size="6" value="${esc(String(o[k] ?? ''))}" placeholder="${ph}"
      oninput="onRemAnOpt('${id}','${k}',this.value)"></label>`;
  const mode = `<label class="rem-an-fld">Période
      <select onchange="onRemAnOpt('${id}','mode',this.value,true)">
        <option value="semaines"${annuel ? '' : ' selected'}>plusieurs semaines (cycle, 12 au plus)</option>
        <option value="annuel"${annuel ? ' selected' : ''}>annuelle (1 607 h)</option></select></label>
    <label class="rem-an-fld"><input type="checkbox"${o.fin === false ? '' : ' checked'}
      onchange="onRemAnOpt('${id}','fin',this.checked)"> la période se termine ce mois</label>`
    + fld('limite', 'Limite hebdo. de l\'accord (h, > 35)', '—');
  const generaux = annuel
    ? fld('total', 'Heures réalisées sur la période', '1607') + fld('limAn', 'Limite annuelle (≤ 1 607 h)', '1607')
      + fld('deja', 'Heures déjà payées (limite hebdo.)', '0')
    : fld('premiere', 'Rang de la 1re semaine du mois', '1');
  const nb = annuel ? RELEVE_SEMAINES : AMENAGEMENT_SEMAINES;
  const semaines = Array.from({ length: nb }, (_, i) => fld('w' + i, `${annuel ? 'Sem. du mois' : 'Sem.'} ${i + 1}`, '35h00')).join('');
  const r = lastBulletin?.heures_sup?.amenagement;
  const h = v => (parseFloat(v) || 0).toLocaleString('fr-FR', { minimumFractionDigits: 2, maximumFractionDigits: 2 });
  const detail = (r ? `Réalisé ${h(r.total)} h pour un seuil de ${h(r.seuil)} h${r.mode === 'semaines' ? ` (${r.nb_semaines} semaines × 35 h)` : ''}.`
      + (parseFloat(r.hebdo_25) + parseFloat(r.hebdo_50) > 0 ? ` Au-delà de la limite hebdomadaire, payées ce mois : ${h(r.hebdo_25)} h à +25 %, ${h(r.hebdo_50)} h à +50 %.` : '')
      + (r.fin_periode ? ` Fin de période : <b>${h(r.fin_25)} h à +25 %, ${h(r.fin_50)} h à +50 %</b>.` : ' Période en cours : rien de plus ce mois.') + '<br>' : '')
    + `<span class="rem-h-base">Heures supp. décomptées à l'issue de la période, au-delà de 35 h de moyenne ou de 1 607 h par an (C. trav. L3121-41) ; salaire lissé, les semaines basses ne retranchent rien (D3121-28). Le relevé et les heures par taux sont ignorés.</span>`;
  return _remLineRow(id, `
        <select class="rem-type-sel" onchange="onRemTypeChange('${id}',this.value)">${selOpts}</select>`, '') + `
      <div class="rem-an-opts">${mode}${generaux}</div>
      <div class="rem-an-opts">${semaines}</div>
      <div class="rem-h-detail" data-rl="${id}">${detail}</div>`;
}

// Ligne « Journée de solidarité » (lot F7). Pas de montant : la mention et le
// traitement viennent du dernier bulletin (salarie.solidarite, alertes).
function _remSolidariteLineHtml(l, selOpts) {
  const o = l.opt || {};
  const id = l.id;
  const fld = (k, lbl, ph) => `<label class="rem-an-fld">${lbl}
      <input type="text" inputmode="decimal" maxlength="8" size="6" value="${esc(String(o[k] ?? ''))}" placeholder="${ph}"
      oninput="onRemAnOpt('${id}','${k}',this.value)"></label>`;
  const etp = parseFloat(document.getElementById('d-etp')?.value) || 100;
  const limite = (Math.round(7 * Math.min(etp, 100)) / 100).toLocaleString('fr-FR');
  const champs = `<label class="rem-an-fld">Date
      <input type="date" value="${esc(o.date || '')}" onchange="onRemAnOpt('${id}','date',this.value,true)"></label>`
    + fld('heures', 'Heures faites ce jour', limite + 'h')
    + fld('semaine', 'Semaine du relevé (vide = calculée)', '')
    + `<label class="rem-an-fld"><input type="checkbox"${o.deja === true ? ' checked' : ''}
      onchange="onRemAnOpt('${id}','deja',this.checked)"> déjà accomplie cette année chez un autre employeur</label>`;
  const m = lastBulletin?.salarie?.solidarite?.mention;
  const detail = `${m ? `${esc(m)}<br>` : ''}<span class="rem-h-base">Journée de travail non rémunérée (C. trav. L3133-7 et L3133-8) dans la limite de 7 h, au prorata pour un temps partiel ; ces heures ne sont ni des heures supplémentaires ou complémentaires ni imputées sur le contingent (L3133-9). Elles sont retirées de leur semaine du relevé ; sans relevé, le salaire ne bouge pas.</span>`;
  return _remLineRow(id, `
        <select class="rem-type-sel" onchange="onRemTypeChange('${id}',this.value)">${selOpts}</select>`, '') + `
      <div class="rem-an-opts">${champs}</div>
      <div class="rem-h-detail" data-rl="${id}">${detail}</div>`;
}

// Fin de CDD (calculs/cdd.rs) : issue du contrat, rémunération des mois
// précédents, taux de 6 % par accord (L1243-9), indemnité prévue par accord
// malgré le cas de recours (L1243-10 1°). Le moteur rend l'indemnité dans
// salarie.fin_cdd.resultat ; il faut aussi « CDD » dans les Paramètres.
const FIN_CDD_TYPE = 'fin_cdd';
const _estFinCdd = type => type === FIN_CDD_TYPE;
const FIN_CDD_ISSUES = [
  ['terme', 'Au terme prévu'], ['commun_accord', 'Rupture d\'un commun accord'],
  ['cdi', 'Poursuite en CDI'], ['refus_cdi', 'Refus d\'un CDI équivalent'],
  ['initiative_salarie', 'Rupture anticipée à l\'initiative du salarié'], ['faute_grave', 'Faute grave'],
  ['force_majeure', 'Force majeure'], ['vacances', 'Jeune pendant ses vacances scolaires'],
];
function getFinCdd() {
  const l = _remLines.find(x => _estFinCdd(x.type));
  if (!l) return null;
  const o = l.opt || {};
  const ant = parseFloat(String(o.ant ?? '').replace(',', '.'));
  const jours = v => { const x = parseFloat(String(v ?? '').replace(',', '.')); return Number.isFinite(x) && x >= 0 ? String(Math.min(x, 400)) : null; };
  return {
    issue: FIN_CDD_ISSUES.some(([v]) => v === o.issue) ? o.issue : 'terme',
    remuneration_anterieure: Number.isFinite(ant) && ant > 0 ? ant.toFixed(2) : null,
    taux_reduit: o.six === true,
    due_par_accord: o.accord === true,
    conges_acquis: jours(o.cacq),
    conges_pris: jours(o.cpris),
    conges_unite: o.cuni === 'ouvres' ? 'ouvres' : 'ouvrables',
  };
}
function _remFinCddLineHtml(l, selOpts) {
  const o = l.opt || {};
  const id = l.id;
  const f = lastBulletin?.salarie?.fin_cdd?.resultat;
  const p = f?.precarite;
  const issue = `<label class="rem-an-fld">Issue du contrat
      <select class="rem-an-sel" onchange="onRemAnOpt('${id}','issue',this.value,true)">${
      FIN_CDD_ISSUES.map(([v, t]) => `<option value="${v}"${(o.issue || 'terme') === v ? ' selected' : ''}>${t}</option>`).join('')}</select></label>`;
  const ant = `<label class="rem-an-fld">Brut versé les mois précédents du contrat (€)
      <input type="text" inputmode="decimal" maxlength="12" size="9" value="${esc(String(o.ant ?? ''))}" placeholder="0"
      oninput="onRemAnOpt('${id}','ant',this.value)"></label>`;
  const chk = (k, lbl) => `<label class="rem-an-fld"><input type="checkbox"${o[k] === true ? ' checked' : ''}
      onchange="onRemAnOpt('${id}','${k}',this.checked)"> ${lbl}</label>`;
  const pct = v => (parseFloat(v) * 100).toLocaleString('fr-FR', { maximumFractionDigits: 2 });
  const ic = f?.iccp;
  const nb = v => parseFloat(v).toLocaleString('fr-FR', { maximumFractionDigits: 2 });
  const jfld = (k, lbl) => `<label class="rem-an-fld">${lbl}
      <input type="text" inputmode="decimal" maxlength="6" size="5" value="${esc(String(o[k] ?? ''))}" placeholder="—"
      oninput="onRemAnOpt('${id}','${k}',this.value)"></label>`;
  const unite = `<label class="rem-an-fld">en jours
      <select class="rem-an-sel" onchange="onRemAnOpt('${id}','cuni',this.value,true)">${
      [['ouvrables', 'ouvrables'], ['ouvres', 'ouvrés']].map(([v, t]) => `<option value="${v}"${(o.cuni || 'ouvrables') === v ? ' selected' : ''}>${t}</option>`).join('')}</select></label>`;
  const total = (p ? parseFloat(p.montant) : 0) + (ic ? parseFloat(ic.montant) : 0);
  const detail = (p ? `Fin de contrat : ${fmt(p.base)} × ${pct(p.taux)} % = <b>${fmt(p.montant)}</b> (${fmt(p.anterieure)} les mois précédents + ${fmt(p.du_mois)} ce mois)<br>` : '')
    + (ic ? `Congés non pris${ic.jours_restants ? ` (${nb(ic.jours_restants)} j)` : ''} : dixième ${fmt(ic.dixieme)}${ic.maintien ? `, maintien ${fmt(ic.maintien)}` : ''} → <b>${fmt(ic.montant)}</b><br>` : '')
    + (_params.cdd ? '' : '<b>Choisissez « CDD » dans les Paramètres.</b><br>')
    + '<span class="rem-h-base">Indemnité de fin de contrat : 10 % de la rémunération brute totale versée pendant le contrat (C. trav. L1243-8), 6 % si un accord le prévoit avec des contreparties de formation (L1243-9). Non due en cas de poursuite en CDI, ni dans les cas de L1243-10 : contrat saisonnier, d\'usage ou aidé (sauf accord plus favorable), jeune en vacances, refus d\'un CDI équivalent, rupture anticipée à l\'initiative du salarié, faute grave, force majeure.<br>Congés non pris : indemnité compensatrice due quelle que soit l\'issue, sauf poursuite en CDI (L1242-16, L3141-28) ; le plus favorable du dixième de la rémunération du contrat, indemnité de fin de contrat comprise, et du maintien du salaire (L3141-24). Jours acquis : 2,5 jours ouvrables par mois de travail effectif (L3141-3) ; jours pris : ceux du contrat, ce mois compris.</span>';
  return _remLineRow(id, `
        <select class="rem-type-sel" onchange="onRemTypeChange('${id}',this.value)">${selOpts}</select>`, total ? fmt(total) : '') + `
      <div class="rem-an-opts">${issue}${ant}</div>
      <div class="rem-an-opts">${chk('six', 'taux de 6 % par accord (L1243-9)')}${chk('accord', 'due par accord malgré le cas de recours')}</div>
      <div class="rem-an-opts">${jfld('cacq', 'Congés acquis sur le contrat')}${jfld('cpris', 'déjà pris')}${unite}</div>
      <div class="rem-h-detail" data-rl="${id}">${detail}</div>`;
}

// Ligne « Commission sur chiffre d'affaires » (lot D). Montant et détail
// viennent du dernier bulletin (élément COMMISSION_BAREME, salarie.commission_bareme).
function _remCommissionLineHtml(l, selOpts) {
  const o = l.opt || {};
  const id = l.id;
  const fld = (k, lbl, ph) => `<label class="rem-an-fld">${lbl}
      <input type="text" inputmode="decimal" maxlength="12" size="8" value="${esc(String(o[k] ?? ''))}" placeholder="${ph}"
      oninput="onRemAnOpt('${id}','${k}',this.value)"></label>`;
  const tranches = Array.from({ length: COMMISSION_TRANCHES }, (_, i) =>
    fld('j' + i, `Tranche ${i + 1} : jusqu'à (€)`, i === COMMISSION_TRANCHES - 1 ? 'sans limite' : '') + fld('t' + i, 'taux (%)', '')).join('');
  const el = (lastBulletin?.salarie?.elements || []).find(e => e.code === 'COMMISSION_BAREME');
  const det = lastBulletin?.salarie?.commission_bareme?.detail || [];
  const pct = v => (parseFloat(v) * 100).toLocaleString('fr-FR', { maximumFractionDigits: 3 });
  const detail = (det.length ? det.map(p => `${fmt(p.assiette)} de ${fmt(p.de)} à ${p.a == null ? 'au-delà' : fmt(p.a)} × ${pct(p.taux)} % = <b>${fmt(p.montant)}</b>`).join('<br>') + '<br>' : '')
    + '<span class="rem-h-base">Barème du contrat, progressif : chaque part du chiffre d\'affaires prend le taux de sa tranche. Dernière borne vide = tranche sans limite.</span>';
  return _remLineRow(id, `
        <select class="rem-type-sel" onchange="onRemTypeChange('${id}',this.value)">${selOpts}</select>`, el ? fmt(el.montant) : '') + `
      <div class="rem-an-opts">${fld('ca', 'Chiffre d\'affaires du mois (€)', '19 000')}</div>
      <div class="rem-an-opts">${tranches}</div>
      <div class="rem-h-detail" data-rl="${id}">${detail}</div>`;
}

// Ligne « Astreinte » (lot F4). Montant = indemnité rendue par le dernier
// bulletin (élément ASTREINTE) ; les interventions passent par le relevé.
function _remAstreinteLineHtml(l, selOpts) {
  const o = l.opt || {};
  const id = l.id;
  const fld = (k, lbl, ph) => `<label class="rem-an-fld">${lbl}
      <input type="text" inputmode="decimal" maxlength="8" size="6" value="${esc(String(o[k] ?? ''))}" placeholder="${ph}"
      oninput="onRemAnOpt('${id}','${k}',this.value)"></label>`;
  const champs = fld('heures', 'Heures d\'astreinte du mois', '48h')
    + fld('comp', 'Contrepartie financière (€)', '0')
    + fld('repos', 'Ou repos compensateur (h)', '0');
  const inter = Array.from({ length: RELEVE_SEMAINES }, (_, i) => fld('i' + i, `Interv. sem. ${i + 1}`, '0h00')).join('');
  const el = (lastBulletin?.salarie?.elements || []).find(e => e.code === 'ASTREINTE');
  const detail = `${el ? `${esc(el.libelle)} = <b>${fmt(el.montant)}</b><br>` : ''}<span class="rem-h-base">Contrepartie fixée par l'accord ou, à défaut, par l'employeur (C. trav. L3121-11 et 12). Interventions = travail effectif (L3121-9) : ajoutées à leur semaine du relevé d'heures, puis payées en heures supplémentaires ou complémentaires ; sans relevé, la semaine est prise à l'horaire du contrat.</span>`;
  return _remLineRow(id, `
        <select class="rem-type-sel" onchange="onRemTypeChange('${id}',this.value)">${selOpts}</select>`, el ? fmt(el.montant) : '') + `
      <div class="rem-an-opts">${champs}</div>
      <div class="rem-an-opts">${inter}</div>
      <div class="rem-h-detail" data-rl="${id}">${detail}</div>`;
}

// Ligne « Forfait jours » (lot F3). Le montant affiché est celui du rachat
// rendu par le dernier bulletin (élément FORFAIT_RACHAT).
function _remForfaitLineHtml(l, selOpts) {
  const o = l.opt || {};
  const id = l.id;
  const fld = (k, lbl, ph, extra = '') => `<label class="rem-an-fld">${lbl}
      <input type="text" inputmode="decimal" maxlength="8" size="6" value="${esc(String(o[k] ?? ''))}" placeholder="${ph}" ${extra}
      oninput="onRemAnOpt('${id}','${k}',this.value)"></label>`;
  const champs = fld('jours', 'Jours du forfait (218 au plus)', '218')
    + fld('rachetes', 'Jours de repos rachetés ce mois', '0')
    + fld('maj', 'Majoration de l\'avenant (%)', '10')
    + fld('valeur', 'Valeur d\'une journée (€)', 'auto');
  const date = (k, lbl) => `<label class="rem-an-fld">${lbl}
      <input type="date" value="${esc(String(o[k] ?? ''))}" oninput="onRemAnOpt('${id}','${k}',this.value)" onchange="onRemAnOpt('${id}','${k}',this.value)"></label>`;
  const dates = date('entree', 'Entrée dans le mois (1er jour)') + date('sortie', 'Sortie dans le mois (dernier jour)');
  const el = (lastBulletin?.salarie?.elements || []).find(e => e.code === 'FORFAIT_RACHAT');
  const hc = (lastBulletin?.salarie?.elements || []).find(e => e.code === 'FORFAIT_HORS_CONTRAT');
  const jours = parseInt(o.jours, 10);
  const mention = jours > 0 ? `Mention du bulletin : forfait annuel en jours, ${jours} jours (C. trav. R3243-1). ` : '';
  const detail = `${el ? `${esc(el.libelle)} = <b>${fmt(el.montant)}</b><br>` : ''}${hc ? `${esc(hc.libelle)} = <b>− ${fmt(-hc.montant)}</b><br>` : ''}<span class="rem-h-base">${mention}Pas d'heures supplémentaires ni complémentaires en forfait jours (L3121-62) ; rachat de repos majoré d'au moins 10 % (L3121-59). Valeur d'une journée vide : salaire de base × 12 ÷ jours du forfait (usage, la loi ne la fixe pas). Absence (hors congés payés) : retenue par jour ouvré au salaire × 12 ÷ (jours du forfait + 25 + fériés en semaine), méthode d'usage. Entrée ou sortie dans le mois : les jours ouvrés hors contrat sont retenus de la même façon (méthode choisie, la loi renvoie à l'accord).</span>`;
  return _remLineRow(id, `
        <select class="rem-type-sel" onchange="onRemTypeChange('${id}',this.value)">${selOpts}</select>`, el ? fmt(el.montant) : '') + `
      <div class="rem-an-opts">${champs}</div>
      <div class="rem-an-opts">${dates}</div>
      <div class="rem-h-detail" data-rl="${id}">${detail}</div>`;
}

// Ligne « après le net » (lot I). Les options passent par onRemAnOpt, qui
// n'a rien de propre aux avantages en nature.
function _remApresLineHtml(l, selOpts) {
  const t = APRES_TYPES[l.type];
  const o = l.opt || {};
  const id = l.id;
  const num = (k, lbl, step, ph) => `<label class="rem-an-fld">${lbl}
      <input type="number" min="0" step="${step}" value="${o[k] ?? ''}" placeholder="${ph}"
      oninput="onRemAnOpt('${id}','${k}',this.value)"></label>`;
  // Personnes à charge : un seul barème pour la saisie et la pension, donc un
  // seul champ, sur la ligne de saisie (ou de pension s'il n'y a pas de saisie).
  const pacIci = l.type === 'saisie_salaire'
    || (l.type === 'pension_alimentaire' && !_remLines.some(x => x.type === 'saisie_salaire'));
  const opts = l.type === 'titres_restaurant'
      ? num('valeur', 'Valeur d\'un titre (€)', 0.01, '0.00') + num('part', 'Part patronale (%, 50 à 60)', 1, '50')
    : pacIci ? num('pac', 'Personnes à charge', 1, '0')
    : '';
  // Ligne rendue par le dernier bulletin calculé : frais pour le transport,
  // retenue sur le net pour le reste.
  const b = lastBulletin;
  const rendu = l.type === 'transport_public'
    ? (b?.frais_professionnels || []).find(f => f.code === t.code)
    : (b?.apres_net || []).find(x => x.code === t.code);
  const nature = l.type === 'transport_public' ? 'versé en net, hors brut'
    : l.type === 'titres_restaurant' ? 'part salariale, retenue sur le net'
    : 'retenu après l\'impôt';
  const calcul = !rendu ? '' : l.type === 'transport_public'
    ? `${(parseFloat(rendu.nombre) * 100).toLocaleString('fr-FR')} % × ${fmt(rendu.montant_unitaire)} = ${fmt(rendu.montant)}`
    : l.type === 'saisie_salaire' && !(parseFloat(l.amount) > 0) ? `quotité saisissable : ${fmt(rendu.montant)}`
    : (rendu.calcul || '');
  // Titres : la part patronale au-delà de la limite entre au brut (ligne
  // d'avantage du back) ; c'est le seul montant de ces lignes dans la colonne.
  const excedent = l.type === 'titres_restaurant'
    ? (b?.avantages_nature || []).find(a => a.code === 'TITRES_RESTAURANT_EXCEDENT') : null;
  const detail = rendu ? `${esc(calcul)}${calcul ? ' ' : ''}<span class="rem-h-base">(${nature})</span>${excedent
    ? `<br>${esc(excedent.calcul)} <span class="rem-h-base">(part patronale au-delà de l'exonération, ajoutée au brut)</span>` : ''}` : '';
  return _remLineRow(id, `
        <select class="rem-type-sel" onchange="onRemTypeChange('${id}',this.value)">${selOpts}</select>
        <input type="number" class="rem-amt-inp" value="${l.amount || ''}" placeholder="${t.ph}" min="0" step="${t.step}" inputmode="decimal"
               oninput="onRemAmountChange('${id}',this.value)" />
        <span class="rem-h-unit">${t.unite}</span>`, excedent ? fmt(excedent.montant) : '') + (opts ? `
      <div class="rem-an-opts">${opts}</div>` : '') + (detail ? `
      <div class="rem-h-detail" data-rl="${id}">${detail}</div>` : '');
}

// Option d'un avantage en nature. `rerendre` pour ce qui change la forme de la
// saisie (méthode, achat/location, électrique…) ; sinon on ne touche pas au
// DOM pour garder le focus.
window.onRemAnOpt = function(id, k, v, rerendre) {
  const l = _remLines.find(x => x.id === id);
  if (!l) return;
  l.opt = { ...(l.opt || {}), [k]: v };
  if (rerendre || typeof v === 'boolean') _reRenderRemInPlace();
  _triggerRecalculate();
};

window.onRemTypeChange = function(id, val) {
  const l = _remLines.find(l => l.id === id);
  if (l) { if (_estAN(l.type) !== _estAN(val) || l.type !== val) l.opt = {}; l.type = val; }
  // Le passage euros ↔ heures change la nature de la ligne (placeholder, indice) :
  // on re-rend en place puis on relance le calcul.
  _reRenderRemInPlace();
  _triggerRecalculate();
};

window.onRemAmountChange = function(id, val) {
  const l = _remLines.find(l => l.id === id);
  if (l) l.amount = parseFloat(val) || 0;
  // Mise à jour immédiate du détail et du total sans re-render (évite de tuer le focus input)
  if (l && _estHeure(l.type)) {
    const etp = _params.etp;
    document.querySelectorAll(`.rem-h-detail[data-rl="${id}"]`)
      .forEach(el => { el.innerHTML = _remHeureDetail(l, etp); });
  }
  // Montant en euros de la ligne (les avantages et les frais attendent le back).
  if (l && !_estAN(l.type) && !_estFrais(l.type) && !_estApres(l.type)) {
    document.querySelectorAll(`.rem-line-val[data-rlv="${id}"]`)
      .forEach(el => { el.textContent = _remLineGain(l, _params.etp); });
  }
  const total = getRemDisplayTotal();
  ['d', 'm'].forEach(p => {
    const row = document.querySelector(`#rem-result-${p} .rem-total-row`);
    if (!row) return;
    row.style.display = 'flex';
    const valEl = row.querySelector('.rem-total-val');
    if (valEl) valEl.textContent = fmt(total);
  });
  _triggerRecalculate();
};

function _reRenderRemInPlace() {
  const dBlock = document.getElementById('rem-result-d');
  if (dBlock) dBlock.innerHTML = buildRemSection();
  const mBlock = document.getElementById('rem-result-m');
  if (mBlock) mBlock.innerHTML = buildRemSectionMobile();
  _jaugeSurveiller();
}

let _recalcTimer = null;
function _triggerRecalculate() {
  clearTimeout(_recalcTimer);
  // Recalcul depuis le formulaire de la vue affichée : sur mobile, lire le
  // formulaire bureau écrasait le brut saisi sans clic sur CALCULER.
  const source = document.body.classList.contains('is-mobile') ? 'mobile' : 'desktop';
  _recalcTimer = setTimeout(() => calculate(source), 350);
}
// Exposé pour les handlers inline (onchange) du HTML (module → scope non global).
window._triggerRecalculate = _triggerRecalculate;

// Synchronise un paramètre entre les deux formulaires (desktop ↔ mobile).
// Gère les checkboxes ET les selects (canton, tarif-is).
window.syncParam = function(paramName, value) {
  if (paramName === 'ccn-classe' && !_ccnClasses) _ccnClasseAttente = value;
  ['d', 'm'].forEach(prefix => {
    const el = document.getElementById(`${prefix}-${paramName}`);
    if (!el) return;
    if (el.type === 'checkbox') {
      if (el.checked !== value) el.checked = value;
    } else {
      // select ou autre input
      if (el.value !== value) el.value = value;
    }
  });
  if (paramName === 'ccn') _majClasseCcn(value);
  // Prévoyance à deux taux : les cases de la tranche B n'apparaissent qu'alors.
  // Mutuelle dispensée : pas de taux à saisir.
  if (paramName === 'prev-assiette') ['d', 'm'].forEach(p => {
    const r = document.getElementById(`${p}-prev-t2-row`); if (r) r.hidden = value !== 't1_t2';
  });
  if (paramName === 'mut-assiette') ['d', 'm'].forEach(p => ['mut-sal', 'mut-pat'].forEach(k => {
    const e = document.getElementById(`${p}-${k}`); if (e) e.hidden = value === 'dispense';
    const m = document.getElementById(`${p}-mut-motif`); if (m) m.hidden = value !== 'dispense';
  }));
  // CDD : le cas de recours n'apparaît qu'alors.
  if (paramName === 'contrat') ['d', 'm'].forEach(p => {
    const r = document.getElementById(`${p}-cdd-motif-row`); if (r) r.hidden = value !== 'cdd';
  });
};

// ── Classement conventionnel (IDCC 0016) ─────────────────────────────────────
// Liste des coefficients dont le minimum est en base (ccn_minima), chargée au
// premier choix de la convention. Une valeur posée avant l'arrivée de la liste
// (lien partagé) attend dans _ccnClasseAttente.
let _ccnClasses = null, _ccnClasseAttente = '';
async function _majClasseCcn(idcc) {
  const actif = idcc === '0016';
  ['d', 'm'].forEach(p => { const r = document.getElementById(`${p}-ccn-classe-row`); if (r) r.hidden = !actif; });
  if (!actif || _ccnClasses) return;
  try { _ccnClasses = await api('classifications_ccn', { idcc: '0016' }); }
  catch { _ccnClasses = []; }
  const groupes = new Map();
  for (const c of _ccnClasses) {
    const g = `${c.branche_libelle} — ${(CCN_CATEGORIES.find(k => k[0] === c.categorie) || [, c.categorie])[1]}`;
    if (!groupes.has(g)) groupes.set(g, []);
    const emploi = c.emploi && c.emploi !== c.coefficient ? ` · ${c.emploi.split(' ; ')[0]}` : '';
    groupes.get(g).push(`<option value="${esc(`${c.branche}|${c.categorie}|${c.coefficient}`)}">${esc(c.coefficient + emploi)}</option>`);
  }
  const html = '<option value="">— non précisé —</option>'
    + [...groupes].map(([g, o]) => `<optgroup label="${esc(g)}">${o.join('')}</optgroup>`).join('');
  ['d', 'm'].forEach(p => {
    const el = document.getElementById(`${p}-ccn-classe`);
    if (el) { el.innerHTML = html; el.value = _ccnClasseAttente; }
  });
}

// ── Absence maladie ordinaire ─────────────────────────────────────────────────

let _absence = null;
// { active, type, dateDebut, dateFin, methode, joursType, heuresMois }

// Calcule Pâques (algorithme de Gauss/Meeus)
function _paquesDate(annee) {
  const a = annee % 19, b = Math.floor(annee / 100), c = annee % 100;
  const d = Math.floor(b / 4), e = b % 4, f = Math.floor((b + 8) / 25);
  const g = Math.floor((b - f + 1) / 3), h = (19 * a + b - d - g + 15) % 30;
  const i = Math.floor(c / 4), k = c % 4;
  const l = (32 + 2 * e + 2 * i - h - k) % 7;
  const m = Math.floor((a + 11 * h + 22 * l) / 451);
  const mois = Math.floor((h + l - 7 * m + 114) / 31);
  const jour = ((h + l - 7 * m + 114) % 31) + 1;
  return new Date(annee, mois - 1, jour);
}

function _joursFeries(annee) {
  const paques = _paquesDate(annee);
  const add = (d, n) => { const r = new Date(d); r.setDate(r.getDate() + n); return r; };
  const fmt = d => `${d.getFullYear()}-${String(d.getMonth()+1).padStart(2,'0')}-${String(d.getDate()).padStart(2,'0')}`;
  return new Set([
    `${annee}-01-01`, `${annee}-05-01`, `${annee}-05-08`,
    `${annee}-07-14`, `${annee}-08-15`, `${annee}-11-01`,
    `${annee}-11-11`, `${annee}-12-25`,
    fmt(add(paques, 1)),   // Lundi de Pâques
    fmt(add(paques, 39)),  // Ascension
    fmt(add(paques, 50)),  // Lundi de Pentecôte
  ]);
}

function _countJoursCalendaires(debut, fin) {
  const d1 = new Date(debut), d2 = new Date(fin);
  return Math.round((d2 - d1) / 86400000) + 1;
}

function _countJoursOuvrables(debut, fin) {
  const d1 = new Date(debut), d2 = new Date(fin);
  const feries = _joursFeries(d1.getFullYear());
  let n = 0, cur = new Date(d1);
  while (cur <= d2) {
    const dow = cur.getDay();
    const key = `${cur.getFullYear()}-${String(cur.getMonth()+1).padStart(2,'0')}-${String(cur.getDate()).padStart(2,'0')}`;
    if (dow !== 0 && !feries.has(key)) n++; // 0 = dimanche
    cur.setDate(cur.getDate() + 1);
  }
  return n;
}

function _countJoursOuvres(debut, fin) {
  const d1 = new Date(debut), d2 = new Date(fin);
  const feries = _joursFeries(d1.getFullYear());
  let n = 0, cur = new Date(d1);
  while (cur <= d2) {
    const dow = cur.getDay();
    const key = `${cur.getFullYear()}-${String(cur.getMonth()+1).padStart(2,'0')}-${String(cur.getDate()).padStart(2,'0')}`;
    if (dow !== 0 && dow !== 6 && !feries.has(key)) n++; // 0 = dim, 6 = sam
    cur.setDate(cur.getDate() + 1);
  }
  return n;
}

function _joursCalMois(dateStr) {
  const d = new Date(dateStr);
  return new Date(d.getFullYear(), d.getMonth() + 1, 0).getDate();
}

// ── Frises visuelles du maintien de salaire et des IJSS ───────────────────────
// Une case = un jour calendaire de l'arrêt, disposée sur une grille de 7 colonnes
// alignée sur les vrais jours de la semaine (lundi→dimanche). La CLASSIFICATION de
// chaque jour vient du backend (AbsenceResult.frise_maintien / frise_ijss) : les
// carrés colorés collent donc exactement aux montants calculés.

const _FRISE_LOCALE = { fr: 'fr-FR', en: 'en-GB', de: 'de-DE', nl: 'nl-NL', it: 'it-IT', es: 'es-ES' };

// Parse une date ISO "YYYY-MM-DD" en Date LOCALE (minuit local) — évite le
// décalage de fuseau de new Date("YYYY-MM-DD") (interprété en UTC).
function _parseISO(s) {
  const [y, m, d] = String(s).split('-').map(Number);
  return new Date(y, (m || 1) - 1, d || 1);
}

// Date longue sans jour de semaine ("12 janvier 2026"), localisée.
function _friseFmtDate(d, locale) {
  return d.toLocaleDateString(locale, { day: 'numeric', month: 'long', year: 'numeric' });
}

// Traduction d'un libellé de frise : dictionnaire statique, repli français.
function _friseTr(fr) {
  return (_currentLang === 'fr' ? null : trStatic(fr, _currentLang)) || fr;
}

// Taux décimal ("0.90", "0.6666") → pourcentage lisible ("90", "66,66").
function _frisePct(v) {
  const n = parseFloat(v) || 0;
  return String(Math.round(n * 10000) / 100).replace('.', ',');
}

// En-têtes des 7 colonnes (initiales des jours), localisés. Semaine de référence
// démarrant le lundi 1er janvier 2024.
function _friseWeekHeads(locale) {
  const monday = new Date(2024, 0, 1);
  const out = [];
  for (let i = 0; i < 7; i++) {
    const d = new Date(monday);
    d.setDate(monday.getDate() + i);
    out.push(d.toLocaleDateString(locale, { weekday: 'narrow' }));
  }
  return out;
}

// Légende (infobulle) d'une case selon la grille ('maintien'|'ijss') et le code.
function _friseLegende(kind, code, a) {
  const at = a.type_arret === 'pro';
  if (kind === 'maintien') {
    switch (code) {
      case 'carence': return _friseTr('Carence de maintien');
      case 't1':      return `${_friseTr('Maintien à')} ${_frisePct(a.taux_maintien_t1)} %`;
      case 't2':      return `${_friseTr('Maintien à')} ${_frisePct(a.taux_maintien_t2)} %`;
      default:        return _friseTr('Non indemnisé (week-end/férié ou hors barème)');
    }
  }
  const base = _friseTr(at ? 'du SJR' : 'du SJB');
  switch (code) {
    case 'carence': return _friseTr('Carence IJSS (3 jours)');
    case 'ijss1':   return `${_friseTr('IJSS à')} ${_frisePct(a.taux_ijss_t1)} % ${base}`;
    case 'ijss2':   return `${_friseTr('IJSS à')} ${_frisePct(a.taux_ijss_t2)} % ${base}`;
    // 'hors' : jour indemnisé par la CPAM, mais hors subrogation → absent du bulletin.
    default:        return _friseTr('Hors subrogation — IJSS versées directement par la CPAM');
  }
}

// Grille d'une frise : en-têtes de jours + décalage du 1er jour + carrés colorés.
// `mois` (optionnel) = { year, month } du mois de paie : les cases de ce mois
// sont encadrées, celles des autres mois atténuées (arrêt à cheval sur plusieurs mois).
function _friseGrid(codes, kind, a, startDate, mois) {
  const locale = _FRISE_LOCALE[_currentLang] || 'fr-FR';
  const start = _parseISO(startDate);
  const offset = (start.getDay() + 6) % 7; // lundi = 0
  const heads = _friseWeekHeads(locale)
    .map(h => `<span class="frise-head">${esc(h)}</span>`).join('');
  const empties = Array.from({ length: offset },
    () => `<span class="frise-sq frise-sq--empty"></span>`).join('');
  const squares = codes.map((code, i) => {
    let mCls = '';
    if (mois) {
      const day = new Date(start); day.setDate(start.getDate() + i);
      const inMonth = day.getFullYear() === mois.year && day.getMonth() === mois.month;
      mCls = inMonth ? ' frise-sq--in' : ' frise-sq--out';
    }
    return `<span class="frise-sq frise-sq--${esc(code)}${mCls}" title="${esc(_friseLegende(kind, code, a))}"></span>`;
  }).join('');
  return `<div class="frise-grid">${heads}${empties}${squares}</div>`;
}

// Coût employeur des SEULS jours d'arrêt tombant sur ce bulletin. Le brut du
// mois se scinde en deux parts additives : les jours travaillés (base − retenue)
// et l'arrêt (maintien − IJSS brutes − ajustement de garantie du net). On ne
// retient que la seconde, majorée de sa quote-part de charges patronales
// (allègements déduits) — les charges n'étant pas linéaires (Fillon, plafonds),
// leur ventilation se fait au prorata du brut. Les IJSS nettes n'y figurent pas :
// avancées au salarié puis remboursées par la Sécurité sociale, elles sont
// neutres pour l'employeur.
// Contrôle : sur un arrêt couvrant tout le mois, le résultat retombe exactement
// sur le coût total employeur du bulletin.
function _coutAbsencePeriode(b) {
  const a = b?.absence;
  if (!a) return null;
  const n = v => parseFloat(v) || 0;
  const maintien = n(a.maintien), ijssBrut = n(a.ijss_brut), ajust = n(a.ajustement_net);
  const brut     = n(b.brut);
  const brutAbs  = Math.round((maintien - ijssBrut - ajust) * 100) / 100;
  const totalPat = (b.cotisations || []).reduce((s, c) => s + n(c.montant_pat), 0);
  const tauxPat  = brut > 0 ? totalPat / brut : 0;
  const quotePat = Math.round(brutAbs * tauxPat * 100) / 100;
  return {
    maintien, ijssBrut, ajust, brutAbs, tauxPat, quotePat,
    cout: Math.round((brutAbs + quotePat) * 100) / 100,
  };
}

// Bloc complet inséré avant la ligne « Retenue absence » : en-tête daté, frise du
// maintien, frise des IJSS, puis perte salarié (net avant impôt) et coût employeur.
function _buildAbsenceViz(absInfo, absState) {
  if (!absInfo || absInfo.type_arret === 'sans_solde' || absInfo.type_arret === 'greve') return '';
  const fm = Array.isArray(absInfo.frise_maintien) ? absInfo.frise_maintien : [];
  const fi = Array.isArray(absInfo.frise_ijss) ? absInfo.frise_ijss : [];
  const startDate = absState?.dateDebut;
  if ((fm.length === 0 && fi.length === 0) || !startDate) return '';

  const locale = _FRISE_LOCALE[_currentLang] || 'fr-FR';
  const start = _parseISO(startDate);
  const end   = absState?.dateFin ? _parseISO(absState.dateFin) : start;
  const dateLabel = start.toLocaleDateString(locale,
    { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' });

  // Mois de paie : si l'arrêt déborde (avant et/ou après), on encadre les jours
  // du mois dans les frises et on affiche un encadré rappelant les jours retenus.
  const pay = _parseISO(getDatePaie());
  const payYear = pay.getFullYear(), payMonth = pay.getMonth();
  const monthStart = new Date(payYear, payMonth, 1);
  const monthEnd   = new Date(payYear, payMonth + 1, 0);
  const hasSpill = start < monthStart || end > monthEnd;
  const mois = hasSpill ? { year: payYear, month: payMonth } : null;
  const effStart = start < monthStart ? monthStart : start;
  const effEnd   = end   > monthEnd   ? monthEnd   : end;
  const encadre = hasSpill ? `
      <div class="frise-note">
        <div class="frise-note-title">${_friseTr('Arrêt à cheval sur plusieurs mois')}</div>
        <div class="frise-note-line">${_friseTr('Jours retenus sur ce bulletin')} : ${esc(_friseFmtDate(effStart, locale))} → ${esc(_friseFmtDate(effEnd, locale))}</div>
        <div class="frise-note-line frise-note-dim">${_friseTr('Le reste de l\'arrêt figure sur les autres bulletins de paie.')}</div>
      </div>` : '';

  const net    = parseFloat(lastBulletin?.net_a_payer) || 0;
  const netRef = parseFloat(absInfo.net_reference) || 0;
  const perte  = Math.max(0, netRef - net);
  // Coût employeur des seuls jours d'arrêt de ce bulletin (jamais le mois entier).
  const coutAbs = _coutAbsencePeriode(lastBulletin)?.cout ?? 0;

  // Les deux frises sont toujours affichées : sans maintien (ancienneté < 1 an,
  // maintien épuisé) ou hors subrogation, leurs jours restent en cases vides
  // (« hors ») pour montrer que l'employeur ne verse rien.
  const friseMaintien = fm.length
    ? `<div class="frise-wrap"><div class="frise-title">${_friseTr('Maintien de salaire')}</div>${_friseGrid(fm, 'maintien', absInfo, startDate, mois)}</div>`
    : '';
  const friseIjss = fi.length
    ? `<div class="frise-wrap"><div class="frise-title">${_friseTr('Indemnités journalières (IJSS)')}</div>${_friseGrid(fi, 'ijss', absInfo, startDate, mois)}</div>`
    : '';
  _fmStore['TOT_PERTE_ABSENCE'] = { type: 'total', which: 'perte_absence' };
  _fmStore['TOT_COUT_ABSENCE']  = { type: 'total', which: 'cout_absence' };
  const perteCard = `<div class="frise-card"><span class="frise-card-lbl">${_friseTr('Perte de salaire (net avant impôt)')}</span><span class="frise-card-val c-red" style="cursor:pointer" onclick="showFormula('TOT_PERTE_ABSENCE')">− ${fmt(perte)}${buildFormulaStar('TOT_PERTE_ABSENCE')}</span></div>`;
  const coutCard  = `<div class="frise-card"><span class="frise-card-lbl">${_friseTr('Coût réel employeur de l\'absence')}</span><span class="frise-card-val c-pat" style="cursor:pointer" onclick="showFormula('TOT_COUT_ABSENCE')">${fmt(coutAbs)}${buildFormulaStar('TOT_COUT_ABSENCE')}</span></div>`;
  // Maintien, IJSS, perte salarié, coût employeur alignés sur une même ligne.
  return `<div class="frise-block">
      <div class="frise-start">${_friseTr('Début de l\'arrêt')} : ${esc(dateLabel)}</div>
      ${encadre}
      <div class="frise-row">${friseMaintien}${friseIjss}${perteCard}${coutCard}</div>
    </div>`;
}

function _calcRetenue(brut, abs) {
  if (!abs || !abs.dateDebut || !abs.dateFin) return 0;
  const heuresMois = _params.hMois;
  let nbJours, diviseur;
  switch (abs.methode) {
    case 'calendaire':
      nbJours  = _countJoursCalendaires(abs.dateDebut, abs.dateFin);
      diviseur = _joursCalMois(abs.dateDebut);
      break;
    // Jours moyens : le diviseur dépend du choix ouvré/ouvrable (toggle).
    case 'moyens':
      if (abs.joursType === 'ouvrables') {
        nbJours  = _countJoursOuvrables(abs.dateDebut, abs.dateFin);
        diviseur = 26;
      } else {
        nbJours  = _countJoursOuvres(abs.dateDebut, abs.dateFin);
        diviseur = 21.67;
      }
      break;
    // Anciens codes conservés par compatibilité (réglages mémorisés)
    case 'ouvrables':
      nbJours  = _countJoursOuvrables(abs.dateDebut, abs.dateFin);
      diviseur = 26;
      break;
    case 'ouvres':
      nbJours  = _countJoursOuvres(abs.dateDebut, abs.dateFin);
      diviseur = 21.67;
      break;
    case 'heures': {
      // Heures réelles : retenue = brut × heures d'absence ÷ horaire mensuel
      // (151,67 h temps plein) — 7 h/jour ouvré, 35/6 h/jour ouvrable.
      const ouvrables = abs.joursType === 'ouvrables';
      const joursAbs = ouvrables
        ? _countJoursOuvrables(abs.dateDebut, abs.dateFin)
        : _countJoursOuvres(abs.dateDebut, abs.dateFin);
      const hJour = heuresMois * 12 / 52 / (ouvrables ? 6 : 5);
      nbJours  = joursAbs * hJour; // heures d'absence
      diviseur = heuresMois;
      break;
    }
    default:
      return 0;
  }
  if (diviseur <= 0) return 0;
  return Math.round(brut * nbJours / diviseur * 100) / 100;
}

// Indemnité de congés payés estimée côté client (miroir de conges_payes.rs) :
// MAX(maintien = retenue ; dixième = 12 × brut ÷ 10 × jours pris ÷ jours acquis).
// Aperçu seulement : le moteur trie les primes par nature (lot D).
// Le prorata du dixième se compte toujours en jours ouvrés (25/an) ou
// ouvrables (30/an), jamais en calendaire.
function _calcIndemniteCP(brut, abs) {
  if (!abs || !abs.dateDebut || !abs.dateFin) return null;
  const maintien = _calcRetenue(brut, abs);
  const ouvrables = abs.joursType === 'ouvrables';
  const jours10 = ouvrables
    ? _countJoursOuvrables(abs.dateDebut, abs.dateFin)
    : _countJoursOuvres(abs.dateDebut, abs.dateFin);
  const acquis = ouvrables ? 30 : 25;
  const dixieme = Math.round(brut * 12 / 10 * jours10 / acquis * 100) / 100;
  return dixieme > maintien
    ? { maintien, dixieme, indemnite: dixieme, methode: 'dixieme' }
    : { maintien, dixieme, indemnite: maintien, methode: 'maintien' };
}

function _absenceStats(abs) {
  if (!abs || !abs.dateDebut || !abs.dateFin) return null;
  const cal  = _countJoursCalendaires(abs.dateDebut, abs.dateFin);
  const ouv  = _countJoursOuvrables(abs.dateDebut, abs.dateFin);
  const ouvr = _countJoursOuvres(abs.dateDebut, abs.dateFin);
  const heuresMois = _params.hMois;
  const salaireH   = _remBase > 0 ? (_remBase / heuresMois) : 0;
  const diviseurJ  = abs.methode === 'calendaire' ? _joursCalMois(abs.dateDebut)
                   : abs.methode === 'moyens'     ? (abs.joursType === 'ouvrables' ? 26 : 21.67)
                   : abs.methode === 'ouvrables'  ? 26
                   : abs.methode === 'ouvres'     ? 21.67
                   : (abs.joursType === 'ouvrables' ? 26 : 65 / 3); // heures : ÷151,67 h ⇔ 26 ouvrables / 21,67 ouvrés
  const salaireJ   = diviseurJ > 0 ? Math.round(_remBase / diviseurJ * 100) / 100 : 0;
  return { cal, ouv, ouvr, salaireH: Math.round(salaireH * 100) / 100, salaireJ };
}

function _absenceLibelle(abs) {
  if (!abs) return '';
  const prefixe = { maladie: 'maladie', conge: 'congés payés', sans_solde: 'congé sans solde', greve: 'non rémunérée', pro: 'AT/MP' }[abs.type] || 'maladie';
  if (abs.methode === 'moyens') {
    return `${prefixe} · ${abs.joursType === 'ouvrables' ? '÷26 ouvrables' : '÷21,67 ouvrés'}`;
  }
  const labels = { calendaire: 'jours cal.', ouvrables: '÷26 ouvrables', ouvres: '÷21,67 ouvrés', heures: 'heures réelles' };
  return `${prefixe} · ${labels[abs.methode] || abs.methode}`;
}

// Lot G — compteurs N-1 et N, en jours de l'unité du décompte (ouvrés ou
// ouvrables). Vide = estimé par le moteur (calculs/conges_payes.rs) : N-1
// complet, N au prorata des mois depuis le 1er juin (R3141-4), mois du congé
// compris, comme le pied du bulletin PDF.
const CP_CHAMPS = ['n1_acquis', 'n1_pris', 'n1_reference', 'n_acquis', 'n_pris', 'n_reference'];
function _cpCompteursPayload() {
  const v = _absence?.cp || {};
  const nb = x => { const n = parseFloat(String(x ?? '').replace(',', '.')); return Number.isFinite(n) && n >= 0 ? n : null; };
  const r = Object.fromEntries(CP_CHAMPS.map(k => [k, nb(v[k])]));
  return Object.values(r).some(x => x !== null) ? r : null;
}
function _cpCompteursHtml(abs, jType) {
  const ouvrables = jType === 'ouvrables';
  const annuel = ouvrables ? 30 : 25;
  const d = abs.dateDebut ? new Date(abs.dateDebut + 'T00:00:00') : null;
  const juin = d && d.getMonth() >= 5;
  const an = d ? (juin ? d.getFullYear() : d.getFullYear() - 1) : null;
  const mois = d ? (juin ? d.getMonth() - 4 : d.getMonth() + 8) : null;
  const nDef = mois ? (Math.round(annuel / 12 * mois * 100) / 100).toLocaleString('fr-FR') : '';
  const v = abs.cp || {};
  const champ = (k, ph, step) => `<input type="number" min="0" step="${step}" value="${esc(String(v[k] ?? ''))}"
      placeholder="${ph}" aria-label="${k}" oninput="onAbsenceCp('${k}',this.value)">`;
  return `
      <div class="absence-cp">
        <div class="absence-cp-titre">Compteurs de congés, en jours ${ouvrables ? 'ouvrables' : 'ouvrés'} — vide : estimé</div>
        <table class="absence-cp-tbl">
          <thead><tr><th></th><th>Acquis</th><th>Déjà pris</th><th>Rémunération de référence</th></tr></thead>
          <tbody>
            <tr><td>N-1${an ? ` <span class="c-dim">(01/06/${an - 1} – 31/05/${an})</span>` : ''}</td>
              <td>${champ('n1_acquis', annuel, 0.5)}</td><td>${champ('n1_pris', '0', 0.5)}</td><td>${champ('n1_reference', '12 × salaire', 100)} €</td></tr>
            <tr><td>N${an ? ` <span class="c-dim">(depuis le 01/06/${an})</span>` : ''}</td>
              <td>${champ('n_acquis', nDef, 0.5)}</td><td>${champ('n_pris', '0', 0.5)}</td><td>${champ('n_reference', 'salaire × mois', 100)} €</td></tr>
          </tbody>
        </table>
        <div class="absence-cp-note">Les jours pris s'imputent sur N-1, puis sur N (ordre d'usage, aucun texte ne le fixe).
          Chaque compteur garde le dixième de sa rémunération de référence : brut de la période, indemnités de
          congés comprises, 13e mois exclu (C. trav. L3141-24 ; service-public F33359).</div>
      </div>`;
}
window.onAbsenceCp = function(k, val) {
  if (!_absence || !CP_CHAMPS.includes(k)) return;
  _absence.cp = { ...(_absence.cp || {}), [k]: val };
  if (_absence.active) _triggerRecalculate();
};

function _buildAbsencePanel(isMob) {
  const p = isMob ? 'm' : 'd';
  const abs = _absence || {};
  const type    = abs.type    || 'maladie';
  const methode = abs.methode || 'moyens';
  const jType   = abs.joursType || 'ouvres';
  if (!abs.joursType) { if (_absence) _absence.joursType = jType; }

  const heuresMois = _params.hMois;
  const retenue    = _absence ? _calcRetenue(_remBase, { ..._absence, joursType: jType }) : 0;
  const stats      = _absence?.dateDebut && _absence?.dateFin
    ? _absenceStats({ ..._absence, methode, joursType: jType }) : null;

  const baseNet = _modeSaisie === 'net';
  // Compteurs saisis (lot G) : l'indemnité dépend de leurs références, seul
  // le moteur la calcule ; l'aperçu se tait plutôt que d'estimer faux.
  const cpSaisis = type === 'conge' && !!_cpCompteursPayload();
  const cpPrev = (type === 'conge' && stats && !cpSaisis)
    ? _calcIndemniteCP(_remBase, { ..._absence, methode, joursType: jType }) : null;
  const previewHtml = stats ? `
    <div class="absence-preview">
      <span>Base : <b>${fmt(_remBase)}</b> ${baseNet ? '(brut reconstitué)' : '(brut)'}</span>
      <span>Jours calendaires : <b>${stats.cal}</b> &nbsp;|&nbsp; Ouvrables : <b>${stats.ouv}</b> &nbsp;|&nbsp; Ouvrés : <b>${stats.ouvr}</b></span>
      <span>Salaire horaire : <b>${fmt(stats.salaireH)}</b> &nbsp;|&nbsp; Salaire journalier : <b>${fmt(stats.salaireJ)}</b></span>
      <span>Retenue estimée : <b class="retenue-val">− ${fmt(retenue)}</b></span>
      ${cpPrev ? `<span>Indemnité CP estimée : <b class="c-green">+ ${fmt(cpPrev.indemnite)}</b> (${cpPrev.methode === 'dixieme' ? 'règle du 1/10e' : 'maintien de salaire'})</span>` : ''}
      ${cpSaisis && stats ? `<span>Indemnité CP : calculée avec les compteurs saisis</span>` : ''}
      ${type === 'sans_solde' ? `<span>Aucune indemnité — retenue sèche (ni maintien, ni IJSS)</span>` : ''}
      ${type === 'greve' ? `<span>Retenue strictement proportionnelle, sans maintien ni IJSS. Le bulletin dit « absence non rémunérée » : il ne peut mentionner l'exercice du droit de grève (C. trav. R3243-4).</span>` : ''}
      ${type === 'pro' ? `<span>IJSS AT/MP (60 %/80 % sans carence) et maintien calculés avec le bulletin</span>` : ''}
    </div>` : '';

  const toggleHtml = (methode !== 'calendaire') ? `
    <div class="absence-toggle-row" role="group" aria-label="Décompte des jours d'absence">
      <button class="absence-toggle-btn${jType==='ouvres'?' active':''}" type="button" aria-pressed="${jType==='ouvres'}"
        onclick="onAbsenceJoursType('${p}','ouvres')">Ouvrés (L–V)</button>
      <button class="absence-toggle-btn${jType==='ouvrables'?' active':''}" type="button" aria-pressed="${jType==='ouvrables'}"
        onclick="onAbsenceJoursType('${p}','ouvrables')">Ouvrables (L–S)</button>
    </div>` : '';

  return `
    <div class="absence-panel" id="absence-panel-${p}">
      <div class="absence-type-row">
        <label><input type="radio" name="abs-type-${p}" value="maladie" ${type==='maladie'?'checked':''} onchange="onAbsenceTypeChange('${p}','maladie')"> Absence maladie ordinaire</label>
        <label><input type="radio" name="abs-type-${p}" value="conge" ${type==='conge'?'checked':''} onchange="onAbsenceTypeChange('${p}','conge')"> Congé payé</label>
        <label><input type="radio" name="abs-type-${p}" value="sans_solde" ${type==='sans_solde'?'checked':''} onchange="onAbsenceTypeChange('${p}','sans_solde')"> Congé sans solde</label>
        <label><input type="radio" name="abs-type-${p}" value="greve" ${type==='greve'?'checked':''} onchange="onAbsenceTypeChange('${p}','greve')"> Grève</label>
        <label><input type="radio" name="abs-type-${p}" value="pro" ${type==='pro'?'checked':''} onchange="onAbsenceTypeChange('${p}','pro')"> Accident du travail / MP</label>
      </div>
      <div class="absence-dates">
        <label class="absence-date-row" for="abs-debut-${p}">
          <span>Début</span>
          <input type="date" id="abs-debut-${p}" value="${abs.dateDebut||''}" oninput="onAbsenceChange('${p}')" onchange="onAbsenceChange('${p}')">
        </label>
        <label class="absence-date-row" for="abs-fin-${p}">
          <span>Fin</span>
          <input type="date" id="abs-fin-${p}" value="${abs.dateFin||''}" min="${abs.dateDebut||''}" oninput="onAbsenceChange('${p}')" onchange="onAbsenceChange('${p}')">
        </label>
      </div>
      <div class="absence-methode-row">
        ${[
          ['calendaire', `Jours calendaires (÷ ${abs.dateDebut ? _joursCalMois(abs.dateDebut) : 'jours du mois'})`],
          ['moyens',     `Jours moyens (÷ ${jType === 'ouvrables' ? '26' : '21,67'})`],
          ['heures',     `Heures réelles (÷ ${heuresMois.toLocaleString('fr-FR')} h/mois)`],
        ].map(([v, lbl]) =>
          `<label><input type="radio" name="abs-methode-${p}" value="${v}" ${methode===v?'checked':''} onchange="onAbsenceChange('${p}')"> ${lbl}</label>`
        ).join('')}
      </div>
      ${toggleHtml}
      ${type === 'conge' ? _cpCompteursHtml(abs, jType) : ''}
      ${previewHtml}
      <div class="absence-actions">
        <button class="btn-absence-apply" onclick="appliquerAbsence('${p}')">Appliquer</button>
        <button class="btn-absence-clear" onclick="effacerAbsence()">Effacer</button>
      </div>
    </div>`;
}

window.toggleAbsencePanel = function(p) {
  if (!_absence) {
    _absence = { active: false, type: 'maladie', dateDebut: '', dateFin: '',
      methode: 'moyens', joursType: 'ouvres' };
    _reRenderRemInPlace(); // insère le panneau dans le DOM
    return;
  }
  const panel = document.getElementById(`absence-panel-${p}`);
  if (panel) {
    const visible = panel.style.display !== 'none';
    panel.style.display = visible ? 'none' : '';
    document.getElementById(`btn-absence-${p}`)?.classList.toggle('active', !visible);
  }
};

window.onAbsenceTypeChange = function(p, val) {
  if (!_absence) return;
  _absence.type = val;
  _refreshAbsencePanel(p);
};

window.onAbsenceChange = function(p) {
  if (!_absence) return;
  const methodeEl = document.querySelector(`input[name="abs-methode-${p}"]:checked`);
  _absence.methode  = methodeEl ? methodeEl.value : 'moyens';
  _absence.dateDebut = document.getElementById(`abs-debut-${p}`)?.value || '';
  _absence.dateFin   = document.getElementById(`abs-fin-${p}`)?.value   || '';
  _refreshAbsencePanel(p);
};

window.onAbsenceJoursType = function(p, val) {
  if (!_absence) return;
  _absence.joursType = val;
  _refreshAbsencePanel(p);
};

function _refreshAbsencePanel(p) {
  const existing = document.getElementById(`absence-panel-${p}`);
  if (!existing) return;
  const temp = document.createElement('div');
  temp.innerHTML = _buildAbsencePanel(p === 'm');
  existing.replaceWith(temp.firstElementChild);
}

window.appliquerAbsence = function(p) {
  if (!_absence) return;
  // Relit les dates à la validation : le sélecteur de date de Firefox Android
  // ne déclenche pas toujours `input`, et l'état restait alors vide.
  const debut = document.getElementById(`abs-debut-${p}`)?.value;
  const fin   = document.getElementById(`abs-fin-${p}`)?.value;
  if (debut) _absence.dateDebut = debut;
  if (fin)   _absence.dateFin   = fin;
  if (!_absence.dateDebut || !_absence.dateFin) return;
  _absence.active = true;
  _reRenderRemInPlace();
  _triggerRecalculate();
};

window.effacerAbsence = function() {
  _absence = null;
  _reRenderRemInPlace();
  _triggerRecalculate();
};

// Affiche/masque les sélecteurs canton + tarif IS selon la checkbox assujetti-IS
window.onToggleAssujetti = function(checked) {
  ['d', 'm'].forEach(p => {
    const detail = document.getElementById(`${p}-ch-is-detail`);
    if (detail) detail.style.display = checked ? '' : 'none';
  });
};

// ── Listeners ────────────────────────────────────────────────────────────────
document.getElementById("d-calc").addEventListener("click", () => calculate("desktop"));
document.getElementById("m-calc").addEventListener("click", () => calculate("mobile"));
document.getElementById("a-calc").addEventListener("click", calculerAnnee);
_annGrilleInit();

// ── Toggle H / F ─────────────────────────────────────────────────────────────
//
// Bascule le couple prénom/nom affiché ; le salaire n'est jamais touché.
// Les noms par défaut sont des héros de fantasy d'auteurs européens.

const HEROS_H = [
  { prenom: 'Geralt',   nom: 'de Riv' },          // Sapkowski (polonais)
  { prenom: 'Sam',      nom: 'Vimes' },            // Pratchett (britannique)
  { prenom: 'Elric',    nom: 'de Melniboné' },     // Moorcock (britannique)
  { prenom: 'Druss',    nom: 'la Légende' },       // Gemmell (britannique)
  { prenom: 'Logen',    nom: 'Neuf-Doigts' },      // Abercrombie (britannique)
  { prenom: 'Aragorn',  nom: 'Grands-Pas' },       // Tolkien (britannique)
  { prenom: 'Jon',      nom: 'Shannow' },          // Gemmell (britannique)
  { prenom: 'Salim',    nom: 'Dhibi' },            // Bottero (français)
  { prenom: 'Bayaz',    nom: 'le Magi' },          // Abercrombie (britannique)
  { prenom: 'Merlin',   nom: "l'Enchanteur" },     // tradition arthurienne européenne
];

const HEROS_F = [
  { prenom: 'Lyra',     nom: 'Belacqua' },         // Pullman (britannique)
  { prenom: 'Hermione', nom: 'Granger' },           // Rowling (britannique)
  { prenom: 'Eowyn',    nom: 'du Rohan' },          // Tolkien (britannique)
  { prenom: 'Ellana',   nom: 'Caldin' },            // Bottero (français)
  { prenom: 'Ferro',    nom: 'Maljinn' },           // Abercrombie (britannique)
  { prenom: 'Magrat',   nom: 'Garlick' },           // Pratchett (britannique)
  { prenom: 'Ewilan',   nom: "Gil'Sayan" },         // Bottero (français)
  { prenom: 'Sigarni',  nom: 'la Guerrière' },      // Gemmell (britannique)
  { prenom: 'Rikke',    nom: 'la Nord' },           // Abercrombie (britannique)
  { prenom: 'Tanaquil', nom: 'la Magicienne' },     // Tanith Lee (britannique)
];

let _genre = 'H';

// Mémoire des noms par sexe — chaque sexe conserve son propre couple prénom/nom.
// Initialisé au tirage au sort, puis écrasé de façon permanente dès saisie.
let _noms = { H: { prenom: '', nom: '' }, F: { prenom: '', nom: '' } };

function _heroRandom(list) {
  return list[Math.floor(Math.random() * list.length)];
}

function _setNomFields(prenom, nom) {
  ['d-prenom', 'm-prenom'].forEach(id => { const el = document.getElementById(id); if (el) el.value = prenom; });
  ['d-nom',    'm-nom'   ].forEach(id => { const el = document.getElementById(id); if (el) el.value = nom;    });
}

// Affiche le couple mémorisé pour un sexe donné dans les deux vues (desktop + mobile).
function _applyNoms(genre) {
  _setNomFields(_noms[genre].prenom, _noms[genre].nom);
}

// Enregistre, pour le sexe donné, les valeurs saisies dans la vue active.
function _captureNoms(genre, prefix) {
  const px = prefix || (document.body.classList.contains('is-mobile') ? 'm' : 'd');
  const prenom = document.getElementById(px + '-prenom')?.value ?? '';
  const nom    = document.getElementById(px + '-nom')?.value ?? '';
  _noms[genre] = { prenom, nom };
}

function _syncToggleUI(genre) {
  const onH = genre === 'H';
  ['d-hf', 'm-hf'].forEach(id => {
    const el = document.getElementById(id);
    if (!el) return;
    el.classList.toggle('is-h', onH);
    el.classList.toggle('is-f', !onH);
    el.setAttribute('aria-checked', onH ? 'false' : 'true');
  });
}

window.toggleGenre = function() { window.setGenre(_genre === 'H' ? 'F' : 'H'); };

window.setGenre = function(genre) {
  if (genre === _genre) return;

  // Mémorise les noms de la vue active pour le sexe quitté, puis affiche
  // ceux mémorisés (tirage au sort ou saisie) pour le sexe demandé.
  _captureNoms(_genre);
  _applyNoms(genre);

  _genre = genre;
  _syncToggleUI(genre);
};

// ── Annuel — disponible uniquement pour un bulletin France secteur privé ──────
function _updateAnnuelBtn() {
  const isFrPriv = lastBulletin?.salarie?.pays === 'france';
  const btn = document.getElementById('btn-ann');
  if (btn) btn.style.display = isFrPriv ? '' : 'none';
  if (!isFrPriv && document.body.classList.contains('is-annuel')) setView('desktop');
}

// ── Hercule Compta ────────────────────────────────────────────────────────────
function herculeInit() {
  const gate    = document.getElementById('herc-gate');
  const content = document.getElementById('herc-content');
  const isFR    = lastBulletin?.salarie?.pays === 'france';

  if (!isFR) {
    const msg = document.getElementById('herc-gate-msg');
    if (msg) msg.textContent = lastBulletin
      ? 'Hercule n\'est disponible que pour les bulletins France secteur privé (y compris Alsace-Moselle).'
      : 'Calculez d\'abord un bulletin France secteur privé pour accéder au journal de paie.';
    if (gate)    gate.style.display    = '';
    if (content) content.style.display = 'none';
    return;
  }
  if (gate)    gate.style.display    = 'none';
  if (content) content.style.display = '';

  const b    = lastBulletin;
  const cots = b.cotisations;
  const brut = parseFloat(b.brut);
  const net  = parseFloat(b.net_a_payer);
  const pas  = _pas(b).total;

  // ── Agrégation par code ───────────────────────────────────────────────────
  const SS   = ['SS_MALADIE','SS_VIEILLESSE_PLAF','SS_VIEILLESSE_DEPLAF','FAMILLE','AT_MP','ALSACE_MOSELLE_MALADIE'];
  const CSG  = ['CSG_DEDUCTIBLE','CSG_NON_DEDUCTIBLE','CRDS','CSG_CRDS_HS'];
  const PREV = ['PREVOYANCE_CADRE_MIN'];
  const RCC  = ['AGIRC_ARRCO_T1','AGIRC_ARRCO_T2','AGIRC_ARRCO_CEG_T1','AGIRC_ARRCO_CEG_T2',
                'AGIRC_ARRCO_CET_T1','AGIRC_ARRCO_CET_T2','APEC'];

  const sumSal = codes => cots.filter(c => codes.includes(c.code)).reduce((a,c) => a + Math.abs(parseFloat(c.montant_sal)), 0);
  const sumPat = codes => cots.filter(c => codes.includes(c.code)).reduce((a,c) => a + Math.abs(parseFloat(c.montant_pat)), 0);
  const sumCode = (code, field) => { const c = cots.find(x => x.code === code); return c ? Math.abs(parseFloat(c[field])) : 0; };

  const ss431_sal   = sumSal(SS);
  const csg4378_sal = sumSal(CSG);
  const cho4379_sal = sumCode('CHOMAGE', 'montant_sal');
  const rcc437_sal  = sumSal([...RCC, ...PREV]);

  const ss431_pat   = sumPat(SS);
  const cho4379_pat = sumCode('CHOMAGE', 'montant_pat');
  const rcc437_pat  = sumPat(RCC);
  const prev6452    = sumPat(PREV);
  const fillon6419  = sumCode('REDUCTION_FILLON', 'montant_pat');
  const urssaf6451  = ss431_pat - fillon6419;   // net Fillon

  // ── Helpers ───────────────────────────────────────────────────────────────
  const fmtE = v => v > 0.005 ? v.toLocaleString('fr-FR',{minimumFractionDigits:2,maximumFractionDigits:2}) + ' €' : '—';
  const row = (sens, num, lib, d, c) =>
    `<tr><td class="${sens==='D'?'herc-d':'herc-c'}">${sens}</td><td><span class="herc-num">${num}</span></td><td>${lib}</td><td>${fmtE(d)}</td><td>${fmtE(c)}</td></tr>`;
  const rowTotal = (label, d, c) =>
    `<tr class="herc-total"><td colspan="3">${label}</td><td>${fmtE(d)}</td><td>${fmtE(c)}</td></tr>`;

  // ── Info bulletin ─────────────────────────────────────────────────────────
  const info = document.getElementById('herc-bulletin-info');
  if (info) info.innerHTML = `Bulletin de <strong>${b.salarie.prenom} ${b.salarie.nom}</strong> · Brut ${fmtE(brut)} · ${b.salarie.alsace_moselle ? 'Alsace-Moselle · ' : ''}${b.salarie.entreprise_adaptee ? '♿ Entreprise adaptée · ' : ''}${b.salarie.esat ? '♿ ESAT · ' : ''}${b.salarie.statut === 'cadre' ? 'Cadre' : 'Non-cadre'}`;

  // ── Écriture 1 : Constatation de la rémunération ──────────────────────────
  const totalRetenues = ss431_sal + csg4378_sal + cho4379_sal + rcc437_sal + pas;
  const tbody1 = [
    row('D', '641', 'Rémunérations du personnel',                brut, 0),
    row('C', '421', 'Personnel — Rémunérations dues',             0, net),
    ss431_sal   > 0.005 ? row('C', '431', 'Sécurité sociale (part salariale)',           0, ss431_sal)   : '',
    csg4378_sal > 0.005 ? row('C', '4378','CSG · CRDS',                                  0, csg4378_sal) : '',
    cho4379_sal > 0.005 ? row('C', '4379','Assurance chômage (part salariale)',           0, cho4379_sal) : '',
    rcc437_sal  > 0.005 ? row('C', '437', 'Retraite complémentaire · Prévoyance (sal.)', 0, rcc437_sal)  : '',
    pas         > 0.005 ? row('C', '444', 'État — Prélèvement à la source',              0, pas)         : '',
    rowTotal('TOTAL', brut, net + totalRetenues),
  ].join('');
  document.querySelector('#herc-jnl-1 tbody').innerHTML = tbody1;
  const diff1 = Math.abs(brut - (net + totalRetenues));
  document.getElementById('herc-eq-1').textContent =
    diff1 < 0.02 ? '∑ Débit = ∑ Crédit ✓' : `Δ = ${fmtE(diff1)} (écart d'arrondi)`;

  // ── Écriture 2 : Charges patronales ──────────────────────────────────────
  const debit2  = urssaf6451 + prev6452 + rcc437_pat + cho4379_pat;
  const credit2 = ss431_pat + rcc437_pat + prev6452 + cho4379_pat - fillon6419;
  const tbody2 = [
    urssaf6451  > 0.005 ? row('D', '6451','Cotisations URSSAF (net réduction Fillon)',        urssaf6451,  0) : '',
    prev6452    > 0.005 ? row('D', '6452','Cotisations prévoyance (part patronale)',           prev6452,    0) : '',
    rcc437_pat  > 0.005 ? row('D', '6453','Cotisations retraite complémentaire (pat.)',        rcc437_pat,  0) : '',
    cho4379_pat > 0.005 ? row('D', '6454','Cotisations France Travail (part patronale)',       cho4379_pat, 0) : '',
    fillon6419  > 0.005 ? row('C', '6419','Remboursement réduction Fillon',                   0, fillon6419)  : '',
    ss431_pat   > 0.005 ? row('C', '431', 'Sécurité sociale (part patronale)',                0, ss431_pat)   : '',
    rcc437_pat  > 0.005 ? row('C', '437', 'Retraite complémentaire · Prévoyance (pat.)',      0, rcc437_pat + prev6452) : '',
    cho4379_pat > 0.005 ? row('C', '4379','Assurance chômage (part patronale)',               0, cho4379_pat) : '',
    rowTotal('TOTAL', debit2, credit2),
  ].join('');
  document.querySelector('#herc-jnl-2 tbody').innerHTML = tbody2;
  const diff2 = Math.abs(debit2 - credit2);
  document.getElementById('herc-eq-2').textContent =
    diff2 < 0.02 ? '∑ Débit = ∑ Crédit ✓' : `Δ = ${fmtE(diff2)} (écart d'arrondi)`;

  // ── Plan comptable — tous comptes classés par numéro ─────────────────────
  const pca = [
    { num:'421',  lib:'Personnel — Rémunérations dues',          categ:'Passif salarié',      d:0,          c:net },
    { num:'431',  lib:'Sécurité sociale',                        categ:'Passif social',       d:0,          c:ss431_sal + ss431_pat },
    { num:'437',  lib:'Retraite complémentaire · Prévoyance',    categ:'Passif social',       d:0,          c:rcc437_sal + rcc437_pat + prev6452 },
    { num:'4378', lib:'CSG · CRDS',                              categ:'Passif social',       d:0,          c:csg4378_sal },
    { num:'4379', lib:'Assurance chômage',                       categ:'Passif social',       d:0,          c:cho4379_sal + cho4379_pat },
    pas > 0.005 ?
    { num:'444',  lib:'État — Prélèvement à la source',          categ:'Impôt retenu',        d:0,          c:pas } : null,
    { num:'641',  lib:'Rémunérations du personnel',              categ:'Charge salariale',    d:brut,       c:0 },
    urssaf6451 > 0.005 ?
    { num:'6419', lib:'Remboursement réduction Fillon',          categ:'Allègement',          d:0,          c:fillon6419 } : null,
    urssaf6451 > 0.005 ?
    { num:'6451', lib:'Cotisations URSSAF (net Fillon)',         categ:'Charge patronale',    d:urssaf6451, c:0 } : null,
    prev6452 > 0.005 ?
    { num:'6452', lib:'Cotisations prévoyance',                  categ:'Charge patronale',    d:prev6452,   c:0 } : null,
    rcc437_pat > 0.005 ?
    { num:'6453', lib:'Cotisations retraite complémentaire',     categ:'Charge patronale',    d:rcc437_pat, c:0 } : null,
    cho4379_pat > 0.005 ?
    { num:'6454', lib:'Cotisations France Travail',              categ:'Charge patronale',    d:cho4379_pat,c:0 } : null,
  ].filter(Boolean);

  pca.sort((a, b) => a.num.localeCompare(b.num, undefined, { numeric: true }));

  const totalD = pca.reduce((a,x) => a+x.d, 0);
  const totalC = pca.reduce((a,x) => a+x.c, 0);

  const PCG_CLASSES = {
    '4': 'Classe 4 — Comptes de tiers',
    '6': 'Classe 6 — Charges de personnel',
  };
  const RA = 'text-align:right;white-space:nowrap;font-variant-numeric:tabular-nums';

  let lastClasse = '';
  const pcaRows = [];
  for (const x of pca) {
    const cl = x.num[0];
    if (cl !== lastClasse && PCG_CLASSES[cl]) {
      pcaRows.push(`<tr class="herc-pca-classe"><td colspan="5">${PCG_CLASSES[cl]}</td></tr>`);
      lastClasse = cl;
    }
    pcaRows.push(`<tr><td><span class="herc-num">${x.num}</span></td><td>${x.lib}</td><td style="color:var(--dim-txt);font-size:0.6rem;text-align:left">${x.categ}</td><td style="${RA}">${fmtE(x.d)}</td><td style="${RA}">${fmtE(x.c)}</td></tr>`);
  }
  pcaRows.push(`<tr class="herc-total"><td colspan="3">TOTAL</td><td style="${RA}">${fmtE(totalD)}</td><td style="${RA}">${fmtE(totalC)}</td></tr>`);
  document.querySelector('#herc-pca tbody').innerHTML = pcaRows.join('');

  // ── Virements par organisme ───────────────────────────────────────────────
  const VIR_ORGS = [
    {
      id: 'urssaf',
      nom: 'URSSAF',
      desc: 'Sécurité sociale · CSG · CRDS',
      categ: ['Sécurité Sociale', 'CSG/CRDS'],
      reduction: fillon6419,
      reductionLib: 'Réduction Fillon déduite',
    },
    {
      id: 'agirc',
      nom: 'AGIRC-ARRCO',
      desc: 'Retraite complémentaire',
      categ: ['Retraite complémentaire'],
      reduction: 0,
    },
    {
      id: 'ft',
      nom: 'France Travail',
      desc: 'Assurance chômage',
      categ: ['Chômage'],
      reduction: 0,
    },
    {
      id: 'prev',
      nom: 'Prévoyance',
      desc: 'Prévoyance collective',
      categ: ['Prévoyance'],
      reduction: 0,
    },
  ];

  const fmtPct = v => parseFloat(v) === 0 ? '—' : parseFloat(v).toFixed(2).replace('.', ',') + ' %';

  const virCartes = [];
  for (const org of VIR_ORGS) {
    const lignes = cots.filter(c => org.categ.includes(c.categorie));
    const brut_total = lignes.reduce((a, c) => a + Math.abs(parseFloat(c.montant_sal)) + Math.abs(parseFloat(c.montant_pat)), 0);
    const total = brut_total - org.reduction;
    if (total <= 0.005) continue;

    const detailRows = lignes.map(c => {
      const sal = Math.abs(parseFloat(c.montant_sal));
      const pat = Math.abs(parseFloat(c.montant_pat));
      const base = parseFloat(c.base);
      return `<tr>
        <td>${c.libelle}</td>
        <td>${fmtE(base)}</td>
        <td>${fmtPct(c.taux_sal)}</td>
        <td>${sal > 0.005 ? fmtE(sal) : '—'}</td>
        <td>${fmtPct(c.taux_pat)}</td>
        <td>${pat > 0.005 ? fmtE(pat) : '—'}</td>
        <td>${fmtE(sal + pat)}</td>
      </tr>`;
    }).join('');

    const reductionRow = org.reduction > 0.005
      ? `<tr class="herc-vir-reduc"><td>${org.reductionLib}</td><td>—</td><td>—</td><td>—</td><td>—</td><td>—</td><td>− ${fmtE(org.reduction)}</td></tr>`
      : '';

    const totalRow = `<tr class="herc-vir-subtot"><td colspan="6">Total virement</td><td>${fmtE(total)}</td></tr>`;

    virCartes.push(`
      <div class="herc-vir-card" id="herc-vir-${org.id}">
        <div class="herc-vir-hdr" onclick="hercToggleVir('${org.id}')">
          <span class="herc-vir-nom">${org.nom}</span>
          <span class="herc-vir-desc">${org.desc}</span>
          <span class="herc-vir-amt">${fmtE(total)}</span>
          <span class="herc-vir-caret">▶</span>
        </div>
        <div class="herc-vir-detail">
          <table class="herc-vir-table">
            <thead><tr><th>Cotisation</th><th>Base</th><th>Tx sal.</th><th>Mt sal.</th><th>Tx pat.</th><th>Mt pat.</th><th>Total</th></tr></thead>
            <tbody>${detailRows}${reductionRow}${totalRow}</tbody>
          </table>
        </div>
      </div>`);
  }

  document.getElementById('herc-virements').innerHTML = virCartes.join('');
}

window.hercToggleVir = function(id) {
  document.getElementById('herc-vir-' + id)?.classList.toggle('open');
};

// ── Burger menu ───────────────────────────────────────────────────────────────
const burgerBtn  = document.getElementById('burger-btn');
const burgerMenu = document.getElementById('burger-menu');

function openBurger()  {
  burgerBtn.classList.add('open');
  burgerMenu.classList.add('open');
}
window.closeBurger = function() {
  burgerBtn.classList.remove('open');
  burgerMenu.classList.remove('open', 'protos');
};
// Menu des prototypes : remplace la page principale du menu ; la fermeture
// du menu le referme aussi, la prochaine ouverture repart de l'accueil.
window.ouvrirProtos = function() {
  burgerMenu.classList.add('protos');
  burgerMenu.querySelector('#burger-protos .burger-item:not(.burger-item--retour)')?.focus();
};
window.fermerProtos = function() {
  burgerMenu.classList.remove('protos');
  burgerMenu.querySelector('.burger-item--protos')?.focus();
};

burgerBtn.addEventListener('click', e => {
  e.stopPropagation();
  burgerMenu.classList.contains('open') ? closeBurger() : openBurger();
});

// Ferme le menu sur clic en dehors
document.addEventListener('click', () => closeBurger());
// Empêche la fermeture immédiate sur clic à l'intérieur du menu
burgerMenu.addEventListener('click', e => e.stopPropagation());

// ── Gaabrielle RH ─────────────────────────────────────────────────────────────
// Effectif fictif. sexe H/F, naissance ISO (= embauche − âge à l'embauche), rqth :
// 11/20 RQTH = 55 %, cohérent avec le seuil légal d'une entreprise adaptée.
const GAAB_EMPLOYES = [
  { mat:'XN-001', nom:'de Riv',        prenom:'Geralt',   sexe:'H', naissance:'1978-02-04', rqth:true,  embauche:'2016-04-11', poste:'Chasseur de Bugs Mutants — Résilience Maximale',                 bh:44.00, etp:100 },
  { mat:'XN-002', nom:'Belacqua',      prenom:'Lyra',     sexe:'F', naissance:'2001-08-18', rqth:false, embauche:'2023-09-01', poste:'Cartographe des Mondes Parallèles Contractuels',                bh:16.50, etp:80  },
  { mat:'XN-003', nom:'Vimes',         prenom:'Sam',      sexe:'H', naissance:'1971-08-17', rqth:true,  embauche:'2017-02-20', poste:'Commissaire aux Anomalies Comportementales',                    bh:38.50, etp:100 },
  { mat:'XN-004', nom:'Granger',       prenom:'Hermione', sexe:'F', naissance:'1992-09-01', rqth:true,  embauche:'2020-09-01', poste:'Directrice des Procédures Magiques et de la Conformité',        bh:31.00, etp:100 },
  { mat:'XN-005', nom:'de Melniboné',  prenom:'Elric',    sexe:'H', naissance:'1985-02-24', rqth:false, embauche:'2018-06-15', poste:'Canalisateur des Flux d\'Entropie Numérique',                   bh:51.00, etp:100 },
  { mat:'XN-006', nom:'du Rohan',      prenom:'Eowyn',    sexe:'F', naissance:'1988-03-12', rqth:true,  embauche:'2019-11-03', poste:'Cheffe de Projet Déconstruction des Obstacles Genrés',          bh:24.50, etp:100 },
  { mat:'XN-007', nom:'la Légende',    prenom:'Druss',    sexe:'H', naissance:'1962-07-22', rqth:true,  embauche:'2014-08-30', poste:'Directeur des Opérations Physiques Irréversibles',              bh:48.00, etp:100 },
  { mat:'XN-008', nom:'Caldin',        prenom:'Ellana',   sexe:'F', naissance:'1994-05-24', rqth:false, embauche:'2021-03-08', poste:'Analyste en Trajectoires Inconventionnelles',                   bh:19.75, etp:80  },
  { mat:'XN-009', nom:'Neuf-Doigts',   prenom:'Logen',    sexe:'H', naissance:'1982-08-17', rqth:true,  embauche:'2020-01-13', poste:'Expert en Gestion de Crises Légèrement Incontrôlables',         bh:29.00, etp:100 },
  { mat:'XN-010', nom:'Maljinn',       prenom:'Ferro',    sexe:'F', naissance:'1992-06-12', rqth:false, embauche:'2022-05-16', poste:'Responsable de la Désintégration des Processus Obsolètes',      bh:21.50, etp:100 },
  { mat:'XN-011', nom:'Grands-Pas',    prenom:'Aragorn',  sexe:'H', naissance:'1974-07-11', rqth:false, embauche:'2015-07-22', poste:'Directeur Général des Transitions de Paradigme',                bh:58.00, etp:100 },
  { mat:'XN-012', nom:'Garlick',       prenom:'Magrat',   sexe:'F', naissance:'1983-10-15', rqth:true,  embauche:'2018-04-01', poste:'Consultante en Phytothérapie Algorithmique',                    bh:20.00, etp:80  },
  { mat:'XN-013', nom:'Shannow',       prenom:'Jon',      sexe:'H', naissance:'1974-10-07', rqth:false, embauche:'2019-06-09', poste:'Pisteur de Tendances Post-Apocalyptiques',                      bh:33.75, etp:100 },
  { mat:'XN-014', nom:"Gil'Sayan",     prenom:'Ewilan',   sexe:'F', naissance:'2002-11-13', rqth:true,  embauche:'2024-02-19', poste:'Ingénieure en Dessin de Réalités Augmentées',                   bh:15.50, etp:80  },
  { mat:'XN-015', nom:'Dhibi',         prenom:'Salim',    sexe:'H', naissance:'1991-07-06', rqth:false, embauche:'2021-10-04', poste:'Archiviste des Compétences Émergentes Non-Homologuées',         bh:26.50, etp:100 },
  { mat:'XN-016', nom:'la Guerrière',  prenom:'Sigarni',  sexe:'F', naissance:'1965-05-18', rqth:true,  embauche:'2013-11-18', poste:'Directrice des Restructurations Stratégiques',                  bh:38.00, etp:100 },
  { mat:'XN-017', nom:'le Magi',       prenom:'Bayaz',    sexe:'H', naissance:'1950-03-01', rqth:false, embauche:'2011-03-01', poste:'Conseiller Exécutif en Manipulation des Lois Fondamentales',    bh:62.00, etp:100 },
  { mat:'XN-018', nom:'la Nord',       prenom:'Rikke',    sexe:'F', naissance:'1995-03-13', rqth:true,  embauche:'2022-08-22', poste:'Prévisionniste des Déviations Sociales Involontaires',          bh:22.25, etp:100 },
  { mat:'XN-019', nom:"l'Enchanteur",  prenom:'Merlin',   sexe:'H', naissance:'1942-01-22', rqth:false, embauche:'2009-05-12', poste:'Président du Conseil des Visions à Long Terme',                 bh:55.00, etp:100 },
  { mat:'XN-020', nom:'la Magicienne', prenom:'Tanaquil', sexe:'F', naissance:'1981-08-12', rqth:true,  embauche:'2017-09-25', poste:'Architecte des Sortilèges Organisationnels',                    bh:27.50, etp:80  },
];

function _gaabSalStr(bh, type) {
  const bm = bh * 151.67;
  const nm = bm * 0.79;
  const nh = nm / 151.67;
  const h = v => v.toLocaleString('fr-FR', { minimumFractionDigits: 2, maximumFractionDigits: 2 });
  switch (type) {
    case 'bh': return h(bh)  + ' €/h';
    case 'bm': return h(bm)  + ' €';
    case 'nm': return h(nm)  + ' €';
    case 'nh': return h(nh)  + ' €/h';
  }
}

let _gaabInited = false;

function gaabInit() {
  if (_gaabInited) return;
  _gaabInited = true;
  gaabRenderEffectif();
}

// Rend TOUT ce qui dérive de GAAB_EMPLOYES : initiales, tableau, taux RQTH et
// pyramide des âges. Appelée à l'ouverture du module et après chaque ajout de
// salarié — on reconstruit d'un bloc plutôt que d'insérer une ligne à la main,
// sinon le taux RQTH et la pyramide restent sur l'ancien effectif.
// `matNouveau` (facultatif) surligne brièvement la ligne qui vient d'être créée.
function gaabRenderEffectif(matNouveau) {
  // Initiales avec tooltip CSS
  const initDiv = document.getElementById('gaab-initiales');
  if (initDiv) {
    initDiv.innerHTML = GAAB_EMPLOYES.map((e, i) => {
      const init = e.prenom[0] + '.' + e.nom[0];
      const sep  = i > 0 ? '<span class="gaab-sep"> ; </span>' : '';
      const sel  = e.mat === _gaabSelMat ? ' gaab-init-sel' : '';
      return sep + `<span class="gaab-init${sel}" data-name="${esc(e.prenom)} ${esc(e.nom)}" onclick="gaabSelect('${esc(e.mat)}')">${esc(init)}</span>`;
    }).join('');
  }

  // Tableau
  const tbody = document.getElementById('gaab-tbody');
  if (tbody) {
    tbody.innerHTML = GAAB_EMPLOYES.map(e => {
      const etpCls = e.etp < 100 ? 'style="color:var(--yellow)"' : 'style="color:var(--dim-txt)"';
      const cls    = [e.mat === matNouveau && 'gaab-row-new', e.mat === _gaabSelMat && 'gaab-row-sel'].filter(Boolean).join(' ');
      const trCls  = cls ? ` class="${cls}"` : '';
      return `<tr${trCls} data-mat="${esc(e.mat)}" onclick="gaabSelect('${esc(e.mat)}')" title="Sélectionner ${esc(e.prenom)} ${esc(e.nom)}">
        <td class="gaab-mat">${esc(e.mat)}</td>
        <td>${esc(e.nom)}</td>
        <td>${esc(e.prenom)}</td>
        <td>${esc(e.embauche)}</td>
        <td class="gaab-age">${formatDate(e.naissance)}</td>
        <td class="gaab-poste">${esc(e.poste)}</td>
        <td class="gaab-etp" ${etpCls}>${e.etp} %</td>
        <td class="gaab-sal" data-bh="${e.bh}">${_gaabSalStr(e.bh, 'bh')}</td>
      </tr>`;
    }).join('');
  }

  gaabRenderRqth();
  gaabRenderPyramide();
  _gaabRestaureVueTableau();
  _gaabMajFin();
}

// ── Fin de contrat : bouton « −1 » ─────────────────────────────────────────────
// Un salarié se sélectionne d'un clic sur sa ligne du tableau (ou sur ses
// initiales) ; « −1 » produit alors ses documents de fin de contrat — reçu pour
// solde de tout compte, certificat de travail, notice de portabilité santé et
// prévoyance — à la suite dans un seul PDF, ouvert en aperçu (jamais téléchargé
// d'office). Calculs et textes : src-tauri/src/fin_contrat/. L'employeur est le
// même employeur fictif que celui du bulletin PDF (bpIdentite).
let _gaabSelMat = null;

window.gaabSelect = function (mat) {
  _gaabSelMat = (_gaabSelMat === mat && !_gaabEditMode) ? null : mat;
  document.querySelectorAll('#gaab-tbody tr').forEach(tr =>
    tr.classList.toggle('gaab-row-sel', tr.dataset.mat === _gaabSelMat));
  gaabRenderEffectifInitiales();
  _gaabMajFin();
  _gaabFinChamps();
};

function gaabRenderEffectifInitiales() {
  document.querySelectorAll('#gaab-initiales .gaab-init').forEach((el, i) =>
    el.classList.toggle('gaab-init-sel', GAAB_EMPLOYES[i]?.mat === _gaabSelMat));
}

function _gaabMajFin(msg, cls) {
  const etat = document.getElementById('gaab-fin-etat');
  const date = document.getElementById('gaab-fin-date');
  if (date && !date.value) date.value = DATE_TODAY;
  if (!etat) return;
  const e = GAAB_EMPLOYES.find(x => x.mat === _gaabSelMat);
  if (msg !== undefined) {
    etat.className = 'gaab-fin-etat' + (cls ? ' ' + cls : '');
    etat.textContent = msg;
    return;
  }
  etat.className = 'gaab-fin-etat';
  etat.textContent = e
    ? `−1 : documents de fin de contrat de ${e.prenom} ${e.nom} (${e.mat})`
    : '−1 : cliquez d’abord une ligne du tableau pour choisir le salarié';
}

// Champs du −1 selon le motif : préavis de licenciement (licenciement, départ
// ou mise à la retraite), indemnité négociable (licenciement, rupture
// conventionnelle, retraite). Un champ caché n'est pas envoyé.
function _gaabFinChamps() {
  const motif = document.getElementById('gaab-fin-motif')?.value || 'licenciement';
  const preavis = document.getElementById('gaab-fin-preavis');
  const indem = document.getElementById('gaab-fin-indemnite');
  if (preavis) preavis.hidden = !['licenciement', 'depart_retraite', 'mise_retraite'].includes(motif);
  if (indem) indem.hidden = ['demission', 'fin_cdd'].includes(motif);
  // Forfait jours : cadres seulement (l'effectif ne dit pas qui est autonome).
  const fj = document.getElementById('gaab-fin-forfait');
  const e = GAAB_EMPLOYES.find(x => x.mat === _gaabSelMat);
  if (fj) fj.hidden = !(e && POSTE_CADRE.test(e.poste));
}
document.getElementById('gaab-fin-motif')?.addEventListener('change', _gaabFinChamps);
_gaabFinChamps();

/** Ville de l'établissement : ce qui suit le code postal de l'adresse tirée au sort. */
function _gaabVille(adresse) {
  const m = /\b\d{5}\s+(.+)$/.exec(adresse || '');
  return m ? m[1].trim() : '';
}

window.gaabFinContrat = async function () {
  const e = GAAB_EMPLOYES.find(x => x.mat === _gaabSelMat);
  if (!e) {
    _gaabMajFin('Choisissez d’abord un salarié : cliquez sa ligne dans le tableau.', 'err');
    return;
  }
  const motif = document.getElementById('gaab-fin-motif')?.value || 'licenciement';
  const dateSortie = document.getElementById('gaab-fin-date')?.value || DATE_TODAY;
  const champ = id => { const el = document.getElementById(id); return el && !el.hidden ? el.value : ''; };
  const id = bpIdentite();
  _gaabMajFin('composition en cours…');
  // Avant tout await, sinon le navigateur bloque l'onglet : voir ouvrirOngletApercu().
  const fen = ouvrirOngletApercu();
  try {
    const r = await api('generer_fin_contrat_pdf', {
      salarie: {
        mat: e.mat, nom: e.nom, prenom: e.prenom, sexe: e.sexe,
        naissance: e.naissance, embauche: e.embauche, poste: e.poste,
        bh: String(e.bh), etp: e.etp, cadre: POSTE_CADRE.test(e.poste),
      },
      motif,
      dateSortie,
      preavis: champ('gaab-fin-preavis') || 'effectue',
      prorata: champ('gaab-fin-prorata') || 'calendaires',
      indemniteVersee: champ('gaab-fin-indemnite').trim() || null,
      treizieme: champ('gaab-fin-treizieme').trim() || null,
      forfaitJours: champ('gaab-fin-forfait').trim() || null,
      employeur: {
        raison_sociale: id.emp_raison_sociale, forme: id.emp_forme,
        adresse: id.emp_adresse_etab, ville: _gaabVille(id.emp_adresse_etab),
        siret: id.emp_siret, ape: id.emp_ape,
        signataire: id.emp_rep_nom, qualite: id.emp_rep_qualite,
        mutuelle: id.emp_mutuelle, prevoyance: id.emp_prevoyance,
      },
    });
    const u8  = pdfOctets(r.pdf_base64);
    const nom = `fin-de-contrat-${e.mat}-${dateSortie}.pdf`;
    const taille = r.pages + ' page' + (r.pages > 1 ? 's' : '') + ', ' + Math.max(1, Math.round(u8.length / 1024)) + ' Ko';
    if (fen && !fen.closed) {
      afficherApercuPdf(fen, u8, nom);
      _gaabMajFin('✓ aperçu ouvert dans un nouvel onglet — ' + nom + ', ' + taille, 'ok');
    } else {
      _gaabMajFin('✓ ' + nom + ', ' + taille + " — l'onglet d'aperçu n'a pas pu s'ouvrir : ", 'ok');
      lienPdfSecours(document.getElementById('gaab-fin-etat'), u8, nom);
    }
  } catch (err) {
    fen?.close();
    _gaabMajFin('échec : ' + errToStr(err), 'err');
  }
};

// Le tableau est reconstruit à neuf : il faut lui rendre l'état d'affichage
// courant (mode édition, colonne de rémunération révélée), sinon un ajout
// referme silencieusement ce que l'utilisateur avait ouvert.
function _gaabRestaureVueTableau() {
  if (_gaabEditMode) {
    document.querySelectorAll('#gaab-tbody td').forEach(td => { td.contentEditable = 'true'; });
  }
  const type = document.getElementById('gaab-saltype')?.value;
  if (type && document.getElementById('gaab-table')?.classList.contains('gaab-sal-visible')) {
    document.querySelectorAll('.gaab-sal').forEach(cell => {
      cell.textContent = _gaabSalStr(parseFloat(cell.dataset.bh), type);
    });
    gaabRenderBox(type);   // l'effectif a changé → la dispersion aussi
  }
}

// Âge courant (années révolues) à partir de la date de naissance ISO.
function _gaabAge(naissanceIso) {
  const [y, m, d] = naissanceIso.split('-').map(Number);
  const [ty, tm, td] = DATE_TODAY.split('-').map(Number);
  let age = ty - y;
  if (tm < m || (tm === m && td < d)) age--;
  return age;
}

// ── Taux de RQTH ───────────────────────────────────────────────────────────────
function gaabRenderRqth() {
  const host = document.getElementById('gaab-rqth');
  if (!host) return;
  const total  = GAAB_EMPLOYES.length;
  const nRqth  = GAAB_EMPLOYES.filter(e => e.rqth).length;
  const taux   = total ? (nRqth / total) * 100 : 0;
  const txtTaux = taux.toLocaleString('fr-FR', { minimumFractionDigits: 1, maximumFractionDigits: 1 });
  const SEUIL_EA = 55;
  const atteint  = taux >= SEUIL_EA;
  const w = Math.min(100, taux / SEUIL_EA * 100).toFixed(1); // jauge : 100 % = seuil EA atteint
  host.innerHTML = `
    <div class="gaab-rqth-row">
      <span class="gaab-rqth-pct">${txtTaux} %</span>
      <span class="gaab-rqth-frac">${nRqth} / ${total} salariés RQTH</span>
      <span class="gaab-rqth-badge ${atteint ? 'ok' : 'ko'}">${atteint ? '✓ seuil entreprise adaptée atteint' : '✗ sous le seuil entreprise adaptée'}</span>
    </div>
    <div class="gaab-rqth-bar"><span style="width:${w}%"></span><i class="gaab-rqth-seuil" title="Seuil EA 55 %"></i></div>
    <div class="gaab-rqth-note">Entreprise adaptée : au moins <b>55 %</b> de l'effectif en situation de handicap (RQTH).
    Pour mémoire, l'obligation d'emploi (OETH) des entreprises ordinaires d'au moins 20 salariés est de <b>6 %</b>.</div>`;
}

// ── Pyramide des âges H/F ──────────────────────────────────────────────────────
function gaabRenderPyramide() {
  const host = document.getElementById('gaab-pyramide');
  if (!host) return;

  // Tranches de 5 ans, de la plus âgée (en haut) à la plus jeune (en bas).
  const bands = [
    { lbl: '60 +',    lo: 60, hi: 200 },
    { lbl: '55–59',   lo: 55, hi: 59  },
    { lbl: '50–54',   lo: 50, hi: 54  },
    { lbl: '45–49',   lo: 45, hi: 49  },
    { lbl: '40–44',   lo: 40, hi: 44  },
    { lbl: '35–39',   lo: 35, hi: 39  },
    { lbl: '30–34',   lo: 30, hi: 34  },
    { lbl: '25–29',   lo: 25, hi: 29  },
    { lbl: '< 25',    lo: 0,  hi: 24  },
  ];
  const ages = GAAB_EMPLOYES.map(e => ({ age: _gaabAge(e.naissance), sexe: e.sexe }));
  const rows = bands.map(b => ({
    lbl: b.lbl,
    h: ages.filter(a => a.sexe === 'H' && a.age >= b.lo && a.age <= b.hi).length,
    f: ages.filter(a => a.sexe === 'F' && a.age >= b.lo && a.age <= b.hi).length,
  }));
  const totH = ages.filter(a => a.sexe === 'H').length;
  const totF = ages.filter(a => a.sexe === 'F').length;
  const moyH = totH ? ages.filter(a => a.sexe === 'H').reduce((s, a) => s + a.age, 0) / totH : 0;
  const moyF = totF ? ages.filter(a => a.sexe === 'F').reduce((s, a) => s + a.age, 0) / totF : 0;
  const maxC = Math.max(1, ...rows.map(r => Math.max(r.h, r.f)));

  // Géométrie SVG : axe central, H à gauche (miroir), F à droite.
  const W = 1000, cx = 500, lblW = 96, gap = 56;
  const xMaxL = lblW + 10, xMaxR = W - 10;     // bornes des barres
  const halfL = cx - gap / 2 - xMaxL;          // largeur dispo côté H
  const halfR = xMaxR - (cx + gap / 2);        // largeur dispo côté F
  const rowH = 30, top = 24, barH = 20;
  const H = top + rows.length * rowH + 46;

  const svgRows = rows.map((r, i) => {
    const y = top + i * rowH;
    const wH = (r.h / maxC) * halfL;
    const wF = (r.f / maxC) * halfR;
    const xH = cx - gap / 2 - wH;
    const xF = cx + gap / 2;
    const barHtml =
      (r.h ? `<rect x="${xH.toFixed(1)}" y="${y}" width="${wH.toFixed(1)}" height="${barH}" class="gp-bar-h"/>
              <text x="${(xH - 6).toFixed(1)}" y="${y + barH / 2 + 4}" text-anchor="end" class="gp-cnt">${r.h}</text>` : '')
      + (r.f ? `<rect x="${xF.toFixed(1)}" y="${y}" width="${wF.toFixed(1)}" height="${barH}" class="gp-bar-f"/>
              <text x="${(xF + wF + 6).toFixed(1)}" y="${y + barH / 2 + 4}" text-anchor="start" class="gp-cnt">${r.f}</text>` : '');
    return `${barHtml}
      <text x="${cx}" y="${y + barH / 2 + 4}" text-anchor="middle" class="gp-band">${r.lbl}</text>`;
  }).join('');

  const yBase = top + rows.length * rowH + 4;
  host.innerHTML = `
  <svg viewBox="0 0 ${W} ${H}" class="gaab-pyr-svg" preserveAspectRatio="xMidYMid meet">
    <text x="${(xMaxL + (cx - gap / 2)) / 2}" y="16" text-anchor="middle" class="gp-head gp-h">Hommes (${totH})</text>
    <text x="${((cx + gap / 2) + xMaxR) / 2}" y="16" text-anchor="middle" class="gp-head gp-f">Femmes (${totF})</text>
    ${svgRows}
    <line x1="${cx}" y1="${top - 4}" x2="${cx}" y2="${yBase}" class="gp-axis"/>
    <text x="${(xMaxL + (cx - gap / 2)) / 2}" y="${yBase + 26}" text-anchor="middle" class="gp-moy">âge moyen ${moyH.toFixed(0)} ans</text>
    <text x="${((cx + gap / 2) + xMaxR) / 2}" y="${yBase + 26}" text-anchor="middle" class="gp-moy">âge moyen ${moyF.toFixed(0)} ans</text>
  </svg>`;
}

let _gaabEditMode = false;
window.gaabToggleEdit = function() {
  _gaabEditMode = !_gaabEditMode;
  const btn  = document.getElementById('gaab-edit-toggle');
  const icon = document.getElementById('gaab-lock-icon');
  btn?.classList.toggle('active', _gaabEditMode);
  if (icon) icon.textContent = _gaabEditMode ? '🔓' : '🔒';
  document.getElementById('gaab-table')?.classList.toggle('gaab-edit-mode', _gaabEditMode);
  document.querySelectorAll('#gaab-tbody td').forEach(td => {
    td.contentEditable = _gaabEditMode ? 'true' : 'false';
  });
};

let _gaabSalTimer = null;
let _gaabSalTick  = 0;

function _gaabHideSal() {
  clearInterval(_gaabSalTimer);
  _gaabSalTimer = null;
  document.getElementById('gaab-table')?.classList.remove('gaab-sal-visible');
  document.getElementById('gaab-box-section')?.classList.remove('revealed');
  const sel = document.getElementById('gaab-saltype');
  if (sel) sel.value = '';
  const cd = document.getElementById('gaab-countdown');
  if (cd) cd.textContent = '';
}

window.gaabUpdateSal = function(ticks) {
  const type = document.getElementById('gaab-saltype')?.value;
  if (!type) { _gaabHideSal(); return; }

  document.querySelectorAll('.gaab-sal').forEach(cell => {
    cell.textContent = _gaabSalStr(parseFloat(cell.dataset.bh), type);
  });

  document.getElementById('gaab-table')?.classList.add('gaab-sal-visible');

  // Boîte à moustaches — même base que la colonne révélée
  gaabRenderBox(type);
  document.getElementById('gaab-box-section')?.classList.add('revealed');

  clearInterval(_gaabSalTimer);
  _gaabSalTick = ticks ?? 10;
  const cd = document.getElementById('gaab-countdown');
  if (cd) cd.textContent = _gaabSalTick;
  _gaabSalTimer = setInterval(() => {
    _gaabSalTick--;
    if (cd) cd.textContent = _gaabSalTick > 0 ? _gaabSalTick : '';
    if (_gaabSalTick <= 0) _gaabHideSal();
  }, 1000);
};

window.gaabRevealSal = function() {
  const sel = document.getElementById('gaab-saltype');
  if (sel && !sel.value) sel.value = 'bm';
  if (_gaabSalTimer) {
    _gaabSalTick += 20;
    const cd = document.getElementById('gaab-countdown');
    if (cd) cd.textContent = _gaabSalTick;
  } else {
    gaabUpdateSal(10);
  }
};

// ── Répartition des salaires — boîte à moustaches ──────────────────────────────
const _GAAB_BASIS_LBL = { bh: 'brut horaire', bm: 'brut mensuel', nm: 'net mensuel', nh: 'net horaire' };

function _gaabSalVal(bh, type) {
  const bm = bh * 151.67;
  const nm = bm * 0.79;
  switch (type) {
    case 'bh': return bh;
    case 'nh': return nm / 151.67;
    case 'nm': return nm;
    default:   return bm;            // 'bm'
  }
}

// Quantile par interpolation linéaire (méthode dite « type 7 », celle d'Excel/R par défaut)
function _gaabQuantile(sorted, q) {
  const pos  = (sorted.length - 1) * q;
  const base = Math.floor(pos);
  const rest = pos - base;
  return sorted[base + 1] !== undefined
    ? sorted[base] + rest * (sorted[base + 1] - sorted[base])
    : sorted[base];
}

window.gaabRenderBox = function(type) {
  type = type || document.getElementById('gaab-saltype')?.value || 'bm';
  const host = document.getElementById('gaab-box-plot');
  if (!host) return;

  // Chaque point garde le sexe du salarié, pour colorer H/F dans le nuage
  const pts  = GAAB_EMPLOYES.map(e => ({ v: _gaabSalVal(e.bh, type), sexe: e.sexe }))
                            .sort((a, b) => a.v - b.v);
  const vals = pts.map(p => p.v);
  const n    = vals.length;
  const min  = vals[0], max = vals[n - 1];
  const q1   = _gaabQuantile(vals, 0.25);
  const med  = _gaabQuantile(vals, 0.50);
  const q3   = _gaabQuantile(vals, 0.75);
  const iqr  = q3 - q1;
  const mean = vals.reduce((s, v) => s + v, 0) / n;

  // Moustaches de Tukey : extrêmes contenus dans [Q1−1,5·IQR ; Q3+1,5·IQR]
  const loFence = q1 - 1.5 * iqr;
  const hiFence = q3 + 1.5 * iqr;
  const wLo = vals.find(v => v >= loFence);
  const wHi = [...vals].reverse().find(v => v <= hiFence);
  const outliers = vals.filter(v => v < loFence || v > hiFence);

  // Échelle horizontale avec marge
  const lo  = Math.min(min, wLo);
  const hi  = Math.max(max, wHi);
  const pad = (hi - lo) * 0.08 || 1;
  const dLo = lo - pad, dHi = hi + pad;

  const W = 1000, x0 = 70, x1 = 960;
  const sx = v => (x0 + (v - dLo) / (dHi - dLo) * (x1 - x0)).toFixed(1);
  const cy = 78, bTop = 50, bBot = 106, capTop = 60, capBot = 96;

  const dec  = (type === 'bh' || type === 'nh') ? 2 : 0;
  const fmt  = v => v.toLocaleString('fr-FR', { minimumFractionDigits: dec, maximumFractionDigits: dec });
  const unit = (type === 'bh' || type === 'nh') ? ' €/h' : ' €';

  // Points individuels (jitter déterministe, donc stable d'un rendu à l'autre)
  const dots = pts.map(({ v, sexe }, i) => {
    const j     = (((i * 37 + 11) % 23) / 23 - 0.5) * 30;
    const isOut = v < loFence || v > hiFence;
    const sx_   = sexe === 'F' ? 'gb-f' : 'gb-h';
    return `<circle cx="${sx(v)}" cy="${(cy + j).toFixed(1)}" r="3.6" class="gb-dot ${sx_}${isOut ? ' gb-out' : ''}"><title>${sexe === 'F' ? 'Femme' : 'Homme'} — ${fmt(v)}${unit}</title></circle>`;
  }).join('');

  // Médianes par sexe : deux traits courts au-dessus de la boîte
  const parSexe = s => pts.filter(p => p.sexe === s).map(p => p.v);
  const vH = parSexe('H'), vF = parSexe('F');
  const medH = vH.length ? _gaabQuantile(vH, 0.5) : null;
  const medF = vF.length ? _gaabQuantile(vF, 0.5) : null;
  const medSx = (m, c) => m == null ? ''
    : `<line x1="${sx(m)}" y1="${bTop - 22}" x2="${sx(m)}" y2="${bTop - 4}" class="gb-medsx ${c}"/>`;

  const lbl = (v, txt) =>
    `<text x="${sx(v)}" y="138" text-anchor="middle" class="gb-tick">${txt}</text>
     <text x="${sx(v)}" y="158" text-anchor="middle" class="gb-val">${fmt(v)}</text>`;

  host.innerHTML = `
  <svg viewBox="0 0 ${W} 200" class="gaab-box-svg" preserveAspectRatio="xMidYMid meet">
    <line x1="${sx(wLo)}" y1="${cy}" x2="${sx(q1)}" y2="${cy}" class="gb-whisk"/>
    <line x1="${sx(q3)}" y1="${cy}" x2="${sx(wHi)}" y2="${cy}" class="gb-whisk"/>
    <line x1="${sx(wLo)}" y1="${capTop}" x2="${sx(wLo)}" y2="${capBot}" class="gb-whisk"/>
    <line x1="${sx(wHi)}" y1="${capTop}" x2="${sx(wHi)}" y2="${capBot}" class="gb-whisk"/>
    <rect x="${sx(q1)}" y="${bTop}" width="${(sx(q3) - sx(q1)).toFixed(1)}" height="${bBot - bTop}" class="gb-box"/>
    <line x1="${sx(med)}"  y1="${bTop}"     x2="${sx(med)}"  y2="${bBot}"     class="gb-med"/>
    <line x1="${sx(mean)}" y1="${bTop - 6}" x2="${sx(mean)}" y2="${bBot + 6}" class="gb-mean"/>
    ${medSx(medH, 'gb-h')}
    ${medSx(medF, 'gb-f')}
    ${dots}
    ${lbl(wLo, 'min')}
    ${lbl(q1,  'Q1')}
    ${lbl(med, 'méd.')}
    ${lbl(q3,  'Q3')}
    ${lbl(wHi, 'max')}
  </svg>`;

  const basis = document.getElementById('gaab-box-basis');
  if (basis) basis.textContent = '// ' + (_GAAB_BASIS_LBL[type] || 'brut mensuel');

  const leg = document.getElementById('gaab-box-legend');
  if (leg) {
    const ratio = (q3 / q1).toFixed(2).replace('.', ',');
    leg.innerHTML = `
      <span><b>${n}</b> salariés</span>
      <span class="gb-l-med">— médiane <b class="gb-num">${fmt(med)}${unit}</b></span>
      <span class="gb-l-mean">┄ moyenne <b class="gb-num">${fmt(mean)}${unit}</b></span>
      <span>écart interquartile <b class="gb-num">${fmt(iqr)}${unit}</b></span>
      <span>ratio Q3/Q1 <b>${ratio}</b></span>
      ${medH != null ? `<span class="gb-l-h"><span class="gb-sw">●</span> hommes (${vH.length}) — méd. <b>${fmt(medH)}${unit}</b></span>` : ''}
      ${medF != null ? `<span class="gb-l-f"><span class="gb-sw">●</span> femmes (${vF.length}) — méd. <b>${fmt(medF)}${unit}</b></span>` : ''}
      ${medH != null && medF != null ? `<span class="gb-l-gap">écart médian F/H <b>${((medF / medH - 1) * 100).toFixed(1).replace('.', ',')} %</b></span>` : ''}
      ${outliers.length ? `<span class="gb-l-out">${outliers.length} atypique${outliers.length > 1 ? 's' : ''}</span>` : ''}`;
  }
};

// ── Ajout d'un salarié ────────────────────────────────────────────────────────
// Le formulaire saisit EXACTEMENT les champs du modèle GAAB_EMPLOYES : les huit
// colonnes du tableau, plus le sexe et la RQTH. Ces deux-là ne sont pas des
// colonnes, mais ils alimentent la pyramide des âges et le taux de travailleurs
// handicapés : les omettre ferait entrer le nouveau salarié dans l'effectif sans
// qu'il apparaisse dans aucun des deux indicateurs.

// Date du jour au sens strict. DATE_TODAY, dans le simulateur, vaut le DERNIER
// jour du mois courant (c'est une date de paie, pas une date calendaire) : la
// reprendre telle quelle daterait toute embauche de la fin du mois.
function _gaabAujourdhui() {
  const d = new Date();
  return [d.getFullYear(),
          String(d.getMonth() + 1).padStart(2, '0'),
          String(d.getDate()).padStart(2, '0')].join('-');
}

// Matricule suivant au format XN-NNN, en repartant du plus grand numéro utilisé
// (et non du nombre de salariés : une suppression ne doit pas rejouer un numéro).
function _gaabProchainMat() {
  const max = GAAB_EMPLOYES.reduce((m, e) => {
    const n = parseInt(String(e.mat).replace(/\D/g, ''), 10);
    return Number.isFinite(n) && n > m ? n : m;
  }, 0);
  return 'XN-' + String(max + 1).padStart(3, '0');
}

// Lecture d'un montant saisi à la française. `parseFloat` s'arrête au premier
// caractère non numérique : sur « 3 200,50 » — la forme même que le tableau
// affiche, et donc celle qu'on recopie — il rend 3, et le salarié entre dans
// l'effectif à 0,02 €/h sans que rien ne le signale. On retire donc les espaces
// (y compris l'insécable étroit de toLocaleString), on traite le point comme un
// séparateur de milliers dès qu'une virgule est présente, et on REFUSE tout ce
// qui n'est pas un nombre entier de bout en bout plutôt que d'en tronquer un.
function _gaabNombre(txt) {
  let t = String(txt).replace(/[\s\u00a0\u202f\u2009]/g, '');
  if (t.includes(',')) t = t.replace(/\./g, '').replace(',', '.');
  return /^\d+(\.\d+)?$/.test(t) ? parseFloat(t) : NaN;
}

// Conversion inverse de _gaabSalVal : quelle que soit la base saisie, on stocke
// un brut horaire, seule valeur retenue par le modèle.
function _gaabBhDepuis(val, base) {
  switch (base) {
    case 'bm': return val / 151.67;
    case 'nm': return val / 0.79 / 151.67;
    case 'nh': return val / 0.79;
    default:   return val;          // 'bh'
  }
}

window.gaabOpenForm = function() {
  const panel = document.getElementById('gaab-form-panel');
  if (!panel) return;

  // Réinitialisation complète : le panneau sert aussi bien au 1er qu'au 10e ajout.
  document.getElementById('gaab-next').style.display  = 'none';
  document.getElementById('gaab-form-body').style.display = '';
  document.getElementById('gaab-form-err').textContent = '';
  document.getElementById('gaab-next-note').textContent = '';

  const v = (id, val) => { const el = document.getElementById(id); if (el) el.value = val; };
  v('gf-mat',       _gaabProchainMat());
  v('gf-nom',       '');
  v('gf-prenom',    '');
  v('gf-sexe',      'H');
  v('gf-naissance', '');
  v('gf-embauche',  _gaabAujourdhui());
  v('gf-poste',     '');
  v('gf-etp',       '100');
  v('gf-salbase',   'bm');
  v('gf-sal',       '');
  const rqth = document.getElementById('gf-rqth');
  if (rqth) rqth.checked = false;
  gaabPreviewSal();

  // Le formulaire prend toute la vue : tableau, indicateurs et barre d'outils
  // s'effacent le temps de la saisie, sinon on saisit une embauche par-dessus
  // un effectif qui n'est pas encore le bon.
  document.querySelector('.gaab-wrap')?.classList.add('gaab-form-open');
  panel.style.display = 'block';
  window.scrollTo({ top: 0, behavior: 'smooth' });
  document.getElementById('gf-nom')?.focus();
};

window.gaabCloseForm = function() {
  document.querySelector('.gaab-wrap')?.classList.remove('gaab-form-open');
  const panel = document.getElementById('gaab-form-panel');
  if (panel) panel.style.display = 'none';
};

// Aperçu des quatre bases à partir de la valeur saisie : le gestionnaire saisit
// dans l'unité qu'il a sous la main (brut mensuel le plus souvent) et vérifie
// tout de suite ce que ça donne ailleurs.
window.gaabPreviewSal = function() {
  const host = document.getElementById('gf-sal-preview');
  if (!host) return;
  const val  = _gaabNombre(document.getElementById('gf-sal')?.value || '');
  const base = document.getElementById('gf-salbase')?.value || 'bm';
  if (!Number.isFinite(val) || val <= 0) { host.textContent = ''; return; }
  const bh = _gaabBhDepuis(val, base);
  host.textContent = ['bh', 'bm', 'nm', 'nh']
    .filter(t => t !== base)
    .map(t => _GAAB_BASIS_LBL[t] + ' ' + _gaabSalStr(bh, t))
    .join('  ·  ');
};

window.gaabSubmitForm = function() {
  const val = id => String(document.getElementById(id)?.value || '').trim();
  const err = document.getElementById('gaab-form-err');

  const mat       = val('gf-mat');
  const nom       = val('gf-nom');
  const prenom    = val('gf-prenom');
  const sexe      = val('gf-sexe');
  const naissance = val('gf-naissance');
  const embauche  = val('gf-embauche');
  const poste     = val('gf-poste');
  const etp       = _gaabNombre(val('gf-etp'));
  const salBrut   = _gaabNombre(val('gf-sal'));
  const salBase   = val('gf-salbase');
  const rqth      = document.getElementById('gf-rqth')?.checked ?? false;

  const pbs = [];
  if (!mat)                                       pbs.push('matricule obligatoire');
  else if (GAAB_EMPLOYES.some(e => e.mat === mat)) pbs.push(`le matricule ${mat} est déjà attribué`);
  if (!nom)       pbs.push('nom obligatoire');
  if (!prenom)    pbs.push('prénom obligatoire');
  if (!poste)     pbs.push('poste obligatoire');
  if (!naissance) pbs.push('date de naissance obligatoire');
  if (!embauche)  pbs.push('date d\'embauche obligatoire');
  if (naissance && embauche) {
    if (naissance >= embauche) pbs.push('la naissance doit précéder l\'embauche');
    else if (_gaabAgeALaDate(naissance, embauche) < 16) {
      pbs.push('moins de 16 ans à l\'embauche (art. L4153-1 C. trav.)');
    }
  }
  if (!Number.isInteger(etp) || etp < 1 || etp > 100) pbs.push('ETP attendu : nombre entier entre 1 et 100');
  if (!Number.isFinite(salBrut) || salBrut <= 0) {
    pbs.push('rémunération illisible ou nulle — attendu un nombre, ex. 3 200,50');
  }

  if (pbs.length) {
    err.innerHTML = pbs.map(p => '· ' + esc(p)).join('<br>');
    return;
  }
  err.textContent = '';

  // Brut horaire arrondi au millionième. Le centime ne suffit pas : 3 200,50 €
  // mensuels font 21,101668 €/h, et arrondir à 21,10 rendrait 3 200,24 € quand
  // le gestionnaire rebascule la colonne en brut mensuel — un écart qu'il verra.
  // Six décimales font tenir l'aller-retour au centime près sur toute la plage
  // de salaires utile (vérifié de 1 000 à 12 000 € mensuels) ; deux et quatre
  // décimales ne le font pas. L'affichage arrondit à deux de toute façon.
  const bh = Math.round(_gaabBhDepuis(salBrut, salBase) * 1e6) / 1e6;

  GAAB_EMPLOYES.push({ mat, nom, prenom, sexe, naissance, rqth, embauche, poste, bh, etp });
  _gaabDernierMat = mat;
  gaabRenderEffectif(mat);

  // Saisie terminée → on masque le formulaire et on propose la suite.
  document.getElementById('gaab-form-body').style.display = 'none';
  document.getElementById('gaab-next-who').textContent = `${prenom} ${nom} — ${mat}`;
  document.getElementById('gaab-next').style.display = 'block';
};

// Âge révolu à une date donnée (l'embauche), et non à aujourd'hui : c'est l'âge
// à l'embauche que le code du travail encadre.
function _gaabAgeALaDate(naissanceIso, refIso) {
  const [y, m, d]    = naissanceIso.split('-').map(Number);
  const [ry, rm, rd] = refIso.split('-').map(Number);
  let age = ry - y;
  if (rm < m || (rm === m && rd < d)) age--;
  return age;
}

// Les trois suites de la saisie. Rien n'est branché pour l'instant : ces écrans
// restent à écrire, et annoncer le contraire ne rendrait service à personne.
const _GAAB_NEXT_LBL = {
  contrat:   'Contrat de travail',
  dpae:      'DPAE (déclaration préalable à l\'embauche)',
  documents: 'Documents d\'embauche',
  // Depuis le décret n° 2016-1908, la visite médicale d'embauche n'existe plus
  // sous ce nom : c'est une visite d'information et de prévention, dans les
  // trois mois suivant la prise de poste — sauf suivi individuel renforcé
  // (poste à risque), où l'examen d'aptitude reste préalable à l'embauche.
  visite:    'Visite d\'information et de prévention (VIP)',
};

// Matricule du dernier salarié enregistré, pour enchaîner sur son contrat.
let _gaabDernierMat = null;

window.gaabNextAction = function(kind) {
  if (kind === 'contrat') { ctDepuisGaabrielle(_gaabDernierMat); return; }
  const note = document.getElementById('gaab-next-note');
  if (!note) return;
  note.innerHTML = `<b>${esc(_GAAB_NEXT_LBL[kind] || kind)}</b> — module non encore écrit.
    Le salarié est bien enregistré dans l'effectif ; cette étape viendra s'y greffer.`;
};


// ── Contrat de travail ────────────────────────────────────────────────────────
// Rédaction d'un contrat à partir de trois choses : les informations saisies en
// haut, un catalogue de clauses qu'on coche et qu'on ordonne, et un aperçu qui
// se recompose à chaque frappe.
//
// Un principe gouverne tout le module : CT_CHAMPS est la SEULE déclaration d'une
// information. Chaque entrée produit à la fois le champ de saisie, la variable
// utilisable dans les clauses ({{cle}}) et le libellé affiché tant que rien n'est
// saisi. Ajouter une information, c'est ajouter une ligne — pas trois.
//
// Les corps de clause sont volontairement farfelus : cette itération sert à
// éprouver la mise en page, pas à produire un contrat opposable. L'ossature, en
// revanche, est celle d'un vrai contrat français (mentions obligatoires,
// articles, formules d'usage, bloc de signatures).

// Sociétés proposées au pré-remplissage. Aucune n'existe, et c'est voulu :
// le module ne conserve aucune donnée d'entreprise réelle.
const CT_ENTREPRISES = [
  {
    nom: 'Xenna Industries',
    v: {
      emp_raison_sociale: 'Xenna Industries',
      emp_forme:          'société par actions simplifiée',
      emp_capital:        '250 000 €',
      emp_siren:          '842 517 093',
      emp_siret:          '842 517 093 00027',
      emp_ape:            '62.01Z',
      emp_rcs:            'Nanterre',
      emp_adresse_siege:  '14, allée des Signaux Faibles — 92130 Issy-les-Moulineaux',
      emp_adresse_etab:   '14, allée des Signaux Faibles — 92130 Issy-les-Moulineaux',
      emp_rep_nom:        'Bayaz le Magi',
      emp_rep_qualite:    'président',
      emp_urssaf:         'URSSAF Île-de-France',
      emp_urssaf_num:     '117 000000 842517093',
      emp_idcc:           '1486',
      emp_ccn:            'Bureaux d’études techniques (Syntec)',
      emp_retraite:       'AGIRC-ARRCO — Malakoff Humanis',
      emp_prevoyance:     'Malakoff Humanis Prévoyance',
      emp_mutuelle:       'Harmonie Mutuelle',
      emp_sante_travail:  'SST Hauts-de-Seine',
      emp_effectif:       '20 salariés',
    },
  },
  {
    nom: 'Gaabrielle Services',
    v: {
      emp_raison_sociale: 'Gaabrielle Services',
      emp_forme:          'société à responsabilité limitée',
      emp_capital:        '40 000 €',
      emp_siren:          '509 331 774',
      emp_siret:          '509 331 774 00013',
      emp_ape:            '78.10Z',
      emp_rcs:            'Metz',
      emp_adresse_siege:  '3, quai des Écritures Anciennes — 57000 Metz',
      emp_adresse_etab:   '3, quai des Écritures Anciennes — 57000 Metz',
      emp_rep_nom:        'Sigarni la Guerrière',
      emp_rep_qualite:    'gérante',
      emp_urssaf:         'URSSAF Lorraine',
      emp_urssaf_num:     '157 000000 509331774',
      emp_idcc:           '0016',
      emp_ccn:            'Transports routiers et activités auxiliaires',
      emp_retraite:       'AGIRC-ARRCO — AG2R La Mondiale',
      emp_prevoyance:     'AG2R Prévoyance',
      emp_mutuelle:       'Mutuelle de l’Est',
      emp_sante_travail:  'Santé au travail Moselle',
      emp_effectif:       '8 salariés',
    },
  },
];

// Motifs de recours au CDD — liste de l'article L1242-2 du code du travail.
const CT_MOTIFS_CDD = [
  'Remplacement d’un salarié absent',
  'Remplacement d’un salarié passé provisoirement à temps partiel',
  'Attente de l’entrée en service d’un salarié recruté en CDI',
  'Attente de la suppression définitive du poste',
  'Accroissement temporaire de l’activité de l’entreprise',
  'Emploi à caractère saisonnier',
  'Emploi pour lequel il est d’usage de ne pas recourir au CDI',
  'Remplacement du chef d’entreprise ou de son conjoint',
  'Contrat conclu au titre de la politique de l’emploi',
  'Complément de formation professionnelle au salarié',
];

// ── Le schéma unique ──────────────────────────────────────────────────────────
// k    clé (= id du champ « ctf-<k> » ET nom de la variable « {{k}} »)
// l    libellé du champ de saisie
// p    libellé d'attente, imprimé dans les clauses tant que rien n'est saisi
// t    type : text (défaut), date, euro, num, area, check, ou un tableau d'options
// w    largeur : 'h' (double colonne) ou 'w' (pleine largeur)
// c    condition d'affichage : nom d'un groupe conditionnel (voir ctCond)
// d    valeur par défaut
const CT_CHAMPS = [
  { id: 'emp', titre: 'Employeur', champs: [
    { k: 'emp_raison_sociale', l: 'Raison sociale',              p: 'RAISON SOCIALE DE L’EMPLOYEUR', w: 'h' },
    { k: 'emp_forme',          l: 'Forme juridique',             p: 'FORME JURIDIQUE' },
    { k: 'emp_capital',        l: 'Capital social',              p: 'CAPITAL SOCIAL' },
    { k: 'emp_siren',          l: 'SIREN',                       p: 'NUMÉRO SIREN' },
    { k: 'emp_siret',          l: 'SIRET de l’établissement', p: 'SIRET DE L’ÉTABLISSEMENT' },
    { k: 'emp_ape',            l: 'Code APE / NAF',              p: 'CODE APE' },
    { k: 'emp_rcs',            l: 'RCS (ville)',                 p: 'VILLE DU RCS' },
    { k: 'emp_adresse_siege',  l: 'Adresse du siège',            p: 'ADRESSE DU SIÈGE', w: 'w' },
    { k: 'emp_adresse_etab',   l: 'Adresse de l’établissement', p: 'ADRESSE DE L’ÉTABLISSEMENT', w: 'w' },
    { k: 'emp_rep_nom',        l: 'Représentant légal',          p: 'REPRÉSENTANT LÉGAL', w: 'h' },
    { k: 'emp_rep_qualite',    l: 'Qualité du représentant',     p: 'QUALITÉ DU REPRÉSENTANT' },
    { s: 'Rattachements' },
    { k: 'emp_urssaf',         l: 'URSSAF de rattachement',      p: 'URSSAF DE RATTACHEMENT', w: 'h' },
    { k: 'emp_urssaf_num',     l: 'N° de compte URSSAF',         p: 'NUMÉRO DE COMPTE URSSAF' },
    { k: 'emp_idcc',           l: 'IDCC',                        p: 'IDCC' },
    { k: 'emp_ccn',            l: 'Convention collective',       p: 'CONVENTION COLLECTIVE APPLICABLE', w: 'h' },
    { k: 'emp_retraite',       l: 'Retraite complémentaire',     p: 'CAISSE DE RETRAITE COMPLÉMENTAIRE' },
    { k: 'emp_prevoyance',     l: 'Prévoyance',                  p: 'ORGANISME DE PRÉVOYANCE' },
    { k: 'emp_mutuelle',       l: 'Mutuelle',                    p: 'ORGANISME DE MUTUELLE' },
    { k: 'emp_sante_travail',  l: 'Service de santé au travail', p: 'SERVICE DE SANTÉ AU TRAVAIL' },
    { k: 'emp_effectif',       l: 'Effectif',                    p: 'EFFECTIF DE L’ENTREPRISE' },
  ]},

  { id: 'sal', titre: 'Salarié', champs: [
    { k: 'sal_nom',            l: 'Nom de naissance',            p: 'NOM DU SALARIÉ' },
    { k: 'sal_nom_usage',      l: 'Nom d’usage',            p: 'NOM D’USAGE' },
    { k: 'sal_prenoms',        l: 'Prénom(s)',                   p: 'PRÉNOM DU SALARIÉ' },
    { k: 'sal_naissance',      l: 'Date de naissance',           p: 'DATE DE NAISSANCE', t: 'date' },
    { k: 'sal_lieu_naissance', l: 'Lieu de naissance',           p: 'LIEU DE NAISSANCE' },
    { k: 'sal_nationalite',    l: 'Nationalité',                 p: 'NATIONALITÉ', d: 'française' },
    { k: 'sal_nir',            l: 'N° de sécurité sociale',      p: 'NUMÉRO DE SÉCURITÉ SOCIALE', w: 'h' },
    { k: 'sal_matricule',      l: 'Matricule',                   p: 'MATRICULE' },
    { k: 'sal_adresse',        l: 'Adresse',                     p: 'ADRESSE DU SALARIÉ', w: 'w' },
    { k: 'sal_tel',            l: 'Téléphone',                   p: 'TÉLÉPHONE' },
    { k: 'sal_email',          l: 'Courriel',                    p: 'COURRIEL' },
    { k: 'sal_urgence',        l: 'Personne à prévenir',         p: 'PERSONNE À PRÉVENIR', w: 'h' },
    { k: 'sal_iban',           l: 'IBAN',                        p: 'IBAN DU SALARIÉ', w: 'h' },
    { k: 'sal_situation',      l: 'Situation avant l’embauche', p: 'SITUATION ANTÉRIEURE' },
    { k: 'sal_hors_ue',        l: 'Ressortissant hors UE / EEE / Suisse — titre de séjour requis', t: 'check', w: 'w' },
    { k: 'sal_sejour_num',     l: 'N° de titre de séjour',       p: 'NUMÉRO DE TITRE DE SÉJOUR', c: 'sejour' },
    { k: 'sal_sejour_fin',     l: 'Validité du titre de séjour', p: 'VALIDITÉ DU TITRE DE SÉJOUR', t: 'date', c: 'sejour' },
  ]},

  { id: 'ctr', titre: 'Le contrat', champs: [
    { k: 'ctr_type',            l: 'Nature du contrat', p: 'NATURE DU CONTRAT', d: 'CDI',
      t: ['CDI', 'CDD', 'Apprentissage', 'Professionnalisation'] },
    { k: 'ctr_date_conclusion', l: 'Date de conclusion',   p: 'DATE DE CONCLUSION', t: 'date' },
    { k: 'ctr_date_effet',      l: 'Date de prise d’effet', p: 'DATE DE PRISE D’EFFET', t: 'date' },
    { k: 'ctr_lieu_signature',  l: 'Fait à',               p: 'LIEU DE SIGNATURE' },

    { s: 'Contrat à durée déterminée', c: 'cdd' },
    { k: 'ctr_cdd_motif',          l: 'Motif de recours', p: 'MOTIF DE RECOURS AU CDD', c: 'cdd', w: 'h', t: CT_MOTIFS_CDD },
    { k: 'ctr_cdd_terme',          l: 'Terme',            p: 'TYPE DE TERME', c: 'cdd', t: ['Terme précis', 'Terme imprécis'] },
    { k: 'ctr_cdd_fin',            l: 'Date de fin',      p: 'DATE DE FIN DU CONTRAT', c: 'cdd', t: 'date' },
    { k: 'ctr_cdd_duree_min',      l: 'Durée minimale',   p: 'DURÉE MINIMALE', c: 'cdd' },
    { k: 'ctr_cdd_remplace',       l: 'Salarié remplacé', p: 'NOM DU SALARIÉ REMPLACÉ', c: 'cdd' },
    { k: 'ctr_cdd_remplace_quali', l: 'Qualification du remplacé', p: 'QUALIFICATION DU SALARIÉ REMPLACÉ', c: 'cdd' },
    { k: 'ctr_cdd_renouv',         l: 'Renouvellements',  p: 'NOMBRE DE RENOUVELLEMENTS', c: 'cdd' },
    { k: 'ctr_cdd_indemnite',      l: 'Indemnité de fin de contrat', p: 'INDEMNITÉ DE FIN DE CONTRAT', c: 'cdd', d: '10 % de la rémunération brute totale' },

    { s: 'Alternance', c: 'alt' },
    { k: 'ctr_alt_cfa',          l: 'CFA / organisme de formation', p: 'CENTRE DE FORMATION', c: 'alt', w: 'h' },
    { k: 'ctr_alt_diplome',      l: 'Diplôme ou titre préparé',     p: 'DIPLÔME PRÉPARÉ', c: 'alt', w: 'h' },
    { k: 'ctr_alt_debut_cycle',  l: 'Début du cycle',               p: 'DÉBUT DU CYCLE DE FORMATION', c: 'alt', t: 'date' },
    { k: 'ctr_alt_fin_cycle',    l: 'Fin du cycle',                 p: 'FIN DU CYCLE DE FORMATION', c: 'alt', t: 'date' },
    { k: 'ctr_alt_tuteur',       l: 'Maître d’apprentissage / tuteur', p: 'MAÎTRE D’APPRENTISSAGE', c: 'alt', w: 'h' },
    { k: 'ctr_alt_tuteur_quali', l: 'Qualification du tuteur',      p: 'QUALIFICATION DU TUTEUR', c: 'alt' },
    { k: 'ctr_alt_tuteur_exp',   l: 'Expérience du tuteur',         p: 'EXPÉRIENCE DU TUTEUR', c: 'alt' },
    { k: 'ctr_alt_pct',          l: 'Rémunération (% SMIC / SMC)',  p: 'POURCENTAGE DU SMIC', c: 'alt' },
  ]},

  { id: 'pos', titre: 'Poste et temps de travail', champs: [
    { k: 'pos_intitule',    l: 'Intitulé du poste', p: 'INTITULÉ DU POSTE', w: 'h' },
    { k: 'pos_statut',      l: 'Statut',            p: 'STATUT', t: ['Ouvrier', 'Employé', 'Agent de maîtrise', 'Cadre'], d: 'Employé' },
    { k: 'pos_niveau',      l: 'Niveau',            p: 'NIVEAU' },
    { k: 'pos_echelon',     l: 'Échelon',           p: 'ÉCHELON' },
    { k: 'pos_coefficient', l: 'Coefficient',       p: 'COEFFICIENT' },
    { k: 'pos_position',    l: 'Position',          p: 'POSITION' },
    { k: 'pos_lieu',        l: 'Lieu de travail',   p: 'LIEU DE TRAVAIL', w: 'h' },
    { k: 'pos_mobilite',    l: 'Périmètre de mobilité', p: 'PÉRIMÈTRE DE MOBILITÉ', w: 'h' },

    { s: 'Durée du travail' },
    { k: 'pos_regime',   l: 'Régime', p: 'RÉGIME DE DURÉE DU TRAVAIL', w: 'h', d: 'Temps plein — 35 heures hebdomadaires',
      t: ['Temps plein — 35 heures hebdomadaires', 'Forfait annuel en heures', 'Forfait annuel en jours', 'Temps partiel'] },
    { k: 'pos_duree',    l: 'Durée contractuelle', p: 'DURÉE DU TRAVAIL', d: '35 heures hebdomadaires' },
    { k: 'pos_horaires', l: 'Horaires habituels',  p: 'HORAIRES DE TRAVAIL', w: 'h' },
    { k: 'pos_tp_repartition', l: 'Répartition hebdomadaire', p: 'RÉPARTITION DE LA DURÉE DU TRAVAIL', c: 'tp', w: 'w' },
    { k: 'pos_tp_hc',          l: 'Limite d’heures complémentaires', p: 'LIMITE D’HEURES COMPLÉMENTAIRES', c: 'tp' },
    { k: 'pos_tp_prevenance',  l: 'Délai de prévenance', p: 'DÉLAI DE PRÉVENANCE', c: 'tp', d: '7 jours ouvrés' },

    { s: 'Essai, congés, préavis' },
    { k: 'pos_essai',        l: 'Période d’essai',      p: 'DURÉE DE LA PÉRIODE D’ESSAI' },
    { k: 'pos_essai_renouv', l: 'Renouvellement de l’essai', p: 'RENOUVELLEMENT DE LA PÉRIODE D’ESSAI' },
    { k: 'pos_conges',       l: 'Congés payés',              p: 'DROIT À CONGÉS PAYÉS', d: '2,5 jours ouvrables par mois de travail effectif' },
    { k: 'pos_preavis',      l: 'Préavis',                   p: 'DURÉE DU PRÉAVIS' },
    { k: 'pos_teletravail',  l: 'Télétravail',               p: 'RÉGIME DE TÉLÉTRAVAIL' },

    { s: 'Non-concurrence' },
    { k: 'pos_nc_duree',        l: 'Durée',                 p: 'DURÉE DE LA NON-CONCURRENCE' },
    { k: 'pos_nc_perimetre',    l: 'Périmètre',             p: 'PÉRIMÈTRE DE NON-CONCURRENCE', w: 'h' },
    { k: 'pos_nc_contrepartie', l: 'Contrepartie financière', p: 'CONTREPARTIE FINANCIÈRE' },
  ]},

  { id: 'rem', titre: 'Rémunération', champs: [
    { k: 'rem_brut_mensuel', l: 'Brut mensuel',    p: 'RÉMUNÉRATION BRUTE MENSUELLE', t: 'euro' },
    { k: 'rem_brut_horaire', l: 'Brut horaire',    p: 'TAUX HORAIRE BRUT', t: 'euro' },
    { k: 'rem_mensualites',  l: 'Mensualités',     p: 'NOMBRE DE MENSUALITÉS', d: '12' },
    { k: 'rem_date_paiement', l: 'Date de paiement', p: 'DATE DE PAIEMENT DU SALAIRE', d: 'dernier jour ouvré' },
    { k: 'rem_mode_paiement', l: 'Mode de paiement', p: 'MODE DE PAIEMENT', d: 'virement bancaire' },

    { s: 'Primes' },
    { k: 'rem_13e',        l: 'Treizième mois',     p: 'TREIZIÈME MOIS' },
    { k: 'rem_anciennete', l: 'Prime d’ancienneté', p: 'PRIME D’ANCIENNETÉ' },
    { k: 'rem_objectifs',  l: 'Prime d’objectifs',  p: 'PRIME D’OBJECTIFS' },
    { k: 'rem_panier',     l: 'Prime de panier',    p: 'PRIME DE PANIER' },
    { k: 'rem_transport',  l: 'Frais de transport', p: 'PARTICIPATION AUX FRAIS DE TRANSPORT', d: '50 % de l’abonnement' },

    { s: 'Avantages en nature et frais' },
    { k: 'rem_avn_vehicule', l: 'Véhicule',         p: 'VÉHICULE DE FONCTION' },
    { k: 'rem_avn_logement', l: 'Logement',         p: 'AVANTAGE LOGEMENT' },
    { k: 'rem_avn_repas',    l: 'Repas',            p: 'AVANTAGE REPAS' },
    { k: 'rem_frais',        l: 'Barème de frais',  p: 'BARÈME DE FRAIS PROFESSIONNELS', w: 'h' },
  ]},
];

// Index plat : clé → définition. Construit une fois, consulté partout.
const CT_DEF = {};
CT_CHAMPS.forEach(g => g.champs.forEach(c => { if (c.k) CT_DEF[c.k] = c; }));

// Variables calculées — elles n'ont pas de champ de saisie mais s'emploient dans
// les clauses comme les autres. `get` reçoit l'état de saisie et rend une chaîne
// vide quand l'information manque, ce qui déclenche l'affichage du libellé.
const CT_DERIVES = {
  sal_nom_complet: {
    p: 'PRÉNOM ET NOM DU SALARIÉ',
    get: d => [d.sal_prenoms, d.sal_nom_usage || d.sal_nom].filter(Boolean).join(' '),
  },
  sal_age: {
    p: 'ÂGE DU SALARIÉ',
    get: d => (d.sal_naissance && d.ctr_date_effet && d.sal_naissance < d.ctr_date_effet)
      ? _gaabAgeALaDate(d.sal_naissance, d.ctr_date_effet) + ' ans' : '',
  },
  rem_brut_annuel: {
    p: 'RÉMUNÉRATION BRUTE ANNUELLE',
    get: d => {
      const b = _gaabNombre(d.rem_brut_mensuel || ''), m = _gaabNombre(d.rem_mensualites || '');
      return (Number.isFinite(b) && Number.isFinite(m) && b > 0 && m > 0) ? _ctEuro(b * m) : '';
    },
  },
};

// ── Les vingt clauses ─────────────────────────────────────────────────────────
// Titres et enchaînement d'un vrai contrat de travail français ; corps délibérément
// délirant, dans un futur proche où le droit du travail a mal tourné. C'est la mise
// en page qu'on éprouve ici, pas le fond.
//
// k    clé stable (sert aux renvois {{ref:k}} et au brouillon)
// t    intitulé de l'article
// on   cochée par défaut
// tag  pastille affichée dans le catalogue
// c    paragraphes : une chaîne, ou { si:'cdd'|'alt'|'tp'|'nc', t:'…' } pour un
//      paragraphe qui ne s'imprime que dans certaines configurations
const CT_CLAUSES_SRC = [
  { k: 'engagement', t: 'Engagement et objet du contrat', on: true, c: [
    '{{emp_raison_sociale}}, {{emp_forme}} au capital de {{emp_capital}}, immatriculée au registre du commerce et des sociétés de {{emp_rcs}} sous le numéro SIREN {{emp_siren}}, dont le siège est situé {{emp_adresse_siege}}, représentée par {{emp_rep_nom}}, agissant en qualité de {{emp_rep_qualite}}, engage {{sal_nom_complet}} en qualité de {{pos_intitule}}.',
    'L’engagement porte sur la mise à disposition de la disponibilité attentionnelle du salarié pendant les heures convenues. Il ne s’étend pas aux souvenirs formés antérieurement à la signature, qui demeurent la propriété pleine et entière de l’intéressé.',
    'Le salarié déclare se trouver, à la date des présentes, dans la situation suivante au regard de l’emploi : {{sal_situation}}. Il déclare en outre n’être lié à aucun autre employeur, à aucune entité successorale de lui-même, ni à aucune instance de lui-même hébergée sur un support tiers.',
    'Il reconnaît avoir pris connaissance du règlement intérieur, affiché {{emp_adresse_etab}} sur un panneau dont la lisibilité varie selon l’heure.',
  ]},

  { k: 'duree', t: 'Date d’effet et durée du contrat', on: true, c: [
    'Le présent contrat est conclu le {{ctr_date_conclusion}} et prend effet le {{ctr_date_effet}}, au premier réveil constaté du salarié suivant cette date. Il annule et remplace tout accord antérieur, y compris ceux conclus dans un état de conscience non homologué.',
    { si: 'cdi', t: 'Il est conclu pour une durée indéterminée. Chacune des parties peut y mettre fin dans les conditions fixées à l’{{ref:rupture}}.' },
    { si: 'cdd', t: 'Il est conclu pour une durée déterminée, au motif suivant : {{ctr_cdd_motif}}. Assorti d’un {{ctr_cdd_terme}}, il prend fin le {{ctr_cdd_fin}}, sans pouvoir durer moins de {{ctr_cdd_duree_min}}, et pourra être renouvelé {{ctr_cdd_renouv}} fois. Le salarié remplacé est {{ctr_cdd_remplace}}, occupant les fonctions de {{ctr_cdd_remplace_quali}}.' },
    { si: 'alt', t: 'Il couvre le cycle de formation dispensé par {{ctr_alt_cfa}} en vue de la préparation du diplôme suivant : {{ctr_alt_diplome}}, du {{ctr_alt_debut_cycle}} au {{ctr_alt_fin_cycle}}. Le suivi en entreprise est assuré par {{ctr_alt_tuteur}}, {{ctr_alt_tuteur_quali}}, justifiant de {{ctr_alt_tuteur_exp}} d’expérience et d’un taux de présence corporelle supérieur à la moyenne du service.' },
  ]},

  { k: 'essai', t: 'Période d’essai', on: true, c: [
    'Le contrat ne deviendra définitif qu’au terme d’une période d’essai de {{pos_essai}}, renouvelable {{pos_essai_renouv}}. Durant cette période, chacune des parties peut y mettre fin dans le respect du délai de prévenance légal.',
    'L’appréciation du salarié repose sur deux évaluations concordantes : celle de son supérieur hiérarchique et celle de son badge, ce dernier disposant d’une voix prépondérante en cas de divergence. Le salarié peut consulter l’avis de son badge une fois par trimestre, sur rendez-vous et en présence d’un tiers.',
  ]},

  { k: 'fonctions', t: 'Fonctions et attributions', on: true, c: [
    '{{sal_nom_complet}} exerce les fonctions de {{pos_intitule}}, sous l’autorité de {{emp_rep_nom}}. La fiche de poste correspondante est révisée chaque semestre par le Comité des Attributions Flottantes, lequel ne s’est plus réuni depuis onze ans mais continue de statuer.',
    'Le salarié pourra se voir confier toute mission relevant de sa qualification, ainsi que, à titre exceptionnel et néanmoins permanent, les missions relevant de la qualification de ses collègues absents, disparus ou requalifiés.',
  ]},

  { k: 'classification', t: 'Classification conventionnelle', on: true, c: [
    'Le salarié relève de la convention collective {{emp_ccn}} (IDCC {{emp_idcc}}), au statut {{pos_statut}}, niveau {{pos_niveau}}, échelon {{pos_echelon}}, coefficient {{pos_coefficient}}, position {{pos_position}}.',
    'Le coefficient est indexé sur l’humeur moyenne du service, relevée chaque lundi à 9 h 12. Une baisse consécutive à un lundi difficile ne constitue pas une modification du contrat au sens de la jurisprudence interne, laquelle n’est pas publiée.',
  ]},

  { k: 'lieu', t: 'Lieu de travail', on: true, c: [
    'Le salarié exerce ses fonctions à {{pos_lieu}}, dans les locaux de l’établissement sis {{emp_adresse_etab}}.',
    'Le poste de travail est géolocalisé variable : sa position exacte est communiquée chaque matin par notification, dans un rayon n’excédant pas celui du bâtiment — sauf les jours où le bâtiment lui-même a été déplacé, auquel cas la notification est envoyée avec retard.',
  ]},

  { k: 'mobilite', t: 'Clause de mobilité géographique', c: [
    'Compte tenu de la nature de ses fonctions, le salarié accepte que son lieu de travail puisse être modifié dans le périmètre suivant : {{pos_mobilite}}.',
    'Ce périmètre comprend les deux étages non cartographiés de l’immeuble, dont l’accès requiert un accompagnement. Toute affectation à un étage non cartographié est précédée d’un délai de prévenance de sept jours et de la remise d’une lampe, dont le salarié demeure responsable.',
  ]},

  { k: 'duree_travail', t: 'Durée et organisation du travail', on: true, c: [
    'La durée du travail est fixée à {{pos_duree}}, selon le régime « {{pos_regime}} ». Les horaires habituels sont les suivants : {{pos_horaires}}.',
    { si: 'tp', t: 'Le salarié étant employé à temps partiel, la répartition de sa durée de travail est la suivante : {{pos_tp_repartition}}. Le nombre d’heures complémentaires ne pourra excéder {{pos_tp_hc}} et toute modification de la répartition lui sera notifiée dans un délai de prévenance de {{pos_tp_prevenance}}.' },
    'À cette durée s’ajoutent les plages de vigilance passive, pendant lesquelles le salarié n’accomplit aucune tâche mais demeure interrogeable. Ces plages ne constituent pas du temps de travail effectif ; elles ne constituent pas davantage du repos. Leur nature exacte fait l’objet d’un contentieux pendant depuis 2043.',
    'Le télétravail est organisé selon les modalités suivantes : {{pos_teletravail}}. Le salarié en télétravail demeure tenu de paraître éveillé.',
  ]},

  { k: 'heures_supp', t: 'Heures supplémentaires', c: [
    'Les heures accomplies au-delà de {{pos_duree}} à la demande expresse de l’employeur donnent lieu aux majorations prévues par la convention collective {{emp_ccn}}.',
    'Le paiement de ces majorations intervient en temps différé sur le compte-mémoire du salarié, où elles sont conservées sous forme de fins de journée. Le salarié peut en demander la liquidation deux fois au cours de sa carrière, sous réserve que les souvenirs concernés n’aient pas été altérés par le stockage.',
  ]},

  { k: 'remuneration', t: 'Rémunération', on: true, tag: 'salaire', c: [
    'En contrepartie de son travail, {{sal_nom_complet}} percevra une rémunération brute mensuelle de {{rem_brut_mensuel}}, correspondant à un taux horaire brut de {{rem_brut_horaire}}, versée en {{rem_mensualites}} mensualités, soit une rémunération brute annuelle de {{rem_brut_annuel}}.',
    'Le salaire est payé le {{rem_date_paiement}} de chaque mois par {{rem_mode_paiement}}, sur le compte {{sal_iban}}.',
    { si: 'alt', t: 'Le salarié étant en alternance et âgé de {{sal_age}} à la prise d’effet, sa rémunération est fixée à {{ctr_alt_pct}} du salaire minimum applicable, sans pouvoir être inférieure au minimum légal correspondant à sa tranche d’âge et à son année d’exécution.' },
    'Le versement est subordonné au maintien d’un indice de conformité émotionnelle supérieur à 0,62, relevé quotidiennement par le badge à l’entrée et à la sortie. En deçà de ce seuil, la fraction non conforme de la rémunération est convertie en jours de rétention affective portés au compte épargne-humeur du salarié, sans que cette conversion puisse être regardée comme une modification du contrat.',
    'Le salarié reconnaît que l’indice mentionné à l’alinéa précédent n’est ni contestable, ni consultable, ni, à proprement parler, mesurable.',
  ]},

  { k: 'primes', t: 'Primes et gratifications', on: true, tag: 'primes', c: [
    'S’ajoutent à la rémunération fixée à l’{{ref:remuneration}} les primes suivantes : treizième mois — {{rem_13e}} ; prime d’ancienneté — {{rem_anciennete}} ; prime d’objectifs — {{rem_objectifs}} ; prime de panier — {{rem_panier}} ; participation aux frais de transport — {{rem_transport}}.',
    'La prime d’objectifs est versée en crédits respiratoires, utilisables dans les espaces pressurisés de l’établissement et périmés au 31 décembre. La prime de panier ouvre droit à un panier, dont le contenu est arrêté par un algorithme tenant compte du bilan carbone du salarié et de son comportement dans l’ascenseur.',
    'Il est en outre institué une prime de tempérance algorithmique, versée au salarié n’ayant contredit aucune recommandation automatique au cours du trimestre, et une prime de silence en espace ouvert, dont le montant décroît d’un centime à chaque mot prononcé au-delà du quatre-centième.',
    'Ces primes présentent un caractère bénévole et révocable. Leur suppression est réputée notifiée dès lors qu’elle a été rêvée par au moins trois salariés du service.',
  ]},

  { k: 'avantages', t: 'Avantages en nature', c: [
    'Le salarié bénéficie des avantages en nature suivants : véhicule — {{rem_avn_vehicule}} ; logement — {{rem_avn_logement}} ; repas — {{rem_avn_repas}}. Ces avantages sont évalués et soumis à cotisations selon les barèmes en vigueur.',
    'Il est en outre attribué au salarié une fenêtre, entendue comme un droit d’accès visuel à l’extérieur d’une durée de vingt minutes par jour ouvré, non reportable, non cessible et suspendu les jours de forte luminosité.',
  ]},

  { k: 'frais', t: 'Frais professionnels', c: [
    'Les frais engagés pour les besoins du service sont remboursés sur justificatifs, selon le barème {{rem_frais}}.',
    'Sont exclus du remboursement les trajets accomplis en songe, y compris lorsqu’ils portent sur un déplacement professionnel réel et que le salarié en rapporte la preuve par témoin.',
  ]},

  { k: 'conges', t: 'Congés payés', on: true, c: [
    'Le salarié bénéficie de {{pos_conges}}, pris selon les modalités arrêtées par l’employeur en fonction des nécessités du service.',
    'Trois de ces jours sont non remémorables : le salarié en jouit pleinement mais n’en conserve aucun souvenir. Il est réputé informé de cette particularité et ne peut s’en prévaloir pour en demander de nouveaux.',
  ]},

  { k: 'absences', t: 'Absences et maladie', c: [
    'Toute absence doit être justifiée dans les quarante-huit heures. En cas d’arrêt de travail, le salarié bénéficie du maintien de salaire prévu par la convention collective {{emp_ccn}}, sous réserve des conditions d’ancienneté qu’elle fixe.',
    'Un délai de carence de trois jours est appliqué au silence : l’absence de nouvelles du salarié pendant trois jours consécutifs ouvre une procédure de recherche, dont le coût est imputé à son compte épargne-humeur.',
  ]},

  { k: 'protection', t: 'Protection sociale complémentaire', on: true, c: [
    'Le salarié est affilié à la caisse de retraite complémentaire {{emp_retraite}}, à l’organisme de prévoyance {{emp_prevoyance}} et à la mutuelle {{emp_mutuelle}}, dont il reconnaît avoir reçu les notices. Les cotisations sont déclarées auprès de l’{{emp_urssaf}} sous le numéro de compte {{emp_urssaf_num}}.',
    'Le suivi médical est assuré par {{emp_sante_travail}}, qui procède à une visite d’information et de prévention dans les trois mois de la prise de poste, puis à un relevé annuel de sincérité posturale dont les résultats ne sont communiqués à personne.',
  ]},

  { k: 'loyaute', t: 'Obligation de loyauté et de discrétion', on: true, c: [
    'Le salarié s’engage à observer la plus stricte discrétion sur l’ensemble des informations dont il aurait connaissance à l’occasion de ses fonctions, pendant l’exécution du contrat comme après sa rupture.',
    'Cette obligation s’étend aux rêves à contenu professionnel. Le salarié qui rêve de l’entreprise s’abstient d’en faire état, y compris auprès de ses proches, et signale sans délai tout rêve dont il ressort une information qu’il n’était pas censé détenir.',
  ]},

  { k: 'propriete', t: 'Confidentialité et propriété intellectuelle', c: [
    'Toute création réalisée par le salarié dans le cadre de ses fonctions est la propriété exclusive de {{emp_raison_sociale}}, qui en détient l’intégralité des droits patrimoniaux pour la durée légale et pour tous pays.',
    'La cession porte également sur les idées abandonnées — celles que le salarié a formées puis écartées — ainsi que sur celles qu’il aurait formées s’il avait disposé de davantage de temps. Le salarié renonce à en revendiquer la paternité, y compris lorsqu’elles lui reviennent après la rupture du contrat.',
  ]},

  { k: 'non_concurrence', t: 'Clause de non-concurrence', c: [
    'À l’expiration du contrat, pour quelque cause que ce soit, le salarié s’interdit pendant {{pos_nc_duree}} d’exercer une activité concurrente dans le périmètre suivant : {{pos_nc_perimetre}}.',
    'Ce périmètre s’exprime en kilomètres et en degrés de séparation : le salarié s’abstient de travailler pour toute entreprise située à moins de la distance convenue, ainsi que pour toute entreprise dont un salarié connaît un salarié de {{emp_raison_sociale}}, fût-ce de vue.',
    'En contrepartie de cette obligation, le salarié percevra une indemnité de {{pos_nc_contrepartie}}. L’employeur se réserve la faculté de renoncer à la présente clause, y compris rétroactivement, y compris après l’avoir invoquée.',
  ]},

  { k: 'rupture', t: 'Rupture du contrat et préavis', on: true, c: [
    'Passée la période d’essai prévue à l’{{ref:essai}}, le contrat peut être rompu par l’une ou l’autre des parties dans les conditions légales et conventionnelles, moyennant un préavis de {{pos_preavis}}.',
    { si: 'cdd', t: 'S’agissant d’un contrat à durée déterminée, il prend fin de plein droit le {{ctr_cdd_fin}} et ouvre droit, sauf les exceptions prévues par la loi, à une indemnité de fin de contrat de {{ctr_cdd_indemnite}}.' },
    'Au dernier jour, le salarié restitue l’ensemble du matériel confié, son badge, ainsi que la part de son attention encore détenue par l’entreprise. La restitution de l’attention peut prendre plusieurs semaines ; le solde de tout compte n’est établi qu’à son terme.',
    'Fait en deux exemplaires originaux, dont un remis à chacune des parties, l’exemplaire du salarié étant réputé remis dès lors qu’il en a été informé.',
  ]},
];

// Mentions imprimées dans le préambule « ENTRE LES SOUSSIGNÉS ». Le texte passe
// par le même moteur de substitution que les clauses : une information non
// saisie y affiche donc, elle aussi, son libellé d'attente.
const CT_MENTIONS_EMP = [
  { l: 'Raison sociale',        t: '{{emp_raison_sociale}}' },
  { l: 'Forme et capital',      t: '{{emp_forme}} au capital de {{emp_capital}}' },
  { l: 'SIREN / SIRET',         t: '{{emp_siren}} — établissement {{emp_siret}}' },
  { l: 'Code APE — RCS',        t: '{{emp_ape}} — RCS {{emp_rcs}}' },
  { l: 'Siège social',          t: '{{emp_adresse_siege}}' },
  { l: 'Établissement',         t: '{{emp_adresse_etab}}' },
  { l: 'Représentée par',       t: '{{emp_rep_nom}}, {{emp_rep_qualite}}' },
  { l: 'URSSAF',                t: '{{emp_urssaf}} — compte {{emp_urssaf_num}}' },
  { l: 'Convention collective', t: '{{emp_ccn}} (IDCC {{emp_idcc}})' },
  { l: 'Effectif',              t: '{{emp_effectif}}' },
];

const CT_MENTIONS_SAL = [
  { l: 'Nom et prénom',      t: '{{sal_nom}}{{sal_nom_usage_paren}}, {{sal_prenoms}}' },
  { l: 'Né(e) le',           t: '{{sal_naissance}} à {{sal_lieu_naissance}}' },
  { l: 'Nationalité',        t: '{{sal_nationalite}}' },
  { l: 'N° de sécurité sociale', t: '{{sal_nir}}' },
  { l: 'Domicile',           t: '{{sal_adresse}}' },
  { l: 'Coordonnées',        t: '{{sal_tel}} — {{sal_email}}' },
  { l: 'Personne à prévenir', t: '{{sal_urgence}}' },
  { l: 'Titre de séjour',    t: '{{sal_sejour_num}}, valable jusqu’au {{sal_sejour_fin}}', si: 'sejour' },
  { l: 'Matricule',          t: '{{sal_matricule}}' },
];

const CT_TITRES = {
  'CDI':                  'Contrat de travail à durée indéterminée',
  'CDD':                  'Contrat de travail à durée déterminée',
  'Apprentissage':        'Contrat d’apprentissage',
  'Professionnalisation': 'Contrat de professionnalisation',
};

const CT_MOIS = ['janvier', 'février', 'mars', 'avril', 'mai', 'juin',
                 'juillet', 'août', 'septembre', 'octobre', 'novembre', 'décembre'];

// Date en toutes lettres — c'est la forme qu'emploie un contrat, pas le 01/10/2026.
function _ctDateFr(iso) {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(iso || '')) return iso || '';
  const [y, m, d] = iso.split('-').map(Number);
  return (d === 1 ? '1er' : String(d)) + ' ' + CT_MOIS[m - 1] + ' ' + y;
}

function _ctEuro(n) {
  return n.toLocaleString('fr-FR', { minimumFractionDigits: 2, maximumFractionDigits: 2 }) + ' €';
}

// ── État ──────────────────────────────────────────────────────────────────────
const CT_BROUILLON = 'xenna.contrat.brouillon';
let _ctInited  = false;
let _ctD       = {};      // clé → valeur saisie
let _ctClauses = [];      // clauses dans l'ordre courant
let _ctEditK   = null;    // clause ouverte en édition
let _ctSaveT   = null;

function _ctClausesNeuves() {
  return CT_CLAUSES_SRC.map(c => ({
    k: c.k, t: c.t, tag: c.tag || '', on: !!c.on,
    c: c.c.map(p => (typeof p === 'string' ? { t: p } : { si: p.si, t: p.t })),
    libre: false, modifiee: false,
  }));
}

// Groupes conditionnels actifs, déduits de la saisie. Sert aussi bien à
// l'affichage des champs qu'au filtrage des paragraphes marqués `si`.
function _ctCond() {
  const type = _ctD.ctr_type || 'CDI';
  return {
    cdi:    type === 'CDI',
    cdd:    type === 'CDD',
    alt:    type === 'Apprentissage' || type === 'Professionnalisation',
    tp:     (_ctD.pos_regime || '') === 'Temps partiel',
    sejour: !!_ctD.sal_hors_ue,
  };
}

// ── Substitution ──────────────────────────────────────────────────────────────
// Rend une suite de fragments stylés : 'n' courant, 'b' valeur saisie,
// 'i' libellé d'attente, 'r' renvoi vers une clause non retenue. La même sortie
// alimente l'aperçu HTML et le moteur PDF, ce qui garantit que les deux disent
// exactement la même chose.
function _ctValeur(k) {
  if (CT_DERIVES[k]) return CT_DERIVES[k].get(_ctD) || '';
  const def = CT_DEF[k];
  const brut = String(_ctD[k] ?? '').trim();
  if (!brut || !def) return brut;
  if (def.t === 'date') return _ctDateFr(brut);
  if (def.t === 'euro') {
    const n = _gaabNombre(brut);
    return Number.isFinite(n) ? _ctEuro(n) : brut;
  }
  return brut;
}

function _ctLibelle(k) {
  const src = CT_DERIVES[k] || CT_DEF[k];
  return (src && src.p) || k.toUpperCase();
}

function _ctSubst(txt, numeros) {
  const runs = [];
  const push = (t, s) => { if (t) runs.push({ t, s }); };
  let reste = String(txt), m;
  const re = /\{\{([a-z0-9_]+(?::[a-z0-9_]+)?)\}\}/;
  while ((m = re.exec(reste))) {
    push(reste.slice(0, m.index), 'n');
    reste = reste.slice(m.index + m[0].length);
    const cle = m[1];

    if (cle.startsWith('ref:')) {
      const num = numeros && numeros[cle.slice(4)];
      if (num) push('article ' + num, 'n');
      else     push('[ARTICLE NON RETENU]', 'r');
      continue;
    }
    // Parenthèse de nom d'usage : ne s'imprime que si le nom d'usage existe.
    if (cle === 'sal_nom_usage_paren') {
      const nu = String(_ctD.sal_nom_usage || '').trim();
      if (nu) { push(' (nom d’usage : ', 'n'); push(nu, 'b'); push(')', 'n'); }
      continue;
    }
    const v = _ctValeur(cle);
    if (v) push(v, 'b');
    else   push('[' + _ctLibelle(cle) + ']', 'i');
  }
  push(reste, 'n');
  return runs;
}

function _ctRunsHtml(runs) {
  return runs.map(r => {
    const t = esc(r.t);
    if (r.s === 'b') return '<span class="ct-val">' + t + '</span>';
    if (r.s === 'i') return '<span class="ct-ph">' + t + '</span>';
    if (r.s === 'r') return '<span class="ct-ref-off">' + t + '</span>';
    return t;
  }).join('');
}

// ── Le contrat composé ────────────────────────────────────────────────────────
// Numérotation : rang parmi les clauses COCHÉES. Décocher un article ne laisse
// donc jamais de trou, et les renvois {{ref:…}} suivent automatiquement.
function _ctComposer() {
  const cond = _ctCond();
  const retenues = _ctClauses.filter(c => c.on);
  const numeros = {};
  retenues.forEach((c, i) => { numeros[c.k] = i + 1; });

  const articles = retenues.map((c, i) => ({
    numero: i + 1,
    titre: c.t,
    corps: c.c
      .filter(p => !p.si || cond[p.si])
      .map(p => _ctSubst(p.t, numeros))
      .filter(runs => runs.length),
  }));

  const type = _ctD.ctr_type || 'CDI';
  return {
    titre: (CT_TITRES[type] || CT_TITRES.CDI).toUpperCase(),
    sous_titre: _ctSubst('Convention collective {{emp_ccn}} — IDCC {{emp_idcc}}', numeros),
    employeur: CT_MENTIONS_EMP.map(m => ({ l: m.l, runs: _ctSubst(m.t, numeros) })),
    salarie:   CT_MENTIONS_SAL.filter(m => !m.si || cond[m.si])
                              .map(m => ({ l: m.l, runs: _ctSubst(m.t, numeros) })),
    articles,
    lieu: _ctSubst('{{ctr_lieu_signature}}', numeros),
    date: _ctSubst('{{ctr_date_conclusion}}', numeros),
    pied: String(_ctD.emp_raison_sociale || '').trim(),
  };
}

function ctRenderApercu() {
  const host = document.getElementById('ct-feuille');
  if (!host) return;
  const doc = _ctComposer();

  if (!doc.articles.length) {
    host.innerHTML = '<div class="ct-doc-vide">Aucune clause retenue — le contrat est vide.<br>'
      + 'Cochez au moins un article ci-dessus.</div>';
    return;
  }

  const mention = m => '<div class="ct-doc-mention"><span class="ct-doc-mention-lbl">'
    + esc(m.l) + '</span><span>' + _ctRunsHtml(m.runs) + '</span></div>';

  host.innerHTML =
      '<div class="ct-doc-titre">' + esc(doc.titre)
        + '<span class="ct-doc-sstitre">' + _ctRunsHtml(doc.sous_titre) + '</span></div>'
    + '<div class="ct-doc-chapeau">Entre les soussignés</div>'
    + '<div class="ct-doc-partie">' + doc.employeur.map(mention).join('') + '</div>'
    + '<div class="ct-doc-dune">ci-après « l’employeur », d’une part,</div>'
    + '<div class="ct-doc-partie">' + doc.salarie.map(mention).join('') + '</div>'
    + '<div class="ct-doc-dune">ci-après « le salarié », d’autre part,</div>'
    + '<div class="ct-doc-chapeau">Il a été convenu ce qui suit</div>'
    + doc.articles.map(a =>
        '<div class="ct-doc-art-t">Article ' + a.numero + ' — ' + esc(a.titre) + '</div>'
        + a.corps.map(runs => '<p class="ct-doc-p">' + _ctRunsHtml(runs) + '</p>').join('')
      ).join('')
    + '<div class="ct-doc-fait">Fait à ' + _ctRunsHtml(doc.lieu)
        + ', le ' + _ctRunsHtml(doc.date) + ', en deux exemplaires originaux.</div>'
    + '<div class="ct-doc-sign">'
      + '<div><div class="ct-doc-sign-r">L’employeur</div>'
        + '<div class="ct-doc-sign-m">signature et cachet</div><div class="ct-doc-sign-box"></div></div>'
      + '<div><div class="ct-doc-sign-r">Le salarié</div>'
        + '<div class="ct-doc-sign-m">précédée de la mention « lu et approuvé »</div>'
        + '<div class="ct-doc-sign-box"></div></div>'
    + '</div>';
}

// ── Remplissage au hasard ─────────────────────────────────────────────────────
// Un formulaire vide ne montre rien de la mise en page : à l'ouverture, tous les
// champs reçoivent une valeur tirée au sort. « Vider le brouillon » rend l'état
// vierge, où chaque clause réaffiche le libellé de l'information attendue.
//
// Le fond est emprunté à la fantasy européenne, dans le registre de l'effectif de
// Gaabrielle, avec un penchant pour les titres qu'on ne cite jamais : Gormenghast
// et son Rituel (Peake), Lud-en-Brume (Mirrlees), Momo et la Caisse d'Épargne du
// Temps (Ende), La Horde du Contrevent (Damasio), Le Serpent Ouroboros (Eddison),
// le Vieux Royaume (Jaworski), Gwendalavir (Bottero), Zamonie (Moers), les
// Chroniques de Corum et de Hawkmoon (Moorcock), Waylander et les Trente
// (Gemmell), Le Dernier Vœu (Sapkowski), la Terre Plate (Tanith Lee).

const _ctPick = a => a[Math.floor(Math.random() * a.length)];
const _ctEntre = (min, max) => Math.floor(Math.random() * (max - min + 1)) + min;
const _ctChiffres = n => Array.from({ length: n }, () => _ctEntre(0, 9)).join('');

function _ctIsoPlus(iso, jours) {
  const d = new Date(iso + 'T12:00:00');
  d.setDate(d.getDate() + jours);
  return d.toISOString().slice(0, 10);
}

function _ctIsoEntre(anMin, anMax) {
  const y = _ctEntre(anMin, anMax);
  const m = String(_ctEntre(1, 12)).padStart(2, '0');
  const j = String(_ctEntre(1, 28)).padStart(2, '0');
  return `${y}-${m}-${j}`;
}

const CT_PERSONNAGES = [
  { p: 'Titus',        n: 'Groan' },              // Peake, Gormenghast
  { p: 'Fuchsia',      n: 'Groan', f: true },
  { p: 'Barquentine',  n: 'du Rituel' },
  { p: 'Nathanael',    n: 'Chanteclair' },        // Mirrlees, Lud-en-Brume
  { p: 'Endymion',     n: 'Leer' },
  { p: 'Golgoth',      n: 'du Contrevent' },      // Damasio, La Horde du Contrevent
  { p: 'Caracole',     n: "l'Oblique" },
  { p: 'Sov',          n: 'Strochnis' },
  { p: 'Oroshi',       n: 'Melicerte', f: true },
  { p: 'Momo',         n: 'des Ruines', f: true },  // Ende, Momo
  { p: 'Beppo',        n: 'Balayeur' },
  { p: 'Atrejou',      n: 'des Grandes Plaines' },
  { p: 'Benvenuto',    n: 'Gesufal' },            // Jaworski, Gagner la guerre
  { p: 'Bellovèse',    n: 'des Turons' },
  { p: 'Waylander',    n: 'Dakeyras' },           // Gemmell, Waylander
  { p: 'Skilgannon',   n: 'le Damné' },
  { p: 'Serbitar',     n: 'des Trente' },
  { p: 'Nogusta',      n: 'de Ventria' },
  { p: 'Corum',        n: "Jhaelen Irsei" },      // Moorcock, Corum
  { p: 'Dorian',       n: 'Hawkmoon' },
  { p: 'Erekosë',      n: 'le Champion' },
  { p: 'Gorice',       n: 'de Carcë' },           // Eddison, Le Serpent Ouroboros
  { p: 'Brandoch',     n: 'Daha' },
  { p: 'Mémé',         n: 'Ciredutemps', f: true }, // Pratchett, Lancre
  { p: 'Rincevent',    n: "de l'Université" },
  { p: 'Edwin',        n: "Til'Illan" },          // Bottero, Gwendalavir
  { p: 'Duom',         n: "Nil'Erg" },
  { p: 'Bjorn',        n: "Wil'Wayart" },
  { p: 'Yennefer',     n: 'de Vengerberg', f: true }, // Sapkowski
  { p: 'Emiel',        n: 'Regis' },
  { p: 'Zoltan',       n: 'Chivay' },
  { p: 'Eithné',       n: 'de Brokilone', f: true },
  { p: 'Vazkor',       n: 'de la Terre Plate' },  // Tanith Lee
  { p: 'Azhrarn',      n: 'le Prince Démon' },
  { p: 'Hildegunst',   n: 'Taillemythes' },       // Moers, Zamonie
  { p: 'Ronya',        n: 'Fille-de-Brigand', f: true }, // Lindgren
  { p: 'Túrin',        n: 'Turambar' },           // Tolkien, Les Enfants de Húrin
  { p: 'Beren',        n: 'Erchamion' },
  { p: 'Ciri',         n: 'de Cintra', f: true },      // Sapkowski
  { p: 'Milva',        n: 'Barring', f: true },
  { p: 'Tiphaine',     n: 'Patraque', f: true },       // Pratchett, Les Ch'tits Hommes libres
  { p: 'Angua',        n: 'von Überwald', f: true },
  { p: 'Monza',        n: 'Murcatto', f: true },       // Abercrombie, Servez-le froid
  { p: 'Marigold',     n: 'Chanteclair', f: true },    // Mirrlees, Lud-en-Brume
  { p: 'Ayesha',       n: 'de Kôr', f: true },         // Haggard, She
  { p: 'Clarissima',   n: 'de Ciudalia', f: true },    // Jaworski, Gagner la guerre
];

const CT_VILLES = [
  'Ankh-Morpork', 'Lud-en-Brume', 'Gormenghast', 'Ciudalia', 'Abyme', 'Tanelorn',
  'Imrryr', 'Al-Jeit', 'Kaer Morhen', 'Novigrad', 'Sto Lat', 'Quirm', 'Überwald',
  'Carcë', 'Adua', 'Sipani', 'Dros Delnoch', 'Melniboné', 'Dorimare', 'Ombra',
  'Ville-des-Rêves', 'Extrême-Amont', 'Brokilone',
];

const CT_RUES = [
  'rue des Petits-Dieux', 'allée des Contrevents', 'quai des Scribes Mineurs',
  'impasse du Rituel Quotidien', 'boulevard des Heures Économisées',
  'passage des Marchombres', 'rue de la Corne de Brume', 'venelle des Trente',
  'place du Serpent Ouroboros', 'chemin des Fleurs de Brume',
  'rue Basse-des-Cendres', 'esplanade de la Chambre Fermée',
  'cour des Seuils Consentis', 'sentier des Neuf Vents',
];

const CT_POSTES = [
  'Gardien de Seuil Non Répertorié', 'Contrôleur des Vents Contraires',
  'Archiviste du Rituel Quotidien', 'Économe des Heures Non Vécues',
  'Interprète des Silences Hiérarchiques', 'Cartographe des Étages Manquants',
  'Régisseur des Brumes Administratives', 'Auditeur de Conformité Onirique',
  'Préposé à la Décrue des Ambitions', 'Veilleur de Nuit du Département Diurne',
  'Ingénieur en Persistance Rétinienne', 'Dépositaire des Serments Périmés',
  'Chargé de la Redistribution des Regrets', 'Métreur des Distances Intérieures',
];

const CT_SOCIETES = [
  'Gormenghast Logistique', 'Ouroboros Ressources', 'Melniboné Services Généraux',
  'Tanelorn Continuité', 'Lud-en-Brume Analytique', 'Kaer Morhen Maintenance',
  'Extrême-Amont Aéraulique', 'Ciudalia Négoce', 'Zamonie Manufacture',
  'Dorimare Conserves & Brumes', 'Les Trente — Sécurité Rituelle',
];

function _ctAdresse() {
  return `${_ctEntre(1, 180)}, ${_ctPick(CT_RUES)} — ${_ctChiffres(5)} ${_ctPick(CT_VILLES)}`;
}

function _ctNir(naissanceIso, sexeH) {
  const [y, m] = naissanceIso.split('-');
  return `${sexeH ? 1 : 2} ${y.slice(2)} ${m} ${_ctChiffres(2)} ${_ctChiffres(3)} ${_ctChiffres(3)} ${_ctChiffres(2)}`;
}

function _ctSansAccent(s) {
  return String(s).normalize('NFD').replace(/[\u0300-\u036f]/g, '')
    .toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');
}

/// Un jeu complet de valeurs cohérentes entre elles : les dates s'ordonnent, le
/// taux horaire découle du brut mensuel et de la durée du travail, la période
/// d'essai et le préavis suivent le statut.
function _ctAleatoire() {
  const societe   = _ctPick(CT_SOCIETES);
  const dirigeant = _ctPick(CT_PERSONNAGES);
  const salarie   = _ctPick(CT_PERSONNAGES.filter(p => p !== dirigeant));
  const urgence   = _ctPick(CT_PERSONNAGES.filter(p => p !== salarie && p !== dirigeant));
  const remplace  = _ctPick(CT_PERSONNAGES.filter(p => p !== salarie));
  const tuteur    = _ctPick(CT_PERSONNAGES.filter(p => p !== salarie));
  const ville     = _ctPick(CT_VILLES);
  const siege     = _ctAdresse();
  const siren     = `${_ctChiffres(3)} ${_ctChiffres(3)} ${_ctChiffres(3)}`;
  const sexeH     = !salarie.f;

  const type      = _ctPick(['CDI', 'CDI', 'CDI', 'CDD', 'Apprentissage', 'Professionnalisation']);
  const alternant = type === 'Apprentissage' || type === 'Professionnalisation';
  const naissance = alternant ? _ctIsoEntre(2004, 2008) : _ctIsoEntre(1958, 2002);
  const conclusion = _gaabAujourdhui();
  const effet     = _ctIsoPlus(conclusion, _ctEntre(3, 75));

  const statut    = alternant ? 'Employé' : _ctPick(['Ouvrier', 'Employé', 'Employé', 'Agent de maîtrise', 'Cadre']);
  const regime    = alternant ? 'Temps plein — 35 heures hebdomadaires'
                              : _ctPick(['Temps plein — 35 heures hebdomadaires',
                                         'Temps plein — 35 heures hebdomadaires',
                                         'Temps partiel', 'Forfait annuel en jours', 'Forfait annuel en heures']);
  const partiel   = regime === 'Temps partiel';
  const quotite   = partiel ? _ctPick([50, 60, 70, 80, 90]) : 100;
  const heuresMois = 151.67 * quotite / 100;

  const horaire = statut === 'Cadre'            ? _ctEntre(3200, 6400) / 100
                : statut === 'Agent de maîtrise' ? _ctEntre(2100, 3200) / 100
                : alternant                      ? _ctEntre(900, 1400) / 100
                                                 : _ctEntre(1250, 2400) / 100;
  const mensuel = horaire * heuresMois;
  const eur = n => n.toFixed(2).replace('.', ',');

  const essai = statut === 'Cadre' ? '4 mois' : statut === 'Agent de maîtrise' ? '3 mois' : '2 mois';
  const preavis = statut === 'Cadre' ? '3 mois' : statut === 'Agent de maîtrise' ? '2 mois' : '1 mois';

  const jours = ['lundi', 'mardi', 'mercredi', 'jeudi', 'vendredi'];
  const retenus = jours.slice(0, Math.max(2, Math.round(5 * quotite / 100)));

  return {
    // ── Employeur ───────────────────────────────────────────────────────────
    emp_raison_sociale: societe,
    emp_forme: _ctPick(['société par actions simplifiée', 'société à responsabilité limitée',
                        'société anonyme à directoire', 'société coopérative de production',
                        'société en commandite par actions']),
    emp_capital: `${_ctEntre(1, 900) * 1000} €`.replace(/\B(?=(\d{3})+(?!\d))/g, ' '),
    emp_siren: siren,
    emp_siret: `${siren} 000${_ctChiffres(2)}`,
    emp_ape: _ctPick(['62.01Z', '70.22Z', '78.10Z', '82.11Z', '90.02Z', '52.10B', '32.99Z']),
    emp_rcs: _ctPick(CT_VILLES),
    emp_adresse_siege: siege,
    emp_adresse_etab: Math.random() < 0.6 ? siege : _ctAdresse(),
    emp_rep_nom: `${dirigeant.p} ${dirigeant.n}`,
    emp_rep_qualite: _ctPick(dirigeant.f
      ? ['présidente', 'gérante', 'directrice générale', 'directrice des opérations',
         'Maîtresse du Rituel', 'intendante générale']
      : ['président', 'gérant', 'directeur général', 'directeur des opérations',
         'Maître du Rituel', 'intendant général']),
    emp_urssaf: _ctPick(['URSSAF de Gwendalavir', 'URSSAF du Vieux Royaume', 'URSSAF de Dorimare',
                         'URSSAF des Marches du Nord', 'URSSAF du Kamarg', "URSSAF de l'Extrême-Amont"]),
    emp_urssaf_num: `${_ctChiffres(3)} ${_ctChiffres(6)} ${siren.replace(/ /g, '')}`,
    emp_idcc: _ctChiffres(4),
    emp_ccn: _ctPick(['Porteurs de fardeaux et gardiens de seuils',
                      'Scriptoria, copistes et enlumineurs',
                      'Industries du vent et de ses dérivés',
                      'Négoce des heures et denrées périssables',
                      "Bureaux d'études rituelles et connexes"]),
    emp_retraite: _ctPick(["AGIRC-ARRCO — Caisse d'Épargne du Temps",
                           'AGIRC-ARRCO — Institution des Trente',
                           "AGIRC-ARRCO — Caisse d'Imrryr"]),
    emp_prevoyance: _ctPick(['Prévoyance Tanelorn', 'Institution de Prévoyance de Carcë',
                             'Prévoyance des Contrevents']),
    emp_mutuelle: _ctPick(['Mutuelle des Gardiens de Seuil', 'Harmonie du Vieux Royaume',
                           'Mutualité de Lud-en-Brume']),
    emp_sante_travail: _ctPick(["Service de santé au travail d'Ankh-Morpork",
                                'SST des Étages Non Cartographiés',
                                'Médecine du travail de Gormenghast']),
    emp_effectif: `${_ctEntre(4, 640)} salariés`,

    // ── Salarié ─────────────────────────────────────────────────────────────
    sal_nom: salarie.n,
    sal_nom_usage: Math.random() < 0.25 ? _ctPick(CT_PERSONNAGES).n : '',
    sal_prenoms: salarie.p,
    sal_naissance: naissance,
    sal_lieu_naissance: _ctPick(CT_VILLES),
    sal_nationalite: _ctPick(['française', 'française', 'française', 'polonaise', 'suédoise',
                              'nilfgaardienne', 'alavirienne', 'zamonienne']),
    sal_nir: _ctNir(naissance, sexeH),
    sal_matricule: `XN-${String(_ctEntre(21, 199)).padStart(3, '0')}`,
    sal_adresse: _ctAdresse(),
    sal_tel: `0${_ctPick([6, 7])} ${_ctChiffres(2)} ${_ctChiffres(2)} ${_ctChiffres(2)} ${_ctChiffres(2)}`,
    sal_email: `${_ctSansAccent(salarie.p)}.${_ctSansAccent(salarie.n)}@${_ctSansAccent(societe)}.fr`,
    sal_urgence: `${urgence.p} ${urgence.n} — ${_ctPick(['sœur', 'frère', 'mère', 'père', 'conjoint',
                    'conjointe', 'voisine de palier', "ancien maître d'armes", 'tuteur légal'])}`,
    sal_iban: `FR76 ${_ctChiffres(4)} ${_ctChiffres(4)} ${_ctChiffres(4)} ${_ctChiffres(4)} ${_ctChiffres(4)} ${_ctChiffres(3)}`,
    sal_situation: alternant
      ? _ctPick(['scolarisé, en fin de cycle', 'étudiant, sortant de première année'])
      : _ctPick([`demandeur d'emploi depuis ${_ctEntre(2, 19)} mois`,
                 'salarié en préavis chez un tiers', "sortant d'apprentissage",
                 'en reconversion professionnelle', 'première expérience professionnelle',
                 'sortant de congé sabbatique non déclaré']),
    sal_hors_ue: Math.random() < 0.3,
    sal_sejour_num: `${_ctChiffres(4)}-${_ctChiffres(6)}-${_ctChiffres(2)}`,
    sal_sejour_fin: _ctIsoPlus(effet, _ctEntre(400, 1500)),

    // ── Contrat ─────────────────────────────────────────────────────────────
    ctr_type: type,
    ctr_date_conclusion: conclusion,
    ctr_date_effet: effet,
    ctr_lieu_signature: ville,
    ctr_cdd_motif: _ctPick(CT_MOTIFS_CDD),
    ctr_cdd_terme: _ctPick(['Terme précis', 'Terme précis', 'Terme imprécis']),
    ctr_cdd_fin: _ctIsoPlus(effet, _ctEntre(90, 540)),
    ctr_cdd_duree_min: `${_ctEntre(2, 8)} mois`,
    ctr_cdd_remplace: `${remplace.p} ${remplace.n}`,
    ctr_cdd_remplace_quali: _ctPick(CT_POSTES),
    ctr_cdd_renouv: _ctPick(['1', '2']),
    ctr_cdd_indemnite: '10 % de la rémunération brute totale',

    ctr_alt_cfa: _ctPick(['CFA de Gormenghast — section Rituel',
                          'Institut des Scribes Mineurs de Ciudalia',
                          "École des Marchombres d'Al-Jeit",
                          "Collège Aéraulique de l'Extrême-Amont"]),
    ctr_alt_diplome: _ctPick(['Titre professionnel de Gardien de Seuil (niveau 5)',
                              'BTS Régie des Brumes et Fluides Administratifs',
                              'Licence professionnelle Conformité Onirique',
                              'CAP Veille Passive et Vigilance Assise']),
    ctr_alt_debut_cycle: effet,
    ctr_alt_fin_cycle: _ctIsoPlus(effet, _ctEntre(360, 730)),
    ctr_alt_tuteur: `${tuteur.p} ${tuteur.n}`,
    ctr_alt_tuteur_quali: _ctPick(CT_POSTES),
    ctr_alt_tuteur_exp: `${_ctEntre(3, 24)} ans`,
    ctr_alt_pct: `${_ctPick([43, 51, 61, 67, 78, 100])} %`,

    // ── Poste et temps de travail ───────────────────────────────────────────
    pos_intitule: _ctPick(CT_POSTES),
    pos_statut: statut,
    pos_niveau: _ctPick(['I', 'II', 'III', 'IV', 'V']),
    pos_echelon: String(_ctEntre(1, 4)),
    pos_coefficient: String(_ctEntre(180, 600)),
    pos_position: _ctPick(['1.1', '1.2', '2.1', '2.2', '3.1']),
    pos_lieu: `${ville} — établissement de ${_ctPick(['la Cour Extérieure', "l'aile ouest",
                 'la Tour des Silex', 'la Halle aux Brumes', 'la Chambre Fermée'])}`,
    pos_mobilite: _ctPick([`un rayon de ${_ctEntre(20, 90)} km autour de ${ville}, brumes comprises`,
                           "l'ensemble des sites du Vieux Royaume et leurs annexes oniriques",
                           'les trois étages accessibles et les deux qui ne le sont pas']),
    pos_regime: regime,
    pos_duree: regime === 'Forfait annuel en jours' ? `${_ctPick([214, 216, 218])} jours par an`
             : regime === 'Forfait annuel en heures' ? `${_ctPick([1607, 1687, 1780])} heures par an`
             : partiel ? `${(35 * quotite / 100).toFixed(2).replace('.', ',').replace(/,00$/, '')} heures hebdomadaires (${quotite} %)`
             : '35 heures hebdomadaires',
    pos_horaires: _ctPick(['9 h — 12 h 30 / 13 h 30 — 17 h',
                           '8 h 45 — 17 h 15, pause méridienne de 45 minutes',
                           '7 h — 15 h, en alternance une semaine sur deux',
                           'de la deuxième corne de brume au coucher du soleil']),
    pos_tp_repartition: retenus.join(', ') + ` — ${(35 * quotite / 100 / retenus.length).toFixed(1).replace('.', ',')} heures par jour`,
    pos_tp_hc: "un tiers de la durée contractuelle, sans jamais atteindre la durée légale",
    pos_tp_prevenance: `${_ctPick([3, 7, 7, 14])} jours ouvrés`,
    pos_essai: essai,
    pos_essai_renouv: _ctPick(['une fois, pour la même durée', 'une fois, pour la même durée', 'non renouvelable']),
    pos_conges: '2,5 jours ouvrables par mois de travail effectif',
    pos_preavis: preavis,
    pos_teletravail: _ctPick([`${_ctEntre(1, 3)} jours par semaine, hors jours de brume`,
                              "1 jour par semaine, indemnité de 2,70 € par jour de télétravail",
                              'non applicable au poste, la présence corporelle étant requise']),
    pos_nc_duree: _ctPick(['12 mois', '18 mois', '24 mois']),
    pos_nc_perimetre: `un rayon de ${_ctEntre(30, 120)} km autour de ${ville} et deux degrés de séparation`,
    pos_nc_contrepartie: `${_ctPick([25, 30, 33, 40])} % de la moyenne mensuelle des douze derniers mois`,

    // ── Rémunération ────────────────────────────────────────────────────────
    rem_brut_mensuel: eur(mensuel),
    rem_brut_horaire: eur(horaire),
    rem_mensualites: _ctPick(['12', '12', '13']),
    rem_date_paiement: _ctPick(['dernier jour ouvré', '5', '28', 'avant-dernier jeudi']),
    rem_mode_paiement: _ctPick(['virement bancaire', 'virement bancaire', 'virement sur compte à terme scellé']),
    rem_13e: _ctPick(['versé pour moitié en juin, pour moitié en décembre',
                      'un mois de salaire au prorata du temps de présence', 'sans objet']),
    rem_anciennete: _ctPick(['3 % après 3 ans, 6 % après 6 ans, 9 % après 9 ans',
                             '2 % par tranche de deux ans, plafonnée à 15 %', 'sans objet']),
    rem_objectifs: _ctPick([`jusqu'à ${_ctEntre(4, 15)} % du brut annuel, sur critères arrêtés chaque semestre`,
                            'sans objet']),
    rem_panier: _ctPick([`${_ctEntre(620, 890) / 100} € par jour travaillé`.replace('.', ','), 'sans objet']),
    rem_transport: _ctPick(["50 % de l'abonnement de transport public",
                            "75 % de l'abonnement Contrevent, sur justificatif"]),
    rem_avn_vehicule: _ctPick(['véhicule de fonction catégorie B, usage privé autorisé',
                               'sans objet', 'sans objet']),
    rem_avn_logement: _ctPick(['sans objet', 'sans objet',
                               "chambre de fonction, troisième étage de l'aile ouest"]),
    rem_avn_repas: _ctPick(['un repas par jour travaillé, évalué au barème URSSAF', 'sans objet']),
    rem_frais: _ctPick(['barème kilométrique administratif en vigueur',
                        'barème interne révisé au 1er janvier de chaque année']),
  };
}

window.ctRemplirAuHasard = function () {
  Object.assign(_ctD, _ctAleatoire());
  _ctEcrireForm();
  const pe = document.getElementById('ct-pre-emp'); if (pe) pe.value = '';
  const ps = document.getElementById('ct-pre-sal'); if (ps) ps.value = '';
  ctOnSaisie();
  _ctEtat('formulaire rempli au hasard — « Vider le brouillon » rend les libellés d’attente', '');
};

// ── Bloc A : le formulaire ────────────────────────────────────────────────────
function _ctChampHtml(c) {
  const id  = 'ctf-' + c.k;
  const cls = c.w === 'w' ? ' ct-wide' : (c.w === 'h' ? ' ct-half' : '');

  if (c.t === 'check') {
    return '<div class="ct-wide"><label class="param-item" for="' + id + '">'
      + '<input type="checkbox" id="' + id + '"> ' + esc(c.l) + '</label></div>';
  }
  let input;
  if (Array.isArray(c.t)) {
    input = '<select id="' + id + '">'
      + '<option value=""></option>'
      + c.t.map(o => '<option value="' + esc(o) + '">' + esc(o) + '</option>').join('')
      + '</select>';
  } else if (c.t === 'date') {
    input = '<input type="date" id="' + id + '" />';
  } else if (c.t === 'euro' || c.t === 'num') {
    input = '<input type="text" inputmode="decimal" autocomplete="off" id="' + id + '" />';
  } else {
    input = '<input type="text" autocomplete="off" id="' + id + '" />';
  }
  return '<div class="field' + cls + '"><label for="' + id + '">' + esc(c.l) + '</label>' + input + '</div>';
}

function _ctLigneHtml(c) {
  const html = c.s
    ? '<div class="ct-subhead">' + esc(c.s) + '</div>'
    : _ctChampHtml(c);
  return c.c ? '<div class="ct-cond" data-cond="' + esc(c.c) + '">' + html + '</div>' : html;
}

function ctRenderForm() {
  const pre = document.getElementById('ct-prefill');
  if (pre) {
    pre.innerHTML =
        '<div class="field"><label for="ct-pre-emp">Reprendre une entreprise</label>'
      + '<select id="ct-pre-emp" onchange="ctPrefillEmp()"><option value="">—</option>'
      + CT_ENTREPRISES.map((e, i) => '<option value="' + i + '">' + esc(e.nom) + '</option>').join('')
      + '</select></div>'
      + '<div class="field"><label for="ct-pre-sal">Reprendre un salarié de l’effectif</label>'
      + '<select id="ct-pre-sal" onchange="ctPrefillSal()"></select></div>'
      + '<button type="button" class="ct-mini ct-de" onclick="ctRemplirAuHasard()" '
        + 'title="Garnir tous les champs de valeurs tirées au sort">🎲 Au hasard</button>'
      + '<div class="ct-prefill-note">Le pré-remplissage recopie ce que Gaabrielle connaît ; '
      + 'chaque champ reste modifiable, et le modifier ne touche pas l’effectif. '
      + 'Le formulaire s’ouvre garni au hasard — « Vider le brouillon », en bas de page, '
      + 'le remet à blanc et fait réapparaître les libellés d’attente dans les clauses.</div>';
    _ctMajListeSalaries();
  }

  const host = document.getElementById('ct-form');
  if (!host) return;
  host.innerHTML = CT_CHAMPS.map((g, i) =>
      '<div class="ct-fieldset' + (i === 0 ? ' open' : '') + '" id="ct-fs-' + g.id + '">'
    + '<button type="button" class="ct-legend" onclick="ctToggleGroupe(\'' + g.id + '\')">'
      + '<span class="ct-caret">▸</span>' + esc(g.titre)
      + '<span class="ct-legend-count" id="ct-cnt-' + g.id + '"></span></button>'
    + '<div class="ct-fieldset-body"><div class="ct-grid">'
      + g.champs.map(_ctLigneHtml).join('')
    + '</div></div></div>'
  ).join('');

  // Un seul écouteur pour tout le bloc : les champs sont trop nombreux pour
  // qu'on en attache un par input, et le formulaire est rendu d'un bloc.
  host.addEventListener('input',  ctOnSaisie);
  host.addEventListener('change', ctOnSaisie);
}

function _ctMajListeSalaries() {
  const sel = document.getElementById('ct-pre-sal');
  if (!sel) return;
  const garde = sel.value;
  sel.innerHTML = '<option value="">—</option>'
    + GAAB_EMPLOYES.map(e => '<option value="' + esc(e.mat) + '">'
        + esc(e.mat + ' — ' + e.prenom + ' ' + e.nom) + '</option>').join('');
  sel.value = garde;
}

window.ctToggleGroupe = function (id) {
  document.getElementById('ct-fs-' + id)?.classList.toggle('open');
};

function _ctDefauts() {
  CT_CHAMPS.forEach(g => g.champs.forEach(c => { if (c.k && c.d) _ctD[c.k] = c.d; }));
  if (!_ctD.ctr_date_conclusion) _ctD.ctr_date_conclusion = _gaabAujourdhui();
}

function _ctEcrireForm() {
  CT_CHAMPS.forEach(g => g.champs.forEach(c => {
    if (!c.k) return;
    const el = document.getElementById('ctf-' + c.k);
    if (!el) return;
    if (el.type === 'checkbox') el.checked = !!_ctD[c.k];
    else                        el.value   = _ctD[c.k] ?? '';
  }));
}

function _ctLireForm() {
  CT_CHAMPS.forEach(g => g.champs.forEach(c => {
    if (!c.k) return;
    const el = document.getElementById('ctf-' + c.k);
    if (!el) return;
    _ctD[c.k] = el.type === 'checkbox' ? el.checked : el.value;
  }));
}

function _ctMajCond() {
  const cond = _ctCond();
  document.querySelectorAll('#ct-form .ct-cond').forEach(el => {
    el.classList.toggle('on', !!cond[el.dataset.cond]);
  });
}

function _ctMajCompteurs() {
  const cond = _ctCond();
  CT_CHAMPS.forEach(g => {
    const el = document.getElementById('ct-cnt-' + g.id);
    if (!el) return;
    const visibles = g.champs.filter(c => c.k && c.t !== 'check' && (!c.c || cond[c.c]));
    const remplis  = visibles.filter(c => String(_ctD[c.k] ?? '').trim());
    el.textContent = remplis.length + ' / ' + visibles.length;
    el.style.color = remplis.length === visibles.length ? 'var(--green)' : 'var(--dim)';
  });
}

function ctOnSaisie() {
  _ctLireForm();
  _ctMajCond();
  _ctMajCompteurs();
  ctRenderClauses();
  ctRenderApercu();
  _ctSauver();
}

window.ctPrefillEmp = function () {
  const i = document.getElementById('ct-pre-emp')?.value;
  if (i === '' || i == null) return;
  Object.assign(_ctD, CT_ENTREPRISES[Number(i)].v);
  _ctEcrireForm();
  ctOnSaisie();
};

// Le pré-remplissage salarié tire de GAAB_EMPLOYES tout ce que l'effectif sait :
// identité, poste, quotité et brut horaire. Le reste (NIR, adresse, nationalité)
// n'y figure pas — Gaabrielle ne le collecte pas — et reste donc à saisir.
window.ctPrefillSal = function () {
  const mat = document.getElementById('ct-pre-sal')?.value;
  const e = GAAB_EMPLOYES.find(x => x.mat === mat);
  if (!e) return;
  const bm = e.bh * 151.67;
  Object.assign(_ctD, {
    sal_nom: e.nom,
    sal_prenoms: e.prenom,
    sal_naissance: e.naissance,
    sal_matricule: e.mat,
    pos_intitule: e.poste,
    ctr_date_effet: e.embauche,
    rem_brut_horaire: e.bh.toFixed(2).replace('.', ','),
    rem_brut_mensuel: bm.toFixed(2).replace('.', ','),
  });
  if (e.etp < 100) {
    _ctD.pos_regime = 'Temps partiel';
    _ctD.pos_duree  = (35 * e.etp / 100).toFixed(2).replace('.', ',').replace(/,00$/, '')
                      + ' heures hebdomadaires (' + e.etp + ' %)';
  } else {
    _ctD.pos_regime = 'Temps plein — 35 heures hebdomadaires';
    _ctD.pos_duree  = '35 heures hebdomadaires';
  }
  _ctEcrireForm();
  ctOnSaisie();
};

// ── Bloc B : le catalogue de clauses ──────────────────────────────────────────
function ctRenderClauses() {
  const host = document.getElementById('ct-clauses');
  if (!host) return;

  let num = 0;
  host.innerHTML = _ctClauses.map((c, i) => {
    if (c.on) num++;
    const lignes =
        '<div class="ct-clause-row' + (c.on ? '' : ' off') + (c.libre ? ' libre' : '') + '">'
      + '<input type="checkbox" class="ct-clause-cb"' + (c.on ? ' checked' : '')
        + ' onchange="ctCocher(\'' + c.k + '\', this.checked)"'
        + ' aria-label="Retenir cette clause" />'
      + '<span class="ct-clause-num">' + (c.on ? num + '.' : '—') + '</span>'
      + '<span class="ct-clause-titre" id="ct-t-' + c.k + '" onclick="ctEditer(\'' + c.k + '\')">' + esc(c.t)
        + (c.modifiee ? ' <span style="color:var(--orange);font-size:0.8em">· modifiée</span>' : '') + '</span>'
      + (c.tag ? '<span class="ct-clause-tag">' + esc(c.tag) + '</span>' : '')
      + '<span class="ct-clause-acts">'
        + '<button class="ct-act" onclick="ctDeplacer(\'' + c.k + '\',-1)" title="Monter"'
          + (i === 0 ? ' disabled' : '') + '>▲</button>'
        + '<button class="ct-act" onclick="ctDeplacer(\'' + c.k + '\',1)" title="Descendre"'
          + (i === _ctClauses.length - 1 ? ' disabled' : '') + '>▼</button>'
        + '<button class="ct-act' + (_ctEditK === c.k ? ' on' : '') + '" onclick="ctEditer(\'' + c.k + '\')" title="Modifier le texte">✎</button>'
        + (c.libre ? '<button class="ct-act ct-act-del" onclick="ctSupprimer(\'' + c.k + '\')" title="Supprimer">✕</button>' : '')
      + '</span></div>';
    return lignes + (_ctEditK === c.k ? _ctEditHtml(c) : '');
  }).join('');

  const cnt = document.getElementById('ct-count');
  if (cnt) cnt.textContent = num + ' clause' + (num > 1 ? 's' : '') + ' sur ' + _ctClauses.length + ' retenue' + (num > 1 ? 's' : '');
}

function _ctClauseTexte(c) {
  return c.c.map(p => (p.si ? '[si:' + p.si + '] ' : '') + p.t).join('\n\n');
}

function _ctTexteClause(txt) {
  return String(txt).split(/\n\s*\n/).map(s => s.trim()).filter(Boolean).map(s => {
    const m = s.match(/^\[si:([a-z]+)\]\s*/);
    return m ? { si: m[1], t: s.slice(m[0].length) } : { t: s };
  });
}

function _ctEditHtml(c) {
  const vars = Object.keys(CT_DEF).concat(Object.keys(CT_DERIVES)).sort();
  return '<div class="ct-clause-edit">'
    + '<div class="field ct-wide" style="margin-bottom:0.5rem"><label for="ct-edit-titre">Intitulé de l’article</label>'
      + '<input type="text" id="ct-edit-titre" value="' + esc(c.t) + '" oninput="ctMajTitre(\'' + c.k + '\', this.value)" /></div>'
    + '<textarea id="ct-edit-corps" oninput="ctMajCorps(\'' + c.k + '\', this.value)">' + esc(_ctClauseTexte(c)) + '</textarea>'
    + '<div class="ct-edit-bar">'
      + '<select onchange="ctInsererVar(this.value); this.value=\'\'">'
        + '<option value="">＋ insérer une information…</option>'
        + vars.map(k => '<option value="' + esc(k) + '">' + esc(_ctLibelle(k)) + '</option>').join('')
        + '<optgroup label="Renvoi vers un article">'
        + _ctClauses.map(x => '<option value="ref:' + esc(x.k) + '">→ ' + esc(x.t) + '</option>').join('')
        + '</optgroup>'
      + '</select>'
      + (c.libre ? '' : '<button class="ct-mini" onclick="ctRetablirClause(\'' + c.k + '\')">Rétablir le texte d’origine</button>')
      + '<button class="ct-mini" onclick="ctEditer(null)">Fermer</button>'
      + '<div class="ct-edit-note">Un paragraphe par bloc séparé d’une ligne vide. '
        + 'Préfixez un paragraphe de <b>[si:cdd]</b>, <b>[si:alt]</b>, <b>[si:tp]</b> ou <b>[si:cdi]</b> '
        + 'pour ne l’imprimer que dans cette configuration.</div>'
    + '</div></div>';
}

window.ctCocher = function (k, on) {
  const c = _ctClauses.find(x => x.k === k);
  if (c) { c.on = on; ctRenderClauses(); ctRenderApercu(); _ctSauver(); }
};

window.ctDeplacer = function (k, sens) {
  const i = _ctClauses.findIndex(x => x.k === k);
  const j = i + sens;
  if (i < 0 || j < 0 || j >= _ctClauses.length) return;
  [_ctClauses[i], _ctClauses[j]] = [_ctClauses[j], _ctClauses[i]];
  ctRenderClauses(); ctRenderApercu(); _ctSauver();
};

window.ctEditer = function (k) {
  _ctEditK = (_ctEditK === k) ? null : k;
  ctRenderClauses();
  if (_ctEditK) document.getElementById('ct-edit-corps')?.focus();
};

window.ctMajTitre = function (k, v) {
  const c = _ctClauses.find(x => x.k === k);
  if (!c) return;
  c.t = v; c.modifiee = true;
  // Retouche ciblée plutôt que re-rendu : re-rendre le catalogue arracherait le
  // focus du champ à chaque caractère tapé.
  const lbl = document.getElementById('ct-t-' + k);
  if (lbl) lbl.innerHTML = esc(c.t) + ' <span style="color:var(--orange);font-size:0.8em">· modifiée</span>';
  ctRenderApercu(); _ctSauver();
};

window.ctMajCorps = function (k, v) {
  const c = _ctClauses.find(x => x.k === k);
  if (!c) return;
  c.c = _ctTexteClause(v); c.modifiee = true;
  ctRenderApercu(); _ctSauver();
};

window.ctInsererVar = function (k) {
  if (!k) return;
  const ta = document.getElementById('ct-edit-corps');
  if (!ta || !_ctEditK) return;
  const jeton = '{{' + k + '}}';
  const a = ta.selectionStart, b = ta.selectionEnd;
  ta.value = ta.value.slice(0, a) + jeton + ta.value.slice(b);
  ta.selectionStart = ta.selectionEnd = a + jeton.length;
  ta.focus();
  ctMajCorps(_ctEditK, ta.value);
};

window.ctRetablirClause = function (k) {
  const src = CT_CLAUSES_SRC.find(x => x.k === k);
  const c   = _ctClauses.find(x => x.k === k);
  if (!src || !c) return;
  c.t = src.t;
  c.c = src.c.map(p => (typeof p === 'string' ? { t: p } : { si: p.si, t: p.t }));
  c.modifiee = false;
  ctRenderClauses(); ctRenderApercu(); _ctSauver();
};

window.ctNouvelleClause = function () {
  const k = 'libre_' + Date.now().toString(36);
  _ctClauses.push({
    k, t: 'Nouvel article', tag: '', on: true, libre: true, modifiee: false,
    c: [{ t: 'Rédigez ici le texte de l’article. Les informations saisies plus haut '
           + 's’y insèrent avec le menu ci-dessous, par exemple {{sal_nom_complet}}.' }],
  });
  _ctEditK = k;
  ctRenderClauses(); ctRenderApercu(); _ctSauver();
  document.getElementById('ct-edit-titre')?.focus();
};

window.ctSupprimer = function (k) {
  const i = _ctClauses.findIndex(x => x.k === k);
  if (i < 0 || !_ctClauses[i].libre) return;
  _ctClauses.splice(i, 1);
  if (_ctEditK === k) _ctEditK = null;
  ctRenderClauses(); ctRenderApercu(); _ctSauver();
};

window.ctToutCocher = function (on) {
  _ctClauses.forEach(c => { c.on = on; });
  ctRenderClauses(); ctRenderApercu(); _ctSauver();
};

window.ctRetablirClauses = function () {
  _ctClauses = _ctClausesNeuves();
  _ctEditK = null;
  ctRenderClauses(); ctRenderApercu(); _ctSauver();
};

// ── Brouillon local ───────────────────────────────────────────────────────────
// Reste sur le poste : rien de tout cela ne part sur le réseau.
function _ctSauver() {
  clearTimeout(_ctSaveT);
  _ctSaveT = setTimeout(() => {
    try {
      localStorage.setItem(CT_BROUILLON, JSON.stringify({
        d: _ctD,
        cl: _ctClauses.map(c => ({
          k: c.k, on: c.on, libre: c.libre, modifiee: c.modifiee,
          t: (c.modifiee || c.libre) ? c.t : undefined,
          c: (c.modifiee || c.libre) ? c.c : undefined,
        })),
      }));
    } catch (e) { /* mode privé, quota, stockage bloqué : le module marche sans */ }
  }, 400);
}

// Rend `true` si un brouillon a été repris, `false` sinon — c'est ce qui décide
// si le formulaire s'ouvre garni au hasard ou sur ce que l'utilisateur avait laissé.
function _ctCharger() {
  let brut = null;
  try { brut = localStorage.getItem(CT_BROUILLON); } catch (e) { return false; }
  if (!brut) return false;
  let etat;
  try { etat = JSON.parse(brut); } catch (e) { return false; }
  if (!etat || typeof etat !== 'object') return false;

  if (etat.d && typeof etat.d === 'object') Object.assign(_ctD, etat.d);

  if (Array.isArray(etat.cl)) {
    const neuves = _ctClausesNeuves();
    const parCle = {};
    neuves.forEach(c => { parCle[c.k] = c; });
    const ordonnees = [];
    etat.cl.forEach(s => {
      if (!s || !s.k) return;
      let c = parCle[s.k];
      if (!c) {
        if (!s.libre || !Array.isArray(s.c)) return;   // clause inconnue et non reconstructible
        c = { k: s.k, t: s.t || 'Article', tag: '', libre: true, c: s.c };
      } else {
        delete parCle[s.k];
      }
      c.on = !!s.on;
      c.modifiee = !!s.modifiee;
      if (s.t) c.t = s.t;
      if (Array.isArray(s.c) && s.c.length) c.c = s.c;
      ordonnees.push(c);
    });
    // Une clause ajoutée au catalogue depuis l'écriture du brouillon doit
    // apparaître quand même, plutôt que de disparaître silencieusement.
    neuves.forEach(c => { if (parCle[c.k]) ordonnees.push(c); });
    if (ordonnees.length) _ctClauses = ordonnees;
  }
  return true;
}

window.ctViderBrouillon = function () {
  try { localStorage.removeItem(CT_BROUILLON); } catch (e) { /* rien à vider */ }
  _ctD = {}; _ctEditK = null;
  _ctClauses = _ctClausesNeuves();
  _ctDefauts();
  _ctEcrireForm();
  const pe = document.getElementById('ct-pre-emp'); if (pe) pe.value = '';
  const ps = document.getElementById('ct-pre-sal'); if (ps) ps.value = '';
  ctOnSaisie();
  ctRenderClauses();
  _ctEtat('brouillon vidé — les libellés d’attente sont de nouveau visibles', '');
};

// ── Bloc D : le PDF, fabriqué par le moteur Rust ──────────────────────────────
function _ctEtat(msg, cls) {
  const el = document.getElementById('ct-pdf-etat');
  if (!el) return;
  el.className = 'ct-pdf-etat' + (cls ? ' ' + cls : '');
  el.textContent = msg;
}

function _ctNomFichier() {
  const brut = ['contrat', _ctD.sal_nom_usage || _ctD.sal_nom, _ctD.sal_prenoms,
                _ctD.ctr_date_effet || _gaabAujourdhui()].filter(Boolean).join('_');
  return brut.normalize('NFD').replace(/[\u0300-\u036f]/g, '')
             .replace(/[^A-Za-z0-9_-]+/g, '_').replace(/_+/g, '_') + '.pdf';
}

window.ctGenererPdf = async function () {
  const doc = _ctComposer();
  if (!doc.articles.length) {
    _ctEtat('aucune clause retenue — rien à imprimer', 'err');
    return;
  }
  _ctEtat('composition en cours…', '');
  // Avant tout await, sinon le navigateur bloque l'onglet : voir ouvrirOngletApercu().
  const fen = ouvrirOngletApercu();
  try {
    const r   = await api('generer_contrat_pdf', { contrat: doc });
    const u8  = pdfOctets(r.pdf_base64);
    const nom = _ctNomFichier();
    const taille = r.pages + ' page' + (r.pages > 1 ? 's' : '')
                 + ', ' + Math.max(1, Math.round(u8.length / 1024)) + ' Ko';

    if (fen && !fen.closed) {
      afficherApercuPdf(fen, u8, nom);
      _ctEtat('✓ aperçu ouvert dans un nouvel onglet — ' + nom + ', ' + taille, 'ok');
    } else {
      _ctEtat('✓ ' + nom + ', ' + taille + " — l'onglet d'aperçu n'a pas pu s'ouvrir : ", 'ok');
      lienPdfSecours(document.getElementById('ct-pdf-etat'), u8, nom);
    }
  } catch (e) {
    fen?.close();
    const msg = (e && e.message) ? e.message : String(e);
    _ctEtat('échec de la génération : ' + msg + ' — le moteur tourne-t-il ? (cargo run --bin web)', 'err');
  }
};

// ── Entrée ────────────────────────────────────────────────────────────────────
function contratInit() {
  if (_ctInited) {
    _ctMajListeSalaries();   // l'effectif a pu s'agrandir depuis la dernière visite
    return;
  }
  _ctInited = true;
  _ctClauses = _ctClausesNeuves();
  ctRenderForm();
  _ctDefauts();
  // Un formulaire vide ne montre rien de la mise en page : à la première ouverture,
  // tout est garni au hasard. « Vider le brouillon » rend l'état vierge, celui où
  // chaque clause affiche le libellé de l'information qu'elle attend.
  if (!_ctCharger()) Object.assign(_ctD, _ctAleatoire());
  _ctEcrireForm();
  _ctLireForm();
  _ctMajCond();
  _ctMajCompteurs();
  ctRenderClauses();
  ctRenderApercu();
}

// Appelée depuis Gaabrielle : bouton « § Contrat » de la barre d'outils, et
// bouton « Contrat » de l'écran de suite d'embauche (qui passe le matricule
// du salarié tout juste enregistré).
window.ctDepuisGaabrielle = function (mat) {
  setView('contrat');
  if (mat) {
    const sel = document.getElementById('ct-pre-sal');
    if (sel) { sel.value = mat; ctPrefillSal(); }
  }
  window.scrollTo({ top: 0, behavior: 'smooth' });
};

// ── Quizz Paie ────────────────────────────────────────────────────────────────
const QUIZZ_DATA = [
  // ── France (régime général) ───────────────────────────────────────────────
  { id:  1, pays:'fr', q: "Quel est le taux global de la CSG sur les revenus d'activité ?",
    rep: "9,2 %",          mr: ["9,4 %", "9,6 %", "9,8 %"],                              src: "CSS, art. L136-8" },
  { id:  2, pays:'fr', q: "Quelle part de la CSG est déductible de l'impôt sur le revenu ?",
    rep: "6,8 %",          mr: ["8,4 %", "7,4 %", "8,2 %"],                              src: "CGI, art. 154 quinquies" },
  { id:  3, pays:'fr', q: "Quelle part de la CSG est non déductible ?",
    rep: "2,4 %",          mr: ["3,2 %", "2,8 %", "3,0 %"],                              src: "CGI, art. 154 quinquies" },
  { id:  4, pays:'fr', q: "Quel est le taux de la CRDS ?",
    rep: "0,5 %",          mr: ["0,4 %", "0,37 %", "0,45 %"],                            src: "Ordonnance n°96-50 du 24/01/1996" },
  { id:  5, pays:'fr', q: "Sur quelle base se calcule la CSG/CRDS ?",
    rep: "98,25 % du brut", mr: ["97,25 % du brut", "98,75 % du brut", "99,25 % du brut"], src: "CSS, art. L136-2" },
  { id:  6, pays:'fr', q: "Quel est le PMSS mensuel 2024 ?",
    rep: "3 864 €",        mr: ["3 666 €", "3 925 €", "3 428 €"],                        src: "Arrêté du 19/12/2023" },
  { id:  7, pays:'fr', q: "Quel est le PMSS annuel 2024 ?",
    rep: "46 368 €",       mr: ["43 992 €", "46 836 €", "47 004 €"],                     src: "Arrêté du 19/12/2023" },
  { id:  8, pays:'fr', q: "Quel est le nombre de jours de carence avant versement des IJSS maladie ?",
    rep: "3 jours",        mr: ["1 jour", "7 jours", "5 jours"],                         src: "CSS, art. R323-1" },
  { id:  9, pays:'fr', q: "Quel est le taux de base des IJSS maladie ?",
    rep: "50 %",           mr: ["60 %", "66,66 %", "45 %"],                              src: "CSS, art. R323-4" },
  { id: 10, pays:'fr', q: "Quelle est la période de référence retenue pour calculer les IJSS ?",
    rep: "3 mois",         mr: ["6 mois", "12 mois", "1 mois"],                          src: "CSS, art. R323-4" },
  { id: 11, pays:'fr', q: "Quel est le plafond des IJSS maladie ?",
    rep: "1,8 SMIC",       mr: ["1,5 SMIC", "2 SMIC", "1,6 SMIC"],                      src: "CSS, art. R323-4" },
  { id: 12, pays:'fr', q: "Quel est le taux de la cotisation vieillesse plafonnée salarié ?",
    rep: "6,90 %",         mr: ["6,70 %", "7,10 %", "6,60 %"],                          src: "CSS, art. D242-4" },
  { id: 13, pays:'fr', q: "Quel est le taux de la cotisation vieillesse déplafonnée salarié ?",
    rep: "0,40 %",         mr: ["0,30 %", "0,50 %", "0,45 %"],                          src: "CSS, art. D242-4" },
  { id: 14, pays:'fr', q: "Quel est le taux de la cotisation vieillesse plafonnée employeur ?",
    rep: "8,55 %",         mr: ["8,45 %", "8,75 %", "8,20 %"],                          src: "CSS, art. D242-4" },
  { id: 15, pays:'fr', q: "Quel est le taux normal des allocations familiales ?",
    rep: "5,25 %",         mr: ["5,40 %", "4,90 %", "5,10 %"],                          src: "CSS, art. L241-6" },
  { id: 16, pays:'fr', q: "De 2016 à 2024, en dessous de quel seuil (en SMIC) s'appliquait le taux réduit des allocations familiales ?",
    rep: "3,5 SMIC",       mr: ["3 SMIC", "2,5 SMIC", "4 SMIC"],                        src: "CSS, art. L241-6-1" },
  { id: 17, pays:'fr', q: "Quel était le taux réduit des allocations familiales (supprimé en 2026) ?",
    rep: "3,45 %",         mr: ["3,25 %", "3,75 %", "3,60 %"],                          src: "CSS, art. L241-6-1" },
  { id: 18, pays:'fr', q: "Quel est le taux de la contribution solidarité autonomie (CSA) ?",
    rep: "0,30 %",         mr: ["0,10 %", "0,50 %", "0,25 %"],                          src: "CSS, art. L137-40" },
  { id: 19, pays:'fr', q: "Quel est le taux du FNAL pour les entreprises de moins de 50 salariés ?",
    rep: "0,10 %",         mr: ["0,30 %", "0,20 %", "0,50 %"],                          src: "CCH, art. L813-5" },
  { id: 20, pays:'fr', q: "Quel est le taux du FNAL pour les entreprises d'au moins 50 salariés ?",
    rep: "0,50 %",         mr: ["0,30 %", "0,10 %", "0,40 %"],                          src: "CCH, art. L813-5" },
  { id: 21, pays:'fr', q: "Comment est déterminé le taux AT/MP ?",
    rep: "Variable",       mr: ["Fixé à 0,70 % pour tous", "Forfait de 2 % du brut", "Fixé légalement à 1 %"], src: "CSS, art. L242-5" },
  { id: 22, pays:'fr', q: "Quel est le SMIC mensuel brut 2024 (base 35h) ?",
    rep: "1 766,92 €",     mr: ["1 709,28 €", "1 801,80 €", "1 747,20 €"],              src: "Décret n°2023-1216" },
  { id: 23, pays:'fr', q: "Quelle est la durée mensuelle de travail pour 35h hebdomadaires ?",
    rep: "151,67 h",       mr: ["152,25 h", "150,50 h", "153,33 h"],                    src: "Code du travail, art. L3121-27" },
  { id: 24, pays:'fr', q: "Quel est le taux de majoration pour les 8 premières heures supplémentaires ?",
    rep: "25 %",           mr: ["10 %", "20 %", "30 %"],                                src: "Code du travail, art. L3121-36" },
  { id: 25, pays:'fr', q: "Quel est le taux de majoration pour les heures supplémentaires au-delà des 8 premières ?",
    rep: "50 %",           mr: ["25 %", "40 %", "75 %"],                                src: "Code du travail, art. L3121-36" },
  { id: 26, pays:'fr', q: "Quel est le plafond annuel d'exonération fiscale et sociale sur les heures supplémentaires ?",
    rep: "7 500 €",        mr: ["5 000 €", "7 000 €", "8 000 €"],                       src: "CGI, art. 81 quater" },
  { id: 27, pays:'fr', q: "La réduction générale de cotisations patronales est-elle fixe ou variable ?",
    rep: "Variable",       mr: ["Fixée à 16 % du brut", "Plafonnée à 26 % pour tous", "Identique quel que soit l'effectif"], src: "CSS, art. L241-13" },
  { id: 28, pays:'fr', q: "Quel est le taux maximum de la réduction Fillon ?",
    rep: "~32 %",          mr: ["~26 %", "~28 %", "~35 %"],                             src: "CSS, art. D241-7" },
  { id: 29, pays:'fr', q: "Quel est le taux de cotisation chômage à la charge du salarié ?",
    rep: "0 %",            mr: ["2,40 %", "0,95 %", "1,20 %"],                          src: "Loi n°2018-771" },
  { id: 30, pays:'fr', q: "Quel est le taux de cotisation chômage à la charge de l'employeur ?",
    rep: "4,05 %",         mr: ["3,45 %", "4,40 %", "3,90 %"],                          src: "Convention Unédic" },

  // ── Suisse ────────────────────────────────────────────────────────────────
  { id: 31, pays:'ch', q: "Quel est le taux AVS salarié en Suisse ?",
    rep: "4,35 %",         mr: ["4,50 %", "5,15 %", "4,20 %"],                          src: "LAVS, RS 831.10" },
  { id: 32, pays:'ch', q: "Quel est le taux AVS total (salarié + employeur) en Suisse ?",
    rep: "8,70 %",         mr: ["8,40 %", "9,20 %", "8,50 %"],                          src: "LAVS, RS 831.10" },
  { id: 33, pays:'ch', q: "Quel est le taux AI (assurance invalidité) salarié en Suisse ?",
    rep: "0,70 %",         mr: ["0,50 %", "0,80 %", "0,75 %"],                          src: "LAI, RS 831.20" },
  { id: 34, pays:'ch', q: "Quel est le taux APG (allocations perte de gain) salarié en Suisse ?",
    rep: "0,25 %",         mr: ["0,20 %", "0,30 %", "0,35 %"],                          src: "LAPG, RS 834.1" },
  { id: 35, pays:'ch', q: "Quel est le taux total des cotisations du 1er pilier (AVS+AI+APG) côté salarié ?",
    rep: "5,30 %",         mr: ["5,05 %", "5,50 %", "4,95 %"],                          src: "LAVS / LAI / LAPG" },
  { id: 36, pays:'ch', q: "Quel est le taux AC (assurance-chômage) salarié en Suisse ?",
    rep: "1,10 %",         mr: ["1,20 %", "1,00 %", "1,25 %"],                          src: "LACI, RS 837.0" },
  { id: 37, pays:'ch', q: "Quel est le plafond annuel soumis à cotisation AC en Suisse ?",
    rep: "148 200 CHF",    mr: ["126 000 CHF", "139 200 CHF", "156 000 CHF"],            src: "LACI, RS 837.0" },
  { id: 38, pays:'ch', q: "Quel est le plafond mensuel AC (148 200 CHF / 12) ?",
    rep: "12 350 CHF",     mr: ["10 500 CHF", "11 600 CHF", "13 000 CHF"],               src: "LACI, RS 837.0" },
  { id: 39, pays:'ch', q: "L'AANP (accidents non professionnels) est-elle à la charge de qui ?",
    rep: "Salarié uniquement", mr: ["Employeur uniquement", "Partagée 50/50", "État suisse"], src: "LAA, RS 832.20" },
  { id: 40, pays:'ch', q: "L'AAP (accidents professionnels) est-elle à la charge de qui ?",
    rep: "Employeur uniquement", mr: ["Salarié uniquement", "Partagée 50/50", "Caisse nationale"], src: "LAA, RS 832.20" },
  { id: 41, pays:'ch', q: "Quel est le taux LPP minimum légal pour la tranche d'âge 35-44 ans (total sal+pat) ?",
    rep: "10 %",           mr: ["7 %", "12 %", "8 %"],                                  src: "LPP, RS 831.40, art. 16" },
  { id: 42, pays:'ch', q: "Quel est le taux LPP salarié (35-44 ans) ?",
    rep: "5 %",            mr: ["3,5 %", "6 %", "7,5 %"],                               src: "LPP, RS 831.40, art. 16" },
  { id: 43, pays:'ch', q: "Quel est le montant de la déduction de coordination LPP (2025) ?",
    rep: "25 725 CHF",     mr: ["22 050 CHF", "28 080 CHF", "24 885 CHF"],               src: "OPP 2, art. 8" },
  { id: 44, pays:'ch', q: "Quel est le seuil d'entrée LPP (salaire annuel minimum pour être affilié, 2025) ?",
    rep: "22 050 CHF",     mr: ["18 000 CHF", "25 725 CHF", "20 000 CHF"],               src: "LPP, art. 2 al. 1" },
  { id: 45, pays:'ch', q: "Sur quelle base est calculée la cotisation LPP ?",
    rep: "Salaire coordonné (brut − déduction coordination)", mr: ["Salaire brut total", "Salaire net", "Salaire limité au PMSS"], src: "LPP, art. 7-8" },
  { id: 46, pays:'ch', q: "Quel organisme collecte les cotisations AVS/AI/APG en Suisse ?",
    rep: "Caisse de compensation (OFAS)", mr: ["SUVA", "SECO", "CCSS"],                  src: "LAVS, art. 53 ss" },
  { id: 47, pays:'ch', q: "Quel organisme gère l'assurance-accidents obligatoire (SUVA) en Suisse ?",
    rep: "SUVA (Caisse nationale d'assurance accidents)", mr: ["OFAS", "SECO", "CNA France"], src: "LAA, art. 61" },
  { id: 48, pays:'ch', q: "Combien de piliers compte le système de prévoyance suisse ?",
    rep: "3",              mr: ["2", "4", "5"],                                          src: "Constitution fédérale, art. 111" },
  { id: 49, pays:'ch', q: "Le 1er pilier suisse (AVS) est-il plafonné ?",
    rep: "Non, pas de plafond de cotisation", mr: ["Oui, plafonné à 148 200 CHF/an", "Oui, au PMSS français", "Oui, à 88 200 CHF"], src: "LAVS, art. 5" },
  { id: 50, pays:'ch', q: "Loi fédérale qui régit l'assurance-chômage en Suisse ?",
    rep: "LACI (RS 837.0)", mr: ["LAA (RS 832.20)", "LAVS (RS 831.10)", "LPP (RS 831.40)"], src: "LACI, RS 837.0" },
  { id: 51, pays:'ch', q: "Le taux LPP légal augmente-t-il avec l'âge ?",
    rep: "Oui (7/10/15/18 % selon les tranches)", mr: ["Non, fixe à 10 % pour tous", "Non, fixe à 8 %", "Oui mais uniquement la part patronale"], src: "LPP, art. 16" },
  { id: 52, pays:'ch', q: "Taux total 1er pilier (AVS+AI+APG) toutes parts (sal+pat) confondues ?",
    rep: "10,60 %",        mr: ["10,20 %", "11,00 %", "9,80 %"],                        src: "LAVS / LAI / LAPG" },
  { id: 53, pays:'ch', q: "Montant minimum légal fédéral des allocations familiales pour enfant jusqu'à 16 ans ?",
    rep: "200 CHF/mois",   mr: ["250 CHF/mois", "300 CHF/mois", "160 CHF/mois"],         src: "LAFam, RS 836.2, art. 5" },
  { id: 54, pays:'ch', q: "Les allocations familiales sont-elles uniformes dans tous les cantons ?",
    rep: "Non, elles varient par canton (minimum fédéral 200 CHF)", mr: ["Oui, uniformes à 250 CHF partout", "Oui, uniformes à 300 CHF", "Non, elles sont purement privées"], src: "LAFam, art. 3 al. 2" },
  { id: 55, pays:'ch', q: "Taux total côté employeur : AVS+AI+APG+AC (jusqu'au plafond) ?",
    rep: "6,40 %",         mr: ["5,75 %", "7,10 %", "6,00 %"],                          src: "LAVS / LAI / LAPG / LACI" },
  { id: 56, pays:'ch', q: "Quelle réforme a harmonisé l'âge de la retraite femmes à 65 ans en Suisse ?",
    rep: "AVS 21",         mr: ["LPP 22", "Réforme Dini", "AVS 2004"],                   src: "Réforme AVS 21, en vigueur 01/01/2024" },
  { id: 57, pays:'ch', q: "L'impôt à la source (IS) en Suisse concerne principalement qui ?",
    rep: "Résidents étrangers sans permis C", mr: ["Tous les salariés", "Frontaliers uniquement", "Cadres supérieurs uniquement"], src: "LIFD, art. 83-98" },
  { id: 58, pays:'ch', q: "Le taux IJM (indemnités journalières maladie) salarié indicatif est de ?",
    rep: "0,75 %",         mr: ["1,50 %", "0,50 %", "1,00 %"],                          src: "LCA / LAMAL (plan collectif type)" },
  { id: 59, pays:'ch', q: "Le plafond LAA (accidents) annuel est-il le même que celui de l'AC ?",
    rep: "Oui, 148 200 CHF/an", mr: ["Non, 126 900 CHF pour la LAA", "Non, 168 000 CHF pour la LAA", "Non, la LAA n'a pas de plafond"], src: "LAA, art. 15 ; LACI, art. 23" },
  { id: 60, pays:'ch', q: "Quel sigle désigne la prévoyance vieillesse du 1er pilier suisse ?",
    rep: "AVS (en allemand : AHV)", mr: ["LPP / BVG", "LAA / UVG", "LACI / AVIG"],      src: "LAVS, RS 831.10" },

  // ── Luxembourg ────────────────────────────────────────────────────────────
  { id: 61, pays:'lu', q: "Quel est le taux d'assurance pension (AP) salarié au Luxembourg ?",
    rep: "8 %",            mr: ["10 %", "6 %", "8,5 %"],                                src: "CSS LU, Livre II (CNAP)" },
  { id: 62, pays:'lu', q: "Quel est le taux total assurance pension (AP) au Luxembourg ?",
    rep: "16 %",           mr: ["20 %", "12 %", "14 %"],                                src: "CSS LU, Livre II (CNAP)" },
  { id: 63, pays:'lu', q: "Quel est le taux assurance maladie-maternité (AM) salarié au Luxembourg ?",
    rep: "3,05 %",         mr: ["2,80 %", "3,50 %", "2,50 %"],                          src: "CSS LU, art. 10 (CNS)" },
  { id: 64, pays:'lu', q: "De quoi se compose le taux AM 3,05 % au Luxembourg ?",
    rep: "Soins 2,80 % + indemnités pécuniaires 0,25 %", mr: ["Soins 2,50 % + ind. 0,55 %", "Soins 3,00 % + ind. 0,05 %", "Soins 2,80 % + ind. 0,30 %"], src: "CSS LU, art. 10 (CNS)" },
  { id: 65, pays:'lu', q: "Quel est le taux de l'assurance dépendance (AD) salarié au Luxembourg ?",
    rep: "1,40 %",         mr: ["0,70 % partagé", "1,40 % partagé", "2,80 % salarié"],  src: "Loi du 19/06/1998 (assurance dépendance)" },
  { id: 66, pays:'lu', q: "L'assurance dépendance (AD) est-elle partagée entre salarié et employeur ?",
    rep: "Non, salarié uniquement", mr: ["Oui, 50/50", "Oui, 70/30 en faveur du salarié", "Non, patronal uniquement"], src: "Loi du 19/06/1998" },
  { id: 67, pays:'lu', q: "Quel est le plafond de cotisations sociales au Luxembourg ?",
    rep: "5 × SSM (~13 518 €/mois)", mr: ["3 × SSM", "4 × PMSS français", "148 200 € / an"], src: "CSS LU, Livre II" },
  { id: 68, pays:'lu', q: "Quel organisme collecte toutes les cotisations sociales au Luxembourg ?",
    rep: "CCSS (Centre commun de la sécurité sociale)", mr: ["CNAP", "CNS", "URSSAF"],  src: "CSS LU" },
  { id: 69, pays:'lu', q: "Quel est le taux indicatif de l'assurance accidents (AA) employeur au Luxembourg ?",
    rep: "0,75 % patronal uniquement", mr: ["1,00 % partagé", "0,50 % salarié", "1,40 % patronal"], src: "CSS LU, Livre III (AAA)" },
  { id: 70, pays:'lu', q: "Qu'est-ce que la mutualité des employeurs (ME) au Luxembourg ?",
    rep: "Rembourse à l'employeur les salaires maintenus pendant la maladie", mr: ["Assurance pension complémentaire", "Cotisation chômage", "Assurance invalidité"], src: "CSS LU, Livre II" },
  { id: 71, pays:'lu', q: "Pendant combien de jours la mutualité des employeurs (ME) rembourse-t-elle les salaires maintenus ?",
    rep: "77 jours (jours 1-77)", mr: ["30 jours", "52 jours", "90 jours"],              src: "CSS LU, art. ME" },
  { id: 72, pays:'lu', q: "Quel est le taux total cotisations salarié LU (AP+AM+AD) ?",
    rep: "12,45 %",        mr: ["11,00 %", "14,00 %", "10,50 %"],                       src: "CSS LU (8+3,05+1,40)" },
  { id: 73, pays:'lu', q: "Quel est le taux total assurance maladie LU toutes parts confondues ?",
    rep: "6,10 %",         mr: ["5,60 %", "7,00 %", "6,00 %"],                          src: "CSS LU (3,05×2)" },
  { id: 74, pays:'lu', q: "Quelle institution gère la pension au Luxembourg ?",
    rep: "CNAP (Caisse nationale d'assurance pension)", mr: ["CCSS", "CNS", "URSSAF"],  src: "CSS LU, Livre II" },
  { id: 75, pays:'lu', q: "Quelle institution gère la santé au Luxembourg ?",
    rep: "CNS (Caisse nationale de santé)", mr: ["CNAP", "CCSS", "AAA"],                src: "CSS LU, art. 10" },
  { id: 76, pays:'lu', q: "Quelle institution gère les accidents du travail au Luxembourg ?",
    rep: "AAA (Association d'assurance accident)", mr: ["CNAP", "CNS", "CCSS"],         src: "CSS LU, Livre III" },
  { id: 77, pays:'lu', q: "Y a-t-il une cotisation chômage salarié au Luxembourg ?",
    rep: "Non, 0 % salarié", mr: ["Oui, 0,50 %", "Oui, 1,20 %", "Oui, 2,40 %"],        src: "CSS LU" },
  { id: 78, pays:'lu', q: "Quel est le salaire social minimum (SSM) non-qualifié estimé 2026 au Luxembourg ?",
    rep: "~2 703 €/mois",  mr: ["~2 256 €/mois", "~3 100 €/mois", "~2 143 €/mois"],    src: "CCSS LU, indexation Jan 2025" },
  { id: 79, pays:'lu', q: "Comment s'appelle le salaire minimum au Luxembourg ?",
    rep: "SSM (Salaire Social Minimum)", mr: ["SMIC", "SMG", "SMN"],                    src: "Loi du 12/03/1969 LU" },
  { id: 80, pays:'lu', q: "L'assurance dépendance (AD) est-elle plafonnée ?",
    rep: "Oui, à 5 × SSM comme les autres cotisations", mr: ["Non, sans plafond", "Oui, à 10 × SSM", "Non, seulement au PMSS"], src: "CSS LU" },
  { id: 81, pays:'lu', q: "Depuis quand existe l'assurance dépendance au Luxembourg ?",
    rep: "1999 (loi du 19/06/1998)", mr: ["1985", "2010", "2005"],                      src: "Loi du 19/06/1998 LU" },
  { id: 82, pays:'lu', q: "L'assurance accidents (AA) est-elle à la charge exclusive de l'employeur au Luxembourg ?",
    rep: "Oui",            mr: ["Non, partagée", "Non, salarié uniquement", "Non, financée par l'État"], src: "CSS LU, Livre III" },
  { id: 83, pays:'lu', q: "La mutualité des employeurs (ME) est-elle obligatoire pour tous les employeurs LU ?",
    rep: "Oui, obligatoire pour tous", mr: ["Non, optionnelle", "Non, >50 salariés seulement", "Non, réservée au secteur privé"], src: "CSS LU" },
  { id: 84, pays:'lu', q: "Taux ME (mutualité employeurs) indicatif moyen national ?",
    rep: "1,40 % patronal uniquement", mr: ["0,70 % partagé", "2,80 % patronal", "1,00 % salarié"], src: "CCSS LU" },
  { id: 85, pays:'lu', q: "Taux total pension LU en comparaison avec la France ?",
    rep: "Supérieur (16 % LU vs ~15,45 % FR vieillesse)", mr: ["Inférieur (12 %)", "Identique (15,45 %)", "Très inférieur (8 %)"], src: "CSS LU / CSS FR" },
  { id: 86, pays:'lu', q: "Quel sigle désigne l'organisme qui collecte TOUTES les cotisations LU ?",
    rep: "CCSS",           mr: ["CNAP", "CNS", "AAA"],                                  src: "CSS LU" },
  { id: 87, pays:'lu', q: "L'assurance pension LU est-elle symétrique (même taux sal et pat) ?",
    rep: "Oui, 8 % chacun", mr: ["Non, patronal supérieur", "Non, salarié supérieur", "Variable selon ancienneté"], src: "CSS LU, Livre II" },
  { id: 88, pays:'lu', q: "Le plafond cotisable LU (5 × SSM) est-il mensuel ou annuel ?",
    rep: "Mensuel (~13 518 €/mois)", mr: ["Annuel (148 200 €/an)", "Hebdomadaire", "Trimestriel"], src: "CSS LU" },
  { id: 89, pays:'lu', q: "Le Luxembourg finance-t-il le chômage via une cotisation explicite sur le bulletin ?",
    rep: "Non, le fonds de l'emploi est alimenté différemment (budget État/entreprises)", mr: ["Oui, 1,00 % salarié", "Oui, 2,40 % patronal", "Oui, 0,50 % partagé"], src: "CSS LU" },
  { id: 90, pays:'lu', q: "Taux patronal total indicatif LU (AP+AM+AA+ME) ?",
    rep: "~13,25 %",       mr: ["~10,00 %", "~16,00 %", "~20,00 %"],                    src: "CSS LU (8+3,05+0,75+1,40)" },

  // ── Italie ────────────────────────────────────────────────────────────────
  { id: 91, pays:'it', q: "Quel est le taux IVS salarié en Italie ?",
    rep: "9,19 %",         mr: ["8,84 %", "9,75 %", "10,00 %"],                         src: "INPS, Circ. — L. 335/1995" },
  { id: 92, pays:'it', q: "Quel est le taux IVS employeur en Italie ?",
    rep: "23,81 %",        mr: ["21,50 %", "25,00 %", "20,00 %"],                       src: "INPS, Circ. — L. 335/1995" },
  { id: 93, pays:'it', q: "Quel est le taux total IVS (sal+pat) en Italie ?",
    rep: "33 %",           mr: ["30 %", "35 %", "32 %"],                                src: "INPS — L. 335/1995" },
  { id: 94, pays:'it', q: "Quel est le taux NASpI (chômage) salarié en Italie ?",
    rep: "0 %",            mr: ["0,50 %", "1,00 %", "2,40 %"],                          src: "L. 228/2012 ; D.Lgs. 22/2015" },
  { id: 95, pays:'it', q: "Quel est le taux NASpI employeur en Italie ?",
    rep: "1,61 %",         mr: ["2,22 %", "1,40 %", "2,44 %"],                          src: "D.Lgs. 22/2015" },
  { id: 96, pays:'it', q: "Quelle majoration s'applique au NASpI pour les CDD en Italie ?",
    rep: "+1,40 % patronal", mr: ["+0,80 %", "+2,00 %", "+0,50 %"],                     src: "L. 92/2012, art. 2 c. 28-29" },
  { id: 97, pays:'it', q: "Quel est le taux d'accrual mensuel du TFR en Italie ?",
    rep: "6,91 %",         mr: ["7,50 %", "6,67 %", "8,00 %"],                          src: "L. 297/1982" },
  { id: 98, pays:'it', q: "Quelle est la formule de calcul du TFR mensuel ?",
    rep: "Salaire brut / 13,5", mr: ["Salaire brut / 12", "Salaire brut × 6,91 %", "Salaire brut / 15"], src: "L. 297/1982 (6,91 % ≈ 1/13,5)" },
  { id: 99, pays:'it', q: "Quel est le taux INAIL indicatif pour un poste de bureau en Italie ?",
    rep: "0,65 % patronal", mr: ["0,30 %", "1,50 %", "2,00 %"],                         src: "INAIL — voce tariffa terziario" },
  { id:100, pays:'it', q: "L'INAIL (accidents du travail) est-elle à la charge de qui en Italie ?",
    rep: "Employeur uniquement", mr: ["Salarié uniquement", "Partagée 50/50", "État"],   src: "INAIL — D.P.R. 1124/1965" },
  { id:101, pays:'it', q: "Quel organisme collecte les cotisations sociales (hors accidents) en Italie ?",
    rep: "INPS",           mr: ["INAIL", "Agenzia Entrate", "CCSS"],                     src: "D.Lgs. 509/1994" },
  { id:102, pays:'it', q: "Quel organisme gère les accidents du travail en Italie ?",
    rep: "INAIL",          mr: ["INPS", "Agenzia Entrate", "ISTAT"],                     src: "D.P.R. 1124/1965" },
  { id:103, pays:'it', q: "Qu'est-ce que la 'carenza' en Italie ?",
    rep: "Les 3 premiers jours de maladie non indemnisés par l'INPS", mr: ["Le délai de carence AT", "La période d'essai", "Une retenue disciplinaire"], src: "D.L. 663/1979 ; CCNL" },
  { id:104, pays:'it', q: "Durée légale du congé maternité en Italie ?",
    rep: "5 mois",         mr: ["3 mois", "6 mois", "4 mois"],                           src: "D.Lgs. 151/2001, art. 16-17" },
  { id:105, pays:'it', q: "Durée minimale du congé paternité obligatoire en Italie (depuis L. 160/2019) ?",
    rep: "10 jours",       mr: ["3 jours", "5 jours", "14 jours"],                       src: "L. 160/2019 ; L. 234/2021" },
  { id:106, pays:'it', q: "Taux d'indemnisation des IJ maternité INPS en Italie ?",
    rep: "80 %",           mr: ["50 %", "66,66 %", "100 %"],                             src: "D.Lgs. 151/2001, art. 22" },
  { id:107, pays:'it', q: "Taux cotisation maternité/paternité (maternità) employeur en Italie ?",
    rep: "0,46 % patronal", mr: ["0,25 % partagé", "0,86 % patronal", "0,20 % salarié"], src: "INPS — stable" },
  { id:108, pays:'it', q: "Taux fondo di garanzia TFR en Italie ?",
    rep: "0,20 % patronal", mr: ["0,50 %", "0,10 %", "0,30 %"],                         src: "L. 297/1982, art. 2 — code F24 GFFT" },
  { id:109, pays:'it', q: "Pour quelles entreprises le TFR doit-il être versé au Fondo Tesoreria INPS ?",
    rep: "Entreprises > 50 salariés", mr: ["> 10 salariés", "> 100 salariés", "Toutes les entreprises"], src: "L. 296/2006, art. 1 c. 755" },
  { id:110, pays:'it', q: "Qu'est-ce que l'auto-liquidazione INAIL en Italie ?",
    rep: "Le versement annuel de la prime INAIL au 16 février", mr: ["Le remboursement auto des IJSS", "La liquidation du TFR", "La régularisation fiscale annuelle IR"], src: "D.P.R. 1124/1965" },
  { id:111, pays:'it', q: "Taux malattia (IJ maladie) employeur indicatif en Italie ?",
    rep: "2,22 % patronal", mr: ["0,46 % partagé", "1,61 % salarié", "2,50 % patronal"], src: "INPS — secteur commercio/industria" },
  { id:112, pays:'it', q: "Quelle loi a réformé le système de retraite IT en introduisant le calcul par capitalisation ?",
    rep: "L. 335/1995 (réforme Dini)", mr: ["L. 297/1982", "D.Lgs. 22/2015", "L. 92/2012"], src: "L. 335/1995" },
  { id:113, pays:'it', q: "Le massimale contributivo IVS s'applique-t-il à tous les salariés ?",
    rep: "Non, uniquement aux salariés sans ancienneté INPS au 31/12/1995", mr: ["Oui, à tous", "Non, uniquement aux cadres", "Oui, depuis 2015"], src: "L. 335/1995" },
  { id:114, pays:'it', q: "Depuis quelle loi la cotisation chômage salarié est-elle à 0 % en Italie ?",
    rep: "L. 228/2012",    mr: ["L. 335/1995", "D.Lgs. 22/2015", "L. 92/2012"],         src: "L. 228/2012 (en vigueur 01/01/2013)" },
  { id:115, pays:'it', q: "Qu'est-ce que le 'taglio del cuneo fiscale' en Italie ?",
    rep: "Une réduction de la cotisation IVS salarié sur les bas salaires", mr: ["Une réduction IS patronale", "Une prime nette exonérée", "Un abattement fiscal pur IR"], src: "DL 115/2022 ; L. 197/2022" },
  { id:116, pays:'it', q: "Taux indicatif total des charges patronales IT (IVS+NASpI+malattia+maternità+fondo+INAIL) ?",
    rep: "~28,95 %",       mr: ["~22,00 %", "~35,00 %", "~32,00 %"],                    src: "INPS / INAIL (23,81+1,61+2,22+0,46+0,20+0,65)" },
  { id:117, pays:'it', q: "La NASpI remplace quelle prestation créée en 2012 en Italie ?",
    rep: "L'ASpI (assurance sociale pour l'emploi, L. 92/2012)", mr: ["La CIG (cassa integrazione)", "L'indennità di mobilità", "Le TFR différé"], src: "D.Lgs. 22/2015" },
  { id:118, pays:'it', q: "Les cotisations IVS ont-elles changé depuis la réforme Dini de 1995 ?",
    rep: "Non, le total 33 % est stable depuis les années 1990", mr: ["Oui, hausse à 36 % en 2015", "Oui, baisse à 30 % en 2012", "Oui, suppression part salarié en 2013"], src: "L. 335/1995" },
  { id:119, pays:'it', q: "Quelle est la base de calcul du TFR annuel selon la loi 297/1982 ?",
    rep: "Rémunération annuelle / 13,5", mr: ["Rémunération annuelle / 12", "Brut mensuel × 13", "Brut mensuel × 6,91 %"], src: "L. 297/1982, art. 2" },
  { id:120, pays:'it', q: "Le versement du TFR en cas de licenciement est-il soumis à la tassazione separata ?",
    rep: "Oui", mr: ["Non, imposé comme revenu ordinaire", "Non, totalement exonéré", "Oui, mais uniquement pour les CDI"], src: "TUIR, art. 17 c. 1 lett. a)" },

  // ── Canada (hors Québec — province de référence : Ontario) ───────────────
  { id:121, pays:'ca', q: "Quel est le taux RPC salarié en 2024 ?",
    rep: "5,95 %",         mr: ["4,95 %", "6,40 %", "5,70 %"],                          src: "L.C. 2013 ch. 33 ; ARC T4001" },
  { id:122, pays:'ca', q: "Le taux RPC employeur est-il identique au taux salarié ?",
    rep: "Oui, 5,95 % chacun", mr: ["Non, employeur paie plus", "Non, 4,95 % patronal", "Non, 7 % patronal"], src: "L.C. 2013 ch. 33" },
  { id:123, pays:'ca', q: "Quelle est l'exonération de base du RPC ?",
    rep: "3 500 CAD/an",   mr: ["5 000 CAD", "2 500 CAD", "1 000 CAD"],                 src: "ARC T4001 2024" },
  { id:124, pays:'ca', q: "Quel est le maximum des gains annuels (MGA) pour le RPC en 2024 ?",
    rep: "68 500 CAD",     mr: ["63 200 CAD", "73 200 CAD", "56 300 CAD"],               src: "ARC T4001 2024" },
  { id:125, pays:'ca', q: "Quel est le taux AE salarié général (hors Québec) en 2024 ?",
    rep: "1,66 %",         mr: ["1,31 %", "1,80 %", "2,40 %"],                          src: "ARC T4001 2024" },
  { id:126, pays:'ca', q: "Quel est le rapport entre le taux AE patronal et salarié ?",
    rep: "Employeur = salarié × 1,4", mr: ["× 1,2", "× 1,5", "× 2"],                   src: "LAE, art. 68" },
  { id:127, pays:'ca', q: "Quel est le taux AE employeur (hors Québec) en 2024 ?",
    rep: "2,324 %",        mr: ["2,00 %", "2,60 %", "1,834 %"],                         src: "ARC T4001 2024 (1,66×1,4)" },
  { id:128, pays:'ca', q: "Quel est le maximum de la rémunération assurable (MAGA) pour l'AE en 2024 ?",
    rep: "63 200 CAD",     mr: ["68 500 CAD", "94 000 CAD", "56 300 CAD"],               src: "ARC T4001 2024" },
  { id:129, pays:'ca', q: "Quel est le taux RPC2 (bonification phase 2) salarié dès 2024 ?",
    rep: "4 %",            mr: ["5,95 %", "2 %", "8 %"],                                src: "L.C. 2018 ch. 12" },
  { id:130, pays:'ca', q: "Sur quelle assiette se calcule le RPC2 ?",
    rep: "Gains entre le MGA et le MGAP2", mr: ["Totalité du salaire brut", "Gains au-delà du MGAP2", "Gains jusqu'au MGA"], src: "L.C. 2018 ch. 12" },
  { id:131, pays:'ca', q: "Quel est le MGAP2 (2ème maximum des gains) en 2024 ?",
    rep: "73 200 CAD",     mr: ["68 500 CAD", "80 000 CAD", "94 000 CAD"],               src: "ARC T4001 2024" },
  { id:132, pays:'ca', q: "Quel est le 1er taux du barème fédéral canadien ?",
    rep: "15 %",           mr: ["18 %", "20,5 %", "12 %"],                              src: "LIR fédérale 2024" },
  { id:133, pays:'ca', q: "Quel est le taux marginal fédéral maximum au Canada ?",
    rep: "33 %",           mr: ["29 %", "39,6 %", "43 %"],                              src: "LIR fédérale (art. 117)" },
  { id:134, pays:'ca', q: "Quel est le montant personnel de base (MPB) fédéral 2024 ?",
    rep: "15 705 CAD",     mr: ["12 000 CAD", "15 000 CAD", "13 521 CAD"],              src: "ARC T4001 2024" },
  { id:135, pays:'ca', q: "Quel formulaire l'employé remplit-il pour ses crédits fédéraux ?",
    rep: "TD1",            mr: ["TP-1015.3", "T4001", "T2200"],                          src: "ARC — formulaire TD1" },
  { id:136, pays:'ca', q: "Quelle province a son propre régime de pensions (hors RPC) ?",
    rep: "Québec (RRQ)",   mr: ["Ontario", "Alberta", "Colombie-Britannique"],           src: "Loi sur le RRQ (Québec)" },
  { id:137, pays:'ca', q: "Quelle est la province de référence dans le simulateur pour Canada hors Québec ?",
    rep: "Ontario",        mr: ["Colombie-Britannique", "Alberta", "Saskatchewan"],      src: "Xenna — seed CA" },
  { id:138, pays:'ca', q: "Quel est le 1er taux du barème provincial ontarien ?",
    rep: "5,05 %",         mr: ["5,50 %", "4,50 %", "6,00 %"],                          src: "Loi de l'impôt sur le revenu (Ontario) 2024" },
  { id:139, pays:'ca', q: "Quel est le taux marginal provincial maximum en Ontario ?",
    rep: "13,16 %",        mr: ["12,00 %", "15,00 %", "11,16 %"],                       src: "Loi de l'impôt (Ontario) 2024" },
  { id:140, pays:'ca', q: "Quel est le montant personnel de base provincial ontarien 2024 ?",
    rep: "11 865 CAD",     mr: ["15 705 CAD", "10 000 CAD", "13 000 CAD"],              src: "ARC — TD1ON 2024" },
  { id:141, pays:'ca', q: "L'exonération de base (3 500 CAD) s'applique-t-elle au RPC2 ?",
    rep: "Non",            mr: ["Oui, identique", "Oui, doublée", "Oui, réduite à 1 750 CAD"], src: "L.C. 2018 ch. 12" },
  { id:142, pays:'ca', q: "Quel formulaire identifie les crédits provinciaux en Ontario ?",
    rep: "TD1ON",          mr: ["TP-1015.3", "T4001", "TD1"],                            src: "ARC — formulaire TD1ON" },
  { id:143, pays:'ca', q: "Comment s'appelle le relevé annuel de paie au Canada ?",
    rep: "Feuillet T4",    mr: ["TP-1 (Québec)", "W-2 (USA)", "Feuillet A"],             src: "ARC — T4" },
  { id:144, pays:'ca', q: "Les cotisations RPC sont-elles déductibles d'impôt ?",
    rep: "Oui, crédit d'impôt non remboursable", mr: ["Non", "Oui, déduction du revenu brut", "Oui, remboursement direct"], src: "LIR fédérale, art. 118.7" },
  { id:145, pays:'ca', q: "Quel était le taux RPC avant la bonification (avant 2019) ?",
    rep: "4,95 %",         mr: ["5,25 %", "5,70 %", "4,80 %"],                          src: "RPC — taux historique" },
  { id:146, pays:'ca', q: "Le RPC2 comporte-t-il une exonération de base ?",
    rep: "Non",            mr: ["Oui, 3 500 CAD comme le RPC", "Oui, 1 750 CAD", "Oui, le même MGAP2"], src: "L.C. 2018 ch. 12" },
  { id:147, pays:'ca', q: "Depuis quelle année la bonification du RPC (phase 1) est-elle en cours ?",
    rep: "2019",           mr: ["2015", "2021", "2017"],                                 src: "L.C. 2018 ch. 12" },
  { id:148, pays:'ca', q: "L'AE au Canada est-elle de compétence fédérale ou provinciale ?",
    rep: "Fédérale",       mr: ["Chaque province gère son AE", "Mixte fédéral/provincial", "Provinciale depuis 2019"], src: "LAE (L.C. 1996 ch. 23)" },
  { id:149, pays:'ca', q: "L'AE comporte-t-elle une exonération de base comme le RPC ?",
    rep: "Non, 0 $ d'exonération", mr: ["Oui, 3 500 CAD", "Oui, 500 CAD", "Oui, identique au RPC"], src: "LAE (L.C. 1996 ch. 23)" },
  { id:150, pays:'ca', q: "Taux fédéral entre 111 733 CAD et 154 906 CAD (3ème tranche) ?",
    rep: "26 %",           mr: ["29 %", "20,5 %", "33 %"],                              src: "LIR fédérale 2024" },

  // ── Québec ────────────────────────────────────────────────────────────────
  { id:151, pays:'qc', q: "Quel est le taux RRQ salarié en 2024 ?",
    rep: "6,40 %",         mr: ["5,95 %", "7,00 %", "6,00 %"],                          src: "Retraite Québec — RRQ 2024" },
  { id:152, pays:'qc', q: "Le taux RRQ est-il supérieur au taux RPC ?",
    rep: "Oui (6,40 % vs 5,95 %)", mr: ["Non, identiques depuis 2023", "Non, RRQ inférieur", "Oui depuis 2019 uniquement"], src: "Retraite Québec / ARC 2024" },
  { id:153, pays:'qc', q: "Quel est le taux RQAP salarié en 2024 ?",
    rep: "0,494 %",        mr: ["0,692 %", "0,500 %", "0,400 %"],                       src: "RQAP 2024" },
  { id:154, pays:'qc', q: "Quel est le taux RQAP employeur en 2024 ?",
    rep: "0,692 %",        mr: ["0,494 %", "0,500 %", "1,000 %"],                       src: "RQAP 2024" },
  { id:155, pays:'qc', q: "Quel est le plafond de la rémunération assurable RQAP 2024 ?",
    rep: "94 000 CAD",     mr: ["68 500 CAD", "63 200 CAD", "78 000 CAD"],               src: "RQAP 2024" },
  { id:156, pays:'qc', q: "Quel est le taux AE salarié réduit au Québec en 2024 ?",
    rep: "1,31 %",         mr: ["1,66 %", "1,20 %", "1,45 %"],                          src: "ARC T4001 2024 — taux Québec" },
  { id:157, pays:'qc', q: "Pourquoi le taux AE est-il réduit au Québec ?",
    rep: "Car le RQAP couvre les prestations parentales", mr: ["Car le RRQ est plus élevé", "Car le Québec finance son propre chômage", "Car le MAGA est plus bas au QC"], src: "LAE, art. 69" },
  { id:158, pays:'qc', q: "Durée maximale du congé maternité dans le régime de base RQAP ?",
    rep: "18 semaines",    mr: ["12 semaines", "15 semaines", "26 semaines"],            src: "RQAP — régime de base" },
  { id:159, pays:'qc', q: "Durée maximale du congé parental (régime de base RQAP) ?",
    rep: "40 semaines",    mr: ["25 semaines", "52 semaines", "35 semaines"],            src: "RQAP — régime de base" },
  { id:160, pays:'qc', q: "Durée du congé paternité dans le RQAP ?",
    rep: "5 semaines",     mr: ["2 semaines", "3 semaines", "10 semaines"],              src: "RQAP — congé paternité" },
  { id:161, pays:'qc', q: "Quel est le 1er taux du barème de l'impôt provincial québécois ?",
    rep: "14 %",           mr: ["15 %", "16 %", "12 %"],                                src: "LIQ (Revenu Québec) 2024" },
  { id:162, pays:'qc', q: "Quel est le taux marginal supérieur de l'impôt provincial QC ?",
    rep: "25,75 %",        mr: ["26 %", "24 %", "29 %"],                                src: "LIQ 2024" },
  { id:163, pays:'qc', q: "Quel est le montant personnel de base (MPB) provincial QC 2024 ?",
    rep: "17 183 CAD",     mr: ["15 705 CAD", "16 000 CAD", "18 500 CAD"],              src: "Revenu Québec — TP-1015.3 2024" },
  { id:164, pays:'qc', q: "Quel organisme perçoit l'impôt provincial au Québec ?",
    rep: "Revenu Québec",  mr: ["ARC (Agence du revenu du Canada)", "EDSC", "Retraite Québec"], src: "Loi sur l'administration fiscale (Québec)" },
  { id:165, pays:'qc', q: "Quel organisme gère le RQAP ?",
    rep: "Conseil de gestion de l'assurance parentale", mr: ["ARC", "Retraite Québec", "CNESST"], src: "Loi sur l'assurance parentale (Québec)" },
  { id:166, pays:'qc', q: "Le FSS (Fonds des services de santé QC) est-il à la charge de qui ?",
    rep: "Employeur uniquement", mr: ["Salarié uniquement", "Partagé 50/50", "État fédéral"], src: "Loi sur la Régie de l'assurance maladie du Québec" },
  { id:167, pays:'qc', q: "Quel est le taux de contribution CNT (normes du travail) employeur ?",
    rep: "0,06 %",         mr: ["0,06 % partagé", "0,50 %", "0,10 %"],                 src: "Loi sur les normes du travail (CNESST) 2024" },
  { id:168, pays:'qc', q: "Quel formulaire l'employé remplit-il pour ses retenues à la source provinciales QC ?",
    rep: "TP-1015.3",      mr: ["TD1", "T4001", "TP-1"],                                src: "Revenu Québec" },
  { id:169, pays:'qc', q: "Comment s'appelle le relevé annuel de paie provincial QC ?",
    rep: "Relevé 1 (R-1)", mr: ["T4", "Feuillet A", "TP-1"],                            src: "Revenu Québec" },
  { id:170, pays:'qc', q: "Que finance la CNESST au Québec ?",
    rep: "Accidents du travail et maladies professionnelles", mr: ["Le chômage", "Les retraites", "L'assurance maladie"], src: "LATMP (Québec)" },
  { id:171, pays:'qc', q: "Quel est le taux RRQ2 salarié dès 2024 ?",
    rep: "4 %",            mr: ["5,95 %", "6,40 %", "2 %"],                             src: "Retraite Québec — RRQ2 2024" },
  { id:172, pays:'qc', q: "Sur quelle assiette se calcule le RRQ2 ?",
    rep: "Gains entre le MGA et le MGAP2", mr: ["Totalité du salaire", "Gains au-delà de MGAP2", "Gains jusqu'au MGA"], src: "Retraite Québec — RRQ2" },
  { id:173, pays:'qc', q: "Le Québec gère-t-il son propre régime de retraite public ?",
    rep: "Oui, via Retraite Québec (RRQ)", mr: ["Non, géré par EDSC", "Non, géré par ARC", "Non, géré par la CNESST"], src: "Loi sur le RRQ (Québec)" },
  { id:174, pays:'qc', q: "Quel est le taux AE employeur réduit au Québec en 2024 ?",
    rep: "1,834 %",        mr: ["2,324 %", "1,31 %", "2,00 %"],                         src: "ARC T4001 2024 (1,31×1,4)" },
  { id:175, pays:'qc', q: "Taux de remplacement dans le régime particulier RQAP (vs 70 % régime de base) ?",
    rep: "75 %",           mr: ["70 %", "80 %", "90 %"],                                src: "RQAP — régime particulier" },
  { id:176, pays:'qc', q: "Durée du congé parental dans le régime particulier RQAP ?",
    rep: "25 semaines à 75 %", mr: ["40 semaines à 70 %", "18 semaines à 80 %", "30 semaines à 75 %"], src: "RQAP — régime particulier" },
  { id:177, pays:'qc', q: "Le FSS QC varie-t-il selon la masse salariale totale de l'employeur ?",
    rep: "Oui, de 1,65 % à 4,26 %", mr: ["Non, fixe à 2,05 %", "Non, fixe à 1,65 %", "Oui, de 0,06 % à 2,05 %"], src: "Loi RAMQ — FSS QC" },
  { id:178, pays:'qc', q: "La contribution CNT est-elle plafonnée par salarié ?",
    rep: "Oui, jusqu'au plafond RQAP (94 000 CAD)", mr: ["Non, sans plafond", "Oui, jusqu'au MGA (68 500 CAD)", "Oui, plafonnée à 63 200 CAD"], src: "CNESST 2024" },
  { id:179, pays:'qc', q: "Quel est le 2ème taux du barème provincial QC (de ~51 780 à ~103 545 CAD) ?",
    rep: "19 %",           mr: ["20 %", "24 %", "17 %"],                                src: "LIQ 2024" },
  { id:180, pays:'qc', q: "Le RQAP couvre-t-il aussi les travailleurs autonomes ?",
    rep: "Oui, à un taux différent", mr: ["Non, uniquement les salariés", "Non, uniquement les employeurs", "Oui, au même taux que les salariés"], src: "Loi sur l'assurance parentale (Québec)" },

  // ── Fonction Publique Territoriale (FPT) ─────────────────────────────────
  { id:181, pays:'fpt', q: "Quel est le taux CNRACL salarié applicable depuis 2020 ?",
    rep: "11,10 %",        mr: ["10,56 %", "11,40 %", "10,83 %"],                       src: "Décret n°2010-1749 modifié (décret n°2014-1531)" },
  { id:182, pays:'fpt', q: "Quel était le taux CNRACL employeur (collectivité) de 2017 à 2023 ?",
    rep: "30,65 %",        mr: ["28,12 %", "32,00 %", "26,50 %"],                       src: "Décret n°2014-1531 ; relevé à 31,65 % en 2024 (décret n°2024-49)" },
  { id:183, pays:'fpt', q: "Les fonctionnaires FPT titulaires cotisent-ils à l'assurance chômage ?",
    rep: "Non",            mr: ["Oui, au même taux que le privé", "Oui, à taux réduit 0,50 %", "Non, mais ils cotisent au FNPE"], src: "Statut FPT — L. 84-53" },
  { id:184, pays:'fpt', q: "La réduction Fillon s'applique-t-elle aux employeurs publics FPT ?",
    rep: "Non",            mr: ["Oui, au même niveau que le privé", "Oui, uniquement pour les contractuels", "Non, mais un abattement spécifique existe"], src: "CSS, art. L241-13 — inapplicable au secteur public" },
  { id:185, pays:'fpt', q: "Quel régime de retraite remplace l'AGIRC-ARRCO pour les agents FPT titulaires ?",
    rep: "CNRACL",         mr: ["IRCANTEC", "AGIRC-ARRCO aussi", "Régime général SS"],   src: "Décret n°2003-1306" },
  { id:186, pays:'fpt', q: "L'IRCANTEC concerne-t-il les agents titulaires de la FPT ?",
    rep: "Non, il couvre les contractuels et non-titulaires", mr: ["Oui, tous les agents FPT", "Non, personne en FPT", "Oui, uniquement catégorie A"], src: "Décret n°70-1277" },
  { id:187, pays:'fpt', q: "Quel était le taux CNRACL salarié en 2017 ?",
    rep: "10,29 %",        mr: ["11,10 %", "10,56 %", "9,82 %"],                        src: "Décret n°2014-1531" },
  { id:188, pays:'fpt', q: "Quel était le taux CNRACL salarié en 2018 ?",
    rep: "10,56 %",        mr: ["10,29 %", "10,83 %", "11,10 %"],                       src: "Décret n°2014-1531" },
  { id:189, pays:'fpt', q: "Quel était le taux CNRACL salarié en 2019 ?",
    rep: "10,83 %",        mr: ["10,56 %", "11,10 %", "10,29 %"],                       src: "Décret n°2014-1531" },
  { id:190, pays:'fpt', q: "Quel décret a fixé la hausse de la retenue CNRACL décidée par la réforme des retraites de 2010 ?",
    rep: "Décret n°2010-1749", mr: ["Décret n°2025-86", "Décret n°2003-1306", "Décret n°91-613"], src: "Décret n°2010-1749 du 30/12/2010 (loi n°2010-1330)" },
  { id:191, pays:'fpt', q: "La CSG/CRDS est-elle prélevée sur les agents FPT ?",
    rep: "Oui, aux mêmes taux qu'en secteur privé", mr: ["Non, exonération pour les fonctionnaires", "Oui, mais à taux réduit 6 %", "Non, remplacée par une contribution spécifique"], src: "CSS, art. L136-1 — applicable à la FP" },
  { id:192, pays:'fpt', q: "Les allocations familiales patronales sont-elles dues en FPT ?",
    rep: "Oui, aux mêmes taux",  mr: ["Non, prises en charge par la CAF", "Oui, à taux réduit", "Non, régime spécial"], src: "CSS, art. L241-6 — applicable" },
  { id:193, pays:'fpt', q: "Le taux CNRACL patronal représente combien de fois le taux salarié ?",
    rep: "Presque 3 fois (30,65 % vs 11,10 % de 2020 à 2023)", mr: ["Identique au taux salarié", "2 fois le taux salarié", "La moitié du taux salarié"], src: "Décret n°2014-1531" },
  { id:194, pays:'fpt', q: "Le plan de convergence CNRACL visait le rapprochement vers quel régime ?",
    rep: "Le régime général des salariés du privé", mr: ["Le régime des fonctionnaires d'État", "L'AGIRC-ARRCO", "Le régime agricole MSA"], src: "Loi n°2010-1330 du 9/11/2010 ; décret n°2010-1749" },
  { id:195, pays:'fpt', q: "Le taux AT/MP suit-il les mêmes règles en FPT qu'en secteur privé ?",
    rep: "Oui, variable selon le risque", mr: ["Non, taux fixe à 0,70 %", "Non, l'État assume directement", "Oui, mais plafonné à 1 %"], src: "CSS, art. L242-5 — applicable FP" },
  { id:196, pays:'fpt', q: "Le FNAL est-il dû par les employeurs territoriaux ?",
    rep: "Oui", mr: ["Non, exonération totale", "Oui, uniquement le taux 0,10 %", "Non, remplacé par une taxe spécifique"], src: "CCH, art. L813-5" },
  { id:197, pays:'fpt', q: "L'assiette de la CNRACL est-elle plafonnée ?",
    rep: "Non, traitement brut total sans plafond", mr: ["Oui, plafonnée au PMSS", "Oui, plafonnée à 4 × PMSS", "Oui, plafonnée au SMIC × 3,5"], src: "Décret n°2003-1306" },
  { id:198, pays:'fpt', q: "Les agents contractuels en FPT cotisent-ils à la CNRACL ?",
    rep: "Non, ils relèvent de l'IRCANTEC", mr: ["Oui, comme les titulaires", "Oui, à taux réduit", "Non, ils relèvent du régime général"], src: "Décret n°70-1277 — IRCANTEC" },
  { id:199, pays:'fpt', q: "Quel était le taux total CNRACL (sal + pat) de 2020 à 2023 ?",
    rep: "41,75 %",        mr: ["33,00 %", "38,00 %", "44,00 %"],                       src: "Décret n°2014-1531 (11,10 + 30,65)" },
  { id:200, pays:'fpt', q: "La CNRACL a-t-elle été créée avant ou après le régime général ?",
    rep: "Avant — elle date de 1947", mr: ["Après, créée en 1975", "Après, créée en 1955", "En même temps, 1945"], src: "Ordonnance n°45-993 / Loi n°47-1465" },
  { id:201, pays:'fpt', q: "Le taux CNRACL patronal a-t-il bougé pendant la hausse de la retenue salariale (2011-2020) ?",
    rep: "Oui, de 27,30 % (2012) à 30,65 % (2017)", mr: ["Non, maintenu à 30,65 % tout au long", "Oui, il a baissé progressivement", "Non, il est resté à 27,30 %"], src: "Décrets n°2012-1525, 2013-1290 et 2014-1531" },
  { id:202, pays:'fpt', q: "À quel taux la retenue salariale CNRACL est-elle arrivée en 2020, au terme de sa hausse ?",
    rep: "11,10 %",        mr: ["12,00 %", "10,00 %", "11,30 %"],                       src: "Décret n°2010-1749 modifié (décret n°2014-1531)" },
  { id:203, pays:'fpt', q: "La CNRACL couvre-t-elle aussi l'invalidité des agents FPT ?",
    rep: "Oui, retraite, invalidité et réversion", mr: ["Non, géré par la SS", "Non, par la MGEN", "Oui mais uniquement la retraite"], src: "Décret n°2003-1306" },
  { id:204, pays:'fpt', q: "La CNRACL est gérée par quelle institution nationale ?",
    rep: "Caisse des Dépôts et Consignations", mr: ["CNAM", "AGIRC-ARRCO", "Caisse nationale d'assurance retraite"], src: "Art. L222-1 CSS / CDC" },
  { id:205, pays:'fpt', q: "Le régime local Alsace-Moselle s'applique-t-il aux agents FPT de ces départements ?",
    rep: "Oui, comme pour le secteur privé", mr: ["Non, les fonctionnaires en sont exonérés", "Non, uniquement pour les contractuels", "Oui mais à taux réduit 0,65 %"], src: "Droit local Alsace-Moselle — applicable à la FP" },
  { id:206, pays:'fpt', q: "Quel était le taux salarié CNRACL au 1er janvier 2012 ?",
    rep: "8,39 %",         mr: ["9,00 %", "10,00 %", "7,85 %"],                         src: "Décret n°2010-1749 du 30/12/2010" },
  { id:207, pays:'fpt', q: "Le PAS (prélèvement à la source) s'applique-t-il aux agents FPT ?",
    rep: "Oui, depuis 2019 comme pour tous les salariés", mr: ["Non, les fonctionnaires déclarent séparément", "Non, impôt prélevé trimestriellement", "Oui, depuis 2024 uniquement"], src: "CGI, art. 204 A — applicable" },
  { id:208, pays:'fpt', q: "En FPT, quel est le traitement de référence pour le calcul de la CNRACL ?",
    rep: "Traitement indiciaire brut (hors primes et indemnités)", mr: ["Traitement brut total primes incluses", "Traitement net imposable", "Traitement indiciaire + NBI"], src: "Décret n°2003-1306 — assiette CNRACL" },
  { id:209, pays:'fpt', q: "La cotisation maladie employeur en FPT est-elle identique au secteur privé ?",
    rep: "Oui, même taux de base (7 %)", mr: ["Non, exonération totale en FPT", "Non, taux réduit à 5 %", "Oui, mais uniquement pour les collectivités > 50 agents"], src: "CSS, art. L241-2 — applicable" },
  { id:210, pays:'fpt', q: "La part déductible de la CSG est-elle identique pour les agents FPT et les salariés du privé ?",
    rep: "Oui, 6,8 % déductibles sur les 9,2 % totaux", mr: ["Non, 7,5 % déductibles pour les fonctionnaires", "Non, la totalité est non-déductible en FP", "Non, taux réduit 5 %"], src: "CGI, art. 154 quinquies — applicable FP" },

  // ── Gestion de la paie ────────────────────────────────────────────────────
  { id:211, pays:'fr', q: "Combien de temps l'employeur est-il tenu de conserver les doubles des bulletins de paie ?",
    rep: "5 ans", mr: ["3 ans", "7 ans", "10 ans"], src: "C. trav., art. L3243-4" },
  { id:212, pays:'fr', q: "Quel est le délai de prescription pour réclamer un rappel de salaire ?",
    rep: "3 ans", mr: ["1 an", "2 ans", "5 ans"], src: "C. trav., art. L3245-1" },
  { id:213, pays:'fr', q: "Dans quel délai maximum avant l'embauche la DPAE peut-elle être transmise à l'URSSAF ?",
    rep: "8 jours", mr: ["24 heures", "15 jours", "48 heures"], src: "Code du travail, art. R1221-5" },
  { id:214, pays:'fr', q: "Quel est le délai de carence légal de la Sécurité sociale avant versement des indemnités journalières maladie ?",
    rep: "3 jours", mr: ["1 jour", "5 jours", "7 jours"], src: "CSS, art. L323-1" },

  // ── France — histoire de la paie et des cotisations ────────────────────────
  //    30 questions : congés payés, temps de travail, salaire minimum,
  //    bulletin, Sécurité sociale, cotisations, retraites.

  // ─ Congés payés & temps de travail ─
  { id:215, pays:'frh', q: "Quel chef du gouvernement du Front populaire fait voter les premiers congés payés en 1936 ?",
    rep: "Léon Blum", mr: ["Édouard Daladier", "Pierre Laval", "Raymond Poincaré"], src: "Loi du 20 juin 1936" },
  { id:216, pays:'frh', q: "Combien de semaines de congés payés la loi de 1936 accorde-t-elle ?",
    rep: "2 semaines", mr: ["1 semaine", "3 semaines", "4 semaines"], src: "Loi du 20 juin 1936" },
  { id:217, pays:'frh', q: "En quelle année la troisième semaine de congés payés est-elle généralisée ?",
    rep: "1956", mr: ["1948", "1962", "1969"], src: "Loi du 27 mars 1956" },
  { id:218, pays:'frh', q: "En quelle année la quatrième semaine de congés payés est-elle généralisée ?",
    rep: "1969", mr: ["1956", "1973", "1982"], src: "Loi du 16 mai 1969" },
  { id:219, pays:'frh', q: "Sous quel Premier ministre est instaurée la cinquième semaine de congés payés en 1982 ?",
    rep: "Pierre Mauroy", mr: ["Raymond Barre", "Jacques Chirac", "Laurent Fabius"], src: "Ordonnance du 16 janvier 1982" },
  { id:220, pays:'frh', q: "En quelle année la semaine de 40 heures est-elle instaurée ?",
    rep: "1936", mr: ["1919", "1946", "1968"], src: "Loi du 21 juin 1936" },
  { id:221, pays:'frh', q: "Quelle ministre porte les lois sur les 35 heures (1998-2000) ?",
    rep: "Martine Aubry", mr: ["Élisabeth Guigou", "Ségolène Royal", "Nicole Notat"], src: "Lois Aubry I et II" },

  // ─ Salaire minimum & bulletin de paie ─
  { id:222, pays:'frh', q: "En quelle année le SMIG (salaire minimum interprofessionnel garanti) est-il créé ?",
    rep: "1950", mr: ["1936", "1945", "1958"], src: "Loi du 11 février 1950" },
  { id:223, pays:'frh', q: "En quelle année le SMIC remplace-t-il le SMIG ?",
    rep: "1970", mr: ["1968", "1975", "1981"], src: "Loi du 2 janvier 1970" },
  { id:224, pays:'frh', q: "De combien les accords de Grenelle (mai 1968) augmentent-ils le SMIG ?",
    rep: "+35 %", mr: ["+10 %", "+20 %", "+50 %"], src: "Accords de Grenelle, mai 1968" },
  { id:225, pays:'frh', q: "Depuis quelle année la remise d'un bulletin de paie au salarié est-elle obligatoire ?",
    rep: "1931", mr: ["1910", "1945", "1958"], src: "Loi du 4 mars 1931" },
  { id:226, pays:'frh', q: "En quelle année la mensualisation du salaire est-elle généralisée par la loi ?",
    rep: "1978", mr: ["1968", "1973", "1982"], src: "Loi du 19 janvier 1978" },
  { id:227, pays:'frh', q: "En quelle année le prélèvement à la source de l'impôt sur le revenu entre-t-il en vigueur ?",
    rep: "2019", mr: ["2017", "2018", "2020"], src: "Loi de finances 2017, en vigueur au 01/01/2019" },

  // ─ Sécurité sociale & cotisations ─
  { id:228, pays:'frh', q: "Quel ministre communiste du Travail est le père de la Sécurité sociale en 1945 ?",
    rep: "Ambroise Croizat", mr: ["Maurice Thorez", "Benoît Frachon", "Jacques Duclos"], src: "Ordonnances des 4 et 19 octobre 1945" },
  { id:229, pays:'frh', q: "En quelle année la loi sur l'indemnisation des accidents du travail (ancêtre de la cotisation AT/MP) est-elle votée ?",
    rep: "1898", mr: ["1884", "1910", "1928"], src: "Loi du 9 avril 1898" },
  { id:230, pays:'frh', q: "Quelles lois créent les assurances sociales (maladie, maternité, vieillesse) avant la Sécurité sociale ?",
    rep: "Les lois de 1928 et 1930", mr: ["Les lois de 1900 et 1902", "Les lois de 1919 et 1920", "Les lois de 1936 et 1937"], src: "Lois du 5 avril 1928 et du 30 avril 1930" },
  { id:231, pays:'frh', q: "En quelle année les allocations familiales sont-elles généralisées à tous les salariés ?",
    rep: "1932", mr: ["1913", "1928", "1945"], src: "Loi Landry du 11 mars 1932" },
  { id:232, pays:'frh', q: "Quel Premier ministre crée la CSG en 1991 ?",
    rep: "Michel Rocard", mr: ["Pierre Bérégovoy", "Édith Cresson", "Lionel Jospin"], src: "Loi de finances du 29 décembre 1990" },
  { id:233, pays:'frh', q: "Quel était le taux de la CSG à sa création en 1991 ?",
    rep: "1,1 %", mr: ["0,5 %", "2,4 %", "3,4 %"], src: "Loi de finances du 29 décembre 1990" },
  { id:234, pays:'frh', q: "Quel Premier ministre crée la CRDS en 1996 ?",
    rep: "Alain Juppé", mr: ["Édouard Balladur", "Lionel Jospin", "Michel Rocard"], src: "Ordonnance du 24 janvier 1996" },
  { id:235, pays:'frh', q: "Quelle cotisation salariale est supprimée en 2018, compensée par une hausse de la CSG ?",
    rep: "La cotisation chômage (2,40 %)", mr: ["La cotisation vieillesse plafonnée", "La cotisation retraite complémentaire", "La cotisation APEC"], src: "LFSS 2018" },
  { id:236, pays:'frh', q: "Quel Premier ministre instaure la journée de solidarité (lundi de Pentecôte travaillé) en 2004 ?",
    rep: "Jean-Pierre Raffarin", mr: ["Dominique de Villepin", "François Fillon", "Lionel Jospin"], src: "Loi du 30 juin 2004" },
  { id:237, pays:'frh', q: "En quelle année la réduction générale de cotisations patronales dite « Fillon » est-elle créée ?",
    rep: "2003", mr: ["1995", "2007", "2010"], src: "Loi Fillon du 17 janvier 2003" },

  // ─ Retraites ─
  { id:238, pays:'frh', q: "En quelle année la première retraite obligatoire (retraites ouvrières et paysannes) est-elle créée ?",
    rep: "1910", mr: ["1898", "1930", "1945"], src: "Loi du 5 avril 1910" },
  { id:239, pays:'frh', q: "Quel régime généralise la retraite par répartition en 1941 ?",
    rep: "Le régime de Vichy", mr: ["Le Front populaire", "Le GPRF", "La IIIe République"], src: "Loi du 14 mars 1941 (AVTS)" },
  { id:240, pays:'frh', q: "En quelle année l'AGIRC (retraite complémentaire des cadres) est-elle créée ?",
    rep: "1947", mr: ["1945", "1958", "1961"], src: "Convention collective nationale du 14 mars 1947" },
  { id:241, pays:'frh', q: "Quel président instaure la retraite à 60 ans en 1982 ?",
    rep: "François Mitterrand", mr: ["Valéry Giscard d'Estaing", "Georges Pompidou", "Charles de Gaulle"], src: "Ordonnance du 26 mars 1982" },
  { id:242, pays:'frh', q: "Quelle réforme de 1993 fait passer le calcul de la retraite des 10 aux 25 meilleures années ?",
    rep: "La réforme Balladur", mr: ["La réforme Juppé", "La réforme Fillon", "La réforme Touraine"], src: "Loi du 22 juillet 1993" },
  { id:243, pays:'frh', q: "Quel ministre du Travail porte la réforme repoussant l'âge de la retraite de 60 à 62 ans en 2010 ?",
    rep: "Éric Woerth", mr: ["Xavier Bertrand", "Jean-Louis Borloo", "François Fillon"], src: "Loi du 9 novembre 2010" },
  { id:244, pays:'frh', q: "Quelle Première ministre fait adopter par 49.3 le report de l'âge de la retraite à 64 ans en 2023 ?",
    rep: "Élisabeth Borne", mr: ["Édith Cresson", "Ségolène Royal", "Aurélie Filippetti"], src: "Loi du 14 avril 2023" },
];

const QZ_SESSION_KEY = 'xenna-qz-pending';
const QZ_START_LABELS = {
  fr: 'Démarrer', fpt: 'Démarrer', ch: 'Starten',
  lu: 'Ufänken',  it: 'Inizia',    ca: 'Start', qc: 'Commencer',
  frh: 'Démarrer',
};

let _qzPays       = 'fr';
let _qzPlaying    = false;
let _qzCurrent    = null;
let _qzTimer      = null;
let _qzStart      = 0;
let _qzOk         = 0;
let _qzTotal      = 0;
let _qzLastId     = -1;
let _qzAnswered   = false;
let _qzFiftyTimer = null;
let _qzFiftyReady = false;
let _qzFiftyUsed  = false;
let _qzFiftyCount = 0;

function _qzNorm(s) {
  return String(s).toLowerCase()
    .replace(/\s+/g, '').replace(/,/g, '.').replace(/[€%°~]/g, '').trim();
}
function _qzMatch(correct, input) {
  if (!input.trim()) return false;
  const nc = _qzNorm(correct), nu = _qzNorm(input);
  if (nc === nu) return true;
  const fc = parseFloat(nc), fu = parseFloat(nu);
  return !isNaN(fc) && !isNaN(fu) && Math.abs(fc - fu) < 0.001;
}
function _qzShuffle(arr) {
  const a = [...arr];
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [a[i], a[j]] = [a[j], a[i]];
  }
  return a;
}
function _qzFmt(ms) {
  return (ms / 1000).toFixed(1) + 's';
}

function _qzStopTimer() {
  if (_qzTimer) { clearInterval(_qzTimer); _qzTimer = null; }
  return Date.now() - _qzStart;
}

function _qzLoadQuestion(q) {
  sessionStorage.setItem(QZ_SESSION_KEY, JSON.stringify({ pays: q.pays, id: q.id }));
  _qzCurrent  = q;
  _qzAnswered = false;

  document.getElementById('qz-num').textContent    = 'Q.' + String(q.id).padStart(2, '0');
  document.getElementById('qz-q').textContent      = q.q;
  document.getElementById('qz-clock').textContent  = '0.0s';
  document.getElementById('qz-input').value        = '';
  document.getElementById('qz-input').disabled     = false;
  document.getElementById('qz-result').style.display = 'none';
  document.getElementById('qz-saisie').style.opacity = '1';
  const cb = document.getElementById('qz-carre-cb');
  cb.checked = false;
  document.getElementById('qz-carre').style.display  = 'none';
  document.getElementById('qz-carre').style.opacity  = '1';
  document.getElementById('qz-fifty').style.display  = 'none';

  // 50/50 : reset + timer 8s
  if (_qzFiftyTimer) clearTimeout(_qzFiftyTimer);
  _qzFiftyReady = false;
  _qzFiftyUsed  = false;
  _qzFiftyTimer = setTimeout(() => {
    _qzFiftyReady = true;
    if (!_qzAnswered && !_qzFiftyUsed &&
        document.getElementById('qz-carre').style.display !== 'none') {
      document.getElementById('qz-fifty').style.display = 'inline-flex';
    }
  }, 15000);

  // Carré : 4 choix mélangés
  const choices = _qzShuffle([q.rep, ...q.mr]);
  const zone = document.getElementById('qz-choix');
  zone.innerHTML = '';
  choices.forEach(c => {
    const btn = document.createElement('button');
    btn.className = 'qz-choice';
    btn.textContent = c;
    btn.onclick = () => quizzChoix(c);
    zone.appendChild(btn);
  });

  // Timer
  if (_qzTimer) clearInterval(_qzTimer);
  _qzStart = Date.now();
  _qzTimer = setInterval(() => {
    if (!_qzAnswered)
      document.getElementById('qz-clock').textContent = _qzFmt(Date.now() - _qzStart);
  }, 100);

  document.getElementById('qz-input').focus();
}

function _qzShowResult(isCorrect, elapsed, via) {
  _qzAnswered = true;
  sessionStorage.removeItem(QZ_SESSION_KEY);
  document.querySelector('.qz-pays-bar').classList.remove('locked');
  _qzStopTimer();
  _qzTotal++;
  if (isCorrect) _qzOk++;

  if (_qzFiftyTimer) { clearTimeout(_qzFiftyTimer); _qzFiftyTimer = null; }
  document.getElementById('qz-fifty').style.display = 'none';
  const scoreSuffix = _qzFiftyCount > 0 ? ' · ½ ×' + _qzFiftyCount : '';
  document.getElementById('qz-score').textContent = _qzOk + ' / ' + _qzTotal + scoreSuffix;

  const verdict = document.getElementById('qz-verdict');
  verdict.textContent = isCorrect ? '✓ JUSTE' : '✗ FAUX';
  verdict.className   = 'qz-verdict ' + (isCorrect ? 'ok' : 'ko');

  const ansLine = document.getElementById('qz-ans-line');
  if (isCorrect) {
    ansLine.innerHTML = 'Bonne réponse : <strong>' + _qzCurrent.rep + '</strong>';
  } else {
    ansLine.innerHTML = 'Réponse correcte : <strong>' + _qzCurrent.rep + '</strong>';
  }

  const fiftyTag = _qzFiftyUsed ? ' · ½' : '';
  document.getElementById('qz-time-line').textContent = '⏱ ' + _qzFmt(elapsed) + ' (' + via + fiftyTag + ')';
  document.getElementById('qz-src-line').textContent  = _qzCurrent.src;
  document.getElementById('qz-result').style.display  = 'block';

  // Désactive la saisie
  document.getElementById('qz-input').disabled = true;
  document.getElementById('qz-saisie').style.opacity = '0.4';

  // Colore les boutons carré (bonne réponse en vert, le reste grisé)
  document.querySelectorAll('.qz-choice').forEach(btn => {
    btn.disabled = true;
    if (btn.textContent === _qzCurrent.rep) btn.classList.add('qz-correct');
  });
}

function quizzToggleCarre(cb) {
  document.getElementById('qz-carre').style.display = cb.checked ? 'block' : 'none';
  if (cb.checked && _qzFiftyReady && !_qzAnswered && !_qzFiftyUsed)
    document.getElementById('qz-fifty').style.display = 'inline-flex';
}

function quizzFiftyFifty() {
  if (_qzFiftyUsed || _qzAnswered) return;
  _qzFiftyUsed = true;
  _qzFiftyCount++;
  document.getElementById('qz-fifty').style.display = 'none';

  const allBtns  = Array.from(document.querySelectorAll('.qz-choice'));
  const wrongBtns = allBtns.filter(b => b.textContent !== _qzCurrent.rep);
  _qzShuffle(wrongBtns).slice(0, 2).forEach(btn => {
    btn.disabled = true;
    btn.style.opacity = '0.12';
    btn.style.pointerEvents = 'none';
  });

  const s = _qzFiftyCount > 0 ? ' · ½ ×' + _qzFiftyCount : '';
  document.getElementById('qz-score').textContent = _qzOk + ' / ' + _qzTotal + s;
}

function quizzValider() {
  if (_qzAnswered) return;
  const val = document.getElementById('qz-input').value;
  const elapsed = Date.now() - _qzStart;
  const ok = _qzMatch(_qzCurrent.rep, val);
  document.querySelectorAll('.qz-choice').forEach(btn => {
    btn.disabled = true;
    if (btn.textContent === _qzCurrent.rep) btn.classList.add('qz-correct');
  });
  _qzShowResult(ok, elapsed, 'saisie');
}

function quizzChoix(choice) {
  if (_qzAnswered) return;
  const elapsed = Date.now() - _qzStart;
  const ok = (choice === _qzCurrent.rep);
  document.querySelectorAll('.qz-choice').forEach(btn => {
    btn.disabled = true;
    if (btn.textContent === _qzCurrent.rep)      btn.classList.add('qz-correct');
    else if (btn.textContent === choice && !ok)  btn.classList.add('qz-wrong');
  });
  _qzShowResult(ok, elapsed, 'carré');
}

function quizzNext() {
  _qzPlaying = true;
  document.querySelector('.qz-pays-bar').classList.add('locked');

  // Anti-F5 : si une question était en cours, on la recharge
  const raw = sessionStorage.getItem(QZ_SESSION_KEY);
  if (raw) {
    try {
      const { pays, id } = JSON.parse(raw);
      if (pays === _qzPays) {
        const q = QUIZZ_DATA.find(x => x.id === id);
        if (q) { _qzLastId = q.id; _qzLoadQuestion(q); return; }
      }
    } catch (_) {}
    sessionStorage.removeItem(QZ_SESSION_KEY);
  }

  const pool = QUIZZ_DATA.filter(q => q.pays === _qzPays && q.id !== _qzLastId);
  const next = pool[Math.floor(Math.random() * pool.length)];
  _qzLastId = next.id;
  _qzLoadQuestion(next);
}

function quizzStart() {
  document.getElementById('qz-start-wrap').style.display = 'none';
  document.getElementById('qz-play').style.display = 'block';
  quizzNext();
}

function quizzSetPays(p) {
  if (_qzPlaying && !_qzAnswered) return; // question en cours — bloqué
  _qzPays    = p;
  _qzLastId  = -1;
  _qzOk      = 0;
  _qzTotal   = 0;
  _qzPlaying = false;
  sessionStorage.removeItem(QZ_SESSION_KEY);
  document.getElementById('qz-score').textContent = '0 / 0';
  document.querySelectorAll('.qz-pays-btn').forEach(b =>
    b.classList.toggle('on', b.dataset.pays === p));
  document.getElementById('qz-start-btn').textContent = QZ_START_LABELS[p] || 'Démarrer';
  document.getElementById('qz-start-wrap').style.display = 'flex';
  document.getElementById('qz-play').style.display = 'none';
  document.querySelector('.qz-pays-bar').classList.remove('locked');
  if (_qzLbOpen)   quizzChargerLb();
  if (_qzVoteOpen) quizzChargerVotes();
}

function quizzInit() {
  const raw = sessionStorage.getItem(QZ_SESSION_KEY);
  if (raw) {
    try {
      const { pays, id } = JSON.parse(raw);
      const q = QUIZZ_DATA.find(x => x.id === id);
      if (q) {
        _qzPays    = pays;
        _qzLastId  = q.id;
        _qzPlaying = true;
        document.querySelectorAll('.qz-pays-btn').forEach(b =>
          b.classList.toggle('on', b.dataset.pays === pays));
        document.getElementById('qz-start-btn').textContent = QZ_START_LABELS[pays] || 'Démarrer';
        document.getElementById('qz-start-wrap').style.display = 'none';
        document.getElementById('qz-play').style.display = 'block';
        document.querySelector('.qz-pays-bar').classList.add('locked');
        _qzLoadQuestion(q);
        return;
      }
    } catch (_) {}
    sessionStorage.removeItem(QZ_SESSION_KEY);
  }
  document.getElementById('qz-start-btn').textContent = QZ_START_LABELS[_qzPays] || 'Démarrer';
}

// Exposition pour les onclick HTML
window.quizzValider     = quizzValider;
window.quizzChoix       = quizzChoix;
window.quizzNext        = quizzNext;
window.quizzStart       = quizzStart;
window.quizzSetPays     = quizzSetPays;
window.quizzToggleCarre = quizzToggleCarre;
window.quizzFiftyFifty  = quizzFiftyFifty;


// ── Quizz community — Leaderboard & Suggestions ──────────────────────────────

const QZ_PAYS_LABELS = {
  fr:'FRANCE', fpt:'FONCTION PUBLIQUE', ch:'SUISSE',
  lu:'LUXEMBOURG', it:'ITALIE', ca:'CANADA', qc:'QUÉBEC',
  frh:'HISTOIRE DE LA PAIE',
};
let _qzLbOpen = false, _qzSuggOpen = false;

function quizzToggleLb() {
  _qzLbOpen = !_qzLbOpen;
  document.getElementById('qz-lb-panel').classList.toggle('open', _qzLbOpen);
  if (_qzLbOpen) quizzChargerLb();
}

async function quizzChargerLb() {
  document.getElementById('qz-lb-pays-label').textContent =
    QZ_PAYS_LABELS[_qzPays] || _qzPays.toUpperCase();

  const submitWrap = document.getElementById('qz-lb-submit');
  if (_qzTotal >= 5 && _qzPlaying) {
    document.getElementById('qz-lb-score-display').textContent =
      `${_qzOk} / ${_qzTotal} (${Math.round(_qzOk * 100 / _qzTotal)} %)`;
    submitWrap.style.display = 'block';
  } else {
    submitWrap.style.display = 'none';
  }

  const body = document.getElementById('qz-lb-body');
  body.innerHTML = `<div class="qz-lb-empty">chargement…</div>`;
  try {
    const r = await fetch(`/quizz/leaderboard/${encodeURIComponent(_qzPays)}`);
    if (!r.ok) throw new Error(`HTTP ${r.status}`);
    const rows = await r.json();
    body.innerHTML = rows.length
      ? `<table class="qz-lb-table"><thead><tr>
           <th>#</th><th>Pseudo</th><th>Score</th><th>%</th><th>Date</th>
         </tr></thead><tbody>${rows.map(e => `<tr>
           <td>${e.rang}</td><td>${esc(e.pseudo)}</td>
           <td>${e.score} / ${e.total}</td><td>${e.pct} %</td><td>${esc(e.date)}</td>
         </tr>`).join('')}</tbody></table>`
      : `<div class="qz-lb-empty">Aucune entrée pour ce pays.</div>`;
  } catch (e) {
    body.innerHTML = `<div class="qz-lb-empty" style="color:var(--red)">${esc(errToStr(e))}</div>`;
  }
}

async function quizzSoumettrScore() {
  const pseudo = document.getElementById('qz-lb-pseudo').value.trim();
  const msgEl  = document.getElementById('qz-lb-msg');
  msgEl.textContent = ''; msgEl.className = 'qz-lb-msg';
  if (!pseudo) { msgEl.textContent = 'Pseudo requis.'; msgEl.className += ' err'; return; }
  if (_qzTotal < 5) { msgEl.textContent = 'Minimum 5 questions requises.'; msgEl.className += ' err'; return; }
  try {
    const r = await fetch('/quizz/score', {
      method:  'POST',
      headers: { 'Content-Type': 'application/json' },
      body:    JSON.stringify({ pseudo, pays: _qzPays, score: _qzOk, total: _qzTotal }),
    });
    if (!r.ok) throw new Error(await r.text() || `HTTP ${r.status}`);
    msgEl.textContent = '✓ Score soumis !'; msgEl.className += ' ok';
    document.getElementById('qz-lb-submit').style.display = 'none';
    quizzChargerLb();
  } catch (e) { msgEl.textContent = errToStr(e); msgEl.className += ' err'; }
}

function quizzToggleSugg() {
  _qzSuggOpen = !_qzSuggOpen;
  document.getElementById('qz-sugg-panel').classList.toggle('open', _qzSuggOpen);
}

async function quizzEnvoyerSuggestion() {
  const question = document.getElementById('qz-sugg-q').value.trim();
  const msgEl    = document.getElementById('qz-sugg-msg');
  msgEl.textContent = ''; msgEl.className = 'qz-lb-msg';
  if (!question) { msgEl.textContent = 'Question requise.'; msgEl.className += ' err'; return; }

  const alt1 = document.getElementById('qz-sugg-alt1').value.trim();
  const alt2 = document.getElementById('qz-sugg-alt2').value.trim();
  const repsAlt = [alt1, alt2].filter(Boolean).join(' | ') || null;

  const mr1 = document.getElementById('qz-sugg-mr1').value.trim();
  const mr2 = document.getElementById('qz-sugg-mr2').value.trim();
  const mr3 = document.getElementById('qz-sugg-mr3').value.trim();
  const mauvaiseRep = [mr1, mr2, mr3].filter(Boolean).join(' | ') || null;

  try {
    const r = await fetch('/quizz/suggestion', {
      method:  'POST',
      headers: { 'Content-Type': 'application/json' },
      body:    JSON.stringify({
        pays:         _qzPays,
        question,
        reponse:      document.getElementById('qz-sugg-rep').value.trim()    || null,
        repsAlt,
        mauvaiseRep,
        source:       document.getElementById('qz-sugg-src').value.trim()    || null,
        pseudo:       document.getElementById('qz-sugg-pseudo').value.trim() || null,
      }),
    });
    if (!r.ok) throw new Error(await r.text() || `HTTP ${r.status}`);
    msgEl.textContent = '✓ Merci pour votre contribution !'; msgEl.className += ' ok';
    ['qz-sugg-q','qz-sugg-rep','qz-sugg-alt1','qz-sugg-alt2',
     'qz-sugg-mr1','qz-sugg-mr2','qz-sugg-mr3','qz-sugg-src','qz-sugg-pseudo'].forEach(id => {
      document.getElementById(id).value = '';
    });
    if (_qzVoteOpen) quizzChargerVotes();
  } catch (e) { msgEl.textContent = errToStr(e); msgEl.className += ' err'; }
}

// ── Quizz — Vote communautaire ────────────────────────────────────────────────

const QZ_VOTER_KEY  = 'xenna-voter-id';
const QZ_VOTED_KEY  = 'xenna-qz-voted-ids';
let _qzVoteOpen = false;

function _qzGetVoterId() {
  let id = localStorage.getItem(QZ_VOTER_KEY);
  if (!id) {
    try { id = crypto.randomUUID(); } catch (_) {}
    if (!id) id = Math.random().toString(36).slice(2, 10) + Date.now().toString(36);
    localStorage.setItem(QZ_VOTER_KEY, id);
  }
  return id;
}

function _qzVotedIds() {
  try { return new Set(JSON.parse(localStorage.getItem(QZ_VOTED_KEY) || '[]')); }
  catch { return new Set(); }
}

function _qzMarkVoted(id) {
  const ids = _qzVotedIds();
  ids.add(id);
  localStorage.setItem(QZ_VOTED_KEY, JSON.stringify([...ids]));
}

function quizzToggleVote() {
  _qzVoteOpen = !_qzVoteOpen;
  document.getElementById('qz-vote-panel').classList.toggle('open', _qzVoteOpen);
  if (_qzVoteOpen) quizzChargerVotes();
}

async function quizzChargerVotes() {
  document.getElementById('qz-vote-pays-label').textContent =
    QZ_PAYS_LABELS[_qzPays] || _qzPays.toUpperCase();
  const body  = document.getElementById('qz-vote-body');
  const voted = _qzVotedIds();
  body.innerHTML = `<div class="qz-vote-empty">chargement…</div>`;
  try {
    const r = await fetch(`/quizz/suggestions/${encodeURIComponent(_qzPays)}`);
    if (!r.ok) throw new Error(`HTTP ${r.status}`);
    const rows = await r.json();
    if (!rows.length) {
      body.innerHTML = `<div class="qz-vote-empty">Aucune suggestion pour ce pays.</div>`;
      return;
    }
    body.innerHTML = rows.map(s => {
      const hasVoted = voted.has(s.id);
      return `<div class="qz-vote-card">
        <div class="qz-vote-q">${esc(s.question)}</div>
        <div class="qz-vote-right">
          <span class="qz-vote-count">${s.votes} vote${s.votes !== 1 ? 's' : ''}</span>
          <button class="qz-vote-btn${hasVoted ? ' voted' : ''}"
                  ${hasVoted ? 'disabled' : `onclick="quizzVoter(${s.id},this)"`}>
            ${hasVoted ? '✓ voté' : '👍 voter'}
          </button>
        </div>
      </div>`;
    }).join('');
  } catch (e) {
    body.innerHTML = `<div class="qz-vote-empty" style="color:var(--red)">${esc(errToStr(e))}</div>`;
  }
}

async function quizzVoter(id, btn) {
  btn.disabled = true;
  try {
    const r = await fetch(`/quizz/vote/${id}`, {
      method:  'POST',
      headers: { 'Content-Type': 'application/json' },
      body:    JSON.stringify({ voterId: _qzGetVoterId() }),
    });
    if (!r.ok) throw new Error(await r.text() || `HTTP ${r.status}`);
    const votes = await r.json();
    _qzMarkVoted(id);
    btn.textContent = '✓ voté';
    btn.classList.add('voted');
    const countEl = btn.closest('.qz-vote-card')?.querySelector('.qz-vote-count');
    if (countEl) countEl.textContent = `${votes} vote${votes !== 1 ? 's' : ''}`;
  } catch (e) {
    btn.disabled = false;
    btn.textContent = `⚠ ${errToStr(e)}`;
  }
}

window.quizzToggleLb          = quizzToggleLb;
window.quizzSoumettrScore     = quizzSoumettrScore;
window.quizzToggleSugg        = quizzToggleSugg;
window.quizzEnvoyerSuggestion = quizzEnvoyerSuggestion;
window.quizzToggleVote        = quizzToggleVote;
window.quizzVoter             = quizzVoter;


// ── Meliinda ─────────────────────────────────────────────────────────────────
let _mlInited = false;
let _mlReplay = null;

function meliindaInit() {
  if (_mlInited) { mlLoadLibrary(); return; }
  _mlInited = true;

  let mlEvents    = [];
  let mlStartTime = null;
  let mlTimers    = [];

  const editor      = document.getElementById('ml-editor');
  const btnSave     = document.getElementById('ml-btn-save');
  const btnReplay   = document.getElementById('ml-btn-replay');
  const btnNew      = document.getElementById('ml-btn-new');
  const btnStop     = document.getElementById('ml-btn-stop');
  const labelInp    = document.getElementById('ml-label-input');
  const statusEl    = document.getElementById('ml-status');
  const replayWrap  = document.getElementById('ml-replay-wrap');
  const replayStage = document.getElementById('ml-replay-stage');

  // ── Pause avec espace ──────────────────────────────────────────────────────
  // Case cochée : deux espaces rapprochés mettent l'enregistrement en pause (le
  // premier espace est retiré du texte et des frappes), un espace le reprend.
  // Pendant la pause la saisie est bloquée, et l'horloge est décalée à la
  // reprise : le replay enchaîne comme si la pause n'avait pas existé.
  const chkPause   = document.getElementById('ml-pause-espace');
  const editorWrap = document.getElementById('ml-editor-wrap');
  let mlPaused = false, mlPauseStart = 0, mlDernierEspace = null, mlIgnorerKeyupEspace = false;

  function mlPause() {
    mlPaused = true;
    mlPauseStart = performance.now();
    mlIgnorerKeyupEspace = true;
    editorWrap.classList.add('ml-en-pause');
    mlUpdateStats();
  }

  function mlReprendre() {
    if (!mlPaused) return;
    mlPaused = false;
    mlDernierEspace = null;
    mlIgnorerKeyupEspace = true;
    if (mlStartTime !== null) mlStartTime += performance.now() - mlPauseStart;
    editorWrap.classList.remove('ml-en-pause');
  }

  // Retire le dernier espace frappé : ses événements et son caractère.
  function mlRetirerDernierEspace() {
    let i = mlEvents.length - 1;
    while (i >= 0 && !(mlEvents[i].type === 'down' && mlEvents[i].key === ' ')) i--;
    if (i >= 0) mlEvents = mlEvents.slice(0, i);
    const c = editor.selectionStart;
    if (c > 0 && editor.value[c - 1] === ' ') editor.setRangeText('', c - 1, c, 'end');
  }

  chkPause.addEventListener('change', () => {
    if (!chkPause.checked) mlReprendre();
    editor.focus();
  });

  // Pendant la pause, rien n'entre dans la zone (collage, glisser-déposer, IME…).
  editor.addEventListener('beforeinput', e => { if (mlPaused) e.preventDefault(); });

  // ── Capture ────────────────────────────────────────────────────────────────
  editor.addEventListener('keydown', e => {
    if (mlPaused) {
      e.preventDefault();
      if (e.key === ' ' && !e.repeat) mlReprendre();
      return;
    }
    if (chkPause.checked && e.key === ' ' && !e.repeat) {
      const now = performance.now();
      const derniere = mlEvents.filter(ev => ev.type === 'down').at(-1);
      if (mlDernierEspace !== null && now - mlDernierEspace <= ML_DOUBLE_ESPACE_MS
          && derniere && derniere.key === ' ') {
        e.preventDefault();
        mlRetirerDernierEspace();
        mlDernierEspace = null;
        mlPause();
        return;
      }
      mlDernierEspace = now;
    } else if (e.key !== ' ') {
      mlDernierEspace = null;
    }
    if (mlStartTime === null) mlStartTime = performance.now();
    mlEvents.push({ key: e.key, t: performance.now() - mlStartTime, type: 'down' });
    mlUpdateStats();
    btnSave.disabled = btnReplay.disabled = false;
  });

  editor.addEventListener('keyup', e => {
    // Le relâchement de l'espace qui met en pause ou reprend n'est pas une frappe.
    if (e.key === ' ' && mlIgnorerKeyupEspace) { mlIgnorerKeyupEspace = false; return; }
    if (mlStartTime === null || mlPaused) return;
    mlEvents.push({ key: e.key, t: performance.now() - mlStartTime, type: 'up' });
  });

  function mlUpdateStats() {
    const downs = mlEvents.filter(e => e.type === 'down');
    const backs = downs.filter(e => e.key === 'Backspace').length;
    const maintenant = mlPaused ? mlPauseStart : performance.now();
    const dur   = mlStartTime ? ((maintenant - mlStartTime) / 1000).toFixed(1) : 0;
    let pauses  = 0, prev = null;
    for (const e of downs) { if (prev !== null && (e.t - prev) > 1000) pauses++; prev = e.t; }
    document.getElementById('ml-stat-keys').textContent   = downs.length;
    document.getElementById('ml-stat-back').textContent   = backs;
    document.getElementById('ml-stat-dur').textContent    = dur + 's';
    document.getElementById('ml-stat-pauses').textContent = pauses;
  }

  // ── Sauvegarde ────────────────────────────────────────────────────────────
  btnSave.addEventListener('click', async () => {
    mlSetStatus('Sauvegarde en cours…', '');
    try {
      const res = await fetch('/api/meliinda/record', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ label: labelInp.value || null, events: mlEvents }),
      });
      if (!res.ok) throw new Error(await res.text());
      const { id } = await res.json();
      mlSetStatus(`Sauvegardé · id : ${id}`, 'ok');
      mlLoadLibrary();
    } catch (err) { mlSetStatus(`Erreur : ${err.message}`, 'err'); }
  });

  // ── Nouvelle session ───────────────────────────────────────────────────────
  btnNew.addEventListener('click', () => {
    mlStopReplay();
    mlReprendre();
    mlEvents = []; mlStartTime = null; mlDernierEspace = null; mlIgnorerKeyupEspace = false;
    editor.value = ''; labelInp.value = '';
    btnSave.disabled = btnReplay.disabled = true;
    mlUpdateStats();
    mlSetStatus('', '');
    editor.focus();
  });

  // ── Replay ────────────────────────────────────────────────────────────────
  _mlReplay = mlStartReplay;
  document.getElementById('ml-btn-replay').addEventListener('click', () => mlStartReplay(mlEvents));
  btnStop.addEventListener('click', mlStopReplay);

  function mlBuildStates(evts) {
    const downs = evts.filter(e => e.type === 'down');
    let buffer = [], states = [];
    for (const ev of downs) {
      if (ev.key === 'Backspace') {
        for (let i = buffer.length - 1; i >= 0; i--) {
          // On horodate l'effacement : le caractère barré disparaîtra 3 s plus tard.
          if (!buffer[i].deleted) { buffer[i].deleted = true; buffer[i].deletedAt = ev.t; break; }
        }
      } else if (ev.key.length === 1 || ev.key === 'Enter') {
        buffer.push({ char: ev.key === 'Enter' ? '\n' : ev.key, deleted: false });
      }
      states.push({ t: ev.t, snapshot: buffer.map(c => ({ ...c })) });
    }
    return states;
  }

  // ── Vitesse de lecture ────────────────────────────────────────────────────
  // On lit plus vite qu'on ne tape : le replay se joue de ×1 à ×4. Le planning
  // reste exprimé en temps d'enregistrement ; changer de vitesse en cours de
  // lecture reprogramme la suite depuis l'instant atteint, sans repartir à zéro.
  const vitesseInp = document.getElementById('ml-vitesse');
  const vitesseVal = document.getElementById('ml-vitesse-val');
  let mlVitesse = 1;
  let mlPlanning = [];          // [{ t, base }] trié, en temps d'enregistrement
  let mlLectureT0 = 0;          // position (temps d'enregistrement) à la dernière (re)programmation
  let mlLectureReel0 = 0;       // horloge réelle à ce moment-là

  function mlPositionLecture() {
    return mlLectureT0 + (performance.now() - mlLectureReel0) * mlVitesse;
  }

  function mlProgrammer(depuis) {
    mlTimers.forEach(clearTimeout); mlTimers = [];
    mlLectureT0 = depuis;
    mlLectureReel0 = performance.now();
    for (const { t, base } of mlPlanning) {
      if (t < depuis) continue;
      mlTimers.push(setTimeout(() => mlRenderSnapshot(base, replayStage, t), (t - depuis) / mlVitesse));
    }
  }

  vitesseInp.addEventListener('input', () => {
    const enCours = mlTimers.length > 0;
    const position = enCours ? mlPositionLecture() : 0;
    mlVitesse = parseFloat(vitesseInp.value) || 1;
    vitesseVal.textContent = '×' + String(mlVitesse).replace('.', ',');
    if (enCours) mlProgrammer(position);
  });

  function mlStartReplay(evts) {
    mlStopReplay();
    replayWrap.style.display = 'block';
    replayStage.innerHTML = '<span class="ml-cursor"></span>';
    const states = mlBuildStates(evts);
    // Instants de rendu = chaque frappe + chaque échéance de disparition d'un ghost
    // (effacement + ML_GHOST_MS). Ce rendu supplémentaire fait disparaître le caractère
    // barré même si aucune frappe n'a lieu à ce moment-là (ex. dernière touche du replay).
    const times = new Set(states.map(s => s.t));
    const last = states[states.length - 1];
    if (last) for (const c of last.snapshot) if (c.deleted) times.add(c.deletedAt + ML_GHOST_MS);
    mlPlanning = [];
    for (const t of [...times].sort((a, b) => a - b)) {
      // Base = état de la dernière frappe à ou avant t ; les ghosts expirés sont filtrés au rendu.
      let base = null;
      for (const s of states) { if (s.t <= t) base = s.snapshot; else break; }
      if (!base) continue;
      mlPlanning.push({ t, base });
    }
    mlProgrammer(0);
  }

  function mlStopReplay() {
    mlTimers.forEach(clearTimeout); mlTimers = [];
    replayWrap.style.display = 'none';
  }

  function mlSetStatus(msg, cls) { statusEl.textContent = msg; statusEl.className = cls; }

  mlLoadLibrary();
}

// Durée d'affichage d'un caractère effacé (rouge barré) avant sa disparition.
const ML_GHOST_MS = 3000;
// Écart maximal entre deux espaces pour qu'ils mettent l'enregistrement en pause.
const ML_DOUBLE_ESPACE_MS = 400;

function mlRenderSnapshot(snapshot, target, now) {
  let parts = [], run = null;
  for (const c of snapshot) {
    // Un caractère effacé disparaît ML_GHOST_MS après son effacement.
    if (c.deleted && now != null && now - c.deletedAt >= ML_GHOST_MS) continue;
    if (!run || run.deleted !== c.deleted) { run = { deleted: c.deleted, chars: [] }; parts.push(run); }
    run.chars.push(c.char === '\n' ? '↵\n' : c.char);
  }
  target.innerHTML = parts.map(p => {
    const txt = p.chars.join('').replace(/&/g,'&amp;').replace(/</g,'&lt;');
    return p.deleted ? `<span class="ml-ghost">${txt}</span>` : txt;
  }).join('') + '<span class="ml-cursor"></span>';
}

async function mlLoadLibrary() {
  const list = document.getElementById('ml-seq-list');
  if (!list) return;
  try {
    const res  = await fetch('/api/meliinda/sequences');
    const data = await res.json();
    if (!data.length) {
      list.innerHTML = '<span style="font-size:0.65rem;color:var(--dim-txt)">Aucune séquence enregistrée.</span>';
      return;
    }
    list.innerHTML = data.map(s => `
      <div class="ml-seq-item" data-id="${s.id}">
        <span class="ml-seq-lbl">${esc(s.label || '(sans label)')}</span>
        <span class="ml-seq-id">${s.id.slice(0,8)}…</span>
        <span class="ml-seq-date">${new Date(s.created_at).toLocaleString('fr-FR')}</span>
      </div>`).join('');
    // Pas de bouton de suppression ici : la bibliothèque est publique, et
    // l'endpoint DELETE est désormais réservé à l'espace admin.
    list.querySelectorAll('.ml-seq-item').forEach(el => {
      el.addEventListener('click', () => mlLoadAndReplay(el.dataset.id));
    });
  } catch { list.innerHTML = '<span style="font-size:0.65rem;color:var(--red)">Erreur de chargement.</span>'; }
}

async function mlLoadAndReplay(id) {
  const statusEl = document.getElementById('ml-status');
  statusEl.textContent = 'Chargement…'; statusEl.className = '';
  try {
    const res = await fetch(`/api/meliinda/sequence/${id}`);
    if (!res.ok) throw new Error(await res.text());
    const seq = await res.json();
    statusEl.textContent = `Replay · ${seq.label || id.slice(0,8)}`; statusEl.className = 'ok';
    if (_mlReplay) _mlReplay(seq.events);
  } catch (err) { statusEl.textContent = `Erreur : ${err.message}`; statusEl.className = 'err'; }
}

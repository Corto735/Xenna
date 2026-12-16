// Aargo — coffre-fort amnésique (prototype). Vue `.view-aargo`, préfixe CSS `ag-`.
//
// Le chiffrement se fait ICI, dans le navigateur, par le module WebAssembly
// compilé depuis aargo/ (ML-KEM-1024 de libcrux, Argon2id, XChaCha20-Poly1305).
// Le serveur ne reçoit que des octets opaques et fait respecter les règles :
// 48 heures, lecture unique, autodestruction au cinquième essai raté
// (src-tauri/src/aargo.rs). Web seulement : le bureau n'a pas de serveur commun.

import urlWasm from './aargo/aargo.wasm?url';
import * as N from './aargo/noyau.js';

let _api, _esc, _module = null, _pret = false;
const WEB = !window.__TAURI_INTERNALS__;

async function moduleWasm() {
  if (!_module) {
    const rep = await fetch(urlWasm);
    if (!rep.ok) throw new Error('module de chiffrement introuvable');
    _module = await WebAssembly.compile(await rep.arrayBuffer());
  }
  // Une instance neuve par opération : sa mémoire part avec elle.
  return N.charger(_module);
}

const $ = id => document.getElementById(id);

function etat(id, msg, cls = '') {
  const el = $(id);
  if (!el) return;
  el.className = 'ag-etat' + (cls ? ' ' + cls : '');
  el.textContent = msg;
}

function rendre(racine) {
  racine.innerHTML = `
    <div class="ag-kicker">// Aargo · prototype · coffre-fort amnésique, chiffrement post-quantique</div>
    <p class="ag-intro">Aargo garde un texte de <strong>${N.MAX_CARACTERES} caractères</strong> au plus, sous deux clés :
      une <strong>phrase secrète</strong> que vous choisissez, et une <strong>clé du coffre</strong> que le site vous
      remet une seule fois. Il faut les deux pour ouvrir. Le coffre est <strong>amnésique</strong> : il s'efface
      au bout de <strong>48 heures</strong>, dès sa <strong>première ouverture</strong>, ou au
      <strong>cinquième essai raté</strong>.</p>
    <p class="ag-intro ag-tech">Tout est chiffré <strong>dans votre navigateur</strong>, par un module WebAssembly écrit
      en Rust : ML-KEM-1024 (norme FIPS 203, bibliothèque libcrux, vérifiée formellement), Argon2id (64 Mio) et
      XChaCha20-Poly1305. La clé du coffre est la graine d'une clé privée ML-KEM. Le serveur ne reçoit que des
      octets chiffrés : il ne voit jamais votre texte, ni votre phrase, ni la clé du coffre.</p>
    ${WEB ? '' : '<div class="ag-etat err">Prototype web seulement : l’application de bureau n’a pas de coffre partagé.</div>'}

    <div class="ag-grille">
      <section class="ag-panneau">
        <h3 class="ag-titre">Déposer</h3>
        <label class="ag-lbl" for="ag-texte">Texte à mettre au coffre</label>
        <textarea id="ag-texte" class="ag-champ" rows="5" maxlength="${N.MAX_CARACTERES * 2}" spellcheck="false"
          placeholder="Ce que personne d'autre ne doit lire…"></textarea>
        <div class="ag-compteur" id="ag-compteur">0 / ${N.MAX_CARACTERES}</div>
        <label class="ag-lbl" for="ag-phrase-d">Phrase secrète (choisie par vous)</label>
        <input id="ag-phrase-d" class="ag-champ" type="password" autocomplete="new-password">
        <label class="ag-lbl" for="ag-phrase-d2">Phrase secrète, une seconde fois</label>
        <input id="ag-phrase-d2" class="ag-champ" type="password" autocomplete="new-password">
        <button type="button" class="ag-btn" id="ag-btn-d" ${WEB ? '' : 'disabled'}>CHIFFRER ET DÉPOSER</button>
        <div class="ag-etat" id="ag-etat-d" aria-live="polite"></div>
        <div class="ag-resultat" id="ag-res-d" hidden></div>
      </section>

      <section class="ag-panneau">
        <h3 class="ag-titre">Ouvrir</h3>
        <label class="ag-lbl" for="ag-cle">Clé du coffre</label>
        <input id="ag-cle" class="ag-champ ag-mono" type="text" spellcheck="false" autocomplete="off" placeholder="${N.PREFIXE_CLE}…">
        <label class="ag-lbl" for="ag-phrase-o">Phrase secrète</label>
        <input id="ag-phrase-o" class="ag-champ" type="password" autocomplete="off">
        <button type="button" class="ag-btn ag-btn-ouvrir" id="ag-btn-o" ${WEB ? '' : 'disabled'}>OUVRIR (LECTURE UNIQUE)</button>
        <div class="ag-etat" id="ag-etat-o" aria-live="polite"></div>
        <div class="ag-resultat" id="ag-res-o" hidden></div>
      </section>
    </div>

    <details class="ag-details">
      <summary>Comment c'est fait, et ses limites</summary>
      <ul>
        <li>De la clé du coffre, le navigateur dérive (HKDF-SHA-512) l'identifiant du dépôt, le sel d'Argon2id et
          la paire de clés ML-KEM-1024. Sans elle, on ne peut même pas désigner le coffre.</li>
        <li>La phrase secrète passe par Argon2id. Il en sort deux clés indépendantes : une clé d'accès, présentée au
          serveur (il n'en garde que l'empreinte SHA-256 et compte les essais), et la clé de chiffrement, mêlée au
          secret ML-KEM, qui ne quitte jamais votre navigateur.</li>
        <li>Une ouverture réussie détruit le coffre côté serveur AVANT le déchiffrement : si la connexion tombe à ce
          moment-là, le texte est perdu. C'est le prix de la lecture unique.</li>
        <li>Face à un ordinateur quantique, la sécurité tient à la taille des clés (256 bits) et à ML-KEM-1024.
          ML-KEM n'ajoute pas ici de secret au-delà de la clé du coffre ; il en fait une vraie clé privée
          post-quantique, ce que ce prototype veut montrer.</li>
        <li>Le serveur efface les octets supprimés (secure_delete de SQLite) et ne garde ni adresse IP ni journal du
          contenu. Une copie de sauvegarde de la base, s'il en existait une, échapperait à l'effacement — sans
          pouvoir être déchiffrée.</li>
      </ul>
    </details>`;

  const texte = $('ag-texte');
  texte.addEventListener('input', () => {
    const n = [...texte.value].length;
    const c = $('ag-compteur');
    c.textContent = `${n} / ${N.MAX_CARACTERES}`;
    c.classList.toggle('err', n > N.MAX_CARACTERES);
  });
  $('ag-btn-d').addEventListener('click', deposer);
  $('ag-btn-o').addEventListener('click', ouvrir);
}

async function deposer() {
  const texte = $('ag-texte').value;
  const p1 = $('ag-phrase-d').value, p2 = $('ag-phrase-d2').value;
  $('ag-res-d').hidden = true;
  if (!texte.trim()) return etat('ag-etat-d', 'Le texte est vide.', 'err');
  if ([...texte].length > N.MAX_CARACTERES) return etat('ag-etat-d', `Le texte dépasse ${N.MAX_CARACTERES} caractères.`, 'err');
  if (!p1) return etat('ag-etat-d', 'Choisissez une phrase secrète.', 'err');
  if (p1 !== p2) return etat('ag-etat-d', 'Les deux phrases secrètes diffèrent.', 'err');
  const btn = $('ag-btn-d');
  btn.disabled = true;
  etat('ag-etat-d', 'chiffrement dans votre navigateur…');
  try {
    const x = await moduleWasm();
    const alea = crypto.getRandomValues(new Uint8Array(88));
    const { cle, depot } = N.deposer(x, texte, p1, alea);
    alea.fill(0);
    etat('ag-etat-d', 'envoi des octets chiffrés…');
    const r = await _api('aargo/deposer', depot);
    const expire = new Date(r.expire_le).toLocaleString('fr-FR', { dateStyle: 'long', timeStyle: 'short' });
    $('ag-texte').value = ''; $('ag-phrase-d').value = ''; $('ag-phrase-d2').value = '';
    $('ag-compteur').textContent = `0 / ${N.MAX_CARACTERES}`;
    const res = $('ag-res-d');
    res.hidden = false;
    res.innerHTML = `
      <div class="ag-res-titre">Clé du coffre — notez-la, elle ne sera plus jamais affichée</div>
      <div class="ag-cle ag-mono" id="ag-cle-remise">${_esc(cle)}</div>
      <button type="button" class="ag-btn ag-btn-petit" id="ag-copier">COPIER LA CLÉ</button>
      <div class="ag-note">Coffre scellé jusqu'au ${_esc(expire)}, ou jusqu'à sa première ouverture.
        Le serveur a reçu ${depot.kem.length + depot.chiffre.length + depot.nonce.length} caractères d'octets chiffrés et
        une empreinte : rien qui permette de lire votre texte.</div>`;
    $('ag-copier').addEventListener('click', async () => {
      try { await navigator.clipboard.writeText(cle); etat('ag-etat-d', '✓ clé copiée', 'ok'); }
      catch { etat('ag-etat-d', 'Copie impossible : sélectionnez la clé à la main.', 'err'); }
    });
    etat('ag-etat-d', '✓ texte chiffré et déposé', 'ok');
  } catch (e) {
    etat('ag-etat-d', 'échec : ' + (e?.message || e), 'err');
  } finally {
    btn.disabled = !WEB;
  }
}

async function ouvrir() {
  const cle = $('ag-cle').value.trim();
  const phrase = $('ag-phrase-o').value;
  const res = $('ag-res-o');
  res.hidden = true;
  if (!cle) return etat('ag-etat-o', 'Collez la clé du coffre.', 'err');
  if (!phrase) return etat('ag-etat-o', 'Saisissez la phrase secrète.', 'err');
  const btn = $('ag-btn-o');
  btn.disabled = true;
  etat('ag-etat-o', 'calcul de la clé d’accès dans votre navigateur…');
  let prep = null;
  try {
    const x = await moduleWasm();
    prep = N.preparer(x, phrase, cle);
    etat('ag-etat-o', 'demande d’ouverture…');
    const rendu = await _api('aargo/ouvrir', { id: prep.id, acces: prep.acces });
    const texte = N.ouvrir(await moduleWasm(), prep.p, cle, rendu);
    $('ag-cle').value = ''; $('ag-phrase-o').value = '';
    res.hidden = false;
    res.innerHTML = `
      <div class="ag-res-titre">Contenu du coffre</div>
      <div class="ag-texte-ouvert">${_esc(texte)}</div>
      <div class="ag-note">Ce coffre n'existe plus : il a été détruit à l'ouverture. Ce texte ne vit plus que
        dans cette page ; quittez-la et il est perdu.</div>`;
    etat('ag-etat-o', '✓ coffre ouvert, puis détruit', 'ok');
  } catch (e) {
    etat('ag-etat-o', String(e?.message || e), 'err');
  } finally {
    prep?.p?.fill(0);
    btn.disabled = !WEB;
  }
}

export function aargoInit(api, esc) {
  _api = api;
  _esc = esc;
  if (_pret) return;
  const racine = $('ag-racine');
  if (!racine) return;
  rendre(racine);
  _pret = true;
}

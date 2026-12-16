// ── Potiidée (prototype) ─────────────────────────────────────────────────────
//
// Des collègues qui se remercient entre eux. Simulation sur l'effectif fictif de
// Gaabrielle : le visiteur dispose de jetons de gratitude (remerciements et une
// reconnaissance), chacun motivé par écrit et converti en prime exceptionnelle.
//
// Le serveur (src-tauri/src/potiidee.rs) porte toutes les règles — budget,
// valeur des jetons, longueur du motif — et chiffre le coût réel de chaque prime
// par le moteur de paie (bulletin avec prime − bulletin sans). Ce module ne fait
// que les montrer : il renvoie à chaque changement l'effectif et la liste
// complète des jetons, et affiche le bilan reçu. Aucune valeur en dur ici.
//
// Les jetons donnés restent dans le navigateur (localStorage) : c'est une
// simulation, rien n'est envoyé ailleurs que pour être recalculé.

const CLE = 'poti.dons';
// Statut fictif déduit de l'intitulé du poste : l'effectif de Gaabrielle ne le
// porte pas, et une prime ne coûte pas pareil pour un cadre.
export const POSTE_CADRE = /^(Directeur|Directrice|Président|Conseiller Exécutif)/;

let _api, _esc, _effectif = [], _dons = [], _bilan = null, _ouvert = null, _erreur = '';

const euros = v => Number(v).toLocaleString('fr-FR', { minimumFractionDigits: 2, maximumFractionDigits: 2 }) + ' €';

function _anciennete(embauche) {
  const e = new Date(embauche), n = new Date();
  let a = n.getFullYear() - e.getFullYear();
  if (n.getMonth() < e.getMonth() || (n.getMonth() === e.getMonth() && n.getDate() < e.getDate())) a--;
  return Math.max(0, a);
}

function _collegues(employes) {
  return employes.map(e => ({
    mat: e.mat,
    prenom: e.prenom,
    nom: e.nom,
    poste: e.poste,
    embauche: e.embauche,
    anciennete: _anciennete(e.embauche),
    etp: e.etp,
    cadre: POSTE_CADRE.test(e.poste),
    brut_mensuel: (Math.round(e.bh * 151.67 * e.etp) / 100).toFixed(2),
  }));
}

function _aujourdhui() {
  const d = new Date();
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
}

function _sauver() {
  try { localStorage.setItem(CLE, JSON.stringify(_dons)); } catch { /* navigation privée */ }
}

function _charger() {
  try {
    const d = JSON.parse(localStorage.getItem(CLE) || '[]');
    return Array.isArray(d) ? d : [];
  } catch { return []; }
}

// Le serveur revalide tout : si la nouvelle liste est refusée, on garde l'ancienne.
async function _recalculer(dons) {
  try {
    const b = await _api('potiidee_bilan', {
      datePaie: _aujourdhui(),
      effectif: _effectif.map(({ mat, prenom, nom, brut_mensuel, etp, cadre, anciennete }) =>
        ({ mat, prenom, nom, brut_mensuel, etp, cadre, anciennete })),
      dons,
    });
    _dons = dons;
    _bilan = b;
    _erreur = '';
    _sauver();
    return true;
  } catch (e) {
    _erreur = typeof e === 'string' && e ? e : 'Le calcul a échoué.';
    return false;
  }
}

/** Ouvre la vue. `employes` : l'effectif courant de Gaabrielle. */
export async function potiInit(employes, api, esc) {
  _api = api;
  _esc = esc;
  _effectif = _collegues(employes);
  const connus = new Set(_effectif.map(c => c.mat));
  // Un salarié retiré de l'effectif emporte ses jetons.
  const dons = _charger().filter(d => connus.has(d.mat));
  if (!(await _recalculer(dons))) await _recalculer([]);
  _rendre();
}

// Par indice dans l'effectif : un matricule ne passe jamais dans un onclick.
window.potiOuvrir = function (i, sorte) {
  const c = _effectif[i];
  if (!c || (sorte !== 'merci' && sorte !== 'reconnaissance')) return;
  _ouvert = { mat: c.mat, sorte };
  _erreur = '';
  _rendre();
  document.getElementById('poti-motif')?.focus();
};

window.potiAnnuler = function () {
  _ouvert = null;
  _erreur = '';
  _rendre();
};

window.potiCompter = function (el) {
  const r = _bilan.regles, n = el.value.trim().length;
  const c = document.getElementById('poti-compte');
  if (c) {
    c.textContent = `${n} / ${r.motif_max}`;
    c.classList.toggle('poti-compte--court', n < r.motif_min);
  }
};

window.potiValider = async function () {
  const motif = (document.getElementById('poti-motif')?.value || '').trim();
  const ok = await _recalculer([..._dons, { mat: _ouvert.mat, sorte: _ouvert.sorte, motif }]);
  if (ok) _ouvert = null;
  _rendre();
  if (!ok) {
    const t = document.getElementById('poti-motif');
    if (t) { t.value = motif; t.focus(); potiCompter(t); }
  }
};

window.potiRetirer = async function (i) {
  await _recalculer(_dons.filter((_, j) => j !== i));
  _rendre();
};

window.potiToutReprendre = async function () {
  await _recalculer([]);
  _ouvert = null;
  _rendre();
};

function _jetons(n, total, glyphe, cls) {
  return Array.from({ length: total }, (_, i) =>
    `<span class="poti-jeton ${cls}${i < n ? '' : ' poti-jeton--donne'}">${glyphe}</span>`).join('');
}

function _rendre() {
  const racine = document.getElementById('poti-racine');
  if (!racine || !_bilan) {
    if (racine && _erreur) racine.innerHTML = `<div class="poti-erreur">${_esc(_erreur)}</div>`;
    return;
  }
  const esc = _esc, b = _bilan, r = b.regles;
  const parMat = Object.fromEntries(b.lignes.map(l => [l.mat, l]));
  const nom = c => `${esc(c.prenom)} ${esc(c.nom)}`;
  const deMat = Object.fromEntries(_effectif.map(c => [c.mat, c]));

  const budget = `
    <div class="poti-budget">
      <div><span class="poti-budget-lbl">Remerciements · ${euros(r.valeur_merci)} brut</span>
        ${_jetons(b.restant_merci, r.budget_merci, '●', 'poti-jeton--merci')}</div>
      <div><span class="poti-budget-lbl">Reconnaissance · ${euros(r.valeur_reco)} brut</span>
        ${_jetons(b.restant_reco, r.budget_reco, '★', 'poti-jeton--reco')}</div>
    </div>`;

  const formulaire = c => `
    <div class="poti-form">
      <label for="poti-motif">${_ouvert.sorte === 'merci' ? 'Remercier' : 'Reconnaître'} ${nom(c)} : pourquoi ?</label>
      <textarea id="poti-motif" rows="3" maxlength="${r.motif_max}" oninput="potiCompter(this)"
        placeholder="Un service rendu, une bonne idée, une réunion, une date… ce qui mérite d'être dit."></textarea>
      <div class="poti-form-pied">
        <span id="poti-compte" class="poti-compte poti-compte--court">0 / ${r.motif_max}</span>
        <span class="poti-form-aide">${r.motif_min} caractères au moins</span>
        <button type="button" class="poti-btn" onclick="potiAnnuler()">Annuler</button>
        <button type="button" class="poti-btn poti-btn--ok" onclick="potiValider()">Donner</button>
      </div>
      ${_erreur ? `<div class="poti-erreur">${esc(_erreur)}</div>` : ''}
    </div>`;

  const lignes = _effectif.map((c, i) => {
    const l = parMat[c.mat];
    const recu = l ? `<span class="poti-recu">${'●'.repeat(l.merci)}${'★'.repeat(l.reconnaissance)}</span>` : '';
    const ouvert = _ouvert && _ouvert.mat === c.mat;
    return `
      <li class="poti-col${ouvert ? ' poti-col--ouvert' : ''}">
        <div class="poti-col-tete">
          <div class="poti-col-id">
            <strong>${nom(c)}</strong> ${recu}
            <span class="poti-col-poste">${esc(c.poste)}</span>
            <span class="poti-col-meta">${c.anciennete} an${c.anciennete > 1 ? 's' : ''} d'ancienneté
              · ${c.cadre ? 'cadre' : 'non-cadre'}${c.etp < 100 ? ` · ${c.etp} %` : ''}</span>
          </div>
          <div class="poti-col-actions">
            <button type="button" class="poti-btn" ${b.restant_merci ? '' : 'disabled'}
              onclick="potiOuvrir(${i},'merci')" title="Donner un remerciement">● Merci</button>
            <button type="button" class="poti-btn poti-btn--reco" ${b.restant_reco ? '' : 'disabled'}
              onclick="potiOuvrir(${i},'reconnaissance')" title="Donner la reconnaissance">★ Reconnaissance</button>
          </div>
        </div>
        ${ouvert ? formulaire(c) : ''}
      </li>`;
  }).join('');

  const journal = _dons.length ? `
    <div class="poti-titre">VOS JETONS</div>
    <ul class="poti-journal">${_dons.map((d, i) => `
      <li>
        <span class="${d.sorte === 'merci' ? 'poti-jeton--merci' : 'poti-jeton--reco'}">${d.sorte === 'merci' ? '●' : '★'}</span>
        <div><strong>${deMat[d.mat] ? nom(deMat[d.mat]) : esc(d.mat)}</strong>
          <span class="poti-journal-motif">${esc(d.motif)}</span></div>
        <button type="button" class="poti-retirer" onclick="potiRetirer(${i})" title="Reprendre ce jeton">×</button>
      </li>`).join('')}
    </ul>` : '';

  const ratio = Number(b.prime_brute) > 0 ? Number(b.cout_employeur) / Number(b.prime_brute) : 0;
  const cout = b.lignes.length ? `
    <div class="poti-titre">CE QUE ÇA COÛTE À L'EMPLOYEUR</div>
    <table class="poti-cout">
      <thead><tr><th>Collègue</th><th>Prime brute</th><th>Net en plus</th><th>Coût employeur</th></tr></thead>
      <tbody>${b.lignes.map(l => `
        <tr><td>${deMat[l.mat] ? nom(deMat[l.mat]) : esc(l.mat)}</td>
          <td>${euros(l.prime_brute)}</td><td>${euros(l.net_en_plus)}</td><td>${euros(l.cout_employeur)}</td></tr>`).join('')}
      </tbody>
      <tfoot><tr><td>Total</td><td>${euros(b.prime_brute)}</td><td>${euros(b.net_en_plus)}</td><td>${euros(b.cout_employeur)}</td></tr></tfoot>
    </table>
    <p class="poti-note">
      Un euro de gratitude coûte ici <strong>${ratio.toLocaleString('fr-FR', { maximumFractionDigits: 2 })} €</strong> à l'employeur.
      La prime est du salaire : cotisations salariales et patronales, et une réduction générale qui baisse
      quand le brut monte, d'où un coût plus lourd sur les petits salaires.
      Chiffré par le moteur de paie France : bulletin du mois avec la prime, moins le même sans.
      Net avant impôt sur le revenu. Statut cadre déduit de l'intitulé du poste (fictif).
    </p>
    <button type="button" class="poti-btn" onclick="potiToutReprendre()">Reprendre tous les jetons</button>` : `
    <p class="poti-note">Aucun jeton donné : rien ne coûte encore. Choisissez un collègue et dites-lui pourquoi.</p>`;

  racine.innerHTML = `
    ${budget}
    <div class="poti-corps">
      <ul class="poti-liste">${lignes}</ul>
      <div class="poti-cote">${journal}${cout}</div>
    </div>`;
  if (_ouvert) potiCompter(document.getElementById('poti-motif'));
}

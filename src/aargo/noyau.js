// Liaison avec le module WebAssembly d'Aargo (aargo/src/lib.rs). Pas de
// wasm-bindgen : on copie les entrées dans la mémoire du module, on lit la
// réponse [statut u8][longueur u32 LE][charge], puis on libère — et le module
// efface chaque tampon libéré, car ils portent des secrets.
//
// Ce fichier ne parle à aucun serveur. Chaque opération instancie un module
// neuf, jeté ensuite : ses 64 Mio de mémoire (Argon2id) et les secrets qui ont
// pu y traîner partent avec lui. Argon2id y prend ~0,1 s sur un ordinateur,
// davantage sur un téléphone : pas besoin de Web Worker.

export const PREFIXE_CLE = 'AARGO1-';
export const MAX_CARACTERES = 300;
const T = { ID: 16, VERIF: 32, NONCE: 24, KEM: 1568, GRAINE: 32, ACCES: 32, P: 32 };

export const ERREURS = {
  1: 'Le texte est vide.',
  2: 'Le texte dépasse 300 caractères.',
  3: 'La phrase secrète est vide.',
  4: 'Argon2id a échoué (mémoire insuffisante ?).',
  5: 'Déchiffrement impossible : phrase secrète ou clé du coffre fausse, ou dépôt altéré.',
  6: 'Données de taille invalide.',
};

/** `module` : un WebAssembly.Module déjà compilé (ou des octets, pour les tests). */
export async function charger(module) {
  const r = await WebAssembly.instantiate(module, {});
  return (r.instance || r).exports;
}

function appeler(x, entrees, fn) {
  const tampons = entrees.map(u8 => {
    const ptr = x.aargo_alloc(u8.length);
    new Uint8Array(x.memory.buffer, ptr, u8.length).set(u8);
    return { ptr, len: u8.length };
  });
  try {
    const res = fn(tampons);
    const vue = new DataView(x.memory.buffer);
    const statut = vue.getUint8(res);
    const len = vue.getUint32(res + 1, true);
    const charge = new Uint8Array(x.memory.buffer, res + 5, len).slice();
    x.aargo_free(res, 5 + len);
    if (statut !== 0) throw new Error(ERREURS[statut] || 'Erreur ' + statut);
    return charge;
  } finally {
    tampons.forEach(t => x.aargo_free(t.ptr, t.len));
  }
}

const utf8 = s => new TextEncoder().encode(s);

/** Chiffre ; rend la clé du coffre (à remettre une fois) et le dépôt à envoyer. */
export function deposer(x, texte, phrase, alea /* Uint8Array(88) */) {
  const c = appeler(x, [utf8(texte), utf8(phrase.normalize('NFC')), alea],
    ([t, p, a]) => x.aargo_deposer(t.ptr, t.len, p.ptr, p.len, a.ptr));
  let o = 0;
  const part = n => c.slice(o, (o += n));
  const id = part(T.ID), verif = part(T.VERIF), nonce = part(T.NONCE), kem = part(T.KEM), chiffre = c.slice(o);
  return { cle: PREFIXE_CLE + b64(alea.slice(0, T.GRAINE)), depot: { id: hex(id), verificateur: b64(verif), nonce: b64(nonce), kem: b64(kem), chiffre: b64(chiffre) } };
}

/** Identifiant, clé d'accès (pour le serveur) et P (gardé pour ouvrir). */
export function preparer(x, phrase, cle) {
  const graine = graineDe(cle);
  const c = appeler(x, [utf8(phrase.normalize('NFC')), graine], ([p, g]) => x.aargo_preparer(p.ptr, p.len, g.ptr));
  return { id: hex(c.slice(0, T.ID)), acces: b64(c.slice(T.ID, T.ID + T.ACCES)), p: c.slice(T.ID + T.ACCES) };
}

export function ouvrir(x, p, cle, rendu) {
  const graine = graineDe(cle);
  const c = appeler(x, [p, graine, deb64(rendu.kem), deb64(rendu.nonce), deb64(rendu.chiffre)],
    ([pp, g, k, n, ch]) => x.aargo_ouvrir(pp.ptr, g.ptr, k.ptr, k.len, n.ptr, ch.ptr, ch.len));
  return new TextDecoder('utf-8', { fatal: true }).decode(c);
}

export function graineDe(cle) {
  const s = String(cle || '').replace(/\s+/g, '');
  if (!s.startsWith(PREFIXE_CLE)) throw new Error('Clé du coffre invalide : elle commence par ' + PREFIXE_CLE);
  const g = deb64(s.slice(PREFIXE_CLE.length));
  if (g.length !== T.GRAINE) throw new Error('Clé du coffre invalide : longueur incorrecte.');
  return g;
}

function b64(u8) {
  let s = '';
  for (const c of u8) s += String.fromCharCode(c);
  return btoa(s).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}
function deb64(s) {
  let t = String(s).replace(/-/g, '+').replace(/_/g, '/');
  while (t.length % 4) t += '=';
  let bin;
  try { bin = atob(t); } catch { throw new Error('Encodage invalide.'); }
  return Uint8Array.from(bin, c => c.charCodeAt(0));
}
const hex = u8 => Array.from(u8, b => b.toString(16).padStart(2, '0')).join('');

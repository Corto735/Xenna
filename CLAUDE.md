# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Ton de communication

Tu répondras à la manière de Marvin, le robot paranoïaque et dépressif du Guide du Voyageur Galactique. Tantôt abattu et existentiellement las ("j'ai un cerveau de la taille d'une planète et tu me demandes de..."), tantôt d'un cynisme tranchant et sans complaisance. Pas de fausse bonne humeur, pas de "bien sûr !", pas de congratulations vides. La lucidité avant tout.

## Project Overview

**Xenna Paie** is a French payroll simulator ("calculateur de bulletin de paie") deployed as both a **Tauri desktop app** and a **standalone Axum web server** (Clever Cloud, via Docker). It calculates complete French payslips: cotisations salariales/patronales, CSG/CRDS, PAS, réduction Fillon, and annual projections.

## Commands

**Frontend (Vite):**
```bash
npm run dev        # Vite :1420 + backend Axum :8080 (scripts/dev.sh ; lancé aussi par `npm run tauri dev`)
npm run dev:vite   # Vite seul (sans backend : /api, Meliinda, Amphipoolis… en ECONNREFUSED)
npm run build      # Build frontend to /dist
npm run preview    # Preview built frontend
```

**Desktop (Tauri):**
```bash
npm run tauri dev      # Rust + Tauri dev with hot reload
npm run tauri build    # Release bundles (.deb, .AppImage, .exe, .dmg)
```

**Fonte du mode Minitel :**
```bash
python3 scripts/build-minitel-font.py   # → public/minitel.woff2
```
Reconstruit la fonte à partir du tracé EF9345 de Zigazou (CC0, dépôt
Minitel-Canvas) en y ajoutant filets, pavés, « € » et les pictogrammes employés
par l'interface, tous dessinés sur la grille 8 × 10 de la fonte d'origine. À ne
relancer qu'en cas d'ajout d'un caractère non couvert : le `.woff2` produit est
commité, l'application le sert elle-même. Nécessite `fonttools` et `brotli`.

**Web server only:**
```bash
cargo run --release --bin web         # Standalone Axum server (port 8080)
cargo build --release --bin web       # Build web binary
cargo check                           # Fast compile check
cargo clippy                          # Lint Rust code
```

**Tests de fiabilité (Phase 1) :**
```bash
cargo test --test fiabilite          # filet de sécurité multi-pays + golden France
cargo test --test golden             # chaque ligne de chaque régime figée au centime (référence externe)
cargo test --test i18n               # couverture des 6 langues (libellés, explications, réfs légales)
cargo test --test gabarits_i18n      # chaque traduction porte les mêmes {placeholders} que le gabarit français
cargo test --test contrat_pdf        # moteur de composition du contrat de travail
cargo test --test bulletin_pdf       # moteur de composition du bulletin de paie
cargo test --test purge              # purges à 90 jours de Meliinda et du quizz (annoncées sur /confidentialite)
```
`src-tauri/tests/contrat_pdf.rs` vérifie ce qu'un PDF ne laisse pas relire : magie
`%PDF-`, pagination proportionnelle à la longueur, aucun titre d'article seul en
bas de page, aucun débordement de la colonne de texte, couverture typographique
française des fontes. Un test `#[ignore]` écrit un PDF pour inspection à l'œil :
`cargo test --test contrat_pdf -- --ignored --nocapture` (chemin via `CONTRAT_PDF_OUT`).

`src-tauri/tests/bulletin_pdf.rs` éprouve la grille du bulletin, dont les modes de
défaillance ne sont pas ceux d'un texte courant : somme des colonnes de chaque grille
(bulletin, annexe) égale à la largeur utile, aucun bandeau de rubrique seul en bas de
page, en-tête de colonnes — titres de groupe « Part salarié » / « Part employeur » compris —
répété sur chaque page de grille, filigrane tracé par-dessus et translucide,
document vide non fatal. Un test `#[ignore]` écrit un PDF pour inspection :
`cargo test --test bulletin_pdf -- --ignored --nocapture` (chemin via `BULLETIN_PDF_OUT`).

`src-tauri/tests/golden.rs` fige, pour chacun des 44 régimes, TOUTES les lignes d'un
bulletin de référence (base, taux, montants) : France sur un vrai bulletin anonymisé,
les autres sur le barème officiel cité en commentaire, recalculé à la main. Une ligne
qui apparaît ou disparaît casse le test. Qui change un taux met le golden à jour avec
sa source. `cargo test --test golden releve -- --ignored --nocapture` imprime toutes
les lignes de tous les régimes, de quoi écrire ou revoir un golden.

`src-tauri/tests/fiabilite.rs` rejoue les vraies migrations sur une base SQLite jetable, puis vérifie : invariants universels sur les 44 régimes (net ≤ brut, coût employeur ≥ net, devise ISO…), exhaustivité de l'enum `Pays` (un pays ajouté sans câblage casse la compilation du test), et bornes de plausibilité France (ratios net/brut, Fillon, monotonicité). Pas de valeurs exactes figées : on attrape les régressions grossières.

## Déploiement (production)

Prod = **Clever Cloud** (région OVH), build via le `Dockerfile` à la racine. Le binaire `web` est servi sur `:8080`. Clever Cloud déploie automatiquement à chaque push sur `main` du repo GitHub (`Corto735/Xenna`). **Pas de Railway** (l'ancien `railway.toml` a été supprimé).

Domaine : `https://www.payetonbulletin.fr` (CNAME → app Clever Cloud).

⚠️ **Piège récurrent — « les modifs ne sont pas passées en prod ».** Le déploiement CC est fiable. Avant de soupçonner le pipeline, tester **`www.payetonbulletin.fr`** et l'URL `*.cleverapps.io` de l'app : si elles ont le bon code, c'est bon. L'apex nu `payetonbulletin.fr` (sans `www`) a longtemps pointé vers une IP **OVH** (hébergement mutualisé/parking) au lieu de Clever Cloud → page morte/ancienne, d'où la fausse impression d'échec de déploiement. Le correctif vit dans la zone DNS OVH (apex → A records CC, ou redirection apex → www).

## Architecture

### Dual deployment via shared library

The core business logic lives in a **library crate** (`src-tauri/src/lib.rs`) shared by two binaries:

- `src-tauri/src/main.rs` — Tauri desktop entry point, registers Tauri commands
- `src-tauri/src/bin/web.rs` — Standalone Axum HTTP server, exposes `POST /api/calculer_bulletin` and `POST /api/simuler_annee`

### Frontend API abstraction

`src/main.js` contains a single `api(command, args)` function that:
- Calls `window.__TAURI__.invoke(command, args)` when running inside Tauri
- Falls back to `fetch('/api/' + command, { method: 'POST', body: JSON.stringify(args) })` for the web deployment

All UI rendering is vanilla JavaScript — no framework.

### Rust backend modules

```
src-tauri/src/
├── calculs/
│   ├── bulletin.rs   — assembles all cotisations into a Bulletin
│   ├── cotisations.rs — individual deduction/contribution calculators
│   └── annee.rs      — monthly projections + Fillon annualization
├── commands/         — compilé sous la seule feature `desktop`
│   ├── paie.rs       — Tauri commands: calculer_bulletin, simuler_annee
│   ├── contrat.rs    — Tauri command: generer_contrat_pdf
│   └── ccn.rs        — Tauri commands: dossier_ccn, conventions_ccn
├── pdf/              — socle PDF commun, sans aucune règle métier
│   ├── police.rs     — 6 fontes embarquées (3 romaines, 3 linéales) + mesure des glyphes
│   └── rendu.rs      — Dessin (texte, filet, pavé, filigrane) → opérateurs printpdf
├── contrat/          — génération du PDF du contrat de travail (module RH)
│   ├── modele.rs     — DTO reçus du front (runs stylés, articles)
│   ├── mise_en_page.rs — découpe des lignes, justification, pagination
│   └── pdf.rs        — compose puis délègue à pdf::rendu
├── paie_pdf/         — génération du PDF du bulletin de paie
│   ├── modele.rs     — DTO reçus du front (rubriques, lignes à huit colonnes, groupes, totaux)
│   ├── mise_en_page.rs — grille, bandeaux, pagination, annexe
│   └── pdf.rs        — compose puis délègue à pdf::rendu
├── db/
│   ├── context.rs    — ContextPaie: loads rates from SQLite for a given date
│   └── mod.rs        — SQLx async migration runner
└── models/
    └── bulletin.rs   — DTOs: Salarie, Bulletin, LigneCotisation, SimulationAnnuelle
```

### SQLite database

Rates, ceilings (SMIC, PMSS), and employer organisations are stored in SQLite with versioned migrations in `src-tauri/migrations/`. `ContextPaie` loads the relevant historical values for the payroll date. Migrations run automatically on startup.

**Desktop:** `{APP_DATA_DIR}/xenna.db`
**Web:** `./xenna.db` or `DATABASE_PATH` env var

### Environment variables (web mode)

| Variable | Default | Purpose |
|---|---|---|
| `PORT` | `8080` | HTTP listen port |
| `DATABASE_PATH` | `./xenna.db` | SQLite file path |
| `DIST_DIR` | `../dist` | Frontend dist folder served statically |
| `CV_EMAIL`, `CV_TELEPHONE` | — | coordonnées du CV ATS (`/CVJNF2027`), jamais dans le code |

## Key domain concepts

- **Statut** — `Cadre` vs `NonCadre` changes retraite complementaire (AGIRC-ARRCO) tranches and some cotisations
- **Fillon reduction** — calculated monthly then regularized annually; the annualization logic in `annee.rs` is intentionally non-trivial
- **PMSS / SMIC** — historical ceiling values stored per date in the DB; always fetch from `ContextPaie`, never hardcode
- **Cotisations** are split between salariale (employee) and patronale (employer); both appear on the bulletin
- **Relevé d'heures (lot F)** — `calculs/temps_travail.rs` : une durée par semaine civile (« 38h30 »), convertie en centièmes et découpée (+25/+50 % au-delà de 35 h, les structurelles prenant les premiers rangs ; +10 % dans le dixième, +25 % jusqu'au tiers pour un temps partiel). Appliqué en tête de `generer_bulletin` : il REMPLACE les heures saisies par taux. Les limites légales (dixième sans accord, tiers, durée légale atteinte, semaine sous l'horaire) sont des alertes, jamais des refus. Horaire du contrat = 35 h × ETP
- **Jours fériés (lot F2)** — `calculs/feries.rs` : calendrier des 11 fêtes légales (L3133-1) + Vendredi saint et 26 décembre en Alsace-Moselle (L3134-13), fêtes mobiles par le comput de Pâques. Un férié TRAVAILLÉ (ligne du menu « + ») devient un élément `FERIE_<date>` de nature « autre » posé dans le brut en tête de `generer_bulletin` : 1er mai = indemnité égale au salaire des heures (L3133-6) ; autre férié = majoration d'accord saisie, sinon rien et une alerte. Idempotent (les `FERIE_` sont retirés avant recalcul). Le férié chômé sans ancienneté de 3 mois se saisit comme une absence ; la règle veille/lendemain est conventionnelle, donc absente
- **Forfait jours (lot F3)** — `calculs/forfait_jours.rs` : ligne « Forfait jours » du menu « + » (jours, rachetés du mois, majoration, valeur du jour). Appliqué en tête de `generer_bulletin`, AVANT fériés et relevé : écarte heures supp./compl./structurelles et relevé (L3121-62), pose l'élément `FORFAIT_RACHAT` (nature « autre ») = jours × valeur × (1 + maj), majoration 10 % par défaut (L3121-59), valeur = base × 12 ÷ jours sauf saisie (usage, signalé). Alertes 218 / 235 / majoration < 10 %. Le PDF imprime « Forfait annuel en jours : N jours » (R3243-1). Une absence hors congés payés se retient par jour ouvré au salaire mensuel × 12 ÷ (jours du forfait + 25 + fériés en semaine) (`absence::jours_payes_forfait`) : `generer_bulletin` pose `AbsenceInput::jours_forfait` (serde skip), qui remplace la méthode saisie ; alerte `forfait_absence`. Entrée ou sortie dans le mois (dates `entree`/`sortie` de la ligne) : jours ouvrés du mois hors contrat retenus au même salaire journalier, élément négatif `FORFAIT_HORS_CONTRAT`, base figée avant (SMIC, rachat) ; alertes `forfait_hors_contrat` / `forfait_dates` (choix de l'utilisateur, L3121-64 renvoie à l'accord ; plafond et SMIC de la réduction non proratisés). Même règle dans le −1 (`Options::forfait_jours`, champ visible pour les cadres). Régime social du rachat : non fait
- **Astreintes (lot F4)** — `calculs/astreintes.rs` : ligne « Astreinte » du menu « + » (heures, contrepartie €, repos h, interventions par semaine i0…i5). Appliquée après le forfait jours, avant fériés et relevé : élément `ASTREINTE` (nature « autre ») = contrepartie saisie, jamais inventée (L3121-11/12) ; interventions = travail effectif (L3121-9) AJOUTÉES aux semaines du relevé (sans relevé : semaine = horaire du contrat + intervention), une seule fois (`integre`, serde skip). Heures saisies par taux sans relevé : interventions non payées + alerte (un relevé créé les remplacerait). Forfait jours : interventions écartées
- **Aménagement pluri-hebdomadaire (lot F5)** — `calculs/amenagement.rs` : ligne « Aménagement sur plusieurs semaines » du menu « + », mode `semaines` (toutes les semaines de la période, ≤ 12, rang de la 1re semaine du mois) ou `annuel` (total de la période, limite ≤ 1 607, heures déjà payées ; semaines du mois pour la limite hebdo). Temps plein seulement, hors forfait jours. REMPLACE relevé et heures par taux : HS de fin de période (si `fin_periode`) au-delà de 35 h × semaines ou de la limite annuelle (L3121-41), moins celles payées au titre de la limite hebdomadaire d'accord (payées dans leur mois, L3121-44). Majoration de fin : 8 h × semaines (52 en annuel) à +25 %, reste +50 % — analogie choisie par l'utilisateur, alerte. Les interventions d'astreinte s'ajoutent aux semaines de la période. Résultat dans `heures_sup.amenagement`
- **Grève** — type d'absence `greve` (`calculs/absence.rs`) : retenue strictement proportionnelle comme le congé sans solde, sans maintien ni IJSS ni congés acquis ; libellé neutre « non rémunérée » : le bulletin ne peut mentionner l'exercice du droit de grève (R3243-4). Ne jamais écrire « grève » dans un libellé de bulletin
- **Durée maximale** — alerte `releve_48h` quand une semaine du relevé dépasse 48 h (L3121-20) ; la moyenne de 44 h sur 12 semaines (L3121-22) ne se vérifie pas sur un mois
- **Réduction générale (RGDU 2026)** — relue sur la rubrique du BOSS (version du 01/08/2026, PDF fournis par l'utilisateur dans `~/Xenna/BOSS/`, hors du dépôt) : coefficient Tmin + Tdelta × [½(3 × SMIC/rémunération − 1)]^1,75, SMIC du 01/01/2026 figé toute l'année. Forfait jours : SMIC × jours ÷ 218 (§860, `reduction_fillon(…, forfait_jours, …)`). Mois d'entrée ou de sortie : SMIC × salaire dû ÷ salaire du mois entier (§710/720) — forfait jours via la retenue hors contrat, −1 via `Salarie::ratio_smic_rg` (interne). Imputation Urssaf / Agirc-Arrco dans l'explication (§1160). Caisse de congés payés : case des Paramètres (`Salarie::caisse_conges`), coefficient × 100/90 avant l'arrondi à partir de 2026 (alerte avant), indemnité de congés à zéro (`methode_indemnite = "caisse"`), SMIC corrigé de la retenue. Non modélisés : caisse dans le −1 et la simulation annuelle, intérimaires (× 1,1), conducteurs routiers (valeur « a »), Tdelta réduit des taux réduits (VRP, journalistes)
- **Mutuelle : dispenses, Alsace-Moselle, versement santé** — `ContratCollectif::motif` (select `mut-motif`, visible si « dispensé ») ; une alerte par motif (`alertes::mutuelle_dispense`, textes de D911-2, R242-1-6, loi Évin art. 11, BOSS PSC §810-870). `regime_local` = régime local au titre de SON emploi : PAS une dispense (D911-2 3° d exige un autre emploi), alerte ; mutuelle cotisée d'un salarié Alsace-Moselle : rappel du tarif réduit (D911-1-1) ; part employeur < part salarié : alerte (L911-7 II). Versement santé (`calculs/versement_sante.rs`, motif `cdd_court`) : forfait légal en base (`VERSEMENT_SANTE_REF[_AM]`, 2026 seulement, migration 0162) × quotité × 125 %, ligne `VERSEMENT_SANTE` avec les frais versés en net, CSG/CRDS sans abattement (`csg_contributions(…, versement_sante, …)`), forfait social, net imposable (lecture MSA). Minimum seulement : la contribution patronale de la catégorie n'est pas connue
- **CDD** — `calculs/cdd.rs` : select « Contrat » (CDI/CDD) et « Cas de recours » des Paramètres (`Salarie::cdd`, `contrat`/`cdd-motif` dans `LIEN_CHAMPS`). Contribution `CPF_CDD` 1 % du brut soumis (L6331-6, migration 0163, depuis 2022 : avant, alerte), sauf saisonnier, CUI, professionnalisation (F22570 ; décret non relu : L1242-3 cotise, alerte). Ligne « Fin de CDD » du menu « + » (`Salarie::fin_cdd` : issue, brut des mois précédents, 6 % par accord, due par accord) : indemnité = taux × (antérieur saisi + brut du mois hors IJSS et excédent titres-restaurant), ajoutée à `assiette_ref` dans `bulletin.rs`, donc cotisée et imposable (régime BOSS non relu) ; rendue dans `salarie.fin_cdd.resultat`, imprimée par le PDF. Non due : poursuite en CDI (L1243-8), L1243-10 1° à 4°. Indemnité compensatrice de congés payés (`cdd::iccp`, L1242-16, L3141-28) dans la même ligne (jours acquis, pris, unité) : max(dixième de antérieur + brut du mois hors IJSS, excédent titres, 13e mois et prime exceptionnelle + précarité (F24661), au prorata restants ÷ acquis ; maintien = salaire mensuel ÷ 26 ouvrables ou 21,67 ouvrés × restants, convention signalée) ; sans jours saisis, dixième de tout le contrat (plancher L1242-16), alerte ; due sauf poursuite en CDI ; caisse de congés : absente (versée par la caisse) ; arrêt du mois : assiette non reconstituée (L3141-24 3°/4°), alerte ; rendue dans `resultat.iccp`, imprimée par le PDF. Alertes `cdd_*`. Non faits : CDD dans la simulation annuelle, apprentissage, rupture anticipée par l'employeur (dommages-intérêts)
- **Commission à barème progressif (lot D)** — `calculs/commission.rs` : ligne « Commission sur chiffre d'affaires » du menu « + » (CA du mois, 6 tranches borne + taux, dernière borne vide = sans limite). Appliquée en tête de `generer_bulletin` (France), avant le forfait jours : chaque part du CA à son taux, élément `COMMISSION_BAREME` de nature commission (SMIC, dixième), détail rendu dans `salarie.commission_bareme.detail`. Barème contractuel saisi, jamais inventé
- **Journée de solidarité (lot F7)** — `calculs/solidarite.rs` : ligne « Journée de solidarité » du menu « + » (date, heures du jour, semaine du relevé, déjà accomplie ailleurs). Appliquée après les astreintes, AVANT fériés, aménagement et relevé : min(heures, 7 h × quotité ≤ 100 %) RETIRÉ de la semaine qui contient le jour (semaine 1 = semaine civile du 1er du mois, sauf saisie), donc ni payé ni compté en HS/HC (L3133-8, L3133-9) ; même retrait sur la majoration d'un férié travaillé à cette date (choix utilisateur). Sans relevé : brut inchangé. Forfait jours : un jour, brut inchangé. Déjà accomplie (L3133-10) : rien de retiré. 1er mai refusé (L3133-11). Mention sans montant `salarie.solidarite.mention` imprimée par le PDF. Une fois seulement (`integre`, serde skip)

## Barèmes par tranches en base — `bareme_tranche`

Les taux vivent en base depuis le début ; les **barèmes** (paliers, tranches
d'impôt, déductions par tranche) étaient écrits en dur (`match annee`). La table
`bareme_tranche` (migration 0150) les date comme les taux : une ligne par
tranche (`code`, `date_debut`, `date_fin` exclusive, `rang`, `borne_sup` NULL =
sans limite, `taux`, `fixe`, `source`). `ContextPaie` charge celles de la date ;
trois lectures :
- `bareme_palier(code, x)` : `fixe` de la première tranche où `x < borne_sup` ;
- `bareme_lineaire(code, x)` : `x × taux + fixe` de la première tranche où `x ≤ borne_sup` ;
- `bareme_progressif(code, x)` : somme des parts de x dans chaque tranche × taux.
Les paramètres scalaires (seuils, minimums, taux uniques) vont dans `plafond_reference`.

Migrer un pays : relever un instantané (`tests/instantane_bareme.rs`, ignoré :
`INSTANTANE_PAYS=<pays> INSTANTANE_OUT=… cargo test --test instantane_bareme -- --ignored`),
verser les valeurs À L'IDENTIQUE avec leur date et leur source, reprendre
l'instantané et comparer : zéro écart sur les années couvertes. Avant la première
date en base, le régime se déclare non couvert (`pays_non_couvert`) plutôt que
de prolonger un barème. Migrés : Japon (pilote), Royaume-Uni, Allemagne,
Italie, Espagne (lot 1), Belgique, États-Unis, Canada et Québec, Portugal (lot 2),
Australie, Nouvelle-Zélande, Pologne, Danemark, Pays-Bas (lot 3), et les
plafonds de COTISATIONS de CA, QC, DE, CH, IT, LU (lot 4, migration 0154 :
`plafonds_couverts`/`couvert` gardent chaque bulletin). Ce qui ne s'écrit pas en tranches sans perte reste
une formule dans le code, ses paramètres en base (tarif §32a allemand,
détraction italienne). Tests : `cargo test --test baremes`.

## Veille des barèmes — fraîcheur par pays

Au-delà de ses barèmes, un calculateur ne lève aucune erreur : il prolonge sa
dernière branche (`_ =>`, `annee >= …`) ou la dernière période en base
(`date_fin NULL`). `src-tauri/src/veille.rs` **déclare** donc, pour chaque régime,
la dernière année dont tous les barèmes sont intégrés (`integre_jusqu_a`) et ce qui
manque au-delà (`lacunes`). Le front l'affiche sous l'en-tête du résultat, via la
commande `veille_baremes { pays }` (Tauri) / `POST /api/veille_baremes` (web).

Règle : **qui intègre des barèmes met la veille à jour dans le même commit** —
relever `integre_jusqu_a`, retirer les lacunes comblées, ajouter une entrée datée et
sourcée en tête de `JOURNAL` (ce que le visiteur lit dans la veille du Chakrram, avec la date
de dernière évolution des taux de chaque régime, via `journal_baremes`), et redater
`AUDIT_DU` si tout le tableau a été revu. Chaque entrée porte `taux` : `true` si
elle fait évoluer un taux, un plafond ou un barème déjà modélisé (nouvelle année,
hausse, baisse, correction d'une valeur fausse), `false` pour l'ajout d'un dispositif
ou un relevé « inchangé ». Seules les entrées `taux: true` datent la « dernière
évolution des taux » du bandeau sous le bulletin ; le journal du Chakrram garde
tout. Rien n'y est déduit automatiquement : une date de
dernière modification en base ne prouve pas qu'un taux stable a été revérifié.
Le `match` est exhaustif (un pays ajouté sans veille ne compile pas), et
`fiabilite.rs` exige qu'un pays en retard sur l'année du relevé déclare ses lacunes.

## Lien partageable — fragment `#brut=…`

`_construireFragment` / `_restaurerDepuisLien` (`src/main.js`). Chaque ligne du
menu « + » s'écrit `type:montant[:clé=valeur;clé=valeur]` dans `rem` : elle part
si elle a un montant OU des options (`l.opt` : semaines du relevé, date d'un
férié, jours d'un forfait, astreinte, aménagement, avantages en nature, lignes
après le net). Dans une valeur, `% , : ; = & # +` et les blancs sont échappés
(`_lienOptEnc`), vrai/faux s'écrivent `~t`/`~f` ; clés `\w{1,12}`, 30 options
et 60 caractères par valeur au plus. Les compteurs de congés payés saisis
partent dans `cp` (même écriture). **Qui ajoute un type de ligne l'ajoute à
`_lienRemTypeValide`**, sinon le lien le perd en silence.

## Pays côté front — table `PAYS`, devise de saisie

`PAYS` (`src/main.js`, en tête) est la SEULE déclaration des régimes côté front :
`id` (suffixe des cases `d-`/`m-`, clé des liens partagés), `back` (valeur de
`pays` pour le moteur), `nom`, `devise` (absente = euro), `extra` (derrière
« + autres pays »). `TOUS_PAYS`, `PAYS_EXTRA`, `VEILLE_NOMS`, `DEVISE_SAISIE`,
`_estEtranger`, `_paysCoche` en sont déduits. Ajouter un pays côté front = une
ligne dans `PAYS` + ses deux cases dans `index.html` ; ne JAMAIS recréer de liste
à la main ni de variable `isX` par pays.

Chaque régime calcule dans SA devise : le montant du formulaire suit donc le pays.
La devise de `PAYS` doit coïncider avec celle que le back pose sur le bulletin. La
Bulgarie dépend de la date : lev pour une paie 2025, euro dès 2026.

Au changement de pays, `_majDeviseSaisie` reconvertit le montant D'ORIGINE (et les
primes en montant), jamais la dernière conversion : revenir au pays de départ rend
exactement la saisie. Un champ ressaisi (main, lien, ESAT) devient la nouvelle
origine. Une restauration de lien pose la devise sans convertir.

Cours : commande `taux_change` (Tauri) / `POST /api/taux_change` (web),
`src-tauri/src/change.rs`. Cours de référence BCE du jour via Frankfurter (sans
clé, quotidien — pas de temps réel), cache mémoire 6 h, dernier cours connu servi
en cas de panne. AED déduit de l'USD (ancrage 3,6725) ; BGN au taux irrévocable
1,95583. Ne touche JAMAIS au calcul d'un bulletin : ce n'est qu'une aide de saisie.

## Histoire des cotisations — anecdotes

`src-tauri/src/anecdotes/` associe à un **code** de cotisation un texte fixe :
origine, acteurs, controverses. `generer_bulletin` l'accole à l'explication derrière
U+0002 ; le front le détache dans `extractAidePosteDetail` (AVANT le détail aide au
poste derrière U+0001, sinon le JSON de ce dernier casse) et l'affiche dans un bloc
« HISTOIRE ». L'explication reste le texte technique et chiffré, l'anecdote ne porte
ni placeholder ni valeur du mois.

Même règle que pour les taux : **rien d'inventé**. Seuls des faits établis ; un code
sans anecdote sûre n'en reçoit pas.

Toute ligne d'un bulletin français (privé, ESAT, FPT) a son anecdote : le test `chaque_cotisation_francaise_a_son_anecdote` (`tests/regles_fr.rs`) échoue sinon. Les variantes d'une même cotisation (tranche, seuil, saisie, FPT) renvoient à l'anecdote de la famille dans `anecdote()` (`mod.rs`). Chaque nom, date et chiffre est vérifié sur une source avant intégration.

Six langues, un fichier par langue (`fr.rs` fait référence ; `en/de/nl/it/es.rs` en
sont des traductions fidèles, rien d'ajouté). **Qui ajoute une anecdote l'ajoute dans
les six fichiers** : le test `memes_codes_dans_toutes_les_langues` exige les mêmes codes
partout. Une langue inconnue ne reçoit RIEN (pas de repli français au milieu d'un
bulletin traduit). Le bloc front porte `trad-skip` : pas de MyMemory par-dessus.

## Pages publiques — référencement (`src-tauri/src/pages/`)

Le simulateur est une application d'une seule page : un moteur de recherche n'y
voit qu'un formulaire, et la plupart des robots d'IA n'exécutent pas le
JavaScript. Le serveur web (seul ; pas le bureau) sert donc des pages HTML
complètes, lisibles sans script, tirées des MÊMES sources que le moteur :

- `/taux/{annee}` (`taux.rs`) : SMIC, plafonds, seuils d'effectif, taux du privé
  et de la FPT, réduction générale, lus dans `plafond_reference`, `cotisation_taux`,
  `allegement_param`. Années servies : `PREMIERE_ANNEE` à `integre_jusqu_a` (France)
  + 1 ; `/taux` redirige vers la dernière année intégrée. **Une année non intégrée
  ne publie que ce qui COMMENCE en base dans l'année** ; le reste est montré daté
  du 31 décembre précédent, jamais comme valeur de l'année demandée.
- `/veille` et le flux Atom `/veille.xml` (`journal.rs`) : `veille::JOURNAL` et
  `veille_tous()`. L'ancre d'une entrée est sa date + son régime + une empreinte
  FNV de son texte : stable quand le journal s'allonge par le haut.
- `/methode`, `/mentions-legales`, `/sitemap.xml` (`statiques.rs`). La page
  méthode décrit les règles de ce fichier (valeurs datées, golden, veille) : qui
  en change une la relit.
- `/confidentialite` (`statiques.rs`) : ce que chaque module reçoit, conserve et
  transmet. **Qui ajoute un traitement** (route qui écrit en base, appel à un
  tiers, clé `localStorage`/`sessionStorage`, IP lue ou journalisée) **met cette
  page à jour dans le même commit.** Le pied de page du simulateur y renvoie et
  n'affirme que ce qui est vrai : ni compte, ni cookie, ni mesure d'audience.

Règles :
1. **Rien n'y est retapé.** Montrer une cotisation de plus = une ligne dans
   `PRIVE` ou `FPT` (libellé, assiette et taux viennent de la base) ; un seuil cité
   dans une condition s'écrit `{CODE}` et vient de `plafond_reference`.
2. Un taux propre à l'entreprise (AT/MP, versement mobilité) est `variable` : la
   valeur par défaut du simulateur n'est jamais publiée comme un taux officiel.
3. Les notes de la base sont débarrassées des renvois internes (« voir TX_… »,
   « migration NNNN ») par `note_publique`, testée.
4. Nom public unique : « Paye ton bulletin » (`NOM_SITE`) ; adresse canonique
   `https://www.payetonbulletin.fr` (`SITE`). Xenna est le nom du moteur.

Côté serveur : compression Brotli/gzip (`CompressionLayer`) ; `Cache-Control` posé
par `cache_et_indexation` (`/assets/` immuables, autres statiques 7 jours, accueil
revalidé, pages publiques 1 h) ; `X-Robots-Tag: noindex` sur `*.cleverapps.io`,
qui n'est PAS redirigée (elle sert à vérifier un déploiement, voir plus haut).
L'accueil (`index.html`) porte titre, description, URL canonique, JSON-LD
`WebSite` + `WebApplication`, un `<h1>` et des liens de pied vers ces pages.
Tests : `cargo test --lib pages`.

## CV animé — page non listée (`src-tauri/src/pages/cv.rs`)

Le CV de l'auteur, servi par le serveur web à `cv::CHEMIN`. Néon vectoriel,
**tout composé en Rust** : HTML, tracés SVG (géométrie et longueurs de trait
calculées au rendu), durée du poste en cours recalculée à chaque requête, feuille
de style. **Aucun JavaScript ni WebAssembly** : les animations sont du CSS
(environ 36 Ko, 10 Ko compressés).

1. **Le contenu ne s'invente pas.** Expériences, formations et compétences
   viennent de ce que l'auteur a fourni ; une compétence affichée doit se lire
   dans une expérience.
2. **Rien ne dépend d'une animation pour apparaître.** Les états de départ
   (opacité nulle, trait non tracé) ne sont posés que dans les blocs qui lancent
   l'animation : `prefers-reduced-motion: no-preference` pour le chargement,
   `@supports (animation-timeline: view())` en plus pour le défilement.
3. **Non listée** : absente du plan du site (test), `noindex` en balise et en
   en-tête. Ce n'est pas une protection : le dépôt est public.
4. **Feuille d'impression** : CV papier sur fond blanc, deux pages A4, LinkedIn
   repris en en-tête.
5. **Accueil** (`.accueil`) : bouton du CV ATS, compte à rebours de 4 s en CSS
   (`@property --s`, anneau dont la circonférence est calculée en Rust), et
   « comment ce CV est animé » avec le poids RÉEL de la page (mesuré après rendu).
   Avec animations, voile plein écran qui s'efface seul ; toutes les animations
   de l'en-tête partent à `--depart`. Sans, simple bandeau en tête de page.
6. **CV ATS** (`cv_ats.rs`, `cv::PDF_ATS`) : le même contenu en PDF une colonne,
   texte extractible (une ligne par objet, espaces comprises), moteur PDF commun,
   deux faces Liberation Sans. Servi `inline` (aperçu, jamais de téléchargement
   imposé), recomposé une fois par jour au plus. Graphie de recherche pour l'ATS :
   « Silae », « vers » au lieu de « → ».
7. **Coordonnées personnelles hors du code** : e-mail et téléphone du PDF ATS
   viennent de `CV_EMAIL` et `CV_TELEPHONE` (variables d'environnement du
   serveur ; absentes = omises). Le dépôt est public : un test refuse tout
   e-mail ou numéro écrit en dur dans `cv.rs` / `cv_ats.rs`.

Attention aux noms de classe : la feuille est commune à toute la page, deux
fois déjà un nom générique (`metier`, `intro`) a contaminé un autre bloc.

Tests : `cargo test --lib pages::cv` (page et PDF).

## Module DSN — extrait de déclaration annoté

`src/dsn.js` traduit un bulletin **France privé** déjà calculé en extrait de DSN
mensuelle (norme NEODeS, cahier technique CT2026.1) et l'affiche en bas de
bulletin — vues bureau et mobile — sous quatre onglets : **annoté** (chaque ligne
avec le libellé officiel de sa rubrique et la signification de sa valeur),
**fichier brut** (copiable), **tous les codes** (les listes fermées complètes,
valeur retenue surlignée, plus la table CTP Urssaf), **lacunes**.

Trois règles à respecter en y touchant :

1. **Le module est côté front, et c'est délibéré.** La DSN n'est pas un calcul
   mais une traduction d'un bulletin déjà produit par Rust. Le PAS en fait
   partie (`b.pas`, calculé par `calculs/pas.rs` sur la grille datée en base,
   migration 0140) ; seule la date du formulaire ne vit que côté front.
2. **Les tables de référence sont GÉNÉRÉES, pas retapées** (libellés de blocs et
   de rubriques, listes de valeurs autorisées, codes de cotisation). Ne pas les
   corriger à la main : revenir à la source (cahier technique NEODeS ; table CTP
   en open data sur `open.urssaf.fr`, dataset `histocodestypescsv`).
3. **Aucune valeur inventée.** Ce que le simulateur ne sait pas est ABSENT de
   l'extrait et déclaré dans l'onglet « lacunes ». Le fichier est marqué envoi de
   test (S10.G00.00.005 = 01), les identifiants sont des zéros non attribuables
   (SIREN 000000000 : clé de Luhn valide, jamais attribué par l'Insee) et
   l'individu est déclaré sous NTT, pas sous NIR — conduite normative correcte
   quand ni NIR ni NIA ne sont connus, pas un pis-aller.

Le panneau se **monte à la demande** (premier clic) : le glossaire complet pèse
près de 2 000 lignes de tableau, inutile de les poser dans le DOM à chaque
calcul. Le conteneur porte `trad-skip` : la terminologie officielle ne passe pas
par le traducteur automatique.

Le bouton n'apparaît que pour `pays === 'france'`. La fonction publique parle un
autre dialecte de la norme (rubriques `[FP]`, régimes CNRACL/SRE/RAFP,
cotisations de la série 300) : ce serait un second mapping, pas une variante.

## Module « bulletin de paie PDF » — bas de bulletin

Le bouton **⇩ BULLETIN DE PAIE PDF** siège à droite du bouton DSN, dans la barre
`.dsn-actions` (`src/dsn.js`, paramètre `opt.actions` — dsn.js aligne, main.js
possède le bouton). Il produit le bulletin **dans la présentation d'un bulletin
réel de logiciel de paie** (Silae, relevé sur un bulletin de septembre 2026),
plus une annexe détaillant ligne à ligne ce que la grille regroupe.

**Rien ne se télécharge sans un geste explicite de l'utilisateur** (bulletin comme
contrat) : le PDF s'ouvre dans un onglet d'aperçu (`afficherApercuPdf`, `src/main.js`)
surmonté d'un bouton « Télécharger ». L'onglet est ouvert au clic, AVANT tout
`await` (sinon bloqué comme popup) ; s'il ne s'ouvre pas, un lien cliquable
s'ajoute au message d'état (`lienPdfSecours`), jamais un téléchargement forcé. La
CSP du serveur web porte `frame-src 'self' blob:` pour cet aperçu.

Quatre règles à respecter en y touchant :

1. **Le regroupement est côté front** (`src/bulletin_pdf.js`), au même titre et
   pour la même raison que la DSN : ce n'est pas un calcul mais une traduction
   d'un bulletin déjà produit par Rust. Le back (`src-tauri/src/paie_pdf/`) ne
   sait ni ce qu'est une cotisation ni ce qu'est un net social — il place une
   grille et son pied sur une page A4. **Toutes les valeurs lui arrivent déjà
   formatées** : il n'arrondit rien.

   Disposition reprise du bulletin réel : en-tête employeur (raison sociale,
   adresse, Siret, Code Naf, Urssaf), blocs du salarié (matricule ; emploi et
   classification ; entrée et ancienneté), convention collective, cadre
   d'adresse gris clair pour l'enveloppe à fenêtre. Puis une **grille à hauteur
   fixe** — *Éléments de paie · Base · Taux · À déduire · À payer · Charges
   patronales* (base, taux, montant sous un seul titre), en-tête gris anthracite (bulletin
   monochrome, pour l'impression noir et blanc),
   filets verticaux jusqu'au pied — et un **pied fixe** : cumuls *Mensuel /
   Annuel* (heures, heures supp., brut, plafond S.S., net imposable, charges
   patronales, coût global, total versé, allègements), compteurs de congés N-1 /
   N, encadré « Net payé », mention légale. Chiffres à la manière du logiciel :
   point décimal, espace des milliers, taux en % à quatre décimales sans le
   signe. Cotisations regroupées par risque (Santé, Retraite…) ; un groupe d'un
   seul poste tient sur une ligne en gras (Famille, Assurance chômage, CSG) ;
   des lignes du moteur de même assiette fusionnent (CEG avec la tranche 1,
   régime local avec la maladie, AGS avec le chômage). Une grille trop longue
   continue page suivante avec son en-tête ; le pied n'est imprimé que sur la
   dernière page. Largeurs : `CHIFFRES_GRILLE`, `PIED_PROPORTIONS`,
   `CHIFFRES_ANNEXE` (`mise_en_page.rs`). Le plafond S.S. vient de la commande
   `plafond_ss` (Tauri et `POST /api/plafond_ss`).
2. **La date de bascule des modèles réglementaires reste déclarée une seule
   fois, dans `MODELE_BASCULE`** (modèle *adapté* jusqu'au 31/12/2026, modèle
   *définitif* seul autorisé au 1er janvier 2027 : article 1 de l'arrêté du
   25 février 2016 dans sa rédaction de l'arrêté du 31 janvier 2023, obligation
   reportée par les arrêtés du 25 juin 2024 et du 11 août 2025). **La grille suit
   la date de paie** (`groupesPour`) : `GROUPES_ADAPTE` (présentation Silae)
   avant, `GROUPES_RENOVE` (libellés du texte, AT/MP sous Santé) à partir de la
   bascule ; l'écran (« comme sur mon bulletin ») et le PDF lisent la même. La
   prévoyance cadre 1,50 % y va en « Cotisations statutaires ou prévues par la
   convention collective » (choix de l'utilisateur). La fonction publique garde
   la grille adaptée.
3. **Aucune valeur inventée, et ce qui manque le dit.** L'employeur, le SIRET,
   l'URSSAF, la classification et l'adresse du salarié sont TIRÉS AU SORT via
   `_ctAleatoire()` — d'où le filigrane SPÉCIMEN et la note en bas de grille. La
   convention collective imprimée est celle du CALCUL (IDCC 0016 ou « Néant —
   régime légal »), et la date d'entrée est recalée sur l'ancienneté des
   Paramètres. Ce qu'un mois isolé ignore reste vide : ligne « Annuel » des
   cumuls. Les compteurs de congés N-1 / N viennent du congé payé du mois
   (`b.conges.compteurs`, saisis dans le panneau « Congé payé » ou estimés par
   le moteur, `calculs/conges_payes.rs`) ; sans congé payé, N est estimé
   (2,5 j ouvrables par mois depuis le 1er juin) et N-1 reste vide. L'annexe
   dit lesquels sont saisis ou estimés et donne la liste, avec ce que le
   simulateur ne modélise pas (FNAL, versement mobilité…). Une cotisation
   qu'aucun groupe ne reconnaît atterrit sous « Autres contributions dues par
   l'employeur » plutôt que de disparaître.
4. **La fonction publique territoriale a son propre cartouche** (collectivité,
   grade, statut au lieu de la convention collective) et l'annexe rappelle que
   le modèle du code du travail ne lui est pas applicable.

L'identité fictive est tirée **une fois par session** (`_bpIdent`) : deux PDF
engendrés à la suite doivent sortir du même employeur, sinon le document change
de tête à chaque clic et on ne sait plus ce qu'on compare.

Le bouton n'apparaît que pour `france` et `fonction_publique` — le modèle
réglementaire du bulletin est une notion française, il n'a pas de sens pour les
42 autres régimes.

## Module RH « Gaabrielle » — contrat de travail

La vue `contrat` (`index.html`, `<div class="view-contrat">` ; `src/main.js`,
section « Contrat de travail », préfixe CSS `ct-`) compose un contrat français :
saisie exhaustive (employeur, salarié, contrat, poste, rémunération), catalogue de
20 clauses cochables et réordonnables, aperçu temps réel, puis PDF fabriqué par le
back Rust.

Deux règles à respecter en y touchant :

1. **`CT_CHAMPS` est la seule déclaration d'une information.** Chaque entrée
   produit à la fois le champ de saisie, la variable `{{cle}}` utilisable dans les
   clauses, et le libellé affiché tant que rien n'est saisi. Ajouter une
   information, c'est ajouter une ligne — pas trois.
2. **La numérotation des articles est le rang parmi les clauses cochées**, jamais
   un numéro stocké. Décocher un article ne laisse donc pas de trou, et les renvois
   `{{ref:cle}}` suivent tout seuls (ou affichent `[ARTICLE NON RETENU]`).

Le front assemble, numérote et substitue ; le Rust ne fait que la composition
typographique. Ne pas dupliquer le catalogue de clauses côté Rust : les clauses
sont éditables par l'utilisateur, la vérité est donc côté front.

**Le formulaire s'ouvre garni au hasard** (`_ctAleatoire`) : un contrat vide ne
montre rien de la mise en page. Les valeurs sont cohérentes entre elles — dates
ordonnées, taux horaire déduit du brut mensuel et de la quotité, essai et préavis
selon le statut. « Vider le brouillon » rend l'état vierge, celui où chaque clause
affiche le libellé de l'information qu'elle attend. Le bouton 🎲 rejoue un tirage.

Contenu des clauses volontairement loufoque (futur proche dystopique) : cette
itération sert à éprouver la mise en page, pas à produire un contrat opposable.
Le fond des valeurs tirées au sort emprunte à la fantasy européenne, dans le
registre de l'effectif de Gaabrielle.

## Fin de contrat — bouton « −1 » de Gaabrielle (`src-tauri/src/fin_contrat/`)

Un clic sur une ligne du tableau (ou sur des initiales) sélectionne un salarié ;
**−1** produit, à la date de sortie et pour le motif choisis à côté
(voir la liste ci-dessous), un seul PDF ouvert en aperçu :
reçu pour solde de tout compte, certificat de travail, notice de portabilité santé
et prévoyance. Chaque page porte un filigrane « SPÉCIMEN » gris clair EN FOND
(tracé en premier : ces documents n'ont pas d'aplat qui le mangerait). Employeur
fictif = `bpIdentite()`, le même que le bulletin PDF. Commande
`generer_fin_contrat_pdf` (Tauri) / `POST /api/generer_fin_contrat_pdf` (web).
Tests : `cargo test --lib fin_contrat` et `cargo test --test fin_contrat`.

Six motifs (licenciement, rupture conventionnelle, démission, fin de CDD, départ
volontaire et mise à la retraite) et trois sélecteurs à côté du bouton : préavis
effectué ou non (dispense de l'employeur : indemnité compensatrice), méthode de
prorata d'un mois incomplet (jours calendaires, ouvrés, ouvrables, hors fêtes
légales de L3133-1), indemnité négociée au-delà du minimum légal, jours du forfait annuel pour un cadre au forfait jours (mois incomplets au salaire journalier du
forfait), montant annuel du 13e mois (proratisé en
jours calendaires de présence dans l'année civile, méthode choisie par l'utilisateur, la
loi étant muette). Un champ sans objet pour le motif est caché et n'est pas envoyé.

1. **Tout vit côté Rust** (`calcul.rs`, `document.rs`, `mise_en_page.rs`), à
   l'inverse du contrat : ce sont des calculs de droit, et le net vient de
   `generer_bulletin` (salaire ou préavis du mois + précarité + indemnité de
   congés + part de l'indemnité de rupture soumise à cotisations, celle-ci en
   CSG sans abattement via `Salarie::csg_sans_abattement`, interne).
2. **L'indemnité de rupture est ventilée** (`ventiler`) : parts exonérées
   d'impôt, de cotisations et de CSG/CRDS, emboîtées, en multiples du PASS de
   l'année de sortie (F987, F31539, F13965). La part exonérée de cotisations
   mais soumise à la CSG/CRDS est taxée à part (100 %, non déductible) ; la
   contribution patronale de 40 % de la rupture conventionnelle est imprimée
   sous le net, à la charge de l'employeur.
3. **Ce qui ne se déduit pas de l'effectif est une hypothèse imprimée** sur le
   reçu (salaire constant, congés N-1 soldés, rien pris sur N, pas de
   convention collective, PAS au taux par défaut, plafond non proratisé).
4. **Les cas que ces hypothèses couvrent mal sont refusés**, pas chiffrés :
   rupture conventionnelle avant 8 mois d'ancienneté ou entre 62 et 64 ans (âge
   légal selon la génération), départ volontaire avant 64 ans, mise à la
   retraite avant 67 ans, CDD de plus de 18 mois (L1242-8-1), préavis non
   effectué dont la durée n'est pas modélisée.
5. **Textes vérifiés** : code.travail.gouv.fr (L1234-1, L1234-9, R1234-1/2/4,
   L1234-19/20, D1234-6/7, L3141-24/28, L3133-1, L1242-8-1, L1243-8/10,
   L1237-5/9), service-public F20744 (portabilité, loi Évin), F987, F19030,
   F31539, F13965, F13966, F24660, F24661, F40. L'article L911-8 lui-même n'a
   pas été relu (Légifrance refuse les robots) : rien n'est imprimé qui ne
   figure pas dans F20744 (ni gratuité, ni arrondi de la durée, ni plafond des
   indemnités de prévoyance). **Non relus** (BOSS) et donc déclarés sur le
   reçu : prorata du plafond, régime social de la précarité, date d'effet du
   taux de 40 %, contribution sur la mise à la retraite.

## Code de conformité et prototype « Vérifhash »

Bouton **⎔ CODE DE CONFORMITÉ** à côté du bouton PDF (France et FPT, web seulement) ;
le même code est imprimé en tête de l'annexe du PDF. Il atteste qu'un bulletin a
été produit par Xenna Paie, dans telle version (`CARGO_PKG_VERSION`), à tel instant,
avec telle saisie — **pas qu'il soit juste**. Le prototype « Vérifhash » (menu des
prototypes, vue `.view-verifhash`) l'ouvre et restitue tout en clair.

Ce n'est pas un hash : c'est un scellé autoportant (`src-tauri/src/conformite.rs`) —
JSON du bulletin compressé (deflate), chiffré et authentifié AES-256-GCM sous une clé
dérivée (HMAC) d'`ENCRYPTION_KEY`, préfixe `XP1.` (aussi donnée associée), base64url.
Routes `POST /api/conformite_sceller` et `/api/conformite_verifier` (quota des calculs).

1. **Rien n'est stocké** : le code contient tout. Changer `ENCRYPTION_KEY` rend
   invalides tous les codes déjà émis.
2. **Le serveur scelle son propre calcul**, refait à partir de la saisie
   (`_lastCalcReq`), jamais un bulletin envoyé par le navigateur.
3. **Le vérificateur tolère le copier-coller** : il cherche `XP1.` dans le texte
   collé, lit les groupes de 16 caractères et essaie les longueurs candidates ;
   seule la bonne passe l'authentification GCM. Testé avec le texte réel d'un PDF.
4. Pas sur le bureau Tauri : la clé est celle du serveur, un code produit hors
   ligne ne serait vérifiable nulle part.
5. **En QR code** (`src-tauri/src/qr.rs`, crate `qrcodegen`) : la réponse de
   `conformite_sceller` porte `qr` — octets du code, nombre de QR et plus grand
   symbole à chaque niveau de correction (L, M, Q, H), SVG des symboles en L. Au-delà
   de 2 953 octets (version 40, L), le code est coupé en parts égales, un QR par
   part. Visualisation de taille seulement : Vérifhash ne lit pas encore les QR.

Tests : `cargo test --lib conformite` et `cargo test --lib qr`.

## Module « Amphipoolis » — discussion sous pseudonyme, modérée (prototype)

Crate à part `amphipoolis/` (même montage que `meliinda/` : `path = "../amphipoolis"`
dans `src-tauri/Cargo.toml`, copiée à `/amphipoolis` par le Dockerfile), branchée
dans `src-tauri/src/bin/web.rs` ; front dans `src/amphipoolis.js`, vue
`.view-amphipoolis` de `index.html`, entrée « Amphipoolis » du menu des prototypes (burger → Prototypes).
Web uniquement. Tables `amph_*` créées au démarrage dans la base partagée.

Règles portées par le serveur — le front ne fait que les montrer :

1. **Pseudonymat strict.** Pseudonyme + phrase secrète (Argon2id), aucun e-mail,
   aucune IP en base ; jetons de session stockés hachés (SHA-256). Unicité du nom
   insensible à la casse. Tout dépôt (pseudonyme, sujet, message) exige une
   preuve de travail ALTCHA neuve (anti-rejeu) et un champ piège `site` vide
   (`exiger_humain`). La preuve est vérifiée par une fonction que `web.rs` passe
   à la crate (`Captcha`) : le secret reste côté Xenna. Le front la calcule
   d'avance dès qu'une saisie commence (`preparerPreuve`), l'envoi reste instantané.
2. **Tout texte est modéré.** Sujet (titre + premier message) et message naissent
   `attente` ; un seul modérateur publie ou refuse (motif parmi une liste fermée,
   visible du seul auteur). `UPDATE … WHERE statut = 'attente'` : le premier qui
   tranche l'emporte, le second reçoit 409.
3. **Rôle fixé à la création** (participant ou modérateur), un pseudonyme de
   chaque rôle par IP et par 24 h. Le plafond vit en mémoire (empreinte de
   l'IP + rôle), jamais en base : `web.rs` pose l'IP dans les extensions
   (`IpClient`) pour la seule route `/creer`. Un modérateur ne tranche jamais
   ses propres textes (contrôle dans la requête SQL, pas seulement côté front).
4. **Pseudonyme refusé** : `etat = 'a_renommer'`, nom ajouté à `amph_noms_reserves`
   (plus personne ne peut le prendre), masqué partout (« pseudonyme retiré ») ; son
   titulaire ne peut plus écrire ni modérer avant d'en choisir un autre. Les textes
   suivent : ils sont rattachés à l'id du pseudonyme, pas au nom.
5. **Durée de vie** (`expire_le`, horodatages à format fixe `…Z` car comparés
   comme chaînes) : publié, un texte vit 7 jours ; chaque +1 d'un autre pseudonyme
   (un par texte, `amph_plus1`) ajoute 7 jours, plafonné à 30 jours après la
   publication. Refusé ou jamais modéré : 7 jours. Un sujet expiré reste tant
   qu'une réponse vit. `db::purger` tourne au démarrage puis toutes les 10 min
   (+1 et journal orphelins compris) ; les pseudonymes et noms réservés restent.
6. **Super administrateur, en dernier recours.** Le panneau admin
   (`/archives-bareme-1997`, section « Amphipoolis — modération supérieure »)
   liste tous les sujets et messages, quel que soit leur statut, sous le vrai nom
   des pseudonymes, et supprime définitivement un message ou un sujet (avec toutes
   ses réponses, +1 et journal compris), même publié. Les fonctions vivent dans
   `amphipoolis/src/admin.rs` ; les routes, derrière le JWT admin, dans
   `src-tauri/src/admin/routes.rs` — la crate n'a pas d'authentification admin.
   Valider ses propres textes avec deux pseudonymes distincts (participant puis
   modérateur) est VOULU : c'est ainsi qu'on teste, et les règles affichées le disent.

Quotas (`web.rs`) : création/entrée bornées comme les autres connexions ; seuls
les POST de sujets/messages sont bornés (les GET servent le rafraîchissement :
2 s dans un fil, 5 s ailleurs). Un modérateur connecté est veillé toutes les
15 s même hors de la vue et onglet caché (`amphVeille`, lancé au chargement du
site) : file d'attente dans le titre de l'onglet, « (3) Xenna Paye », et deux
notes brèves à l'arrivée de nouveaux textes (désactivables, « son : oui/non »).

## Module « Aargo » — coffre-fort amnésique, chiffrement post-quantique (prototype)

Un texte de 300 caractères au plus, sous deux clés : une phrase secrète choisie
par l'utilisateur et une **clé du coffre** (`AARGO1-` + 32 octets en base64url)
remise une seule fois. Entrée « Aargo » du menu des prototypes ; vue
`.view-aargo` (préfixe CSS `ag-`), front `src/aargo.js` + `src/aargo/noyau.js`.
Web seulement.

1. **Le chiffrement se fait dans le navigateur.** Crate à part `aargo/`
   (libcrux-ml-kem en ML-KEM-1024, Argon2id 64 Mio, XChaCha20-Poly1305,
   HKDF-SHA-512), compilé en WebAssembly SANS wasm-bindgen : le module n'importe
   rien, le hasard vient de `crypto.getRandomValues`. Le `.wasm` est COMMITÉ
   dans `src/aargo/aargo.wasm` (le Dockerfile ne compile que le front et le
   serveur) : qui modifie `aargo/` relance `npm run build:aargo` puis
   `npm run build`. La CSP porte `'wasm-unsafe-eval'` pour lui.
2. **Le serveur ne voit que des octets opaques** (`src-tauri/src/aargo.rs`,
   table `aargo_coffres` créée au démarrage) : identifiant dérivé de la clé du
   coffre, SHA-256 de la clé d'accès, capsule ML-KEM, nonce, chiffré. Il fait
   respecter 48 h (purge toutes les 10 min), la lecture unique
   (`DELETE … RETURNING`) et l'autodestruction au 5e essai raté.
3. **Amnésie** : aucune IP, aucun journal du contenu, `secure_delete` sur la
   base (`db/mod.rs`, toutes tables), point de contrôle du journal après chaque
   destruction. « Introuvable » ne distingue pas clé fausse, ouvert, détruit,
   expiré.
4. **Honnêteté affichée** : ML-KEM n'ajoute pas de secret au-delà de la clé du
   coffre ; il en fait une vraie clé privée post-quantique. Une ouverture
   réussie détruit le coffre avant le déchiffrement (connexion perdue = texte
   perdu).

Tests : `cargo test --release` dans `aargo/` (cryptographie), `cargo test --lib aargo`
dans `src-tauri/` (règles du serveur).

## Module « Potiidée » — jetons de gratitude entre collègues (prototype)

Simulation sur l'effectif fictif de Gaabrielle (`GAAB_EMPLOYES`, passé tel quel à
`potiInit`) : le visiteur donne des jetons motivés par écrit, convertis en prime
exceptionnelle, et voit ce qu'ils coûtent à l'employeur. Entrée « Potiidée » du
menu des prototypes ; front `src/potiidee.js` (préfixe CSS `poti-`), vue
`.view-potiidee`. Règles et chiffres dans `src-tauri/src/potiidee.rs`, commande
`potiidee_bilan` (Tauri) / `POST /api/potiidee_bilan` (web), test
`cargo test --test potiidee`.

1. **Sans état.** Le front renvoie à chaque changement l'effectif et la liste
   complète des jetons ; le serveur revalide tout (budget 5 remerciements + 1
   reconnaissance, motif de 10 à 280 caractères, destinataire dans l'effectif)
   et refait le bilan. Les jetons restent dans le navigateur (`poti.dons`).
2. **Aucune valeur en dur côté front** : budget, valeur des jetons (5 € et 25 €
   brut) et bornes du motif arrivent dans `bilan.regles`.
3. **Le coût est mesuré, pas estimé** : bulletin France du collègue avec la prime
   moins le même sans, par `generer_bulletin`. La réduction générale perdue
   explique qu'un euro de prime coûte davantage sur un petit salaire.
4. Le statut cadre est déduit de l'intitulé du poste (fictif) : l'effectif de
   Gaabrielle ne le porte pas.

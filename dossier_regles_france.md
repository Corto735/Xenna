# Xenna Paie — Dossier des règles de paie France à couvrir

> Inventaire des règles de paie françaises **appliquées dans un recueil de
> 36 bulletins d'exercice corrigés (édition 2026)** et **absentes ou incomplètes**
> dans le moteur France de Xenna. Phase de **documentation préalable** : aucune
> migration ni code Rust n'est encore modifié.
>
> Établi le 16/12/2026.
>
> **Le recueil sert à détecter des cas, pas de source.** Ce n'est ni un texte
> officiel ni un barème publié. Chaque valeur citée ici devra être reprise du
> texte officiel (BOSS, Légifrance, Urssaf, Agirc-Arrco) dans la migration qui
> la pose, avec sa source. Aucun énoncé, corrigé ou extrait du recueil n'entre
> dans le dépôt : seules les règles de droit, qui n'appartiennent à personne.

## Légende

| Statut | Sens |
|---|---|
| `COUVERT` | Xenna le simule déjà correctement. |
| `PARTIEL` | Simulé, mais simplifié ou incomplet par rapport au cas. |
| `ABSENT` | Non simulé. |
| `ERREUR` | Simulé, mais le résultat actuel est faux. À corriger en priorité. |
| `CORRIGÉ` | Était `ERREUR` ou `PARTIEL`, corrigé depuis (date dans la section). |

---

## 1. Ce que Xenna couvre déjà

| Règle | Où |
|---|---|
| Tranches T1/T2, PMSS proratisé au temps partiel | `cotisations.rs` (`pmss_proratise`) |
| Taux réduits maladie et famille, avec les seuils historiques (2,5 puis 2,25 SMIC ; 3,5 puis 3,3 SMIC) | `cotisations.rs`, migration 0130 |
| Réduction générale 2026 (Tmin, Tdelta, P = 1,75, seuil 3 SMIC, SMIC gelé au 1er janvier) | `fillon_coeff`, migrations 0014, 0104 |
| Réduction générale et tranches régularisées sur les cumuls de 12 mois saisis un à un (lot E) | `annee.rs` |
| Heures supp. et compl. : majorations, réduction salariale 11,31 %, déduction patronale, exonération d'impôt | `heures_sup.rs` |
| Heures supp. structurelles (horaire au-delà de 35 h) | `heures_supp_struct_*` |
| Maladie, AT/MP, sans solde : IJSS, carence, maintien légal ou IDCC 0016, subrogation, garantie du net | `absence.rs`, `bulletin.rs` |
| Absences valorisées en heures réelles, jours ouvrés/ouvrables moyens, calendaires | `absence.rs` |
| Congés payés : maintien contre dixième, le plus favorable | `conges_payes.rs` (assiette simplifiée, voir § 3) |
| Avantages en nature : repas (cantine), logement (pièces, participation), véhicule, NTIC, autres | `avantages_nature.rs` |
| PAS : taux personnalisé, grille neutre (métropole et outre-mer), abattement du contrat court | `pas.rs` |
| Alsace-Moselle, entreprise adaptée, ESAT, fonction publique territoriale | modules dédiés |
| Contrôle du salaire de base inférieur au SMIC (alerte) | `alertes.rs` |

---

## 2. Erreurs et oublis du moteur actuel (à corriger d'abord)

Ce lot change des montants **déjà affichés**. Chaque correction modifie le golden France (`tests/golden.rs`), avec sa source.

**Fait le 16/12/2026 : E1 à E6 et E8** (migration 0156, `calculs/effectif.rs`, `tests/regles_fr.rs`, entrée du journal de veille). Le golden France n'a pas bougé : son bulletin réel n'a ni heures supp., ni prévoyance, ni plus de 4 PASS, ni 50 salariés. L'effectif se saisit désormais en nombre de salariés ; les anciennes tranches restent lues. Restent E7 (lot B) et, pour E6, le câblage de l'APEC et de la taxe d'apprentissage au bulletin (lots B et C).

| # | Statut | Constat | Règle |
|---|---|---|---|
| E1 | `CORRIGÉ` | Le SMIC de la réduction générale n'est pas majoré des heures supp. et compl. Le brut inclut les heures, le SMIC non : la réduction est **sous-estimée** dès qu'il y a des heures supp. (structurelles comprises). | CSS D241-7 : SMIC annuel calculé sur la durée légale **augmentée des heures supp./compl. rémunérées**, hors majorations. Soit SMIC × ratio + heures × SMIC horaire. |
| E2 | `CORRIGÉ` | La CSG/CRDS sur les heures supp. est ventilée comme le reste (6,8 % déductible). Une heure exonérée d'impôt porte une CSG/CRDS **entièrement non déductible** (9,70 %). Le net imposable est donc faux dès qu'il y a des heures supp. | CGI art. 81 quater et 154 quinquies ; CSS L136-1-1. Une ligne « CSG/CRDS sur HS/HC » à part, assiette = heures × 98,25 %. |
| E3 | `CORRIGÉ` | L'assiette CSG/CRDS ne réintègre pas les contributions patronales de prévoyance et de santé. Pour un cadre, la prévoyance minimale 1,50 % **déjà calculée** manque à l'assiette. | CSS L136-1-1 : assiette = brut × 98,25 % + contributions patronales de prévoyance complémentaire (sans abattement). |
| E4 | `CORRIGÉ` | Abattement de 1,75 % appliqué sans plafond. | L'abattement ne joue que jusqu'à **4 PASS** ; au-delà, CSG sur 100 %. Ne concerne que les très hauts salaires. |
| E5 | `CORRIGÉ` | Réduction générale : un seul jeu de paramètres (Tmax 0,3981). Une entreprise de **50 salariés et plus** a un Tdelta différent, car son FNAL est à 0,50 % (0,3821 / 0,4021 en 2026 : majoration de 0,0040, seuil 20 avant 2020 puis 50). | CSS D241-7 ; le coefficient dépend du taux FNAL, donc de l'effectif. |
| E6 | `CORRIGÉ` | Données en base non câblées mais **fausses** : APEC 0,0024 / 0,0036 (soit 0,24 % / 0,36 %, dix fois trop) ; taxe d'apprentissage 0,59 % libellée « solde ». | APEC : 0,024 % / 0,036 %. Taxe d'apprentissage : part principale 0,59 % et solde 0,09 %, deux lignes (CGI 1599 ter A, C. trav. L6241-2). |
| E7 | `PARTIEL` | Coût employeur sous-estimé. Les contributions patronales générales manquent au bulletin (voir lot B). Potiidée et le comparateur de coût héritent de l'écart. | Voir lot B. |
| E8 | `CORRIGÉ` | Exonération d'impôt des heures supp. calculée au prorata net imposable/brut (lacune connue). | Montant exonéré = rémunération des heures moins leurs cotisations salariales déductibles (estimées au taux moyen du bulletin, moins la réduction salariale), dans la limite annuelle de 7 500 €. |

---

## 3. Briques à implémenter, par lot

Chaque lot liste la règle, les cas du recueil qui l'exigent (par numéro de bulletin) et ce que le moteur doit recevoir. Les valeurs sont **à sourcer**, même quand elles paraissent évidentes.

### Lot A — L'entreprise, enfin paramétrable

Aujourd'hui le salarié porte tout. Un bulletin dépend pourtant de l'employeur : effectif, taux AT, versement mobilité, contrats collectifs.

| Règle | Cas | Statut |
|---|---|---|
| **Effectif numérique** (pas trois tranches), avec ses seuils : 11, 50, 250. Il pilote le FNAL, la réduction générale (E5), la formation professionnelle, la PEEC, le forfait social et la déduction heures supp. | tous | `PARTIEL` (tranches HS seulement) |
| **Taux AT/MP saisi** (propre à chaque entreprise ; aujourd'hui fixe à 2,35 %) | tous | `ABSENT` |
| **Taux de versement mobilité saisi** (fixé par la commune, dû à partir de 11 salariés) | tous | `ABSENT` |
| **Mutuelle** : assiette au choix (forfait €, % PMSS, % brut, % brut plafonné T1), part patronale et salariale distinctes, non proratisée en cas d'absence (option) | 1-5, 7-13, 15-22, 24, 27-36 | `ABSENT` |
| **Prévoyance complémentaire** : T1, T2 ou brut, répartition paramétrable (50/50, 55/45, taux distincts) | 1, 2, 4, 5, 7-13, 15-22, 24, 25, 28-30, 32, 34 | `ABSENT` |
| Participation du **CSE** à la part patronale de prévoyance (entre dans le forfait social et l'assiette CSG) | 32 | `ABSENT` |
| Dispense d'adhésion à la mutuelle | 6, 23, 25, 26 | `ABSENT` |
| Contrats en entrée de l'assiette CSG (E3) et du forfait social (lot B) | tous | `ABSENT` |

### Lot B — Les contributions patronales manquantes

Fait le 16/12/2026 (migration 0158, `calculs/contributions.rs`) : FNAL, CSA, dialogue social, formation professionnelle, taxe d'apprentissage (Alsace-Moselle comprise), PEEC, forfait social sur la prévoyance, versement mobilité (taux saisi) ; taux AT saisi (lot A). Restent : CPF-CDD (pas de notion de CDD), contribution supplémentaire à l'apprentissage, imputation de la réduction générale, report en DSN de ces contributions.

Toutes s'imputent en part patronale ; leur absence fausse le coût employeur (E7).

| Ligne | Règle (à sourcer) | Statut |
|---|---|---|
| FNAL | 0,10 % plafonné (< 50) ; 0,50 % déplafonné (≥ 50) | `ABSENT` (FPT seulement) |
| Contribution solidarité autonomie | 0,30 % | `ABSENT` |
| Contribution au dialogue social | 0,016 % | `ABSENT` |
| Versement mobilité | taux saisi, ≥ 11 salariés | `ABSENT` |
| Formation professionnelle | 0,55 % (< 11) ; 1 % (≥ 11) | `ABSENT` (en base, non câblée) |
| CPF-CDD | 1 % du brut des CDD | `ABSENT` |
| Taxe d'apprentissage | part principale + solde (E6) ; contribution supplémentaire à partir de 250 | `ABSENT` (en base, fausse) |
| Participation à l'effort de construction | 0,45 %, ≥ 50 salariés | `ABSENT` |
| Forfait social sur la prévoyance | 8 % des contributions patronales de prévoyance et de santé, ≥ 11 salariés | `ABSENT` |
| Imputation de la réduction générale | part retraite complémentaire / part Urssaf-chômage (au prorata des taux) : utile pour la DSN et la lecture | `ABSENT` |

### Lot C — Retraite complémentaire et cadres complets

Fait le 16/12/2026 (migration 0157) : CEG T2, CET et APEC câblées ; taux patronal T2 corrigé à 12,95 % (10,20 % × 127 %, Chiffr'Agirc-Arrco 2026), la base portait 12,96 %. La projection annuelle reçoit l'effectif.

| Ligne | Règle | Cas | Statut |
|---|---|---|---|
| CEG T2 | 1,08 % / 1,62 % sur T2 | 12, 14, 27, 29, 34, 36 | `COUVERT` (16/12/2026) |
| CET | 0,14 % / 0,21 % sur T1 + T2, seulement si brut > PMSS ; régularisée sur les cumuls | 12, 14, 23, 27, 29, 34, 36 | `FAIT` (16/12/2026 : au mois, une ligne par tranche ; 18/12/2026 : régularisée sur les cumuls dans la simulation annuelle, lot E) |
| APEC | 0,024 % / 0,036 %, cadres, jusqu'à 4 PMSS (E6) | 2, 7, 8, 12, 19, 20, 22, 27, 29 | `COUVERT` (16/12/2026) |
| Prévoyance cadre 1,50 % | déjà calculée, dans l'assiette CSG depuis E3 ; manque le forfait social (lot B) | 2, 7, 8, 12, 19, 20, 22, 27, 29, 33 | `PARTIEL` |

### Lot D — Les éléments de rémunération typés (brique fondatrice)

Fait le 18/12/2026 (`calculs/elements.rs`, `tests/elements.rs`) : `elements: [{code, libelle, montant, nature}]` dans `Salarie`, natures rendement, commission, ancienneté, assiduité, conditions de travail, 13e mois, exceptionnelle, autre ; complément différentiel SMIC ajouté d'office au brut ; taux horaire des heures supp. et dixième des congés payés (12 × éléments admis, 13e mois exclu) tirés des natures ; 13e mois et prime exceptionnelle hors de la base de la retenue d'absence ; panneau « Composition de la rémunération ». Sources : service-public F2300, F33359, F2258 ; Cass. soc. 22 juin 2017 n° 16-16.113 (attendu non relu). Restent : commission à barème progressif, 13e mois proratisé au départ (lot H), maintien des CP hors commissions, avantages en nature dans le taux des heures supp. (non sourcé), DSN des primes (S21.G00.52, types non générés).

Aujourd'hui le moteur reçoit un brut et un salaire de base. Or chaque assiette retient ou exclut certaines primes. C'est l'équivalent des rubriques et de leurs cumuls dans Silae : une prime n'est pas un montant, c'est un montant **et une nature**.

| Assiette | Règle | Cas | Statut |
|---|---|---|---|
| **Complément différentiel SMIC** | Comparé au SMIC : base, avantages en nature, primes liées à la performance individuelle. Exclus : ancienneté, assiduité, primes collectives, primes de conditions de travail (insalubrité…), primes non mensuelles. | 1 | `FAIT` (18/12/2026) |
| **Taux horaire des heures supp.** | Base + primes inhérentes à la nature du travail (dimanche, salissure, rendement individuel, avantages en nature) ; excluent ancienneté et prime exceptionnelle | 17, 18 | `FAIT` (avantages en nature non retenus) |
| **Dixième des congés payés** | Inclut base, heures supp., primes de rendement individuel, ancienneté (selon accord) ; exclut 13e mois et primes annuelles qui rémunèrent indistinctement travail et congés | 5, 13, 21, 31 | `FAIT` (12 × éléments admis, salaire constant) |
| Maintien de salaire des CP | peut exclure les commissions (selon accord) | 21 | `ABSENT` |
| Commission à **barème progressif** par tranches de chiffre d'affaires | calcul pédagogique sur le modèle des tranches | 2 | `ABSENT` |
| 13e mois proratisé au départ | selon contrat ou CCN | 28 | `ABSENT` |

Modèle proposé : `ElementRemuneration { code, libelle, montant, nature }`, où `nature` décide des inclusions par défaut (`Base`, `PrimeIndividuelle`, `PrimeCollective`, `Anciennete`, `ConditionsTravail`, `Annuelle`, `Exceptionnelle`, `Commission`, `AvantageNature`…). Un réglage d'entreprise peut forcer une inclusion (cas 13 : « l'entreprise retient l'ancienneté »). Le panneau f(x) de chaque assiette dit quels éléments il a pris et pourquoi.

### Lot E — L'historique de l'année (cumuls)

Xenna calcule un mois isolé. Plusieurs règles se calculent pourtant **sur les cumuls depuis janvier**.

| Règle | Cas | Statut |
|---|---|---|
| Réduction générale **cumulée** sur les mois réels, avec régularisation (y compris **négative** : reprise d'une réduction trop versée) | 2, 3, 4, 6, 9, 13, 20, 21, 23, 28, 30, 34 | `FAIT` (18/12/2026, modalités BOSS à relire) |
| SMIC de la réduction générale mois par mois (proratisé absence, majoré des heures supp.) cumulé | 2, 3, 6, 13, 20, 30 | `PARTIEL` (temps partiel et heures supp. ; pas d'absence dans la grille) |
| **Régularisation progressive des tranches** (plafond cumulé) : un mois exceptionnel récupère le plafond inutilisé des mois précédents | 23, 34 | `FAIT` (18/12/2026, texte du plafond à relire) |
| Régularisation de la CET sur les cumuls | 23, 34 | `FAIT` (18/12/2026, appréciation sur les cumuls = hypothèse) |
| Absence à cheval sur deux mois en forfait jours (lissage) | 19, 20 | `FAIT` (19/12/2026) — chaque bulletin retient les jours ouvrés de l'arrêt tombant dans son mois, au salaire journalier du forfait |

Modèle proposé : `historique: Vec<MoisAnterieur { mois, brut, brut_hors_hs, heures_sup, smic_rg, plafond }>`, facultatif. Sans historique, le comportement actuel (mois isolé) reste.

**Fait le 18/12/2026 (choix de l'utilisateur : grille annuelle mois par mois, régularisation progressive et option annuelle).** La simulation annuelle reçoit 12 `MoisAnnee` (salaire de base, primes typées du lot D, heures supp. 25/50 %) et une `MethodeRegularisation`. Chaque mois est un vrai bulletin (`generer_bulletin`). La régularisation porte sur les cumuls depuis janvier :
- réduction générale : coefficient sur (brut cumulé, SMIC de référence cumulé), moins la réduction déjà appliquée. La reprise négative n'est plus bornée à zéro ;
- assiettes plafonnées (`TRANCHES` dans `annee.rs`) : tranche du brut cumulé dans le plafond cumulé, moins l'assiette déjà retenue, rendue ligne à ligne (`LigneRegularisation`) ;
- CET : due sur les cumuls seulement si le brut cumulé dépasse le plafond cumulé.

Un mois à 0 est hors contrat : il n'apporte ni plafond ni SMIC, et l'annuelle régularise au dernier mois payé. Sans grille, l'ancienne projection reste : salaire constant, 13e mois en décembre, régularisation progressive. Tests : `cargo test --test cumuls`.

Reste à faire :
- relire le BOSS (réduction générale : régularisation progressive/annuelle, reprise) et l'Agirc-Arrco (tranches, CET), inaccessibles depuis la machine le 18/12/2026 ;
- absences dans la grille (SMIC proratisé) ;
- cumuls saisis dans le bulletin du mois, pour contrôler un vrai bulletin ;
- absence à cheval en forfait jours (lot F).

### Lot F — Le temps de travail réel

| Règle | Cas | Statut |
|---|---|---|
| **Relevé d'heures hebdomadaire** → heures supp. par semaine, 8 premières à +25 %, au-delà +50 % (le simulateur découpe à la place de l'utilisateur) | 17, 24 | `FAIT` (18/12/2026, `calculs/temps_travail.rs` ; structurelles sur les premiers rangs) |
| Relevé du temps partiel → heures compl. avec le **plafond du dixième** à +10 %, au-delà +25 % | 30 | `FAIT` (alertes dixième, tiers, durée légale) |
| Conversion heures-minutes en centièmes | 3, 30 | `FAIT` (« 38h30 » = 38,50) |
| **Jour férié** : chômé payé et non compté comme travail effectif (défaut), ou assimilé à du travail effectif par la CCN ; férié travaillé | 10, 15, 24 | `PARTIEL` (18/12/2026, `calculs/feries.rs` : calendrier + Alsace-Moselle, 1er mai travaillé payé double, majoration d'accord saisie ; chômé < 3 mois = absence à saisir ; assimilation conventionnelle au travail effectif non modélisée) |
| Absence la veille **et** le lendemain d'un férié (règle conventionnelle de non-paiement) | 7 | `HORS CHAMP` (aucune règle légale, L3133-1 à L3133-8 relus : purement conventionnel) |
| **Cycle de travail** : heures supp. sur la moyenne du cycle ; heures sous 35 h payées au taux normal | 10 | `FAIT` (temps plein) — F5 (19/12/2026), `calculs/amenagement.rs` : cycle ≤ 12 semaines ou période annuelle ; HS à l'issue de la période au-delà de 35 h de moyenne ou de 1 607 h (L3121-41, limite d'accord inférieure admise, L3121-44) ; limite hebdomadaire d'accord payée dans le mois et sortie du décompte (L3121-44) ; salaire lissé (D3121-28) ; majoration de fin de période 8 h × semaines à +25 %, reste à +50 % (analogie L3121-36, choix de l'utilisateur) ; alertes 4/9 semaines sans accord (L3121-45). Temps partiel aménagé, absences et entrées/sorties en cours de période : non faits (accord, L3121-44 3°) |
| **Forfait jours** : salaire journalier (forfait + CP + fériés), retenue d'absence, départ au prorata des jours travaillés | 8, 19, 20 | `PARTIEL` — F3 (19/12/2026) : convention (jours ≤ 218, L3121-64), heures écartées (L3121-62), rachat de repos majoré ≥ 10 % (L3121-59), alerte 235 j (L3121-66), mention du bulletin (R3243-1). Valeur du jour rachetée = base × 12 ÷ jours (choix de l'utilisateur, la loi ne la fixe pas). Retenue d'absence FAITE (19/12/2026) : jours ouvrés × salaire mensuel × 12 ÷ (jours du forfait + 25 CP + fériés en semaine de l'année), méthode du recueil choisie par l'utilisateur, la loi renvoyant à l'accord (L3121-64 I 4°) ; congés payés hors de cette règle. Entrée/sortie au prorata : non faite (le −1 n'a pas de salarié en forfait) ; régime social du rachat non relu |
| Salaire forfaitaire incluant des heures supp. (taux = salaire ÷ (151,67 + heures × 1,25)) | 16 | `PARTIEL` |
| **Astreinte** : compensation ; interventions, déplacements et permanences = travail effectif, majorés comme des heures supp. | 22 | `PARTIEL` — F4 (19/12/2026) : contrepartie financière saisie (accord, L3121-11/12) ou repos, alerte sans contrepartie (L3121-9), libellé récapitulatif heures + compensation (R3121-2) ; interventions = travail effectif ajouté à leur semaine du relevé (sans relevé : horaire du contrat + intervention, alerte), puis HS/HC du lot F1 ; écartées en forfait jours. Trajets d'intervention et régime social propre de l'indemnité : non relus |
| **Journée de solidarité** : 7 h non rémunérées (prorata temps partiel), hors HS et contingent | — | `FAIT` — F7 (19/12/2026), `calculs/solidarite.rs` : ligne du menu « + » (date, heures du jour, semaine, déjà accomplie) ; min(heures, 7 h × quotité) retiré de la semaine du relevé ou de l'aménagement (L3133-8, L3133-9), surplus payé normalement ; sans relevé, brut inchangé ; forfait jours : un jour, brut inchangé ; déjà accomplie chez un autre employeur : rien de retiré (L3133-10) ; 1er mai refusé (L3133-11) ; férié travaillé le même jour : heures retirées de la majoration (lecture de L3133-8, choix de l'utilisateur) ; mention sans montant au bulletin (choix de l'utilisateur). Absence ce jour-là et non-mensualisés : non faits. Textes lus sur code.travail.gouv.fr (Légifrance inaccessible) |
| Proratisation du plafond pour entrée, sortie ou absence non rémunérée (jours calendaires ou heures : **règle à sourcer au BOSS**, le recueil emploie les deux) | 3, 7, 8, 11, 19, 35, 36 | `ABSENT` (temps partiel seulement) |

### Lot G — Congés payés complets

| Règle | Cas | Statut |
|---|---|---|
| Compteurs N-1 et N distincts, avec leur salaire de référence propre | 5 | `FAIT` (18/12/2026 : panneau « Congé payé », N-1 puis N, dixième par compteur) |
| Dixième sur le **salaire de référence réel** saisi (lot D), pas 13 × brut | 5, 13, 21 | `FAIT` (12 × éléments admis par défaut, lot D ; référence de chaque période saisissable, lot G) |
| Férié inclus dans la période de congé : non décompté | 13 | `FAIT` (tous les fériés comptés chômés, test `ferie_exclu_du_decompte` ; fiche F682 : décompté s'il est habituellement travaillé, non modélisé) |
| Salarié travaillant le week-end, décompte en jours ouvrables | 5 | `ABSENT` (aucune règle trouvée sur service-public ni au code du travail) |
| **Indemnité compensatrice de CP** au départ (maintien contre dixième) | 28, 31, 36 | `FAIT` (lot H, −1 : N-1 réputé soldé, N au plus favorable) |

**Fait le 18/12/2026, dans le panneau « Congé payé » (choix de l'utilisateur), N-1 consommé d'abord, estimation actuelle sans saisie.** `calculs/conges_payes.rs` (`imputer`), `CongesPayesResult::compteurs`, tests `tests/conges_payes.rs` (4 nouveaux). Sources : C. trav. L3141-3, L3141-7, L3141-24, R3141-4 ; service-public F2258, F33359, F682 (lus le 18/12/2026).

Reste à faire :
- acquisition pendant un arrêt maladie (2 jours ouvrables par mois, 24 au plus, L3141-5-1) et report de 15 mois (L3141-19-1) : non calculés, les compteurs se saisissent ;
- jours de fractionnement (L3141-23) ;
- arrondi du total acquis à l'entier supérieur (L3141-7) en fin de période : laissé à la saisie ;
- férié habituellement travaillé (décompté) ;
- compteurs dans le −1 (N-1 y est réputé soldé) et dans la grille annuelle.

### Lot H — Entrées, sorties et ruptures

Lot le plus riche pédagogiquement : chaque indemnité a son régime social et fiscal, et c'est là que les erreurs coûtent le plus cher.

| Règle | Cas | Statut |
|---|---|---|
| Entrée ou sortie en cours de mois : salaire et plafond au prorata | 8, 36 | `PARTIEL` (18/12/2026, −1 : salaire en jours calendaires, ouvrés ou ouvrables ; plafond non proratisé, règle BOSS à relire) |
| Indemnité de fin de CDD (**précarité**, 10 %), elle-même dans l'assiette du dixième | 31 | `FAIT` (18/12/2026, −1 ; régime social à relire) |
| Indemnité compensatrice de **préavis** non effectué | 34 | `FAIT` (18/12/2026, −1 : dispense de l'employeur) |
| Indemnité légale de **licenciement** (1/4 de mois par an jusqu'à 10 ans, 1/3 au-delà) | 14 | `FAIT` (−1, avec indemnité négociée ventilée) |
| Indemnité de **rupture conventionnelle** et contribution patronale spécifique (taux 2026 à sourcer, LFSS) | 36 | `FAIT` (18/12/2026, −1 : 40 % lus sur F31539, date d'effet à relire) |
| Indemnité de **départ volontaire à la retraite** (barème légal selon l'ancienneté) : soumise à cotisations, CSG **sans abattement** | 34 | `FAIT` (18/12/2026, −1 ; mise à la retraite aussi) |
| Dommages-intérêts prud'homaux : régime d'exonération dans les limites légales (plafonds en PASS) | 14 | `ABSENT` (régime social non trouvé sur service-public, BOSS à lire) |
| **Rappel de salaire** : cotisé aux taux et plafond **de la période d'emploi** (N-1), payé en N | 14 | `PARTIEL` (on peut dater le bulletin en N-1, sans notion de rappel ; règle de rattachement non trouvée hors BOSS) |
| Net social incluant les indemnités de rupture | 14, 36 | `PARTIEL` |

Modèle proposé : `sortie: Option<Sortie { date, motif, anciennete, preavis, cp_restants, salaire_reference }>`. Le moteur produit les lignes d'indemnités et leur ventilation (soumis, exonéré, CSG seule, imposable). Le régime social des indemnités de rupture mérite une table datée en base, comme les taux.

**Fait le 18/12/2026 dans le −1 de Gaabrielle (choix de l'utilisateur), pas dans le bulletin du mois.** Six motifs, préavis effectué ou non, prorata au choix (calendaires, ouvrés, ouvrables, fêtes légales L3133-1 avec Pâques calculé), indemnité négociée. `fin_contrat::calcul::ventiler` rend les parts exonérées d'impôt, de cotisations et de CSG/CRDS (F987, F31539, F13965), en multiples du PASS de l'année de sortie ; la part soumise passe au moteur avec une CSG sans abattement (`Salarie::csg_sans_abattement`), la part « CSG seule » est taxée à 100 % non déductible. Tests : `tests/fin_contrat.rs`.

Reste à faire :
- relire au BOSS : prorata du plafond à l'entrée/sortie, régime social de la précarité, date d'effet des 40 %, contribution sur la mise à la retraite, abattement CSG sur licenciement et rupture conventionnelle ;
- dommages-intérêts prud'homaux et rappel de salaire (régimes non trouvés hors BOSS) ;
- porter ces sorties dans le bulletin du mois et dans la grille annuelle (lot E) ;
- les seuils en PASS et le taux de 40 % sont dans le code, pas en base datée.

### Lot I — Après le net

| Règle | Cas | Statut |
|---|---|---|
| **Titres-restaurant** : part patronale exonérée (quotité et plafond par titre, à sourcer) ; excédent réintégré au brut ; part salariale retenue sur le net | 25 | `FAIT` (18/12/2026 : 50-60 %, 7,32 € par titre en 2026 seulement, F21059 ; régime fiscal de l'excédent à relire) |
| Prise en charge des **transports publics** (50 % obligatoire), non soumise | 35 | `FAIT` (18/12/2026 : R3261-1, prorata sous le mi-temps ; exonération de cotisations supposée, BOSS à relire) |
| **Acompte** déduit du net (au plus la moitié du salaire mensuel) | 30 | `FAIT` (18/12/2026 : après l'impôt, au-delà de la moitié signalé, L3242-1) |
| **Saisie sur salaire** et SATD : barème par tranches du décret annuel, majoration par personne à charge, solde insaisissable égal au RSA | 29 | `FAIT` (18/12/2026 : barème 2026 en base, pension alimentaire comprise ; SATD non distinguée, RSA connu depuis le 01/04/2026 seulement) |
| Frais professionnels hors IDCC 0016 : paniers, grands déplacements, barème kilométrique (barèmes Urssaf datés) | barèmes du recueil | `PARTIEL` (IDCC 0016 seulement ; montants 2026 introuvables hors Urssaf/BOSS) |

**Fait le 18/12/2026, dans le menu « + » (choix de l'utilisateur), saisie et pension alimentaire comprises.** `calculs/apres_net.rs`, migration 0160 (`TITRE_RESTAURANT_EXO`, `SAISIE_SALAIRE`, `SAISIE_MAJORATION_PERSONNE`, `RSA_PERSONNE_SEULE`), tests `tests/apres_net.rs` (exemple de F115 : 1 500 € → 234,76 €). La part salariale des titres reste dans le net à payer avant impôt ; saisie, pension et acompte viennent après le PAS (`Bulletin::apres_net`, `apres_impot`). Le transport passe par les frais versés en net.

Reste à faire :
- relire au BOSS : exonération de cotisations et de CSG de la prise en charge du transport, régime fiscal de l'excédent de titres-restaurant ;
- titres-restaurant et barème de saisie d'avant 2026 et de 2027, RSA d'avant avril 2026 : refusés faute de source ;
- SATD, forfait mobilités durables, prise en charge au-delà de 50 % ;
- frais professionnels hors IDCC 0016 (paniers, grands déplacements, barème kilométrique) ;
- la DSN ne déclare pas ces lignes (lacune affichée), les liens partagés ne les portent pas.

### Lot J — Statuts particuliers

| Règle | Cas | Statut |
|---|---|---|
| **Mandataire social** assimilé salarié (gérant minoritaire de SARL, président de SAS) : ni chômage ni AGS ni réduction générale ; liste exacte des contributions dues **à établir sur le BOSS** (le recueil exclut le versement mobilité : à vérifier) | 33 | `ABSENT` |
| CDD : CPF-CDD, précarité (lot H) | 7, 23, 25, 26, 31 | `ABSENT` |
| Grève : retenue sans motif sur le bulletin (mention interdite) | 35 | `PARTIEL` (sans solde existe ; libellé à neutraliser) |
| Remise sur les produits de l'entreprise : tolérance de 30 % ; au-delà, **toute** la remise devient avantage en nature | 9 | `ABSENT` |

---

## 4. Points du recueil à ne pas recopier tels quels

| Point | Pourquoi |
|---|---|
| Plafond proratisé tantôt en heures (bulletin 3), tantôt en jours calendaires sur 31 (bulletins 7, 11, 35) pour des absences non rémunérées | Deux méthodes pour un même cas : la règle officielle est à établir au BOSS avant d'écrire une ligne. |
| PAS d'un rappel de salaire au taux neutre de l'année N-1 (bulletin 14) | Le PAS se calcule à la date du versement ; à vérifier. |
| Mandataire sans versement mobilité (bulletin 33) | À vérifier au BOSS. |
| Acompte estimé par un « taux moyen de cotisations » (bulletin 30) | Méthode de praticien, pas une règle. Xenna peut la montrer comme telle. |
| Maintien du net par un taux moyen de cotisations (bulletin 6) | Xenna résout exactement par dichotomie (garantie du net) : plus juste. |
| SMIC à 12,02 € sur toute l'année | Le recueil fige janvier 2026. Xenna suit les revalorisations datées (juin, décembre) et le SMIC gelé de la réduction générale. |

---

## 5. Ordre d'implémentation proposé

1. **Lot E1-E6** (corrections) : petits, sûrs, ils réparent des montants affichés. Golden France mis à jour, sources citées.
2. **Lots A + B + C** (entreprise, contributions, cadres) : le bulletin France devient complet ligne à ligne. Le coût employeur devient juste, Potiidée aussi.
3. **Lot D** (éléments typés) : la brique dont dépendent SMIC, heures supp. et congés payés.
4. **Lot E** (historique) : réduction générale cumulée, régularisation des tranches et de la CET.
5. **Lot H** (sorties et ruptures) : le plus pédagogique, appuyé sur D et E.
6. **Lots F, G, I, J** au fil de l'eau.

Après chaque lot : un golden par cas emblématique, recalculé à la main sur la source officielle, comme le veut `tests/golden.rs`.

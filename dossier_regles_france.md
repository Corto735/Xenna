# Xenna Paie — Dossier des règles de paie France à couvrir

> Inventaire des règles de paie françaises **appliquées dans un recueil de
> 36 bulletins d'exercice corrigés (édition 2026)**, avec leur état dans le
> moteur France de Xenna. Établi le 16/12/2026 ; tenu à jour lot après lot.
>
> **Relu en entier le 19/12/2026 pour se passer du recueil**, qui doit quitter
> le dossier de travail. Ce document doit donc se suffire : les numéros de cas
> (1 à 36) renvoient à l'annexe « Situations types », qui décrit chaque cas
> sans en reprendre l'énoncé ni les chiffres. Les règles relevées à la
> relecture et absentes jusque-là sont marquées *(relecture 19/12)*.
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
| Réduction générale : SMIC × jours du forfait ÷ 218 (BOSS §860) ; mois d'entrée ou de sortie, SMIC × salaire dû ÷ salaire du mois entier, indemnités de rupture et congés exclus (§710, §720) ; imputation Urssaf / Agirc-Arrco (§1160) | `reduction_fillon`, `Salarie::ratio_smic_rg` (19/12/2026) |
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
| **Effectif numérique** (pas trois tranches), avec ses seuils : 11, 50, 250. Il pilote le FNAL, la réduction générale (E5), la formation professionnelle, la PEEC, le forfait social et la déduction heures supp. | tous | `FAIT` (16/12/2026, `calculs/effectif.rs`) ; 19/12/2026 : effectif moyen annuel décimal accepté (BOSS Effectif §110, centième inférieur), neutralisation 5 ans (L130-1) rappelée dans l'info-bulle, laissée à la saisie |
| **Taux AT/MP saisi** (propre à chaque entreprise) | tous | `FAIT` (16/12/2026) |
| **Taux de versement mobilité saisi** (fixé par la commune, dû à partir de 11 salariés) | tous | `FAIT` (16/12/2026) |
| **Mutuelle** : assiette au choix (forfait €, % PMSS, % brut, % brut plafonné T1), part patronale et salariale distinctes, non proratisée en cas d'absence (option) | 1-5, 7-13, 15-22, 24, 27-36 | `FAIT` (33f40c8, `calculs/protection_sociale.rs` : forfait, PMSS, brut, T1, T2 ; choix « % tranche 1 » ajouté à la saisie le 19/12/2026). Le « plafonné à 1 % du PMSS » des cas 15 et 16 est un taux sur le PMSS, déjà couvert |
| **Prévoyance complémentaire** : T1, T2 ou brut, répartition paramétrable (50/50, 55/45, taux distincts) | 1, 2, 4, 5, 7-13, 15-22, 24, 25, 28-30, 32, 34 | `FAIT` (19/12/2026 : assiette « % T1 + % T B », deux taux, lignes `PREVOYANCE_CONV` et `PREVOYANCE_CONV_T2`). Hors de la grille annuelle : ni mutuelle ni prévoyance n'y sont régularisées |
| Participation du **CSE** à la part patronale de prévoyance (entre dans le forfait social et l'assiette CSG) | 32 | `ABSENT` — en attente du BOSS (choix de l'utilisateur, 19/12/2026 : pas de méthode du recueil sans source) |
| Dispense d'adhésion à la mutuelle | 6, 23, 25, 26 | `FAIT` (19/12/2026 : choix « dispensé », aucune cotisation, mention au PDF, alerte `mutuelle_dispense` listant les cas de dispense d'après service-public F20740 et F33754). Versement santé non calculé |
| Contrats en entrée de l'assiette CSG (E3) et du forfait social (lot B) | tous | `FAIT` (E3, lot B) |

### Lot B — Les contributions patronales manquantes

Fait le 16/12/2026 (migration 0158, `calculs/contributions.rs`) : FNAL, CSA, dialogue social, formation professionnelle, taxe d'apprentissage (Alsace-Moselle comprise), PEEC, forfait social sur la prévoyance, versement mobilité (taux saisi) ; taux AT saisi (lot A). CPF-CDD : FAITE le 19/12/2026 (`calculs/cdd.rs`, migration 0163). Restent : contribution supplémentaire à l'apprentissage, report en DSN de ces contributions. Imputation de la réduction générale : FAITE le 19/12/2026 (BOSS §1160).

Toutes s'imputent en part patronale ; leur absence faussait le coût employeur (E7). Statuts revus le 19/12/2026.

| Ligne | Règle (à sourcer) | Statut |
|---|---|---|
| FNAL | 0,10 % plafonné (< 50) ; 0,50 % déplafonné (≥ 50) | `FAIT` (0158) |
| Contribution solidarité autonomie | 0,30 % | `FAIT` (0158) |
| Contribution au dialogue social | 0,016 % | `FAIT` (0158) |
| Versement mobilité | taux saisi, ≥ 11 salariés | `FAIT` (0158) |
| Formation professionnelle | 0,55 % (< 11) ; 1 % (≥ 11) | `FAIT` (0158) |
| CPF-CDD | 1 % du brut des CDD | `FAIT` (19/12/2026, L6331-6, depuis 2022 ; hors saisonnier, CUI, professionnalisation) |
| Taxe d'apprentissage | part principale + solde (E6) ; contribution supplémentaire à partir de 250 | `FAIT` (0158), sauf la contribution supplémentaire |
| Participation à l'effort de construction | 0,45 %, ≥ 50 salariés | `FAIT` (0158) |
| Forfait social sur la prévoyance | 8 % des contributions patronales de prévoyance et de santé, ≥ 11 salariés | `FAIT` (0158) ; la participation du CSE à la prévoyance y entre (cas 32) : non saisissable |
| Imputation de la réduction générale | part retraite complémentaire = réduction × (taux patronal de retraite complémentaire compris dans le coefficient ÷ paramètre T du coefficient), le reste en part Urssaf-chômage ; aussi pour une régularisation. Le recueil l'applique à tous les bulletins réduits *(précisé à la relecture 19/12)* | `FAIT` (19/12/2026, BOSS RGDU §1160 : part Urssaf = réduction × taux éligibles payés à l'Urssaf ÷ (Tmin + Tdelta), soit 33,80/39,81 en 2026 sous 50 salariés ; reste sur l'Agirc-Arrco (T1 + CEG). Affichée dans l'explication de la ligne, depuis 2026 seulement (rubrique antérieure non lue) ; pas encore reportée en DSN |

### Lot C — Retraite complémentaire et cadres complets

Fait le 16/12/2026 (migration 0157) : CEG T2, CET et APEC câblées ; taux patronal T2 corrigé à 12,95 % (10,20 % × 127 %, Chiffr'Agirc-Arrco 2026), la base portait 12,96 %. La projection annuelle reçoit l'effectif.

| Ligne | Règle | Cas | Statut |
|---|---|---|---|
| CEG T2 | 1,08 % / 1,62 % sur T2 | 12, 14, 27, 29, 34, 36 | `COUVERT` (16/12/2026) |
| CET | 0,14 % / 0,21 % sur T1 + T2, seulement si brut > PMSS ; régularisée sur les cumuls | 12, 14, 23, 27, 29, 34, 36 | `FAIT` (16/12/2026 : au mois, une ligne par tranche ; 18/12/2026 : régularisée sur les cumuls dans la simulation annuelle, lot E) |
| APEC | 0,024 % / 0,036 %, cadres, jusqu'à 4 PMSS (E6) | 2, 7, 8, 12, 19, 20, 22, 27, 29 | `COUVERT` (16/12/2026) |
| Prévoyance cadre 1,50 % | sur la T1, dans l'assiette CSG (E3) et le forfait social (lot B) ; due aussi pour le mandataire social affilié à l'Agirc-Arrco (cas 33) | 2, 7, 8, 12, 19, 20, 22, 27, 29, 33 | `COUVERT` (mandataire : lot J) |

### Lot D — Les éléments de rémunération typés (brique fondatrice)

Fait le 18/12/2026 (`calculs/elements.rs`, `tests/elements.rs`) : `elements: [{code, libelle, montant, nature}]` dans `Salarie`, natures rendement, commission, ancienneté, assiduité, conditions de travail, 13e mois, exceptionnelle, autre ; complément différentiel SMIC ajouté d'office au brut ; taux horaire des heures supp. et dixième des congés payés (12 × éléments admis, 13e mois exclu) tirés des natures ; 13e mois et prime exceptionnelle hors de la base de la retenue d'absence ; panneau « Composition de la rémunération ». Sources : service-public F2300, F33359, F2258 ; Cass. soc. 22 juin 2017 n° 16-16.113 (attendu non relu). Restent : commission à barème progressif, 13e mois proratisé au départ (lot H), maintien des CP hors commissions, avantages en nature dans le taux des heures supp. (non sourcé), DSN des primes (S21.G00.52, types non générés).

Aujourd'hui le moteur reçoit un brut et un salaire de base. Or chaque assiette retient ou exclut certaines primes. C'est l'équivalent des rubriques et de leurs cumuls dans Silae : une prime n'est pas un montant, c'est un montant **et une nature**.

| Assiette | Règle | Cas | Statut |
|---|---|---|---|
| **Complément différentiel SMIC** | Comparé au SMIC : base, avantages en nature, primes liées à la performance individuelle. Exclus : ancienneté, assiduité, primes collectives, primes de conditions de travail (insalubrité…), primes non mensuelles. | 1 | `FAIT` (18/12/2026) |
| **Taux horaire des heures supp.** | Base + primes inhérentes à la nature du travail (dimanche, salissure, rendement individuel, avantages en nature) ; excluent ancienneté et prime exceptionnelle | 17, 18 | `FAIT` (avantages en nature non retenus) |
| **Dixième des congés payés** | Inclut base, heures supp., primes de rendement individuel, ancienneté (selon accord) ; exclut 13e mois et primes annuelles qui rémunèrent indistinctement travail et congés | 5, 13, 21, 31 | `FAIT` (12 × éléments admis, salaire constant) |
| Maintien de salaire des CP | peut exclure les commissions (selon accord) | 21 | `ABSENT` |
| Commission à **barème progressif** par tranches de chiffre d'affaires | calcul pédagogique sur le modèle des tranches | 2 | `FAIT` (19/12/2026, `calculs/commission.rs` : ligne du menu « + », chiffre d'affaires + 6 tranches saisies, chaque part à son taux ; élément `COMMISSION_BAREME` de nature commission ; alertes barème incohérent et chiffre au-delà de la dernière borne). Barème à paliers (taux unique du palier atteint) non proposé |
| 13e mois proratisé au départ | selon contrat ou CCN ; le recueil prend 13e × mois de présence ÷ 12 | 28 | `FAIT` (19/12/2026, −1 : montant annuel saisi, × jours calendaires de présence dans l'année civile ÷ jours de l'année — méthode choisie par l'utilisateur, la loi étant muette ; soumis comme du salaire, hors du 1/10e, dans l'assiette de la précarité). Bulletin du mois : la ligne « 13e mois » prend le montant saisi |

Modèle proposé : `ElementRemuneration { code, libelle, montant, nature }`, où `nature` décide des inclusions par défaut (`Base`, `PrimeIndividuelle`, `PrimeCollective`, `Anciennete`, `ConditionsTravail`, `Annuelle`, `Exceptionnelle`, `Commission`, `AvantageNature`…). Un réglage d'entreprise peut forcer une inclusion (cas 13 : « l'entreprise retient l'ancienneté »). Le panneau f(x) de chaque assiette dit quels éléments il a pris et pourquoi.

### Lot E — L'historique de l'année (cumuls)

Xenna calcule un mois isolé. Plusieurs règles se calculent pourtant **sur les cumuls depuis janvier**.

| Règle | Cas | Statut |
|---|---|---|
| Réduction générale **cumulée** sur les mois réels, avec régularisation (y compris **négative** : reprise d'une réduction trop versée) | 2, 3, 4, 6, 9, 13, 20, 21, 23, 28, 30, 34 | `FAIT` (18/12/2026 ; modalités relues le 19/12/2026 sur la rubrique RGDU : régularisation progressive §1140 ou annuelle §1150, conformes) |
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
- réduction générale relue le 19/12/2026 (rubrique RGDU du BOSS, version du 01/08/2026) ; reste l'Agirc-Arrco (tranches, CET) ;
- absences dans la grille (SMIC proratisé) ;
- cumuls saisis dans le bulletin du mois, pour contrôler un vrai bulletin.

### Lot F — Le temps de travail réel

| Règle | Cas | Statut |
|---|---|---|
| **Relevé d'heures hebdomadaire** → heures supp. par semaine, 8 premières à +25 %, au-delà +50 % (le simulateur découpe à la place de l'utilisateur) | 17, 24 | `FAIT` (18/12/2026, `calculs/temps_travail.rs` ; structurelles sur les premiers rangs) |
| Relevé du temps partiel → heures compl. avec le **plafond du dixième** à +10 %, au-delà +25 % | 30 | `FAIT` (alertes dixième, tiers, durée légale) |
| Conversion heures-minutes en centièmes | 3, 30 | `FAIT` (« 38h30 » = 38,50) |
| **Jour férié** : chômé payé et non compté comme travail effectif (défaut), ou assimilé à du travail effectif par la CCN ; férié travaillé | 10, 15, 24 | `PARTIEL` (18/12/2026, `calculs/feries.rs` : calendrier + Alsace-Moselle, 1er mai travaillé payé double, majoration d'accord saisie ; chômé < 3 mois = absence à saisir ; assimilation conventionnelle au travail effectif non modélisée) |
| Absence la veille **et** le lendemain d'un férié (règle conventionnelle de non-paiement) | 7 | `HORS CHAMP` (aucune règle légale, L3133-1 à L3133-8 relus : purement conventionnel) |
| **Cycle de travail** : heures supp. sur la moyenne du cycle ; heures sous 35 h payées au taux normal | 10 | `FAIT` (temps plein) — F5 (19/12/2026), `calculs/amenagement.rs` : cycle ≤ 12 semaines ou période annuelle ; HS à l'issue de la période au-delà de 35 h de moyenne ou de 1 607 h (L3121-41, limite d'accord inférieure admise, L3121-44) ; limite hebdomadaire d'accord payée dans le mois et sortie du décompte (L3121-44) ; salaire lissé (D3121-28) ; majoration de fin de période 8 h × semaines à +25 %, reste à +50 % (analogie L3121-36, choix de l'utilisateur) ; alertes 4/9 semaines sans accord (L3121-45). Temps partiel aménagé, absences et entrées/sorties en cours de période : non faits (accord, L3121-44 3°) |
| **Forfait jours** : salaire journalier (forfait + CP + fériés), retenue d'absence, départ au prorata des jours travaillés | 8, 19, 20 | `PARTIEL` — F3 (19/12/2026) : convention (jours ≤ 218, L3121-64), heures écartées (L3121-62), rachat de repos majoré ≥ 10 % (L3121-59), alerte 235 j (L3121-66), mention du bulletin (R3243-1). Valeur du jour rachetée = base × 12 ÷ jours (choix de l'utilisateur, la loi ne la fixe pas). Retenue d'absence FAITE (19/12/2026) : jours ouvrés × salaire mensuel × 12 ÷ (jours du forfait + 25 CP + fériés en semaine de l'année), méthode du recueil choisie par l'utilisateur, la loi renvoyant à l'accord (L3121-64 I 4°) ; congés payés hors de cette règle. Entrée/sortie FAITE (19/12/2026) : jours ouvrés du mois hors contrat retenus au même salaire journalier (choix de l'utilisateur), dans la ligne « Forfait jours » (dates d'entrée et de sortie) et dans le −1 (champ « forfait jours » des cadres) ; régime social du rachat non relu |
| Salaire forfaitaire incluant des heures supp. (taux = salaire ÷ (151,67 + heures × 1,25)) | 16 | `PARTIEL` |
| Forfait jours, **plafond conventionnel de la retenue** : un accord de lissage limite la retenue du mois au nombre moyen de jours travaillés par semaine (jours du forfait ÷ semaines travaillées dans l'année) × semaines d'absence ; l'excédent passe au mois suivant *(relecture 19/12)* | 19, 20 | `ABSENT` (conventionnel : Xenna retient les jours ouvrés de chaque mois, sans plafond) |
| Forfait jours, **départ en cours d'année** : salaire dû = salaire annuel × jours travaillés depuis janvier ÷ jours du forfait, moins les salaires déjà versés (sans compter congés ni fériés) *(précisé à la relecture 19/12)* | 8 | `ÉCARTÉ` (19/12/2026 : l'utilisateur a choisi la retenue des jours ouvrés hors contrat au salaire journalier du forfait, sans régularisation annuelle ; la méthode du recueil reste conventionnelle et non sourcée) |
| **Durées maximales et repos** : 10 h par jour, 48 h sur une semaine, 44 h en moyenne sur 12 semaines ; repos quotidien de 11 h, hebdomadaire de 24 h ; pause de 20 min dès 6 h *(relecture 19/12, notions de base du recueil)* | — | `PARTIEL` (19/12/2026 : alerte `releve_48h` sur le relevé d'heures, L3121-20 lu ; 44 h sur 12 semaines (L3121-22) invérifiable sur un mois, dit dans l'alerte ; 10 h par jour et repos non saisis, donc absents) |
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
| Dommages-intérêts prud'homaux : régime d'exonération dans les limites légales (plafonds en PASS). Le recueil les exonère parce que leur total avec l'indemnité de licenciement reste sous 2 PASS, les verse au net et les compte dans le net social et le coût employeur | 14 | `ABSENT` (régime social non trouvé sur service-public, BOSS à lire ; la règle des 2 PASS du recueil est une simplification à vérifier) |
| **Rappel de salaire** : cotisé aux taux et plafond **de la période d'emploi** (N-1), payé en N ; PAS au taux neutre faute de taux transmis | 14 | `PARTIEL` (on peut dater le bulletin en N-1, sans notion de rappel ; règle de rattachement non trouvée hors BOSS) |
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
- la DSN ne déclare pas ces lignes (lacune affichée). Les liens partagés les portent depuis le 19/12/2026 (836ae72).

### Lot J — Statuts particuliers

| Règle | Cas | Statut |
|---|---|---|
| **Mandataire social** assimilé salarié (gérant minoritaire de SARL, président de SAS) : ni chômage ni AGS ni réduction générale ; liste exacte des contributions dues **à établir sur le BOSS** (le recueil exclut le versement mobilité : à vérifier) | 33 | `ABSENT` |
| CDD : CPF-CDD, précarité (lot H) | 7, 23, 25, 26, 31 | `FAIT` (19/12/2026, `calculs/cdd.rs` : CDD et cas de recours dans les Paramètres, ligne « Fin de CDD » du menu « + », L1243-8 à L1243-10 ; indemnité compensatrice de congés FAITE le 19/12/2026 dans la même ligne (L1242-16, L3141-28, F24661) ; régime social de l'indemnité de fin de contrat non relu au BOSS) |
| Grève : retenue sans motif sur le bulletin (mention interdite) | 35 | `FAIT` (19/12/2026 : type d'absence « Grève », retenue sèche comme le sans solde, libellé « absence non rémunérée », R3243-4 lu ; aucune acquisition de congés) |
| Remise sur les produits de l'entreprise : tolérance de 30 % ; au-delà, **toute** la remise devient avantage en nature | 9 | `ABSENT` |

### Lot K — Notions générales du bulletin *(relecture 19/12)*

Ce que le recueil pose en tête, avant les cas. Pédagogique plus que calculatoire : à verser au glossaire et aux alertes.

| Règle | Statut |
|---|---|
| Mentions obligatoires du bulletin (salarié, employeur avec Siret et code NAF, heures, corps du bulletin) ; présentation par risque | `COUVERT` (bulletin PDF) |
| Mentions **interdites** : grève, heures de délégation (« retenue pour absence » sans motif) | `PARTIEL` (lot J : grève FAIT 19/12/2026 ; heures de délégation non modélisées — R3243-4 les renvoie à une fiche annexe) |
| Conservation : par l'employeur, sous forme électronique, 50 ans ou jusqu'aux 75 ans du salarié ; par le salarié, sans limite | `ABSENT` (glossaire ; texte à relire) |
| Durée mensuelle = horaire hebdomadaire × 52 ÷ 12 (151,67 h à 35 h ; 1 607 h par an) | `COUVERT` |
| Base plafonnée = min(brut, plafond) ; base CSG/CRDS = brut × 98,25 % (dans la limite de 4 PASS) + parts patronales de prévoyance et santé | `COUVERT` (E3, E4) |
| Formules des nets : net imposable = brut − cotisations salariales déductibles − heures supp. exonérées + part patronale santé + IJSS subrogées imposables ; net social = brut − cotisations salariales + IJSS subrogées + indemnités de rupture + prime de partage de la valeur | `PARTIEL` (la prime de partage de la valeur n'est pas modélisée) |
| Coût employeur = brut (hors avantages en nature) + cotisations patronales − réductions | `COUVERT` |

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
| Cycle : heures d'une semaine sous 35 h au-delà du planning payées au taux normal **en plus** des heures supp. calculées sur la moyenne du cycle (bulletin 10) *(relecture 19/12)* | Avec un salaire lissé (D3121-28), ces heures sont déjà comprises dans la moyenne du cycle : les payer aussi revient à les payer deux fois. Xenna ne le fait pas (F5). À trancher sur le texte de l'accord. |
| Dommages-intérêts exonérés « parce que, avec l'indemnité de licenciement, ils restent sous 2 PASS » (bulletin 14) *(relecture 19/12)* | Raccourci : le régime des sommes versées à la rupture combine plusieurs plafonds. À établir au BOSS. |
| Imputation de la réduction générale avec un taux de retraite figé (bulletins réduits) *(relecture 19/12)* | Le rapport dépend des taux de l'année et de l'effectif : il vient de la base, pas d'une constante. |

---

## 5. Ordre d'implémentation proposé

1. **Lot E1-E6** (corrections) : petits, sûrs, ils réparent des montants affichés. Golden France mis à jour, sources citées.
2. **Lots A + B + C** (entreprise, contributions, cadres) : le bulletin France devient complet ligne à ligne. Le coût employeur devient juste, Potiidée aussi.
3. **Lot D** (éléments typés) : la brique dont dépendent SMIC, heures supp. et congés payés.
4. **Lot E** (historique) : réduction générale cumulée, régularisation des tranches et de la CET.
5. **Lot H** (sorties et ruptures) : le plus pédagogique, appuyé sur D et E.
6. **Lots F, G, I, J** au fil de l'eau.

Après chaque lot : un golden par cas emblématique, recalculé à la main sur la source officielle, comme le veut `tests/golden.rs`.

---

## Annexe — Situations types du recueil

Ce que chaque cas du recueil exerce, pour que les numéros cités plus haut gardent un sens une fois le recueil retiré. Ni énoncé, ni montant, ni corrigé : la situation et les règles qu'elle met en jeu. Ces situations peuvent servir de trame à des cas d'école écrits avec nos propres chiffres, recalculés sur les sources officielles (voir `tests/golden.rs`).

| Cas | Situation | Règles en jeu (lots) |
|---|---|---|
| 1 | Non-cadre à temps plein, primes de natures mêlées (ancienneté, résultat collectif, productivité individuelle, insalubrité) et avantage en nature ; brut sous le SMIC | complément différentiel SMIC (D), mutuelle forfaitaire, prévoyance sur le brut, forfait social (A, B), imputation de la réduction (B) |
| 2 | Commercial payé par une commission à barème progressif sur le chiffre d'affaires | commission par tranches (D), mutuelle en % du PMSS, réduction cumulée (E) |
| 3 | Absences autorisées non payées, relevées en heures et minutes | conversion en centièmes (F), retenue à l'horaire réel, mutuelle non proratisée (A), plafond proratisé (F6) |
| 4 | Logement de fonction attribué en cours d'année, avec un loyer payé par le salarié | avantage en nature logement : pièces principales seules, valeur forfaitaire moins le loyer, reprise sur le net |
| 5 | Temps partiel travaillant le samedi, congés payés posés sur N-1 et N | décompte en jours ouvrables, compteurs N-1 / N, dixième contre maintien (G) |
| 6 | Arrêt maladie avec subrogation et maintien du net habituel | IJSS, subrogation, garantie du net, régularisation du brut |
| 7 | CDD, absence non rémunérée encadrant un jour férié | non-paiement du férié (conventionnel, hors champ), plafond proratisé en jours calendaires (F6), prévoyance T1 / T2 |
| 8 | Cadre au forfait jours qui démissionne en cours de mois | salaire au prorata des jours du forfait, régularisation des salaires versés (F), plafond proratisé |
| 9 | Vente au salarié d'un produit de l'entreprise avec une forte remise | tolérance de 30 % sur la remise (J), régularisation positive de la réduction (E) |
| 10 | Horaire en cycle de quatre semaines, avec un férié chômé | heures supp. sur la moyenne du cycle, férié chômé hors travail effectif (F5) |
| 11 | Une journée d'absence non rémunérée | retenue à l'horaire réel, plafond proratisé (F6) |
| 12 | Cadre payé au-delà de 3 SMIC et du plafond | tranches T1 / T2, CET, prévoyance cadre, pas de réduction générale (C) |
| 13 | Congés d'été, prime d'ancienneté retenue par l'entreprise, 13e mois exclu, férié dans la période | dixième sur la référence admise, férié non décompté (D, G) |
| 14 | Rappel de salaire d'une année précédente et dommages-intérêts fixés par les prud'hommes | taux et plafond de la période d'emploi, régime des dommages-intérêts, taux neutre (H) |
| 15 | Repas à la cantine, ordinateur fourni, 1er mai travaillé | avantages en nature repas et outils numériques, férié travaillé (F2), mutuelle plafonnée en % du PMSS (A) |
| 16 | Contrat de 38 heures par semaine | heures supp. structurelles, taux horaire d'un salaire forfaitaire (F) |
| 17 | Heures supp. variables selon les semaines, véhicule de fonction | relevé hebdomadaire +25 / +50 % (F1), avantage en nature véhicule, CSG sur heures supp. (E2) |
| 18 | Heures supp. avec prime de dimanche, prime d'ancienneté et prime exceptionnelle | assiette du taux des heures supp. (D) |
| 19-20 | Cadre au forfait jours, absence non rémunérée à cheval sur deux mois, accord de lissage | salaire journalier du forfait, plafond conventionnel de la retenue (F3) |
| 21 | Congés payés d'un commercial payé à la commission | commissions exclues du maintien selon l'accord, dixième (D, G) |
| 22 | Astreinte avec intervention, déplacement et permanence | travail effectif majoré comme des heures supp. (F4) |
| 23 | Mois exceptionnel après un mois faible | régularisation progressive des tranches et de la CET (E) |
| 24 | Semaine avec un férié que la convention assimile à du travail effectif | férié compté dans le décompte hebdomadaire des heures supp. (F2) |
| 25 | Salarié au SMIC avec titres-restaurant, taux de PAS non transmis | part patronale exonérée et excédent, part salariale sur le net, taux neutre (I) |
| 26 | CDD de moins de deux mois, dispense de mutuelle | abattement du PAS d'un demi-SMIC (contrat court), dispense (A) |
| 27 | Cadre au-delà du plafond, mutuelle en % du brut plafonné à la T1 | T1 / T2, CET (C), assiette de la mutuelle (A) |
| 28 | Démission en fin de mois avec 13e mois et congés restants | 13e mois proratisé (D), indemnité compensatrice de congés (G, H) |
| 29 | Saisie administrative à tiers détenteur sur un salaire de cadre | barème de saisie par tranches sur le net après impôt (I) |
| 30 | Temps partiel avec heures complémentaires et acompte en cours de mois | heures compl. +10 % dans le dixième, +25 % au-delà (F1), acompte (I) |
| 31 | Fin de CDD non renouvelé | indemnité compensatrice de congés, indemnité de précarité (H) |
| 32 | Comité social et économique qui finance une part de la prévoyance | participation du CSE dans le forfait social et l'assiette CSG (A, B) |
| 33 | Gérant minoritaire de SARL, sans contrat de travail | contributions non dues, pas de réduction, prévoyance cadre (J) |
| 34 | Départ volontaire à la retraite avec préavis dispensé | indemnité de départ (CSG sans abattement), préavis, régularisation de la réduction et des tranches (E, H) |
| 35 | Absence pour grève, remboursement des transports | mention interdite (J), retenue à l'horaire réel, plafond proratisé, transport au net (I) |
| 36 | Rupture conventionnelle en début de mois | indemnité et son régime, net social, plafond proratisé (H) |

## Mutuelle : dispenses et Alsace-Moselle (19/12/2026)

`FAIT` : motif de dispense (D911-2, R242-1-6, loi Évin art. 11), alerte « régime local au titre du propre emploi n'est pas une dispense » (D911-2 3° d), rappel du tarif réduit du régime local (D911-1-1), part employeur ≥ 50 % (L911-7 II), versement santé du CDD court (L911-7-1, D911-8 ; forfait 2026 seulement). Non faits : versement santé des temps partiels ≤ 15 h prévu par accord (D911-7), contribution patronale de la catégorie comme montant de référence, forfaits 2016-2025 (sources secondaires seulement), thèse minoritaire d'une dispense « régime local » prévue par l'acte (arrêté du 26/03/2012, note SVP 2022 ; le BOSS §870 ne la retient pas).

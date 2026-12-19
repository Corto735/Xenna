use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Statut {
    Cadre,
    NonCadre,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Pays {
    #[default]
    France,
    Suisse,
    Luxembourg,
    /// Agents titulaires de la Fonction Publique Territoriale (FPT).
    /// Données historiques disponibles depuis le 01/01/2016.
    FonctionPublique,
    /// Salariés du secteur privé italien (INPS + INAIL + IRPEF).
    /// Données disponibles depuis le 01/01/2015.
    Italia,
    /// Salariés canadiens hors Québec (RPC, AE, impôt fédéral + Ontario par défaut).
    /// Données disponibles depuis le 01/01/2019.
    Canada,
    /// Salariés québécois (RRQ remplace RPC, AE réduit, RQAP, FSS, impôt fédéral + QC).
    /// Données disponibles depuis le 01/01/2019.
    Quebec,
    /// Salariés du secteur privé allemand (SGB V/VI/III/XI/VII + Lohnsteuer + Kirchensteuer).
    /// Données disponibles depuis le 01/01/2015.
    Allemagne,
    /// Salariés du secteur privé espagnol (régime général, contrato indefinido).
    /// Cotisations : CC, Desempleo, FOGASA, FP, MEI (depuis 2023).
    /// Données disponibles depuis le 01/01/2015.
    Espagne,
    /// Salariés du secteur privé portugais (regime geral de segurança social).
    /// Cotisations : SS (TSU), Acidentes de Trabalho, FCT, FGCT, IRS retenção.
    /// Données disponibles depuis le 01/01/2015.
    Portugal,
    /// Salariés du secteur privé belge (régime général ONSS).
    /// Cotisations : ONSS sal/pat, bonus emploi, réd. structurelle, PP/BV (régional).
    /// region_be : "wallonie" | "flandre" | "bruxelles".
    /// Données disponibles depuis le 01/01/2015.
    Belgique,
    /// Salariés du secteur privé anglais (NI Class 1 + Income Tax PAYE).
    /// Données disponibles depuis le 06/04/2024 (année fiscale 2024/25).
    Angleterre,
    /// Salariés du secteur privé japonais (健康/介護/厚生/雇用/労災 + 所得税 + 住民税).
    /// Régime 協会けんぽ Tokyo. Hypothèse : salarié ≥ 40 ans.
    /// Données disponibles depuis le 01/04/2024.
    Japon,
    /// Salariés du secteur privé chinois, base Pékin (五险一金 + 个人所得税).
    /// Données disponibles depuis le 01/01/2024.
    Chine,
    /// Salariés du secteur privé néerlandais, sous l'âge AOW (régime général).
    /// Net = loonheffing (loonbelasting + premies volksverzekeringen AOW/Anw/Wlz)
    /// − heffingskortingen (algemene heffingskorting + arbeidskorting).
    /// Premies werknemersverzekeringen (AWf/Aof/Whk) et Zvw : 100 % patronales.
    /// Données disponibles depuis le 01/01/2026 (extension 2015-2025 en cours).
    PaysBas,
    /// Salariés du secteur privé australien, résidents fiscaux (PAYG + Medicare + Super).
    /// Données disponibles pour l'exercice 2025-26 (dates 2026). Devise AUD.
    Australie,
    /// Salariés néo-zélandais, résidents fiscaux (PAYE + ACC earner's levy + KiwiSaver).
    /// Données disponibles pour l'année fiscale 2025-26 (dates 2026). Devise NZD.
    NouvelleZelande,
    /// Salariés polonais (umowa o pracę) : ZUS + składka zdrowotna + PIT 12/32.
    /// Données disponibles pour 2025. Devise PLN.
    Pologne,
    /// Salariés sud-coréens : 4대보험 (NPS, NHI+장기요양, 고용, 산재) + 소득세 + 지방소득세.
    /// Données disponibles pour 2025. Devise KRW.
    CoreeDuSud,
    /// Salariés andorrans : CASS 6,5 % + IRPF (0 / 5 / 10 %, depuis 2015). Devise EUR.
    /// Données disponibles pour 2025.
    Andorre,
    /// Salariés monégasques : CAR (retraite) + chômage ; pas d'IR pour les résidents
    /// (sauf nationaux français). CCSS 100 % patronale. Devise EUR. Données : 2025.
    Monaco,
    /// Salariés danois : AM-bidrag 8 % + ATP + impôt (bund/kommune/topskat). Devise DKK.
    /// Données disponibles pour 2025.
    Danemark,
    /// Salariés finlandais (17-68 ans) : TyEL + chômage + assurance maladie
    /// + impôt d'État progressif + impôt communal moyen. Devise EUR. Données : 2026.
    Finlande,
    /// Salariés suédois : arbetsgivaravgifter 31,42 % (100 % patronales) + impôt
    /// communal moyen + impôt d'État 20 %. Devise SEK. Données : 2025.
    Suede,
    /// Salariés estoniens : sotsiaalmaks 33 % (pat) + chômage + 2ᵉ pilier 2 %
    /// + impôt 22 % (exonération de base dégressive). Devise EUR. Données : 2025.
    Estonie,
    /// Salariés lettons : VSAOI 10,5 % sal / 23,59 % pat + IIN 25,5 % / 33 %.
    /// Minimum non imposable 510 €/mois. Devise EUR. Données : 2025.
    Lettonie,
    /// Salariés lituaniens : Sodra 19,5 % sal + GPM 20 % / 32 % (NPD dégressif).
    /// Devise EUR. Données : 2025.
    Lituanie,
    /// Salariés autrichiens : Sozialversicherung 18,07 % sal (plafonnée) + Lohnsteuer
    /// progressif (0 à 55 %). Devise EUR. Données : 2025.
    Autriche,
    /// Salariés tchèques : sociální 7,1 % + zdravotní 4,5 % sal + daň 15 % / 23 %
    /// (sleva 2 570 CZK/mois). Devise CZK. Données : 2025.
    Tchequie,
    /// Salariés slovaques : santé 4 % + sociální 9,4 % sal + daň 19 % / 25 %
    /// (časť nezdaniteľná). Devise EUR. Données : 2025.
    Slovaquie,
    /// Salariés hongrois : TB 18,5 % sal + SZJA 15 % (flat) ; szocho 13 % pat.
    /// Devise HUF. Données : 2025.
    Hongrie,
    /// Salariés slovènes : cotisations 22,1 % sal / 16,1 % pat + dohodnina (16 à 50 %).
    /// Devise EUR. Données : 2025.
    Slovenie,
    /// Salariés grecs : EFKA 13,87 % sal (plafonné) + impôt progressif (9 à 44 %).
    /// Devise EUR. Données : 2025.
    Grece,
    /// Salariés chypriotes : assurance sociale + GESY 11,45 % sal + impôt (0 à 35 %).
    /// Devise EUR. Données : 2025.
    Chypre,
    /// Salariés maltais : SSC 10 % sal (plafonné) + impôt (0 à 35 %, barème single).
    /// Devise EUR. Données : 2025.
    Malte,
    /// Salariés croates : retraite 20 % sal + porez na dohodak (20 % / 30 %) ;
    /// santé 16,5 % pat. Devise EUR. Données : 2025.
    Croatie,
    /// Salariés irlandais : PRSI 4,1 % + USC + Income Tax 20 % / 40 % (crédits).
    /// Devise EUR. Données : 2025.
    Irlande,
    /// Salariés roumains : CAS 25 % + CASS 10 % sal + impôt 10 % ; CAM 2,25 % pat.
    /// Devise RON. Données : 2018-2025 (taux figés depuis OUG 79/2017).
    Roumanie,
    /// Salariés bulgares : cotisations 13,78 % sal (plafonnées) + impôt 10 %.
    /// Devise BGN (euro au 01/01/2026). Données : 2025.
    Bulgarie,
    /// Salariés américains : FICA (Social Security 6,2 % plafonné, Medicare 1,45 %
    /// + 0,9 % surtaxe), impôt fédéral progressif + impôt d'État selon `us_state`.
    /// Devise USD. Données : 2025.
    EtatsUnis,
    /// Salariés mexicains : IMSS obrero ~2,375 % + ISR (art. 96 LISR) − subsidio ;
    /// INFONAVIT 5 % + retiro 2 % employeur. Devise MXN. Données : 2025.
    Mexique,
    /// Salariés brésiliens (CLT) : INSS progressif plafonné + IRRF ; FGTS 8 % +
    /// INSS patronal 20 % employeur. Devise BRL. Données : 2025.
    Bresil,
    /// Salariés des Émirats arabes unis : aucun impôt. Expatrié → net = brut ;
    /// national (GPSSA) → 5 % sal + 12,5 % pat. Devise AED. Données : 2025.
    Emirats,
    /// Salariés indiens : EPF 12 %, ESI 0,75 % (si ≤ 21 000 ₹), Professional Tax ;
    /// impôt ancien/nouveau régime (sec. 115BAC). Devise INR. Données : 2025-26.
    Inde,
}

impl Pays {
    /// Tous les régimes, dans l'ordre de l'enum. `tests/fiabilite.rs` vérifie
    /// qu'elle suit l'enum : un variant oublié ici y casse un test.
    pub const TOUS: [Pays; 44] = [
        Pays::France, Pays::Suisse, Pays::Luxembourg, Pays::FonctionPublique,
        Pays::Italia, Pays::Canada, Pays::Quebec, Pays::Allemagne, Pays::Espagne,
        Pays::Portugal, Pays::Belgique, Pays::Angleterre, Pays::Japon, Pays::Chine,
        Pays::PaysBas, Pays::Australie, Pays::NouvelleZelande, Pays::Pologne,
        Pays::CoreeDuSud, Pays::Andorre, Pays::Monaco, Pays::Danemark, Pays::Finlande,
        Pays::Suede, Pays::Estonie, Pays::Lettonie, Pays::Lituanie, Pays::Autriche,
        Pays::Tchequie, Pays::Slovaquie, Pays::Hongrie, Pays::Slovenie, Pays::Grece,
        Pays::Chypre, Pays::Malte, Pays::Croatie, Pays::Irlande, Pays::Roumanie,
        Pays::Bulgarie, Pays::EtatsUnis, Pays::Mexique,
        Pays::Bresil, Pays::Emirats, Pays::Inde,
    ];

    /// Nom français du régime, celui des pages publiques (veille, sitemap). Le
    /// front garde le sien dans la table `PAYS` de `src/main.js`, drapeau compris.
    /// `match` exhaustif : un régime ajouté sans nom ne compile pas.
    pub fn nom_fr(&self) -> &'static str {
        match self {
            Pays::France => "France",
            Pays::Suisse => "Suisse",
            Pays::Luxembourg => "Luxembourg",
            Pays::FonctionPublique => "Fonction publique territoriale",
            Pays::Italia => "Italie",
            Pays::Canada => "Canada (Ontario)",
            Pays::Quebec => "Québec",
            Pays::Allemagne => "Allemagne",
            Pays::Espagne => "Espagne",
            Pays::Portugal => "Portugal",
            Pays::Belgique => "Belgique",
            Pays::Angleterre => "Angleterre",
            Pays::Japon => "Japon",
            Pays::Chine => "Chine",
            Pays::PaysBas => "Pays-Bas",
            Pays::Australie => "Australie",
            Pays::NouvelleZelande => "Nouvelle-Zélande",
            Pays::Pologne => "Pologne",
            Pays::CoreeDuSud => "Corée du Sud",
            Pays::Andorre => "Andorre",
            Pays::Monaco => "Monaco",
            Pays::Danemark => "Danemark",
            Pays::Finlande => "Finlande",
            Pays::Suede => "Suède",
            Pays::Estonie => "Estonie",
            Pays::Lettonie => "Lettonie",
            Pays::Lituanie => "Lituanie",
            Pays::Autriche => "Autriche",
            Pays::Tchequie => "Tchéquie",
            Pays::Slovaquie => "Slovaquie",
            Pays::Hongrie => "Hongrie",
            Pays::Slovenie => "Slovénie",
            Pays::Grece => "Grèce",
            Pays::Chypre => "Chypre",
            Pays::Malte => "Malte",
            Pays::Croatie => "Croatie",
            Pays::Irlande => "Irlande",
            Pays::Roumanie => "Roumanie",
            Pays::Bulgarie => "Bulgarie",
            Pays::EtatsUnis => "États-Unis",
            Pays::Mexique => "Mexique",
            Pays::Bresil => "Brésil",
            Pays::Emirats => "Émirats arabes unis",
            Pays::Inde => "Inde",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Salarie {
    pub nom:          String,
    pub prenom:       String,
    #[serde(with = "rust_decimal::serde::str")]
    pub salaire_brut: Decimal,
    pub statut:       Statut,
    #[serde(default)]
    pub alsace_moselle: bool,
    #[serde(default)]
    pub pays: Pays,
    /// Code canton suisse à 2 lettres (ex. "GE", "ZH") — utilisé pour l'IS.
    #[serde(default)]
    pub canton: Option<String>,
    /// Code tarif IS OIS (A0, A1, A2, B0, B1, B2, C0, C1, C2, H0, H1, H2).
    #[serde(default)]
    pub tarif_is: Option<String>,
    /// Vrai si le salarié est soumis à la retenue à la source (IS) suisse.
    #[serde(default)]
    pub assujetti_is: bool,
    /// Code région italienne à 2 lettres (ex. "LO" Lombardia, "LA" Lazio).
    /// Utilisé pour le calcul de l'addizionale regionale IRPEF.
    #[serde(default)]
    pub regione: Option<String>,
    /// Vrai pour les contrats à durée déterminée italiens (contratto a tempo determinato).
    /// Déclenche la majoration NASpI CDD (+1,40 % patronal).
    #[serde(default)]
    pub contratto_termine: bool,
    /// Code province canadienne à 2 lettres (ex. "AB", "BC", "ON").
    /// Détermine l'impôt provincial pour Pays::Canada.
    /// Non utilisé pour Pays::Quebec (régime distinct).
    #[serde(default)]
    pub province: Option<String>,
    /// Code État américain à 2 lettres (TX, FL, WA, IL, CO, PA, CA, NY).
    /// Détermine l'impôt d'État pour Pays::EtatsUnis. Défaut : "TX".
    #[serde(default)]
    pub us_state: Option<String>,
    /// Régime d'impôt indien : "nouveau" (défaut, sec. 115BAC) | "ancien".
    #[serde(default)]
    pub inde_regime: Option<String>,
    /// Émirats : vrai si le salarié est un national émirati (→ GPSSA).
    /// Défaut/false : expatrié, aucune cotisation, net = brut.
    #[serde(default)]
    pub emirati_national: Option<bool>,
    /// Taux AT/MP notifié à l'établissement, en fraction (« 0.0150 ») ; absent :
    /// le taux par défaut en base.
    #[serde(default)]
    pub taux_at: Option<String>,
    /// Taux de versement mobilité de la commune, en fraction (« 0.0295 ») ;
    /// absent ou nul : pas de versement mobilité.
    #[serde(default)]
    pub taux_vm: Option<String>,
    /// Complémentaire santé collective (mutuelle d'entreprise), le cas échéant.
    #[serde(default)]
    pub mutuelle: Option<ContratCollectif>,
    /// Prévoyance complémentaire collective (incapacité, invalidité, décès),
    /// en plus de la prévoyance cadre minimale de 1,50 %.
    #[serde(default)]
    pub prevoyance: Option<ContratCollectif>,
    /// Steuerklasse allemande (1-6). Défaut : 1 (célibataire).
    #[serde(default)]
    pub steuerklasse: Option<u8>,
    /// Vrai si le salarié est sans enfant (>23 ans) → Kinderlosenzuschlag PV actif.
    #[serde(default)]
    pub kinderlos: Option<bool>,
    /// Code Land allemand à 2 lettres (ex. "BY", "BW", "NW"). Kirchensteuer.
    #[serde(default)]
    pub land: Option<String>,
    /// Vrai si membre d'une église → Kirchensteuer prélevée.
    #[serde(default)]
    pub kirchenmitglied: Option<bool>,
    /// Région belge pour le précompte professionnel (PP/BV).
    /// Valeurs : "wallonie", "flandre", "bruxelles" (défaut : "bruxelles").
    #[serde(default)]
    pub region_be: Option<String>,
    /// Quotité de travail en % (100 = temps plein, 80 = 4/5, 50 = mi-temps…).
    /// Sert à proratiser le SMIC dans la formule Fillon (§670 BOSS / CSS art. L241-13).
    #[serde(default = "etp_default")]
    pub etp: f64,
    /// Vrai si l'employeur est une entreprise adaptée (EA) → aide au poste versée
    /// par l'État (ASP) au titre de l'emploi d'un travailleur handicapé (RQTH).
    /// France privé uniquement ; cumulable avec Alsace-Moselle, incompatible FPT.
    #[serde(default)]
    pub entreprise_adaptee: bool,
    /// Vrai si le travailleur handicapé est accueilli en ESAT : rémunération
    /// garantie (CASF art. R243-5), aide au poste et compensation des charges
    /// par l'État, ni chômage ni AGS ni réduction générale. France privé
    /// uniquement ; incompatible avec l'entreprise adaptée.
    #[serde(default)]
    pub esat: bool,
    /// Employeur affilié à une caisse de congés payés pour ce salarié (BTP,
    /// transport routier, spectacle, manutention portuaire, ou affiliation
    /// volontaire) : la caisse verse l'indemnité de congés, pas l'employeur ;
    /// coefficient de la réduction générale × 100/90 (BOSS RGDU §410-430).
    #[serde(default)]
    pub caisse_conges: bool,
    /// Contrat à durée déterminée (Paramètres) : None = CDI. France privé
    /// (crate::calculs::cdd) : contribution CPF-CDD, indemnité de fin de contrat.
    #[serde(default)]
    pub cdd: Option<crate::calculs::cdd::Cdd>,
    /// Fin du CDD dans le mois (ligne du menu « + ») ; le moteur y rend
    /// l'indemnité de fin de contrat (`resultat`).
    #[serde(default)]
    pub fin_cdd: Option<crate::calculs::cdd::FinCdd>,
    /// Convention collective appliquée (code IDCC sur 4 chiffres, ex. "0016").
    /// None = aucune (régime légal). France privé uniquement.
    #[serde(default)]
    pub convention_idcc: Option<String>,
    /// Indemnités de repas IDCC 0016 du mois (nombre de chaque), versées en net
    /// en bas de bulletin. Ignorées si la convention appliquée n'est pas 0016.
    #[serde(default)]
    pub indemnites_repas: Option<IndemnitesRepasCcn>,
    /// Avantages en nature du mois (repas, logement, véhicule, outils NTIC,
    /// autres). Ajoutés au brut soumis à cotisations, puis retenus sur le net :
    /// ils ne sont pas payés en espèces. France privé uniquement.
    #[serde(default)]
    pub avantages_nature: Vec<AvantageNatureInput>,
    /// Tranche d'âge pour l'aide au poste EA : "m50" | "50_55" | "56p". Défaut "m50".
    #[serde(default)]
    pub tranche_age_ea: Option<String>,
    /// Heures supplémentaires du mois (temps plein), saisies par taux de majoration :
    /// l'utilisateur choisit la tranche, le simulateur ne découpe rien. Légalement,
    /// +25 % pour les 8 premières heures de la semaine, +50 % au-delà.
    #[serde(default)]
    pub heures_supp_25: f64,
    #[serde(default)]
    pub heures_supp_50: f64,
    /// Heures complémentaires du mois (temps partiel), saisies par taux de majoration.
    /// Légalement, +10 % dans la limite du dixième des heures contractuelles, +25 % au-delà.
    #[serde(default)]
    pub heures_comp_10: f64,
    #[serde(default)]
    pub heures_comp_25: f64,
    /// Heures supplémentaires STRUCTURELLES mensualisées (horaire au-delà de 35 h :
    /// heures hebdo au-delà de 35 × 52/12), distinctes des heures supp. ponctuelles
    /// ci-dessus. Mêmes majorations (+25 % de la 36e à la 43e heure, +50 % au-delà,
    /// C. trav. L3121-36) et mêmes exonérations.
    #[serde(default)]
    pub heures_struct_25: f64,
    #[serde(default)]
    pub heures_struct_50: f64,
    /// Salaire de base mensuel (hors primes/HS), sert à dériver le taux horaire
    /// = salaire_base / (151,67 × ETP/100). TEXT pour précision ; fallback salaire_brut si absent.
    #[serde(default)]
    pub salaire_base: Option<String>,
    /// Effectif de l'entreprise, en nombre de salariés (« 43 ») : déduction
    /// forfaitaire patronale HS, coefficient de la réduction générale, FNAL de
    /// la fonction publique. Les anciennes tranches "moins20" | "20_249" |
    /// "250p" restent lues (calculs::effectif). Absent : 10 salariés.
    #[serde(default)]
    pub effectif: Option<String>,
    /// Ancienneté dans l'entreprise en années entières (0-100). Conditionne le
    /// maintien de salaire en cas d'absence maladie : < 1 an aucun maintien,
    /// 1 à < 3 ans régime légal de mensualisation, ≥ 3 ans régime conventionnel
    /// IDCC 0016 (plus favorable). Défaut : 1 an (régime légal).
    #[serde(default)]
    pub anciennete: Option<i64>,
    /// Taux de prélèvement à la source personnalisé, en fraction (0.074 = 7,4 %),
    /// tel que transmis par l'administration (avis d'impôt, impots.gouv). None :
    /// taux par défaut de la grille (art. 204 H, III du CGI). France et FPT.
    #[serde(default, with = "rust_decimal::serde::str_option")]
    pub taux_pas: Option<Decimal>,
    /// Domicile fiscal pour la grille de taux par défaut : "metropole" (défaut,
    /// métropole ou hors de France), "grm" (Guadeloupe, La Réunion, Martinique),
    /// "gm" (Guyane, Mayotte).
    #[serde(default)]
    pub pas_zone: Option<String>,
    /// Contrat court (CDD ou mission ≤ 2 mois, deux premiers mois d'embauche) :
    /// abattement d'un demi-SMIC sur l'assiette du PAS au taux par défaut.
    #[serde(default)]
    pub contrat_court: bool,
    /// Classement conventionnel (IDCC 0016 seulement) : branche ("marchandises",
    /// "voyageurs"…), catégorie ("ouvriers"…) et coefficient tels qu'en table
    /// ccn_minima (0146). Les trois ensemble, sinon pas de contrôle du minimum.
    #[serde(default)]
    pub ccn_branche: Option<String>,
    #[serde(default)]
    pub ccn_categorie: Option<String>,
    #[serde(default)]
    pub ccn_coefficient: Option<String>,
    /// Primes et autres éléments en euros du mois, chacun avec sa NATURE, qui
    /// décide de son entrée dans l'assiette du SMIC, du taux horaire des heures
    /// supp. et du dixième des congés payés (crate::calculs::elements). Ils sont
    /// COMPRIS dans `salaire_brut` ; ce qui dépasse `salaire_base` sans être
    /// décrit ici est traité comme un élément de nature « autre ».
    #[serde(default)]
    pub elements: Vec<ElementRemuneration>,
    /// Usage interne de la paie inversée : sonder le net d'un salaire de base
    /// sans complément différentiel SMIC. Jamais lu ni écrit en JSON.
    #[serde(skip)]
    pub sans_complement_smic: bool,
    /// Part du brut soumise à la CSG/CRDS SANS l'abattement de 1,75 % :
    /// indemnité de rupture soumise (service-public F13965 : « sans abattement
    /// de 1,75 % »). Interne, posée par la fin de contrat (lot H).
    #[serde(skip)]
    pub csg_sans_abattement: Decimal,
    /// Rapport « rémunération due au titre du mois ÷ rémunération due si le
    /// salarié avait été présent tout le mois » imposé au SMIC de référence de
    /// la réduction générale, quand le mois est incomplet (entrée ou sortie,
    /// BOSS RGDU §710) ; remplace la correction d'absence. Interne, posé par
    /// la fin de contrat (lot H).
    #[serde(skip)]
    pub ratio_smic_rg: Option<Decimal>,
    /// Lot I — ce qui se règle après le net (titres-restaurant, transport,
    /// acompte, saisie, pension alimentaire). France privé uniquement.
    #[serde(default)]
    pub apres_net: Option<ApresNetInput>,
    /// Lot F — relevé d'heures hebdomadaire (France privé). Présent, il
    /// REMPLACE les heures supp. et compl. saisies par taux : le simulateur
    /// découpe lui-même (crate::calculs::temps_travail).
    #[serde(default)]
    pub releve_heures: Option<crate::calculs::temps_travail::ReleveHeures>,
    /// Lot F2 — jours fériés travaillés du mois (France privé) : indemnité du
    /// 1er mai, majoration d'accord des autres (crate::calculs::feries).
    #[serde(default)]
    pub feries_travailles: Vec<crate::calculs::feries::FerieTravaille>,
    /// Lot F3 — convention de forfait en jours sur l'année (France privé) :
    /// écarte heures supp./compl. et relevé, paie le rachat de jours de repos
    /// (crate::calculs::forfait_jours).
    #[serde(default)]
    pub forfait_jours: Option<crate::calculs::forfait_jours::ForfaitJours>,
    /// Lot F4 — astreintes du mois (France privé) : contrepartie saisie,
    /// interventions versées au relevé (crate::calculs::astreintes).
    #[serde(default)]
    pub astreinte: Option<crate::calculs::astreintes::Astreinte>,
    /// Lot F5 — aménagement du temps de travail sur plusieurs semaines (cycle,
    /// annualisation) : heures supp. décomptées en fin de période
    /// (crate::calculs::amenagement). Remplace relevé et heures par taux.
    #[serde(default)]
    pub amenagement: Option<crate::calculs::amenagement::Amenagement>,
    /// Lot F7 — journée de solidarité du mois (France privé) : heures non
    /// rémunérées retirées du relevé (crate::calculs::solidarite).
    #[serde(default)]
    pub solidarite: Option<crate::calculs::solidarite::Solidarite>,
    /// Lot D — commission à barème progressif sur le chiffre d'affaires
    /// (France privé, crate::calculs::commission).
    #[serde(default)]
    pub commission_bareme: Option<crate::calculs::commission::CommissionBareme>,
}

fn etp_default() -> f64 { 100.0 }

/// Nature d'un élément de rémunération (lot D). Elle seule décide des
/// inclusions : voir `crate::calculs::elements::regle`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NatureElement {
    /// Prime de rendement ou de productivité, individuelle.
    Rendement,
    /// Commissions sur ventes.
    Commission,
    /// Prime d'ancienneté versée chaque mois.
    Anciennete,
    /// Prime d'assiduité versée chaque mois.
    Assiduite,
    /// Prime liée à des conditions particulières de travail (insalubrité,
    /// salissure, danger, coupures…).
    Conditions,
    /// 13e mois, prime de fin d'année ou de vacances, versée pour l'année.
    Treizieme,
    /// Prime exceptionnelle, ponctuelle.
    Exceptionnelle,
    /// Nature non précisée (l'ancienne ligne « Prime »).
    #[default]
    Autre,
    /// Complément différentiel SMIC posé par le moteur, jamais saisi.
    ComplementSmic,
}

/// Un élément de rémunération en euros, compris dans le brut.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ElementRemuneration {
    /// Code de rubrique (« PRIME_ANCIENNETE »…), libre.
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub libelle: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub montant: Decimal,
    #[serde(default)]
    pub nature: NatureElement,
}

/// Les trois assiettes qui trient les éléments de rémunération, renvoyées pour
/// le panneau « composition de la rémunération ». France privé seulement.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssiettesResult {
    /// Rémunération comparée au SMIC (base + éléments retenus + avantages en nature).
    #[serde(with = "rust_decimal::serde::str")] pub smic: Decimal,
    /// Minimum du mois : SMIC mensuel × quotité.
    #[serde(with = "rust_decimal::serde::str")] pub smic_minimum: Decimal,
    /// Complément différentiel ajouté au brut (0 si aucun).
    #[serde(with = "rust_decimal::serde::str")] pub complement_smic: Decimal,
    /// Rémunération mensuelle d'où se déduit le taux horaire des heures supp.
    #[serde(with = "rust_decimal::serde::str")] pub taux_hs: Decimal,
    /// Rémunération mensuelle admise au dixième des congés payés (× 12).
    #[serde(with = "rust_decimal::serde::str")] pub dixieme: Decimal,
    /// Salaire de base et chaque élément, avec ses trois verdicts.
    pub lignes: Vec<LigneComposition>,
}

/// Un élément de la rémunération et son sort dans chacune des trois assiettes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LigneComposition {
    pub libelle: String,
    pub nature: Option<NatureElement>,
    #[serde(with = "rust_decimal::serde::str")]
    pub montant: Decimal,
    pub smic: LigneVerdict,
    pub taux_hs: LigneVerdict,
    pub dixieme: LigneVerdict,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LigneVerdict {
    pub retenu: bool,
    /// Clé du motif ; texte et source dans `elements::motif`.
    pub motif: String,
}

/// Spécification d'une absence maladie envoyée par le front (snake_case,
/// comme les champs de Salarie). Tous les champs hors dates ont un défaut
/// pour rester rétro-compatible.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbsenceInput {
    /// Type d'arrêt : "maladie" (non professionnelle) | "conge" (congés payés)
    /// | "sans_solde" (congé sans solde) | "greve" (retenue au libellé neutre,
    /// R3243-4) | "pro" (accident du travail / MP).
    #[serde(default)]
    pub type_arret: String,
    /// Dates ISO YYYY-MM-DD.
    pub date_debut: String,
    pub date_fin:   String,
    /// "calendaire" | "moyens" | "heures" (+ anciens "ouvrables"/"ouvres").
    #[serde(default)]
    pub methode:    String,
    /// "ouvres" | "ouvrables" — pilote le diviseur pour "moyens"/"heures".
    #[serde(default)]
    pub jours_type: String,
    /// Heures/mois (méthode "heures"). Défaut 151,67 si absent.
    #[serde(default)]
    pub heures_mois: Option<f64>,
    /// Code IDCC de la convention collective. Défaut "0016" (transport).
    #[serde(default)]
    pub convention_idcc: Option<String>,
    /// Lot G — compteurs de congés saisis (type "conge") ; absent = estimés.
    #[serde(default)]
    pub compteurs: Option<CompteursCongesInput>,
    /// Lot F3 — jours du forfait annuel, posé par generer_bulletin quand le
    /// salarié est en forfait jours (jamais lu du JSON) : la retenue d'absence
    /// se fait alors au salaire journalier du forfait (crate::calculs::absence).
    #[serde(skip)]
    pub jours_forfait: Option<u32>,
}

/// Lot G — compteurs de congés payés saisis dans le panneau « Congé payé »,
/// en jours de l'unité du décompte (ouvrés ou ouvrables). Un champ absent est
/// estimé (voir calculs::conges_payes).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CompteursCongesInput {
    /// Jours acquis sur la période de référence précédente (N-1).
    #[serde(default)]
    pub n1_acquis: Option<f64>,
    /// Jours de N-1 déjà pris avant ce congé.
    #[serde(default)]
    pub n1_pris: Option<f64>,
    /// Rémunération brute totale de la période N-1 (assiette du dixième).
    #[serde(default)]
    pub n1_reference: Option<f64>,
    /// Jours acquis depuis le début de la période en cours (N).
    #[serde(default)]
    pub n_acquis: Option<f64>,
    /// Jours de N déjà pris avant ce congé.
    #[serde(default)]
    pub n_pris: Option<f64>,
    /// Rémunération brute perçue depuis le début de la période N.
    #[serde(default)]
    pub n_reference: Option<f64>,
}

/// Un compteur de congés après le congé du mois.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompteurConges {
    #[serde(with = "rust_decimal::serde::str")] pub acquis:     Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub pris_avant: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub pris_mois:  Decimal,
    /// Acquis − pris avant − pris ce mois (négatif : droits dépassés).
    #[serde(with = "rust_decimal::serde::str")] pub solde:      Decimal,
    /// Rémunération de référence de la période (assiette de son dixième).
    #[serde(with = "rust_decimal::serde::str")] pub reference:  Decimal,
    /// Part du dixième due pour les jours pris ce mois sur ce compteur.
    #[serde(with = "rust_decimal::serde::str")] pub dixieme:    Decimal,
    /// Valeurs estimées (rien de saisi) plutôt que saisies.
    pub estime: bool,
}

/// Lot G — compteurs N-1 et N d'un congé payé.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompteursConges {
    /// "ouvres" | "ouvrables".
    pub unite: String,
    /// Début de la période de référence en cours (1er juin), ISO.
    pub debut_periode_n: String,
    pub n1: CompteurConges,
    pub n:  CompteurConges,
    /// Jours pris au-delà des droits des deux compteurs (0 sinon).
    #[serde(with = "rust_decimal::serde::str")] pub au_dela: Decimal,
}

/// Résultat du calcul d'absence maladie (retenue + maintien employeur + IJSS),
/// renvoyé dans le Bulletin pour affichage. Voir crate::calculs::absence.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbsenceResult {
    #[serde(with = "rust_decimal::serde::str")] pub retenue:   Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub maintien:  Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub ijss_brut: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub ijss_net:  Decimal,
    /// Brut mensuel plein réellement utilisé pour les calculs d'absence : le
    /// brut saisi, ou le brut RECONSTITUÉ quand l'utilisateur a saisi un net
    /// (mode paie inversée). Sert de base « Brut » aux panneaux f(x).
    #[serde(with = "rust_decimal::serde::str")] pub brut_mensuel: Decimal,
    /// IJSS imposables (base PAS) : jours indemnisés des 60 premiers jours
    /// d'arrêt (60 − 3 j de carence = 57 j max).
    #[serde(with = "rust_decimal::serde::str")] pub ijss_imposable: Decimal,
    /// Ajustement du net (garantie du net) : retenue supplémentaire sur le brut
    /// neutralisant le gain de cotisations créé par la déduction des IJSS.
    /// Calculé par dichotomie dans le bulletin France (0 si pas d'IJSS).
    #[serde(with = "rust_decimal::serde::str")] pub ajustement_net: Decimal,
    // ── Intermédiaires de calcul (transparence des formules f(x) côté front) ──
    /// Diviseur mensuel de la retenue (jours du mois, 26, 21,67 ou jours réels).
    #[serde(with = "rust_decimal::serde::str")] pub diviseur_retenue: Decimal,
    /// Salaire journalier perdu (retenue ÷ jours comptés) — base du maintien.
    #[serde(with = "rust_decimal::serde::str")] pub per_day_maintien: Decimal,
    /// Carence du maintien en jours (7 légal, 5 conventionnel, 0 si aucun).
    pub carence_maintien: i64,
    /// Jours indemnisés et taux de chaque tranche du maintien (0 si aucune).
    pub jours_maintien_t1: i64,
    pub jours_maintien_t2: i64,
    #[serde(with = "rust_decimal::serde::str")] pub taux_maintien_t1: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub taux_maintien_t2: Decimal,
    /// Régime local Alsace-Moselle appliqué (100 % dès le 1er jour, art. L1226-23).
    #[serde(default)]
    pub am_local: bool,
    /// Salaire de référence IJSS = min(brut mensuel ; coeff × SMIC).
    #[serde(with = "rust_decimal::serde::str")] pub salaire_ref_ijss: Decimal,
    /// Coefficient de plafonnement du salaire de référence (1,4 ou 1,8 SMIC).
    #[serde(with = "rust_decimal::serde::str")] pub coeff_plafond_ijss: Decimal,
    /// Salaire journalier de base SS = salaire de référence × 3 ÷ 91,25.
    #[serde(with = "rust_decimal::serde::str")] pub sjb: Decimal,
    /// Indemnité journalière de la tranche 1 (50 % du SJB en maladie ;
    /// 60 % du SJR les 28 premiers jours en AT/MP), arrondie au centime.
    #[serde(with = "rust_decimal::serde::str")] pub ijss_jour: Decimal,
    // ── Spécifique AT/MP (IJ à deux tranches, sans carence) — zéro en maladie ──
    /// Type d'arrêt du calcul ("maladie" | "sans_solde" | "pro") — branche les
    /// panneaux f(x) côté front sans parser le libellé.
    #[serde(default)]
    pub type_arret: String,
    /// IJ journalière tranche 2 (80 % du SJR dès le 29e jour, AT/MP).
    #[serde(default, with = "rust_decimal::serde::str")] pub ijss_jour_t2: Decimal,
    /// Jours indemnisés par tranche (maladie : t1 = jours_ijss, t2 = 0).
    #[serde(default)]
    pub jours_ijss_t1: i64,
    #[serde(default)]
    pub jours_ijss_t2: i64,
    /// Taux des tranches (0,50 maladie ; 0,60/0,80 AT/MP).
    #[serde(default, with = "rust_decimal::serde::str")] pub taux_ijss_t1: Decimal,
    #[serde(default, with = "rust_decimal::serde::str")] pub taux_ijss_t2: Decimal,
    /// Plafond du salaire journalier de référence AT/MP (0,834 % du PASS).
    #[serde(default, with = "rust_decimal::serde::str")] pub plafond_sjr_ijss: Decimal,
    /// Assiette de référence de la garantie du net (base − retenue + maintien),
    /// et net cible correspondant. Remplis par le bulletin France (0 sinon).
    #[serde(with = "rust_decimal::serde::str")] pub assiette_ref: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub net_cible: Decimal,
    pub jours_absence:  i64,
    pub jours_ijss:     i64,
    pub jours_maintien: i64,
    /// Frise du maintien : un code par jour CALENDAIRE de l'arrêt (du 1er au
    /// dernier), pour la visualisation front. Valeurs : "carence" | "t1" (taux
    /// fort) | "t2" (taux réduit) | "hors" (week-end/férié non compté ou au-delà
    /// du barème). Vide pour un congé sans solde.
    #[serde(default)]
    pub frise_maintien: Vec<String>,
    /// Frise des IJSS : un code par jour calendaire. Valeurs : "carence" (3 j en
    /// maladie) | "ijss1" | "ijss2" (tranche 80 % AT/MP) | "hors".
    #[serde(default)]
    pub frise_ijss: Vec<String>,
    /// Net avant impôt (net à payer) du bulletin de RÉFÉRENCE : plein mois sans
    /// absence, même brut. Rempli par le bulletin France (0 sinon). Sert à
    /// estimer la perte de salaire du salarié (net_reference − net_a_payer).
    #[serde(default, with = "rust_decimal::serde::str")]
    pub net_reference: Decimal,
    /// Coût total employeur du bulletin de RÉFÉRENCE (plein mois sans absence).
    /// Rempli par le bulletin France (0 sinon). Fourni à titre indicatif : il
    /// n'entre PAS dans le coût employeur de l'absence, qui ne porte que sur les
    /// jours d'arrêt du mois et n'est donc pas comparable à un mois plein.
    #[serde(default, with = "rust_decimal::serde::str")]
    pub cout_reference: Decimal,
    /// Ex. "maladie · ÷21,67 ouvrés".
    pub libelle:    String,
    /// Ex. "IDCC 0016".
    pub convention: String,
}

/// Résultat de la prise de congés payés : retenue sur le brut + indemnité de
/// congés payés = MAX(maintien de salaire ; méthode du dixième), art. L3141-24
/// C. trav. Voir crate::calculs::conges_payes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CongesPayesResult {
    /// Retenue pour absence (ligne négative sur le brut).
    #[serde(with = "rust_decimal::serde::str")] pub retenue:   Decimal,
    /// Indemnité de congés payés = max(maintien ; dixième) — L3141-24 III.
    #[serde(with = "rust_decimal::serde::str")] pub indemnite: Decimal,
    /// Méthode retenue pour l'indemnité : "maintien" | "dixieme".
    pub methode_indemnite: String,
    /// Maintien de salaire (L3141-24 II) = montant de la retenue.
    #[serde(with = "rust_decimal::serde::str")] pub montant_maintien: Decimal,
    /// Méthode du dixième (L3141-24 I), proratisée aux jours pris.
    #[serde(with = "rust_decimal::serde::str")] pub montant_dixieme:  Decimal,
    // ── Intermédiaires de calcul (transparence des formules f(x) côté front) ──
    /// Brut mensuel plein (saisi, ou reconstitué en paie inversée).
    #[serde(with = "rust_decimal::serde::str")] pub brut_mensuel: Decimal,
    /// Diviseur mensuel de la retenue (jours du mois, 26, 21,67 ou jours réels).
    #[serde(with = "rust_decimal::serde::str")] pub diviseur_retenue: Decimal,
    /// Jours comptés pour la retenue (selon la méthode choisie).
    pub jours_pris: i64,
    /// Rémunération mensuelle admise au dixième (lot D) : base, primes
    /// mensuelles admises, avantages en nature, heures supp. structurelles.
    #[serde(default, with = "rust_decimal::serde::str")] pub mensuel_dixieme: Decimal,
    /// Assiette du dixième : 12 × `mensuel_dixieme` — hypothèse du simulateur
    /// (salaire constant ; 13e mois et primes annuelles exclus, Cass. soc.
    /// 8 juin 2011, n° 09-71056).
    #[serde(with = "rust_decimal::serde::str")] pub assiette_dixieme: Decimal,
    /// Dixième total de la période de référence = assiette ÷ 10.
    #[serde(with = "rust_decimal::serde::str")] pub dixieme_total: Decimal,
    /// Jours pris comptés pour le prorata du dixième (ouvrés/ouvrables).
    pub jours_pris_dixieme: i64,
    /// Congés acquis annuels du prorata : 30 ouvrables | 25 ouvrés.
    pub jours_acquis: i64,
    /// Unité du prorata du dixième : "ouvres" | "ouvrables".
    pub unite_dixieme: String,
    /// Ex. "congés payés · ÷21,67 ouvrés".
    pub libelle: String,
    /// Lot G — imputation sur les compteurs N-1 puis N, dixième par compteur.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compteurs: Option<CompteursConges>,
}

/// Un avantage en nature saisi. Champs utiles selon `nature` :
///   repas     : nombre (repas du mois), cantine, participation ;
///   logement  : methode "forfait" (nombre = pièces principales) ou "reel"
///               (montant = valeur locative + accessoires du mois), participation ;
///   vehicule  : mode "achat" | "location", cout (achat TTC ou coût global
///               annuel TTC de location), plus_de_5_ans, carburant, electrique,
///               eco_score, mise_a_disposition (AAAA-MM-JJ), participation ;
///   ntic      : cout (achat TTC ou abonnement annuel TTC), participation ;
///   autre     : montant (valeur réelle du mois), libelle, participation.
/// `participation` = somme versée par le salarié pour le mois.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AvantageNatureInput {
    pub nature: String,
    #[serde(default)] pub nombre: f64,
    #[serde(default)] pub montant: f64,
    #[serde(default)] pub cout: f64,
    #[serde(default)] pub participation: f64,
    #[serde(default)] pub cantine: bool,
    #[serde(default)] pub methode: Option<String>,
    #[serde(default)] pub mode: Option<String>,
    #[serde(default)] pub plus_de_5_ans: bool,
    #[serde(default)] pub carburant: bool,
    #[serde(default)] pub electrique: bool,
    #[serde(default)] pub eco_score: bool,
    #[serde(default)] pub mise_a_disposition: Option<String>,
    #[serde(default)] pub libelle: Option<String>,
}

/// Avantage en nature valorisé pour le mois : ajouté au brut, retenu sur le net.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LigneAvantage {
    pub code:        String,
    pub libelle:     String,
    #[serde(with = "rust_decimal::serde::str")]
    pub montant:     Decimal,
    /// Calcul en une ligne (« 12 repas × 5,50 € − 0,00 € = 66,00 € »).
    pub calcul:      String,
    pub explication: String,
    pub loi_ref:     Option<String>,
}

/// Lot I — saisie de ce qui se règle après le net (menu « + »). Montants en
/// euros du mois ; 0 = rien de saisi.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ApresNetInput {
    /// Titres-restaurant : nombre de titres du mois.
    #[serde(default)]
    pub titres_nombre: f64,
    /// Valeur faciale d'un titre.
    #[serde(default)]
    pub titres_valeur: f64,
    /// Part patronale en % de la valeur (50 à 60) ; 0 = minimum légal.
    #[serde(default)]
    pub titres_part_patronale: f64,
    /// Prix mensuel de l'abonnement de transport public (2e classe).
    #[serde(default)]
    pub transport_abonnement: f64,
    /// Acompte versé dans le mois.
    #[serde(default)]
    pub acompte: f64,
    /// Saisie sur salaire notifiée.
    #[serde(default)]
    pub saisie: bool,
    /// Reste dû au créancier de la saisie ; 0 = sans limite (quotité entière).
    #[serde(default)]
    pub saisie_creance: f64,
    /// Pension alimentaire mensuelle recouvrée sur le salaire.
    #[serde(default)]
    pub pension: f64,
    /// Personnes à charge (majorent les seuils du barème de saisie).
    #[serde(default)]
    pub personnes_a_charge: u32,
}

/// Lot I — retenue réglée sur le net : part salariale des titres-restaurant
/// (dans le net à payer avant impôt), saisie, pension alimentaire et acompte
/// (après l'impôt à la source).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LigneApresNet {
    pub code:        String,
    pub libelle:     String,
    #[serde(with = "rust_decimal::serde::str")]
    pub montant:     Decimal,
    /// false : comprise dans `net_a_payer` ; true : retenue après le PAS.
    pub apres_impot: bool,
    /// Calcul en une ligne, chiffres seulement.
    pub calcul:      String,
    pub explication: String,
    pub loi_ref:     Option<String>,
    /// Dépense de l'employeur hors brut que la ligne entraîne (part patronale
    /// exonérée des titres-restaurant), comprise dans le coût employeur.
    #[serde(default, with = "rust_decimal::serde::str_option", skip_serializing_if = "Option::is_none")]
    pub charge_employeur: Option<Decimal>,
}

/// Nombre d'indemnités de repas IDCC 0016 saisies pour le mois.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IndemnitesRepasCcn {
    /// Repas unique, zone de camionnage autour de Paris (protocole art. 4).
    #[serde(default)]
    pub repas_unique: f64,
    /// Repas unique de nuit, service d'au moins 4 h entre 22 h et 7 h (art. 12).
    #[serde(default)]
    pub repas_unique_nuit: f64,
    /// Indemnité spéciale, amplitude sans coupure d'au moins 1 h (art. 7).
    #[serde(default)]
    pub speciale: f64,
    /// Casse-croûte, prise de service avant 5 h en déplacement (art. 5).
    #[serde(default)]
    pub casse_croute: f64,
}

/// Remboursement de frais professionnels versé en net, en bas de bulletin :
/// hors brut, hors cotisations, hors net imposable.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LigneFrais {
    pub code:        String,
    pub libelle:     String,
    #[serde(with = "rust_decimal::serde::str")]
    pub nombre:      Decimal,
    /// None si aucun barème n'est intégré pour la date de paie.
    #[serde(with = "rust_decimal::serde::str_option")]
    pub montant_unitaire: Option<Decimal>,
    #[serde(with = "rust_decimal::serde::str")]
    pub montant:     Decimal,
    pub explication: String,
    pub loi_ref:     Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LigneCotisation {
    pub code:        String,
    pub libelle:     String,
    #[serde(with = "rust_decimal::serde::str")]
    pub base:        Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub taux_sal:    Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub montant_sal: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub taux_pat:    Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub montant_pat: Decimal,
    pub explication: String,
    pub loi_ref:     Option<String>,
    pub categorie:   String,
}

/// Une ligne dans la simulation annuelle (un mois).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LigneMensuelle {
    pub mois:         u32,
    pub mois_libelle: String,
    #[serde(with = "rust_decimal::serde::str")] pub brut:             Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub smic:             Decimal,
    /// SMIC de référence de la réduction générale (gelé au 1er janvier depuis 2025).
    #[serde(with = "rust_decimal::serde::str")] pub smic_fillon:      Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub pmss:             Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub total_sal:        Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub total_pat_brut:   Decimal,
    /// Fillon calculé mois par mois sans régularisation (formule mensuelle simple).
    #[serde(with = "rust_decimal::serde::str")] pub fillon_simple:    Decimal,
    /// Fillon après régularisation annuelle cumulée.
    #[serde(with = "rust_decimal::serde::str")] pub fillon_regularise: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub net_a_payer:      Decimal,
    /// Coût employeur avec Fillon régularisé.
    #[serde(with = "rust_decimal::serde::str")] pub cout_employeur:   Decimal,
    /// Mois sans rémunération (avant l'embauche, après la sortie) : ni
    /// bulletin, ni plafond, ni SMIC dans les cumuls.
    #[serde(default)]
    pub hors_contrat: bool,
    /// Plafond de la Sécurité sociale du mois, au prorata de la quotité.
    #[serde(with = "rust_decimal::serde::str")] pub plafond:          Decimal,
    /// Cumuls depuis janvier, ce mois compris.
    pub cumuls: CumulsAnnee,
    /// Régularisations de tranches du mois (lot E) : une ligne par cotisation
    /// dont l'assiette dépend du plafond, quand l'écart n'est pas nul.
    #[serde(default)]
    pub regularisations: Vec<LigneRegularisation>,
}

/// Méthode de régularisation des cumuls (lot E).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MethodeRegularisation {
    /// Chaque mois, sur les cumuls depuis janvier.
    #[default]
    Progressive,
    /// Calcul mensuel simple, une seule régularisation en décembre.
    Annuelle,
}

/// Un mois de la simulation annuelle : salaire de base, primes typées
/// (lot D) et heures supp. Le brut du mois = base + primes.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MoisAnnee {
    #[serde(with = "rust_decimal::serde::str")]
    pub salaire_base: Decimal,
    #[serde(default)]
    pub elements: Vec<ElementRemuneration>,
    #[serde(default)]
    pub heures_supp_25: f64,
    #[serde(default)]
    pub heures_supp_50: f64,
}

/// Cumuls depuis janvier, ce mois compris.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CumulsAnnee {
    /// Rémunération soumise à cotisations.
    #[serde(with = "rust_decimal::serde::str")] pub brut: Decimal,
    /// Plafond de la Sécurité sociale (au prorata de la quotité).
    #[serde(with = "rust_decimal::serde::str")] pub plafond: Decimal,
    /// SMIC de référence de la réduction générale.
    #[serde(with = "rust_decimal::serde::str")] pub smic_rg: Decimal,
    /// Réduction générale appliquée (mensuelle + régularisations).
    #[serde(with = "rust_decimal::serde::str")] pub reduction: Decimal,
    /// Assiette de tranche 1 retenue (mois + régularisations).
    #[serde(with = "rust_decimal::serde::str")] pub tranche_1: Decimal,
    /// Assiette de tranche 2 retenue (mois + régularisations).
    #[serde(with = "rust_decimal::serde::str")] pub tranche_2: Decimal,
}

/// Régularisation de l'assiette d'une cotisation plafonnée sur les cumuls.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LigneRegularisation {
    pub code: String,
    pub libelle: String,
    /// Assiette calculée sur le seul mois.
    #[serde(with = "rust_decimal::serde::str")] pub base_mois: Decimal,
    /// Écart d'assiette régularisé (positif ou négatif).
    #[serde(with = "rust_decimal::serde::str")] pub base: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub taux_sal: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub taux_pat: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub montant_sal: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub montant_pat: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationAnnuelle {
    pub annee:  i32,
    /// Méthode de régularisation appliquée.
    #[serde(default)]
    pub regularisation: MethodeRegularisation,
    pub lignes: Vec<LigneMensuelle>,
    #[serde(with = "rust_decimal::serde::str")] pub total_brut:     Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub total_fillon:   Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub total_net:      Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub total_cout:     Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub total_sal:      Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub total_pat_brut: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bulletin {
    pub salarie:       Salarie,
    pub cotisations:   Vec<LigneCotisation>,
    #[serde(with = "rust_decimal::serde::str")]
    pub brut:          Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub net_imposable: Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub net_a_payer:   Decimal,
    #[serde(with = "rust_decimal::serde::str")]
    pub cout_total_employeur: Decimal,
    /// "EUR" pour la France, "CHF" pour la Suisse.
    pub devise: String,
    /// Détail absence maladie (retenue, maintien, IJSS) si une absence est saisie.
    /// Absent du JSON sinon. France uniquement pour l'instant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub absence: Option<AbsenceResult>,
    /// Détail heures supplémentaires/complémentaires (gains majorés + exonérations)
    /// si des heures sont saisies. Absent du JSON sinon. France uniquement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heures_sup: Option<HeuresSupResult>,
    /// Détail congés payés (retenue + indemnité max maintien/dixième) si un CP
    /// est saisi. Absent du JSON sinon. France uniquement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conges: Option<CongesPayesResult>,
    /// Frais professionnels remboursés en net (indemnités de repas IDCC 0016),
    /// déjà inclus dans `net_a_payer`. Vide sinon. France uniquement.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub frais_professionnels: Vec<LigneFrais>,
    /// Avantages en nature valorisés : inclus dans `brut`, retenus sur
    /// `net_a_payer`. Vide sinon. France uniquement.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub avantages_nature: Vec<LigneAvantage>,
    /// Prélèvement à la source, retenu sur `net_a_payer` (qui reste le net
    /// AVANT impôt). Absent du JSON hors France et FPT, et avant 2019.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pas: Option<PasResult>,
    /// Droits à la retraite ouverts par ce mois (voir crate::calculs::droits).
    /// France (secteur privé) seulement, depuis 2019.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub droits: Option<DroitsResult>,
    /// Points de vigilance détectés sur le bulletin (crate::calculs::alertes).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alertes: Vec<Alerte>,
    /// Lignes dont le taux a changé dans les douze mois précédant la paie.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evolutions: Vec<EvolutionTaux>,
    /// Lot I — retenues réglées sur le net (titres-restaurant, saisie,
    /// pension alimentaire, acompte). France privé, vide sinon.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub apres_net: Vec<LigneApresNet>,
    /// Composition de la rémunération dans les assiettes du SMIC, des heures
    /// supp. et du dixième, et complément SMIC éventuel. France privé.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assiettes: Option<AssiettesResult>,
}

/// Changement de taux d'une cotisation : période en vigueur et précédente.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvolutionTaux {
    pub code: String,
    /// Date d'effet du taux actuel (AAAA-MM-JJ).
    pub depuis: String,
    #[serde(with = "rust_decimal::serde::str")] pub ancien_sal: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub ancien_pat: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub nouveau_sal: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub nouveau_pat: Decimal,
}

/// Point de vigilance : une règle que le bulletin semble ne pas respecter
/// (« alerte ») ou qu'il faut avoir en tête (« info »).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alerte {
    /// Identifiant stable ("smic", "temps_partiel") : le front compose la
    /// phrase dans la langue d'affichage à partir de `valeurs` (src/textes.js).
    pub code: String,
    /// Valeurs déjà formatées à la française, nommées comme dans les gabarits.
    #[serde(default)]
    pub valeurs: std::collections::BTreeMap<String, String>,
    /// "alerte" | "info".
    pub niveau: String,
    pub titre: String,
    pub texte: String,
    /// Texte de référence (article de code).
    pub source: String,
}

/// Ce que le mois ouvre comme droits à la retraite. Tout est lu sur le
/// bulletin (bases des lignes) et dans la base (paramètres datés).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DroitsResult {
    /// Salaire porté au compte du régime de base (assiette vieillesse plafonnée).
    #[serde(with = "rust_decimal::serde::str")] pub salaire_porte_au_compte: Decimal,
    /// Assiette vieillesse déplafonnée : ce qui compte pour les trimestres.
    #[serde(with = "rust_decimal::serde::str")] pub assiette_trimestres: Decimal,
    /// 150 h × SMIC horaire au 1er janvier.
    #[serde(with = "rust_decimal::serde::str")] pub seuil_trimestre: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub smic_horaire_janvier: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub heures_trimestre: Decimal,
    /// Trimestres que ce salaire validerait sur douze mois identiques (≤ 4).
    pub trimestres_an: u8,
    /// Ce mois représente combien de « seuils » (ex. 1,75).
    #[serde(with = "rust_decimal::serde::str")] pub part_trimestre_mois: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub assiette_t1: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub assiette_t2: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub taux_points_t1: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub taux_points_t2: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub prix_achat_point: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub valeur_point: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub points: Decimal,
    /// Points × valeur de service : rente annuelle brute qu'ils rapporteraient.
    #[serde(with = "rust_decimal::serde::str")] pub rente_annuelle: Decimal,
    /// Compte personnel de formation : alimentation qu'ouvre ce temps de travail.
    pub cpf: Option<CpfResult>,
    /// Sécurité sociale : ouverture et montant des indemnités journalières.
    #[serde(default)]
    pub ss: Option<SsDroits>,
    /// Assurance chômage : affiliation, durée et montant de l'ARE.
    #[serde(default)]
    pub chomage: Option<ChomageDroits>,
    /// Congés payés acquis sur le mois.
    #[serde(default)]
    pub conges: Option<CongesDroits>,
}

/// Indemnités journalières maladie qu'ouvre ce rythme de travail (art. R313-3
/// et R323-4 CSS, migration 0148).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SsDroits {
    /// Heures du mois : durée légale × quotité + heures supplémentaires.
    #[serde(with = "rust_decimal::serde::str")] pub heures_mois: Decimal,
    /// 150 h sur 3 mois, soit le tiers par mois.
    #[serde(with = "rust_decimal::serde::str")] pub heures_requises_3mois: Decimal,
    /// 1 015 × SMIC horaire sur 6 mois.
    #[serde(with = "rust_decimal::serde::str")] pub salaire_requis_6mois: Decimal,
    /// Vrai si trois mois à ce rythme (ou six à ce salaire) ouvrent les IJ.
    pub ouvre: bool,
    /// IJ maladie brute par jour, au salaire de ce mois.
    #[serde(with = "rust_decimal::serde::str")] pub ij_jour: Decimal,
    /// Vrai si le salaire dépasse le plafond (1,4 ou 1,8 SMIC).
    pub plafonne: bool,
    #[serde(with = "rust_decimal::serde::str")] pub coeff_plafond: Decimal,
}

/// Assurance chômage (règlement Unédic, migration 0148).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChomageDroits {
    #[serde(with = "rust_decimal::serde::str")] pub heures_mois: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub heures_requises: Decimal,
    pub jours_requis: i64,
    /// Mois à ce rythme pour réunir les 910 h.
    pub mois_pour_ouvrir: i64,
    /// Jours calendaires du mois et jours d'allocation qu'ils représentent.
    pub jours_mois: i64,
    #[serde(with = "rust_decimal::serde::str")] pub coeff_duree: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub jours_indemnises: Decimal,
    /// Salaire journalier de référence : assiette du mois × 12 ÷ 365.
    #[serde(with = "rust_decimal::serde::str")] pub sjr: Decimal,
    /// Allocation journalière brute ; absente faute de barème relevé à la date.
    #[serde(with = "rust_decimal::serde::str_option")] pub are_jour: Option<Decimal>,
    /// Allocation d'un mois (mensualisée sur 30 jours).
    #[serde(with = "rust_decimal::serde::str_option")] pub are_mois: Option<Decimal>,
    /// Vrai si l'allocation dépasse le seuil de dégressivité (moins de 55 ans).
    pub degressive: bool,
}

/// Congés payés acquis sur le mois (art. L3141-3 et L3141-5-1 C. trav.).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CongesDroits {
    /// Jours ouvrables acquis ce mois.
    #[serde(with = "rust_decimal::serde::str")] pub jours: Decimal,
    /// Vrai si une absence du mois a réduit l'acquisition (maladie : 2 j au lieu de 2,5).
    pub reduit_absence: bool,
    /// Méthode du dixième : brut du mois ÷ 10, plancher de l'indemnité.
    #[serde(with = "rust_decimal::serde::str")] pub dixieme: Decimal,
}

/// Alimentation du CPF (calculs/droits.rs, migration 0147).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpfResult {
    /// "general" (500 €) | "handicap" (entreprise adaptée, 800 €) | "esat" (800 €).
    pub regime: String,
    /// Alimentation d'une année à ce temps de travail.
    #[serde(with = "rust_decimal::serde::str")] pub annuel: Decimal,
    /// Douzième de l'alimentation annuelle, arrondi au centime supérieur.
    #[serde(with = "rust_decimal::serde::str")] pub mois: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub plafond: Decimal,
    /// Montant majoré (800 €) de l'année, que le salarié non qualifié peut viser.
    #[serde(with = "rust_decimal::serde::str")] pub majore: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub plafond_majore: Decimal,
    /// Vrai sous le mi-temps : alimentation au prorata du temps de travail.
    pub prorata: bool,
}

/// Prélèvement à la source (voir crate::calculs::pas).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasResult {
    /// Base mensuelle de prélèvement (= net imposable du bulletin).
    #[serde(with = "rust_decimal::serde::str")] pub base:    Decimal,
    /// Abattement « contrats courts » retranché de la base (0 sinon).
    #[serde(with = "rust_decimal::serde::str")] pub abattement: Decimal,
    /// Assiette effectivement taxée : base − abattement.
    #[serde(with = "rust_decimal::serde::str")] pub assiette: Decimal,
    /// Grille appliquée : "METROPOLE", "GRM" ou "GM".
    pub zone: String,
    /// Taux appliqué à la TOTALITÉ de la base.
    #[serde(with = "rust_decimal::serde::str")] pub taux:    Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub montant: Decimal,
    /// "personnalise" (taux saisi) ou "defaut" (grille).
    pub origine: String,
    /// Grille par défaut en vigueur à la date de paie, pour l'affichage —
    /// même quand un taux personnalisé est saisi (comparaison).
    pub grille: Vec<TranchePas>,
    /// Référence BOFiP de la grille.
    pub source: String,
}

/// Un palier de minimum conventionnel (table ccn_minima, migration 0146).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinimumCcn {
    pub idcc: String,
    pub branche: String,
    pub categorie: String,
    pub coefficient: String,
    pub emploi: Option<String>,
    pub anciennete_mois: i64,
    /// "horaire" (taux de l'heure) | "mensuel" (montant pour heures_base).
    pub unite: String,
    #[serde(with = "rust_decimal::serde::str")] pub montant: Decimal,
    #[serde(with = "rust_decimal::serde::str")] pub heures_base: Decimal,
    pub date_debut: String,
    pub source: String,
}

/// Une plage de la grille de taux par défaut : borne_min ≤ base < borne_max.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranchePas {
    #[serde(with = "rust_decimal::serde::str")] pub borne_min: Decimal,
    #[serde(with = "rust_decimal::serde::str_option")] pub borne_max: Option<Decimal>,
    #[serde(with = "rust_decimal::serde::str")] pub taux: Decimal,
}

/// Résultat du calcul des heures supplémentaires/complémentaires (gains majorés
/// par tranche + exonérations), renvoyé dans le Bulletin pour affichage.
/// Voir crate::calculs::heures_sup.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeuresSupResult {
    #[serde(with = "rust_decimal::serde::str")] pub taux_horaire: Decimal,
    /// Heures supp à +25 % et à +50 %, et leur gain brut.
    pub h_supp_25: f64,
    pub h_supp_50: f64,
    #[serde(with = "rust_decimal::serde::str")] pub gain_hs: Decimal,
    /// Heures supp. structurelles à +25 % et à +50 %, et leur gain brut (non
    /// compris dans gain_hs).
    pub h_struct_25: f64,
    pub h_struct_50: f64,
    #[serde(with = "rust_decimal::serde::str")] pub gain_hs_struct: Decimal,
    /// Heures complémentaires à +10 % et à +25 %.
    pub h_comp_10: f64,
    pub h_comp_25: f64,
    #[serde(with = "rust_decimal::serde::str")] pub gain_hc: Decimal,
    /// Réduction de cotisations salariales (montant positif retranché du net salarial).
    #[serde(with = "rust_decimal::serde::str")] pub reduction_salariale: Decimal,
    /// Déduction forfaitaire patronale (montant positif retranché du coût employeur).
    #[serde(with = "rust_decimal::serde::str")] pub deduction_patronale: Decimal,
    /// Net imposable exonéré d'impôt sur le revenu au titre des HS/HC.
    #[serde(with = "rust_decimal::serde::str")] pub exo_fiscale: Decimal,
    /// Plafond annuel d'exonération applicable à la date (info).
    #[serde(with = "rust_decimal::serde::str")] pub exo_plafond: Decimal,
    /// Relevé hebdomadaire découpé (lot F), quand les heures en viennent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub releve: Option<crate::calculs::temps_travail::ReleveResult>,
    /// Aménagement sur plusieurs semaines (lot F5), quand les heures en viennent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amenagement: Option<crate::calculs::amenagement::AmenagementResult>,
}

/// Contrat collectif de protection sociale complémentaire (santé ou
/// prévoyance). `assiette` : "forfait" (montants en euros par mois), "pmss",
/// "brut", "t1" (0 à 1 plafond), "t2" (tranche B, 1 à 4 plafonds) ou "t1_t2"
/// (deux taux : `sal`/`pat` sur la tranche 1, `sal_t2`/`pat_t2` sur la
/// tranche B) ; `sal` et `pat` : montants (forfait) ou taux en fraction
/// (« 0.0150 »). Mutuelle seulement : "dispense" = dispense d'adhésion, pas
/// de cotisation (service-public F20740, F33754).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ContratCollectif {
    pub assiette: String,
    /// Mutuelle dispensée : motif saisi ("autre_emploi", "individuel", "c2s",
    /// "evin", "cdd_court", "acte", "regime_local"), vide = non précisé.
    #[serde(default)]
    pub motif: String,
    #[serde(default)]
    pub sal: String,
    #[serde(default)]
    pub pat: String,
    #[serde(default)]
    pub sal_t2: String,
    #[serde(default)]
    pub pat_t2: String,
}

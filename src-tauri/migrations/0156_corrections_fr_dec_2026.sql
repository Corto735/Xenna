-- ============================================================
-- CORRECTIONS FRANCE — décembre 2026 (dossier_regles_france.md, E5 et E6)
--
-- 1. Réduction générale selon l'effectif (E5)
--
--    Le coefficient maximal de la réduction générale est la somme des taux
--    patronaux qu'elle couvre (CSS art. L241-13 et D241-7). Le taux FNAL y
--    entre : 0,10 % sous le seuil d'effectif, 0,50 % au-delà (CCH art.
--    L813-5, anciennement CSS art. L834-1). Au-delà du seuil, le coefficient est donc plus élevé de
--    0,40 point, quelle que soit l'année : en 2026, 0,4021 au lieu de
--    0,3981 (Tdelta 0,3821 au lieu de 0,3781).
--
--    Seuil : 20 salariés jusqu'au 31/12/2019, 50 salariés depuis le
--    01/01/2020 (loi n° 2019-486 du 22/05/2019 dite PACTE, art. 11).
--
--    allegement_param garde le coefficient « sous le seuil » ; la
--    majoration et le seuil sont posés ici, datés. Convention date_fin
--    EXCLUSIVE (voir 0049, 0059).
--
-- 2. Données fausses, non câblées au bulletin à ce jour (E6)
--
--    APEC : 0,024 % salarié, 0,036 % employeur (0,06 % au total, sur la
--    rémunération jusqu'à 4 PMSS ; barème Agirc-Arrco). La base portait
--    0,0024 / 0,0036, soit dix fois trop.
--
--    Taxe d'apprentissage : 0,68 % (CGI art. 1599 ter A), dont une part
--    principale de 87 % et un solde de 13 % (C. trav. art. L6241-2), publiés
--    par l'Urssaf à 0,59 % et 0,09 %. La ligne à 0,59 % était libellée
--    « solde » : c'est la part principale. Le solde devient une cotisation
--    à part, à partir de 2022 comme la part principale en base.
-- ============================================================

-- ── 1. Seuil FNAL et majoration du coefficient ──────────────────────────────
INSERT INTO plafond_reference (code, date_debut, date_fin, valeur, periodicite) VALUES
    ('FNAL_SEUIL_EFFECTIF',    '2015-01-01', '2020-01-01', '20',     'MENSUEL'),
    ('FNAL_SEUIL_EFFECTIF',    '2020-01-01', NULL,         '50',     'MENSUEL'),
    ('FILLON_MAJORATION_FNAL', '2015-01-01', NULL,         '0.0040', 'MENSUEL');

-- ── 2a. APEC : taux divisés par dix ─────────────────────────────────────────
UPDATE cotisation_taux
SET taux_salarial = '0.00024',
    taux_patronal = '0.00036',
    notes = 'APEC : 0,024 % salarié, 0,036 % employeur, jusqu''à 4 PMSS (corrigé par la migration 0156 : 0,0024 / 0,0036 auparavant)'
WHERE cotisation_id = (SELECT id FROM cotisation WHERE code = 'APEC');

-- ── 2b. Taxe d'apprentissage : part principale et solde ─────────────────────
UPDATE cotisation
SET libelle = 'Taxe d''apprentissage (part principale)'
WHERE code = 'TAXE_APPRENTISSAGE';

INSERT INTO cotisation (code, libelle, organisme_id, categorie, applicable_cadre, applicable_non_cadre, type_assiette, plafond_coeff_min, plafond_coeff_max, code_dsn_sal, code_dsn_pat)
VALUES ('TAXE_APPRENTISSAGE_SOLDE', 'Taxe d''apprentissage (solde)',
    (SELECT id FROM organisme WHERE code = 'URSSAF'),
    'FORMATION', 1, 1, 'BRUT_TOTAL', '0', NULL, NULL, NULL);

INSERT INTO cotisation_taux (cotisation_id, date_debut, date_fin, taux_salarial, taux_patronal, notes) VALUES
    ((SELECT id FROM cotisation WHERE code = 'TAXE_APPRENTISSAGE_SOLDE'), '2022-01-01', NULL, '0.0000', '0.0009',
     'Solde de la taxe d''apprentissage : 13 % de 0,68 % (C. trav. art. L6241-2 ; CGI art. 1599 ter A), publié à 0,09 % par l''Urssaf');

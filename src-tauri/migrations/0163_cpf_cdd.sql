-- ============================================================
-- CONTRIBUTION CPF-CDD (C. trav. art. L6331-6)
--
-- 1 % du revenu d'activité retenu pour le calcul des cotisations sociales des
-- titulaires d'un CDD, recouvrée par l'Urssaf selon la périodicité des
-- cotisations (DSN, CTP 987) pour les contributions dues à compter du
-- 1er janvier 2022 (NOTA de l'article : ordonnance n° 2021-797, art. 8).
-- Texte relu sur code.travail.gouv.fr le 19/12/2026 ; service-public F22570
-- (vérifié le 21/01/2026). Avant 2022, versée à un opérateur de compétences
-- hors de la paie mensuelle : non versée.
-- Convention date_fin EXCLUSIVE.
-- ============================================================

INSERT INTO cotisation (code, libelle, organisme_id, categorie, applicable_cadre, applicable_non_cadre, type_assiette, plafond_coeff_min, plafond_coeff_max, code_dsn_sal, code_dsn_pat) VALUES
  ('CPF_CDD', 'Contribution CPF-CDD', (SELECT id FROM organisme WHERE code = 'URSSAF'), 'FORMATION', 1, 1, 'BRUT_TOTAL', '0', NULL, NULL, NULL);

INSERT INTO cotisation_taux (cotisation_id, date_debut, date_fin, taux_salarial, taux_patronal, notes) VALUES
  ((SELECT id FROM cotisation WHERE code = 'CPF_CDD'), '2022-01-01', NULL, '0', '0.01', 'C. trav. art. L6331-6 — CDD, hors saisonniers et contrats de formation ou d''alternance');

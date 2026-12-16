-- ============================================================
-- CONTRIBUTIONS PATRONALES DU SECTEUR PRIVÉ (lot B, décembre 2026)
--
-- Valeurs relevées sur les textes, stables sur toute la période couverte
-- (2015 →) sauf mention :
--   FNAL : 0,10 % dans la limite du plafond sous le seuil d'effectif, 0,50 %
--     sur la totalité au-delà (CCH art. L813-4 et L813-5, anciennement CSS
--     art. L834-1) ; seuil FNAL_SEUIL_EFFECTIF (migration 0156).
--   Contribution solidarité autonomie : 0,30 % (CSS art. L137-40, anciennement
--     CASF art. L14-10-4 ; créée au 01/07/2004).
--   Contribution au dialogue social : 0,016 % (C. trav. art. L2135-10 et
--     D2135-34 ; depuis le 01/01/2015).
--   Formation professionnelle : 0,55 % sous le seuil, 1 % au-delà (C. trav.
--     art. L6131-2 ; loi n° 2014-288) ; seuil 10 salariés, 11 depuis 2020
--     (loi PACTE). Le 1 % est en base depuis 0004 / 0007.
--   Taxe d'apprentissage en Alsace-Moselle : 0,44 %, sans solde (CGI art.
--     1599 ter A ; C. trav. art. L6241-2).
--   PEEC : 0,45 % (CCH art. L313-1) ; seuil 20 salariés, 50 depuis 2020.
--   Forfait social sur les contributions patronales de prévoyance : 8 %
--     (CSS art. L137-15 et L137-16) ; seuil 10 salariés, 11 depuis 2020.
--   Versement mobilité : taux voté par l'autorité organisatrice, saisi par
--     l'utilisateur (CGCT art. L2333-64) ; seuil 10 salariés en 2015, 11
--     depuis 2016.
-- Convention date_fin EXCLUSIVE.
-- ============================================================

INSERT INTO cotisation (code, libelle, organisme_id, categorie, applicable_cadre, applicable_non_cadre, type_assiette, plafond_coeff_min, plafond_coeff_max, code_dsn_sal, code_dsn_pat) VALUES
  ('FNAL',                 'FNAL (aide au logement)',                    (SELECT id FROM organisme WHERE code = 'URSSAF'), 'AUTRES',    1, 1, 'BRUT_PLAFONNÉ', '0', '1', NULL, NULL),
  ('FNAL_DEPLAFONNE',      'FNAL (aide au logement, totalité)',          (SELECT id FROM organisme WHERE code = 'URSSAF'), 'AUTRES',    1, 1, 'BRUT_TOTAL',    '0', NULL, NULL, NULL),
  ('CSA',                  'Contribution solidarité autonomie',          (SELECT id FROM organisme WHERE code = 'URSSAF'), 'AUTRES',    1, 1, 'BRUT_TOTAL',    '0', NULL, NULL, NULL),
  ('DIALOGUE_SOCIAL',      'Contribution au dialogue social',            (SELECT id FROM organisme WHERE code = 'URSSAF'), 'AUTRES',    1, 1, 'BRUT_TOTAL',    '0', NULL, NULL, NULL),
  ('FORMATION_PROF_MOINS11','Formation professionnelle (petites entreprises)', (SELECT id FROM organisme WHERE code = 'URSSAF'), 'FORMATION', 1, 1, 'BRUT_TOTAL', '0', NULL, NULL, NULL),
  ('TAXE_APPRENTISSAGE_AM','Taxe d''apprentissage (Alsace-Moselle)',     (SELECT id FROM organisme WHERE code = 'URSSAF'), 'FORMATION', 1, 1, 'BRUT_TOTAL',    '0', NULL, NULL, NULL),
  ('PEEC',                 'Participation à l''effort de construction',  (SELECT id FROM organisme WHERE code = 'URSSAF'), 'AUTRES',    1, 1, 'BRUT_TOTAL',    '0', NULL, NULL, NULL),
  ('FORFAIT_SOCIAL_PREV',  'Forfait social sur la prévoyance',           (SELECT id FROM organisme WHERE code = 'URSSAF'), 'AUTRES',    1, 1, 'BRUT_TOTAL',    '0', NULL, NULL, NULL);

INSERT INTO cotisation_taux (cotisation_id, date_debut, date_fin, taux_salarial, taux_patronal, notes) VALUES
  ((SELECT id FROM cotisation WHERE code = 'FNAL'),                  '2015-01-01', NULL, '0', '0.0010',  'CCH art. L813-4 — dans la limite du plafond'),
  ((SELECT id FROM cotisation WHERE code = 'FNAL_DEPLAFONNE'),       '2015-01-01', NULL, '0', '0.0050',  'CCH art. L813-5 — sur la totalité, au-delà du seuil d''effectif'),
  ((SELECT id FROM cotisation WHERE code = 'CSA'),                   '2015-01-01', NULL, '0', '0.0030',  'CSS art. L137-40'),
  ((SELECT id FROM cotisation WHERE code = 'DIALOGUE_SOCIAL'),       '2015-01-01', NULL, '0', '0.00016', 'C. trav. art. L2135-10 et D2135-34'),
  ((SELECT id FROM cotisation WHERE code = 'FORMATION_PROF_MOINS11'),'2015-01-01', NULL, '0', '0.0055',  'C. trav. art. L6131-2 — sous le seuil d''effectif'),
  ((SELECT id FROM cotisation WHERE code = 'TAXE_APPRENTISSAGE_AM'), '2015-01-01', NULL, '0', '0.0044',  'CGI art. 1599 ter A — Bas-Rhin, Haut-Rhin, Moselle, sans solde'),
  ((SELECT id FROM cotisation WHERE code = 'PEEC'),                  '2015-01-01', NULL, '0', '0.0045',  'CCH art. L313-1'),
  ((SELECT id FROM cotisation WHERE code = 'FORFAIT_SOCIAL_PREV'),   '2015-01-01', NULL, '0', '0.08',    'CSS art. L137-15 et L137-16 — contributions patronales de prévoyance');

INSERT INTO plafond_reference (code, date_debut, date_fin, valeur, periodicite) VALUES
  ('FORMATION_SEUIL_EFFECTIF',     '2015-01-01', '2020-01-01', '10', 'MENSUEL'),
  ('FORMATION_SEUIL_EFFECTIF',     '2020-01-01', NULL,         '11', 'MENSUEL'),
  ('PEEC_SEUIL_EFFECTIF',          '2015-01-01', '2020-01-01', '20', 'MENSUEL'),
  ('PEEC_SEUIL_EFFECTIF',          '2020-01-01', NULL,         '50', 'MENSUEL'),
  ('FORFAIT_SOCIAL_SEUIL_EFFECTIF','2015-01-01', '2020-01-01', '10', 'MENSUEL'),
  ('FORFAIT_SOCIAL_SEUIL_EFFECTIF','2020-01-01', NULL,         '11', 'MENSUEL'),
  ('VM_SEUIL_EFFECTIF',            '2015-01-01', '2016-01-01', '10', 'MENSUEL'),
  ('VM_SEUIL_EFFECTIF',            '2016-01-01', NULL,         '11', 'MENSUEL');

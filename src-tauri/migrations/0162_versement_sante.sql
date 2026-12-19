-- ============================================================
-- VERSEMENT SANTÉ — montant de référence légal (CSS D911-8)
--
-- 2026 : 22,27 € ; 7,44 € pour les salariés relevant à titre obligatoire du
-- régime local d'Alsace-Moselle (CSS L325-1). Arrêté du 8 janvier 2026
-- (JO du 13/01/2026), montants repris par service-public (F33754, vérifié le
-- 20/01/2026) et par le BOSS (protection sociale complémentaire §850).
-- Années antérieures : relevées seulement dans des sources secondaires,
-- non versées (le versement santé n'est pas calculé avant 2026).
-- ============================================================

INSERT INTO plafond_reference (code, date_debut, date_fin, valeur, periodicite) VALUES
    ('VERSEMENT_SANTE_REF',    '2026-01-01', NULL, '22.27', 'MENSUEL'),
    ('VERSEMENT_SANTE_REF_AM', '2026-01-01', NULL, '7.44',  'MENSUEL');

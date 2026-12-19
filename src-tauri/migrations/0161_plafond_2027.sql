-- ============================================================
-- PLAFOND DE LA SÉCURITÉ SOCIALE 2027 — +1,74 %
--
-- Communiqué du BOSS du 16/10/2026 (rubrique Actualités, relu le
-- 19/12/2026) : plafond annuel 48 900 €, plafond mensuel 4 075 € au
-- 1er janvier 2027, en application de l'article D. 242-17 du code de la
-- sécurité sociale (évolution du salaire moyen par tête).
-- Le communiqué annonce l'arrêté pour « avant la fin de l'année 2026 » :
-- l'arrêté lui-même n'a pas été relu. Valeur ANNONCÉE, à confirmer au JO.
--
-- Convention date_fin EXCLUSIVE : la période 2026 se ferme le 2027-01-01.
-- ============================================================

UPDATE plafond_reference
SET date_fin = '2027-01-01'
WHERE code IN ('PMSS', 'PASS')
  AND date_debut = '2026-01-01'
  AND date_fin IS NULL;

INSERT INTO plafond_reference (code, date_debut, date_fin, valeur, periodicite) VALUES
    ('PMSS', '2027-01-01', NULL, '4075.00', 'MENSUEL'),
    ('PASS', '2027-01-01', NULL, '48900.00', 'ANNUEL');

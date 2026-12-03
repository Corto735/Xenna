-- ============================================================
-- SMIC DÉCEMBRE 2026 — revalorisation anticipée de 1,6 % au 1er décembre 2026
--
-- Décret n° 2026-1082 du 25 novembre 2026 portant relèvement du salaire
-- minimum de croissance (JO du 26/11/2026, NOR TRSX2630843D,
-- JORFTEXT000055143987) :
--   Horaire : 12,51 € (au lieu de 12,31 €)
--   Mensuel : 1 897,35 € (12,51 × 1 820 h / 12, base 35 h)
-- Mayotte (9,71 €) et minimum garanti (4,39 €) : non modélisés en base.
--
-- Réduction générale (RGDU) : SMIC_FILLON INCHANGÉ (1 823,03 €, migration
-- 0104). Le décret n° 2026-509 du 12/06/2026 fixe pour toute l'année 2026 la
-- valeur du SMIC au 1er janvier ; la hausse de décembre n'y change rien, pas
-- plus que celle de juin.
--
-- Convention date_fin EXCLUSIVE (voir 0049, 0059) : la période de juin se
-- ferme le 2026-12-01.
-- ============================================================

UPDATE plafond_reference
SET date_fin = '2026-12-01'
WHERE code IN ('SMIC_MENSUEL', 'SMIC_HORAIRE')
  AND date_debut = '2026-06-01'
  AND date_fin IS NULL;

INSERT INTO plafond_reference (code, date_debut, date_fin, valeur, periodicite) VALUES
    ('SMIC_MENSUEL', '2026-12-01', NULL, '1897.35', 'MENSUEL'),
    ('SMIC_HORAIRE', '2026-12-01', NULL, '12.51',   'HORAIRE');

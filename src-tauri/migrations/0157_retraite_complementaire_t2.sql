-- ============================================================
-- RETRAITE COMPLÉMENTAIRE — taux patronal de la tranche 2 (décembre 2026)
--
-- Chiffr'Agirc-Arrco 2026 (https://www.agirc-arrco.fr/storage/chiffrAA_2026_VF.pdf),
-- « Taux de cotisation minimum obligatoire » : tranche 2 à 17,00 % hors taux
-- d'appel, dont 10,20 % employeur et 6,80 % salarié, identique de 2019 à 2026 ;
-- pourcentage d'appel 127 %. Taux appelés : 10,20 × 1,27 = 12,954 → 12,95 %
-- employeur, 6,80 × 1,27 = 8,636 → 8,64 % salarié, 21,59 % au total.
--
-- La migration 0004 portait 12,96 % employeur (21,60 % au total) : un
-- centième de point de trop. Le salarial (8,64 %) était juste.
--
-- Même document : CEG T2 1,62 % / 1,08 %, CET 0,21 % / 0,14 % sur les
-- tranches 1 et 2 pour les salaires au-dessus du plafond, de 2019 à 2026 —
-- valeurs déjà en base (0004), câblées au bulletin en décembre 2026.
-- ============================================================

UPDATE cotisation_taux
SET taux_patronal = '0.1295',
    notes = 'Tranche 2 : 17,00 % × 127 % ; 10,20 % employeur → 12,95 %, 6,80 % salarié → 8,64 % (Chiffr''Agirc-Arrco 2026 ; corrigé par la migration 0157, 12,96 % auparavant)'
WHERE cotisation_id = (SELECT id FROM cotisation WHERE code = 'AGIRC_ARRCO_T2')
  AND date_debut = '2019-01-01';

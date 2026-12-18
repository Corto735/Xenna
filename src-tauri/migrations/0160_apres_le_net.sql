-- ============================================================
-- APRÈS LE NET (lot I, décembre 2026)
--
-- Titres-restaurant : part patronale exonérée « dans la limite de 7,32 € par
--   titre pour les titres 2026 » (service-public F21059, vérifié le
--   08/07/2026). Valeur des titres 2026 seulement : aucune autre année
--   n'est en base, la ligne se refuse hors de 2026.
--
-- Saisie sur salaire : proportions saisissables par tranches de rémunération
--   annuelle (C. trav. art. R3252-2) et majoration des seuils de 1 740 € par
--   personne à charge (art. R3252-3), dans la rédaction du décret
--   n° 2025-1299 du 24/12/2025, en vigueur au 01/01/2026 ; révisées chaque
--   année par décret (art. R3252-4), d'où la fin au 01/01/2027. Barème
--   mensuel de service-public F115 (vérifié le 01/04/2026) = ces seuils / 12.
--   La dernière tranche (au-delà de 25 810 €) est saisissable en totalité.
--
-- Somme laissée dans tous les cas au salarié : montant forfaitaire du RSA
--   pour une personne seule (art. R3252-5 et L3252-3), 651,69 € (F19778,
--   vérifié le 01/04/2026, et F115). Date de début = date de vérification
--   de la fiche, faute d'avoir lu le texte de revalorisation : la saisie se
--   refuse avant le 01/04/2026 plutôt que de prendre un montant inventé.
-- ============================================================

INSERT INTO plafond_reference (code, date_debut, date_fin, valeur, periodicite) VALUES
  ('TITRE_RESTAURANT_EXO',       '2026-01-01', '2027-01-01', '7.32',   'MENSUEL'),
  ('SAISIE_MAJORATION_PERSONNE', '2026-01-01', '2027-01-01', '1740',   'ANNUEL'),
  ('RSA_PERSONNE_SEULE',         '2026-04-01', NULL,         '651.69', 'MENSUEL');

INSERT INTO bareme_tranche (code, date_debut, date_fin, rang, borne_sup, taux, fixe, source) VALUES
  ('SAISIE_SALAIRE', '2026-01-01', '2027-01-01', 1, '4480',  '0.05',                           '0', 'C. trav. art. R3252-2 (décret n° 2025-1299)'),
  ('SAISIE_SALAIRE', '2026-01-01', '2027-01-01', 2, '8730',  '0.10',                           '0', 'C. trav. art. R3252-2 (décret n° 2025-1299)'),
  ('SAISIE_SALAIRE', '2026-01-01', '2027-01-01', 3, '13000', '0.20',                           '0', 'C. trav. art. R3252-2 (décret n° 2025-1299)'),
  ('SAISIE_SALAIRE', '2026-01-01', '2027-01-01', 4, '17230', '0.25',                           '0', 'C. trav. art. R3252-2 (décret n° 2025-1299)'),
  ('SAISIE_SALAIRE', '2026-01-01', '2027-01-01', 5, '21470', '0.3333333333333333333333333333', '0', 'C. trav. art. R3252-2 (décret n° 2025-1299)'),
  ('SAISIE_SALAIRE', '2026-01-01', '2027-01-01', 6, '25810', '0.6666666666666666666666666667', '0', 'C. trav. art. R3252-2 (décret n° 2025-1299)'),
  ('SAISIE_SALAIRE', '2026-01-01', '2027-01-01', 7, NULL,    '1',                              '0', 'C. trav. art. R3252-2 (décret n° 2025-1299)');

-- Retrait de l'ancien espace contributeurs (comptes, profils, expertises,
-- forum, votes) : son code a été supprimé, plus rien ne lit ni n'écrit ces
-- tables. Les migrations qui les ont créées restent (sqlx refuse qu'une
-- migration appliquée disparaisse) ; celle-ci les efface. Les triggers et
-- index partent avec leurs tables. Enfants avant parents, à cause des clés
-- étrangères.
DROP TABLE IF EXISTS forge_votes;
DROP TABLE IF EXISTS forum_replies;
DROP TABLE IF EXISTS forum_topics;
DROP TABLE IF EXISTS contributor_ccn_expertises;
DROP TABLE IF EXISTS contributor_pays_expertises;
DROP TABLE IF EXISTS contributor_profiles;
DROP TABLE IF EXISTS users;

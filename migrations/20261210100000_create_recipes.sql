
-- Crée la table qui stockera les recettes.
CREATE TABLE recipes (

    -- Identifiant unique généré automatiquement par PostgreSQL.
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,

    -- Titre de la recette, obligatoire, limité à 255 caractères.
    title VARCHAR(255) NOT NULL,

    -- Description facultative de la recette.
    description TEXT,

    -- Ingrédients de la recette, obligatoires.
    ingredients TEXT NOT NULL,

    -- Instructions de préparation, obligatoires.
    instructions TEXT NOT NULL,

    -- Temps de préparation en minutes.
    preparation_time INTEGER,

    -- Temps de cuisson en minutes.
    cooking_time INTEGER,

    -- Date de création automatiquement définie à l'insertion.
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

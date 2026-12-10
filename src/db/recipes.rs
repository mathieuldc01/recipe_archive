
use sqlx::PgPool;
// Récupère toutes les recettes de la base de données.
// Représente une recette récupérée depuis PostgreSQL.
#[derive(Debug, sqlx::FromRow, serde::Serialize, serde::Deserialize)]


pub struct Recipe {
    id: i64,
    title: String,
    description: Option<String>,
    ingredients: String,
    instructions: String,
    preparation_time: Option<i32>,
    cooking_time: Option<i32>,
}

// Représente les données nécessaires pour créer une recette.
#[derive(Debug, serde::Deserialize)]
pub struct NewRecipe {
    pub title: String,
    pub description: Option<String>,
    pub ingredients: String,
    pub instructions: String,
    pub preparation_time: Option<i32>,
    pub cooking_time: Option<i32>,
}


pub async fn get_all_recipes(
    pool: &PgPool,
) -> anyhow::Result<Vec<Recipe>> {
    let recipes = sqlx::query_as::<_, Recipe>(
        "SELECT id, title, description, ingredients, instructions,
         preparation_time, cooking_time
         FROM recipes
         ORDER BY created_at DESC"
    )
    .fetch_all(pool)
    .await?;

    Ok(recipes)
}

// Insère une nouvelle recette dans PostgreSQL.
pub async fn create_recipe(
    pool: &PgPool,
    title: &str,
    description: Option<&str>,
    ingredients: &str,
    instructions: &str,
    preparation_time: Option<i32>,
    cooking_time: Option<i32>,
) -> anyhow::Result<i64> {
    let id = sqlx::query_scalar(
        "INSERT INTO recipes
        (title, description, ingredients, instructions,
         preparation_time, cooking_time)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING id"
    )
    .bind(title)
    .bind(description)
    .bind(ingredients)
    .bind(instructions)
    .bind(preparation_time)
    .bind(cooking_time)
    .fetch_one(pool)
    .await?;

    Ok(id)
}


// Supprime une recette grâce à son identifiant.
pub async fn delete_recipe(
    pool: &PgPool,
    id: i64,
) -> anyhow::Result<bool> {
    let result = sqlx::query(
        "DELETE FROM recipes WHERE id = $1"
    )
    .bind(id)
    .execute(pool)
    .await?;

    // Retourne true si une recette a été supprimée.
    Ok(result.rows_affected() > 0)
}
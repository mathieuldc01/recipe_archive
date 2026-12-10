
mod db;

use db::recipes::{create_recipe, get_all_recipes, NewRecipe, Recipe};

// Importe le trait Template de la bibliothèque Askama.
use askama::Template;

// Importe les éléments nécessaires depuis Axum.
use axum::{
    // Permet de partager des données entre les routes.
    extract::State,

    // Permet de renvoyer du HTML et du JSON au navigateur.
    response::{Html, Json},

    // Permet de définir des routes GET et POST.
    routing::{get, post},

    // Permet de créer le routeur.
    Router,
};

// Importe le pool de connexions PostgreSQL de SQLx.
use sqlx::PgPool;

// Définit le template HTML de la page d'accueil.
#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate;

// Définit la fonction qui affiche la page d'accueil.
// Reçoit le pool PostgreSQL transmis par Axum grâce à State.
async fn home(
    State(pool): State<PgPool>,
) -> Html<String> {
    // Pour le moment, on vérifie simplement que le pool est accessible.
    let _pool = pool;

    // Génère le HTML à partir du template.
    Html(IndexTemplate.render().expect("Erreur lors du rendu du template"))
}

// Récupère toutes les recettes et les renvoie au format JSON.
async fn api_get_recipes(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<Recipe>>, (axum::http::StatusCode, String)> {

    // Appelle notre fonction SQLx pour récupérer les recettes.
    let recipes = get_all_recipes(&pool)
        .await
        .map_err(|error| {
            eprintln!("Erreur lors de la récupération des recettes : {error}");
            (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                "Impossible de récupérer les recettes".to_string(),
            )
        })?;

    // Renvoie les recettes au format JSON.
    Ok(Json(recipes))
}

// Reçoit une nouvelle recette et l'enregistre dans PostgreSQL.
async fn api_create_recipe(
    State(pool): State<PgPool>,
    Json(new_recipe): Json<NewRecipe>,
) -> Result<Json<serde_json::Value>, (axum::http::StatusCode, String)> {

    // Appelle la fonction SQLx pour créer la recette.
    let id = create_recipe(
        &pool,
        &new_recipe.title,
        new_recipe.description.as_deref(),
        &new_recipe.ingredients,
        &new_recipe.instructions,
        new_recipe.preparation_time,
        new_recipe.cooking_time,
    )
    .await
    .map_err(|error| {
        eprintln!("Erreur lors de la création de la recette : {error}");
        (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            "Impossible de créer la recette".to_string(),
        )
    })?;

    // Renvoie l'identifiant de la recette créée.
    Ok(Json(serde_json::json!({ "id": id })))
}

// Définit le point d'entrée de notre application.
#[tokio::main]
async fn main() {
    // Charge les variables d'environnement depuis le fichier .env.
    dotenvy::dotenv().ok();

    // Récupère l'adresse de connexion à PostgreSQL.
    let database_url = std::env::var("DATABASE_URL")
        .expect("La variable DATABASE_URL est absente");

    // Crée un pool de connexions vers PostgreSQL.
    let _pool = PgPool::connect(&database_url)
        .await
        .expect("Impossible de se connecter à PostgreSQL");

    // Confirme que la connexion à PostgreSQL fonctionne.
    println!("Connexion à PostgreSQL réussie !");

    // Crée le routeur de notre application web.
    // Lui transmet le pool PostgreSQL.
    let app = Router::new()
        .route("/", get(home))
        .route("/api/recipes", get(api_get_recipes).post(api_create_recipe))
        .with_state(_pool);

    // Ouvre le serveur sur le port 3000.
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Impossible de démarrer le serveur");

    // Affiche l'adresse du serveur.
    println!("Serveur disponible sur http://0.0.0.0:3000");

    // Démarre le serveur Axum.
    axum::serve(listener, app)
        .await
        .expect("Erreur du serveur");
}

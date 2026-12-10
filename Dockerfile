# ============================================================
# ÉTAPE 1 : COMPILATION DE L'APPLICATION RUST
# ============================================================

# Utilise une image contenant Rust et Cargo pour compiler le projet.
FROM rust:1.94 AS builder

# Définit le dossier de travail dans le conteneur.
WORKDIR /app

# Copie les fichiers de configuration et les sources du projet.
COPY Cargo.toml Cargo.lock ./

# Copie le code source Rust.
COPY src ./src

# Copie les templates HTML utilisés par Askama.
COPY templates ./templates

# Copie les migrations SQL utilisées par SQLx.
COPY migrations ./migrations

# Compile l'application en mode optimisé pour la production.
RUN cargo build --release


# ============================================================
# ÉTAPE 2 : IMAGE FINALE D'EXÉCUTION
# ============================================================

# Utilise une image Debian légère pour exécuter l'application.
FROM debian:bookworm-slim AS runtime

# Installe les bibliothèques nécessaires à l'exécution.
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# Définit le dossier de travail de l'application.
WORKDIR /app

# Copie uniquement le programme compilé depuis l'étape builder.
COPY --from=builder /app/target/release/recipe_archive /app/recipe_archive

# Indique que l'application utilise le port 3000.
EXPOSE 3000

# Définit la commande exécutée au démarrage du conteneur.
CMD ["/app/recipe_archive"]

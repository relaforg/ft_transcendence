COMPOSE     := docker compose
COMPOSE_DEV := $(COMPOSE) -f compose.yaml -f compose.dev.yaml

.PHONY: all up dev rag down logs ps clean fclean re

# Production (détaché) : make / make up
all: up

up: .env
	$(COMPOSE) up --build -d

# Développement (premier plan, Ctrl+C pour arrêter) : make dev
dev: .env
	$(COMPOSE_DEV) up --build -V

# Exécute le binaire RAG dans le conteneur de développement
rag: .env
	$(COMPOSE_DEV) run --build --rm --no-deps --user 0 back sh -c 'export DEBIAN_FRONTEND=noninteractive; apt-get update && apt-get install -y pkg-config libssl-dev g++ && cargo run --no-default-features --features rag --bin rag'

## db         : lance uniquement Postgres
db:
	$(COMPOSE_DEV) up -d db

# COMPOSE_DEV connaît tous les services et volumes, dev comme prod.
down:
	$(COMPOSE_DEV) down

logs:
	$(COMPOSE_DEV) logs -f

ps:
	$(COMPOSE_DEV) ps

clean: down

# Supprime aussi les volumes (DONNÉES DE LA BASE comprises) et les images du projet.
fclean:
	$(COMPOSE_DEV) down --volumes --rmi local

re: fclean all

update_openapi:
	cd back && UPDATE_OPENAPI=1 cargo test openapi_spec_is_up_to_date
	cd front && npm run gen:api

.env:
	@echo "Fichier .env manquant : cp .env.example .env puis adapte-le." >&2
	@exit 1

## migrate        : applique les migrations en attente
migrate: db
	cd back && sea-orm-cli migrate up

## migrate-down   : annule la dernière migration appliquée
migrate-down: db
	cd back && sea-orm-cli migrate down

## migrate-status : affiche l'état de chaque migration
migrate-status: db
	cd back && sea-orm-cli migrate status

## migrate-new    : crée une migration vide (make migrate-new name=add_name_to_users)
migrate-new:
	@[ -n "$(name)" ] || { echo "Usage : make migrate-new name=<nom>"; exit 1; }
	cd back && sea-orm-cli migrate generate $(name)

## migrate-fresh  : drop toutes les tables puis réapplique tout (données perdues !)
migrate-fresh: db
	@read -p "Supprimer toutes les tables de la base ? [y/N] " ok && [ "$$ok" = y ]
	cd back && sea-orm-cli migrate fresh

## entities       : régénère src/entities depuis le schéma de la base
entities: db
	cd back && sea-orm-cli generate entity --entity-format dense -o src/entities

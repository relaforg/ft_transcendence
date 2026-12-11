COMPOSE     := docker compose
COMPOSE_DEV := $(COMPOSE) -f compose.yaml -f compose.dev.yaml

.PHONY: all up dev down logs ps clean fclean re

# Production (détaché) : make / make up
all: up

up: .env
	$(COMPOSE) up --build -d

# Développement (premier plan, Ctrl+C pour arrêter) : make dev
dev: .env
	$(COMPOSE_DEV) up --build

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
	npx openapi-typescript@7.13.0 back/openapi.json -o front/src/openapi_schema.d.ts

.env:
	@echo "Fichier .env manquant : cp .env.example .env puis adapte-le." >&2
	@exit 1

# ==============================================================================
# Local development

.PHONY: api
api:
	RUST_LOG=debug cargo run --bin external-api

.PHONY: web
web:
	cd web && npm run dev

.PHONY: check
check:
	cargo check --all-targets
	cd web && npm run build

# ==============================================================================
# Docker Compose

.PHONY: docker-up
docker-up:
	docker compose \
		-p commerce-starter-kit \
		-f docker-compose.yaml \
		--env-file .env.example \
		up \
		--build

.PHONY: db
db:
	docker compose \
		-p commerce-starter-kit \
		-f docker-compose.yaml \
		--env-file .env.example \
		up postgres

.PHONY: docker-down
docker-down:
	docker compose \
		-p commerce-starter-kit \
		-f docker-compose.yaml \
		--env-file .env.example \
		down \

# ==============================================================================
# Database

.PHONY: db-reset
db-reset:
	docker compose \
		-p commerce-starter-kit \
		-f docker-compose.yaml \
		--env-file .env.example \
		down --volumes

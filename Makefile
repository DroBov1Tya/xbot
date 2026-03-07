.PHONY: all build build-release clean run-all test docker-build docker-up docker-down docker-logs docker-restart

SERVICES := whatspam
CARGO := cargo
DOCKER_COMPOSE := docker compose
COMPOSE_FILE := docker/compose.yml
ENV_FILE := .env

build:
	@echo "🔨 Building all services..."
	@for service in $(SERVICES); do \
		echo "  → Building $$service..."; \
		cd services/$$service && $(CARGO) build && cd ../..; \
	done
	@echo "✅ All services built!"

build-release:
	@echo "🚀 Building all services (release)..."
	@for service in $(SERVICES); do \
		echo "  → Building $$service..."; \
		cd services/$$service && $(CARGO) build --release && cd ../..; \
	done
	@echo "✅ All services built (release)!"

clean:
	@echo "🧹 Cleaning..."
	@for service in $(SERVICES); do \
		cd services/$$service && $(CARGO) clean && cd ../..; \
	done

run-all:
	@echo "🚀 Starting all services..."
	@cd services/telegram && $(CARGO) run & \
	cd services/backend && $(CARGO) run & \
	cd services/web && $(CARGO) run & \
	wait

docker-up:
	@echo "🐳 Starting all services with Docker Compose..."
	$(DOCKER_COMPOSE) --env-file $(ENV_FILE) -f $(COMPOSE_FILE) up --build -d
	@echo "✅ All services are running!"
	@echo "📊 View logs: make docker-logs"

docker-start:
	@echo "🐳 Starting services (without rebuild)..."
	$(DOCKER_COMPOSE) -f $(COMPOSE_FILE) up -d

docker-down:
	@echo "🛑 Stopping all services..."
	$(DOCKER_COMPOSE) -f $(COMPOSE_FILE) down

docker-clean:
	@echo "🧹 Stopping and removing containers, networks, volumes..."
	$(DOCKER_COMPOSE) -f $(COMPOSE_FILE) down -v --remove-orphans
	@echo "✅ Cleaned!"

docker-logs:
	$(DOCKER_COMPOSE) -f $(COMPOSE_FILE) logs -f

docker-restart:
	@echo "🔄 Restarting all services..."
	$(DOCKER_COMPOSE) -f $(COMPOSE_FILE) restart

docker-restart-%:
	@echo "🔄 Restarting $*..."
	$(DOCKER_COMPOSE) -f $(COMPOSE_FILE) restart $*

docker-rebuild:
	@echo "🔨 Rebuilding and restarting..."
	$(DOCKER_COMPOSE) --env-file $(ENV_FILE) -f $(COMPOSE_FILE) up --build -d --force-recreate

docker-ps:
	$(DOCKER_COMPOSE) -f $(COMPOSE_FILE) ps

docker-exec-%:
	@echo "🔧 Executing shell in $*..."
	$(DOCKER_COMPOSE) -f $(COMPOSE_FILE) exec $* /bin/bash

docker-build:
	@echo "🔨 Building Docker images..."
	$(DOCKER_COMPOSE) --env-file $(ENV_FILE) -f $(COMPOSE_FILE) build

run: docker-up
	
stop: docker-down

help:
	@echo "📚 Available commands:"
	@echo ""
	@echo "🔨 Local Development:"
	@echo "  make build              - Build all services (debug)"
	@echo "  make build-release      - Build all services (release)"
	@echo "  make run-all            - Run all services locally"
	@echo "  make clean              - Clean build artifacts"
	@echo ""
	@echo "🐳 Docker Commands:"
	@echo "  make run / docker-up    - Build and start all services"
	@echo "  make docker-start       - Start services (no rebuild)"
	@echo "  make stop / docker-down - Stop all services"
	@echo "  make docker-clean       - Stop and remove volumes"
	@echo "  make docker-logs        - View all logs"
	@echo "  make docker-restart     - Restart all services"
	@echo "  make docker-rebuild     - Rebuild and restart"
	@echo "  make docker-ps          - Show service status"
	@echo ""
	@echo "Services: $(SERVICES)"
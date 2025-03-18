run:
	docker compose --env-file ./.env -f docker/docker-compose.yml up --build

stop:
	docker compose -f docker/docker-compose.yml down

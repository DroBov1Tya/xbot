#!/usr/bin/env bash
# Moves data from a v1 xbot database into a fresh v2 database.
#
#   1. Create the v2 schema in an empty database:   ./xbot migrate
#   2. Run this script with a superuser DSN of the v2 database:
#
#        OLD_HOST=old-psql OLD_DB=xbot OLD_USER=postgres OLD_PASSWORD=... \
#          scripts/migrate_v1_to_v2.sh 'postgres://postgres:...@localhost:5432/xbot'
#
# OLD_HOST is resolved by the *v2 Postgres server* (postgres_fdw connects from
# there), e.g. the old container's name on a shared docker network.
# The v1 database is only read; the copy runs in one transaction.
set -euo pipefail

NEW_DSN="${1:?usage: $0 <v2 superuser DSN>}"
: "${OLD_HOST:?set OLD_HOST}" "${OLD_DB:?set OLD_DB}" "${OLD_USER:?set OLD_USER}" "${OLD_PASSWORD:?set OLD_PASSWORD}"
OLD_PORT="${OLD_PORT:-5432}"

command -v psql >/dev/null || { echo "psql is required" >&2; exit 1; }

if ! psql "$NEW_DSN" -tAc "SELECT 1 FROM _sqlx_migrations WHERE version = 1 AND success" | grep -q 1; then
    echo "The v2 schema is missing: run 'xbot migrate' against this database first." >&2
    exit 1
fi

psql "$NEW_DSN" \
    -v old_host="$OLD_HOST" \
    -v old_port="$OLD_PORT" \
    -v old_db="$OLD_DB" \
    -v old_user="$OLD_USER" \
    -v old_password="$OLD_PASSWORD" \
    -f "$(dirname "$0")/migrate_v1_to_v2.sql"

echo "Done. Start the bot: admins and the main bot are synced from .env on startup."

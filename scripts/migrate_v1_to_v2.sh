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
# v1 tg_bots.id to leave behind (e.g. bots whose token was revoked), comma-separated.
SKIP_BOT_IDS="${SKIP_BOT_IDS:-}"

command -v psql >/dev/null || { echo "psql is required" >&2; exit 1; }

if ! psql "$NEW_DSN" -tAc "SELECT 1 FROM _sqlx_migrations WHERE version = 1 AND success" | grep -q 1; then
    echo "The v2 schema is missing: run 'xbot migrate' against this database first." >&2
    exit 1
fi

case "$OLD_PASSWORD" in *"'"*) echo "OLD_PASSWORD must not contain a single quote" >&2; exit 1;; esac

# Variables go through a private file, not the command line (visible in `ps`).
VARS=$(mktemp)
chmod 600 "$VARS"
cleanup() {
    rm -f "$VARS"
    # The fdw user mapping stores the v1 password: never leave it behind.
    psql "$NEW_DSN" -q -c "DROP SCHEMA IF EXISTS legacy CASCADE; DROP SERVER IF EXISTS xbot_legacy CASCADE;" >/dev/null 2>&1 || true
}
trap cleanup EXIT

cat > "$VARS" <<VARS
\\set old_host '$OLD_HOST'
\\set old_port '$OLD_PORT'
\\set old_db '$OLD_DB'
\\set old_user '$OLD_USER'
\\set old_password '$OLD_PASSWORD'
\\set skip_bot_ids '$SKIP_BOT_IDS'
VARS

psql "$NEW_DSN" -f "$VARS" -f "$(dirname "$0")/migrate_v1_to_v2.sql"

echo "Done. Start the bot: admins and the main bot are synced from .env on startup."

<div align="center">

# xbot

**Telegram bot for selling VPN subscriptions on top of a [Remnawave](https://github.com/remnawave) panel.**
One process serves many bots and takes payment in Telegram Stars and crypto.

[![Rust](https://img.shields.io/badge/Rust-2024-000000?logo=rust)](https://www.rust-lang.org)
[![teloxide](https://img.shields.io/badge/teloxide-0.17-26A5E4?logo=telegram&logoColor=white)](https://github.com/teloxide/teloxide)
[![PostgreSQL](https://img.shields.io/badge/PostgreSQL-17-4169E1?logo=postgresql&logoColor=white)](https://www.postgresql.org)
[![Docker](https://img.shields.io/badge/Docker-compose-2496ED?logo=docker&logoColor=white)](https://docs.docker.com/compose/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

<img src="docs/screenshots/menu.png" alt="Main menu" width="340">
&nbsp;&nbsp;
<img src="docs/screenshots/help.png" alt="Setup guides by platform" width="340">

</div>

---

## Features

**Sales**
- Plans from 3 days to 12 months, each with its own traffic quota.
- Payment in **Telegram Stars** or **crypto via [CryptoBot](https://t.me/CryptoBot)**; prices are converted at CryptoBot's own rates; stale rates are never used.
- Free trial, vouchers (`/voucher`), referral program with bonus days and a revenue share credited to the referrer's balance.
- Expiry reminders and Terms of Service acceptance on first start.

**VPN provisioning**
- Users are created and extended in Remnawave through its HTTP API: expiry, traffic limit, device limit, internal squads.
- Subscription links use Remnawave short UUIDs.

**Multi-bot**
- Bots live in the `tg_bots` table. A manager polls it every 30 s and starts new bots without a restart.
- `/createbot` lets a user launch their own branded bot: custom logo, welcome text, broadcasts, per-bot prices and a share of every sale.

## Repository layout

```
.
├── xbot/              Telegram bot (Rust, teloxide, sqlx, tokio)
│   └── src/app/
│       ├── bot/       handlers: commands, buttons, callbacks
│       ├── services/  business logic
│       ├── database/  queries
│       ├── gateway/   Remnawave and CryptoBot clients, Stars rate feed
│       └── workers/   bot manager and background jobs
├── xbot/migrations/   database schema, applied by the bot on start
├── xbot/webapp/       Telegram Mini App (static files served by the bot)
├── docker/compose.yml
├── deploy/            systemd unit
├── scripts/           v1 → v2 data migration
├── bin/images/        plan cover images sent by the bot
└── docs/screenshots/  README images
```

## Quick start

**Requirements:** Docker with Compose, a Remnawave panel and its API token, a bot token from [@BotFather](https://t.me/BotFather), a CryptoBot token. For local development, Rust 1.91+.

### 1. Configure

```sh
cp docker/.env.example docker/.env
cp xbot/.env.example xbot/.env
```

| File | What to fill in |
| --- | --- |
| `docker/.env` | Postgres database and password |
| `xbot/.env` | bot token, `ADMIN_IDS`, Remnawave, CryptoBot |

Both are git-ignored. Generate secrets with `openssl rand -base64 32`. The schema, the admins and the main bot are set up by the bot on start: no SQL seed is needed.

### 2. Run

```sh
cd docker
docker compose --profile full up -d --build
```

Postgres listens on `127.0.0.1` only.

### Local development

```sh
cd docker && docker compose up -d   # Postgres only
cd ../xbot && cargo run
```

Tests need a Postgres to create throwaway databases in:

```sh
DATABASE_URL=postgres://postgres:pw@127.0.0.1:5432/postgres cargo test
```

## Configuration

All settings come from `bin/.env` (see [`xbot/.env.example`](xbot/.env.example)); `./xbot check-config` validates it and lists every problem at once.

| Variable | Default | Description |
| --- | --- | --- |
| `BOT_TOKEN` | | Main bot token; it issues Stars invoices for every bot |
| `ADMIN_IDS` | | Comma-separated Telegram ids with admin rights, synced on start |
| `POSTGRES_DSN` | | `postgres://user:pass@host:5432/db`; the schema is migrated automatically |
| `REMNAWAVE_URL`, `REMNAWAVE_TOKEN` | | Panel URL and API token |
| `REMNAWAVE_SQUAD_UUIDS` | empty | Comma-separated internal squad UUIDs |
| `REMNAWAVE_TRAFFIC_LIMIT_GB` | `100` | Default traffic for paid users, `0` = unlimited |
| `REMNAWAVE_TRIAL_TRAFFIC_LIMIT_GB` | `1` | Traffic for trial users |
| `TRIAL_DAYS` / `REFERRAL_BONUS_DAYS` / `REFERRAL_PCT` / `DEVICE_LIMIT` | `1` / `7` / `15` / `5` | Trial, referral bonus days and cashback, devices |
| `CRYPTOBOT_TOKEN`, `CRYPTOBOT_URL` | `https://pay.crypt.bot` | CryptoBot API |
| `XTR_FALLBACK_RATE` | `0.013` | USD per Star when the live rate is unavailable |
| `SUPPORT_USERNAME`, `TOS_URL` | | Support contact and Terms of Service link |
| `WEBAPP_URL`, `WEBAPP_BIND` | off | Mini App public HTTPS URL and private listen address |
| `IMAGES_DIR`, `LOG_DIR` | `images`, `logs` | Relative to the `.env` directory |
| `INVOICES_W` / `CRYPTO_RATE_W` | `30` s / `1` min | Worker intervals |

## Command line

```
xbot [--env-file PATH] [run | migrate | check-config]
xbot --version        # 2.0.0 (<commit> <build date>)
```

## Running in production

```
/opt/xbot/bin/
├── xbot        the binary
├── .env        configuration (chmod 600)
├── images/     plan images
└── logs/       daily logs, 14 kept
```

[`deploy/xbot.service`](deploy/xbot.service) runs it under systemd as an unprivileged user with a sandbox, restarts it on failure and stops it gracefully (in-flight activations are re-queued on start).

### Mini App

With `WEBAPP_URL` set, the main menu gets an "Open the app" button. The app (account, connection link and QR, trial, Stars and crypto payments, referrals, setup guides) is served by the bot on `WEBAPP_BIND` and must sit behind a TLS proxy such as Caddy. Every request is authenticated with Telegram's signed `initData`; only the main bot and bots owned by admins can open sessions, because a bot's owner holds its token.

### Upgrading from v1

`scripts/migrate_v1_to_v2.sh` copies a v1 database into a fresh v2 one with `postgres_fdw` in one transaction and prints a row-count report; the v1 database is only read. Run `xbot migrate` on the empty target first.

## Bot commands

| Command | Who | Description |
| --- | --- | --- |
| `/start` | everyone | Registration, ToS, main menu |
| `/menu` | everyone | Main menu |
| `/help` | everyone | Setup guides per platform |
| `/voucher` | everyone | Redeem a voucher |
| `/createbot` | everyone | Launch your own branded bot |
| `/admin` | admins (`ADMIN_IDS`) | Admin panel |

## Security

- Never commit `.env` files: they hold tokens and passwords.
- If a token leaks, revoke it: BotFather `/revoke`, a new API token in Remnawave and CryptoBot.
- Do not expose Postgres to the internet.

## License

[MIT](LICENSE)

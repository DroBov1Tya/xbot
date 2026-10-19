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
- Payment in **Telegram Stars** or **crypto via [CryptoBot](https://t.me/CryptoBot)**; prices are converted using live Bybit rates.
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
│       ├── gateway/   Remnawave, CryptoBot, Bybit clients
│       └── workers/   bot manager and background jobs
├── docker/
│   ├── compose.yml
│   └── initdb/        schema and seed, applied on first start
├── bin/images/        plan cover images sent by the bot
└── docs/screenshots/  README images
```

## Quick start

**Requirements:** Docker with Compose, a Remnawave panel and its API token, a bot token from [@BotFather](https://t.me/BotFather), a CryptoBot token. For local development, Rust 1.91+.

### 1. Configure

```sh
cp docker/.env.example docker/.env
cp xbot/.env.example xbot/.env
cp docker/initdb/02-seed.sql.example docker/initdb/02-seed.sql
```

| File | What to fill in |
| --- | --- |
| `docker/.env` | Postgres database and password |
| `xbot/.env` | bot token, Remnawave, CryptoBot, prices, limits |
| `docker/initdb/02-seed.sql` | your Telegram ID (becomes admin) and the main bot's token |

All three are git-ignored. Generate secrets with `openssl rand -base64 32`.

### 2. Run

```sh
cd docker
docker compose --profile full up -d --build
```

This starts Postgres and the bot. The schema and seed are applied only to an empty volume; to re-run them, drop the volume with `docker compose down -v`.

Postgres listens on `127.0.0.1` only.

### Local development

```sh
cd docker && docker compose up -d   # Postgres only
cd ../xbot && cargo run
```

The bot reads `xbot/.env`, writes daily logs to `xbot/logs/` and loads plan images from `./images` relative to its working directory.

## Configuration

`xbot/.env`; required unless a default is given.

| Variable | Default | Description |
| --- | --- | --- |
| `APP_ENV` | | `dev` or `debug` enables verbose logs. `RUST_LOG` overrides it |
| `BOT_TOKEN` | | Telegram bot token |
| `POSTGRES_DSN` | | `postgres://user:pass@host:5432/db` |
| `REMNAWAVE_URL` | | Panel URL |
| `REMNAWAVE_TOKEN` | | Panel API token |
| `REMNAWAVE_SQUAD_UUIDS` | empty | Comma-separated internal squad UUIDs |
| `REMNAWAVE_TRAFFIC_LIMIT_GB` | | Traffic limit for paid users, `0` = unlimited |
| `REMNAWAVE_TRIAL_TRAFFIC_LIMIT_GB` | | Traffic limit for trial users |
| `TRIAL_DAYS` | | Trial length |
| `REFERRAL_BONUS_DAYS` | | Days granted for a referral |
| `DEVICE_LIMIT` | | Devices per subscription |
| `CRYPTOBOT_TOKEN` | | CryptoBot API token |
| `CRYPTOBOT_URL` | `https://pay.crypt.bot` | Use `https://testnet-pay.crypt.bot` for testing |
| `XTR_FALLBACK_RATE` | `0.013` | USD per Star when the live rate is unavailable |
| `INVOICES_W` | `30` | Invoice polling interval, seconds |
| `CRYPTO_RATE_W` | `1` | Crypto rate refresh interval, minutes |

## Bot commands

| Command | Who | Description |
| --- | --- | --- |
| `/start` | everyone | Registration, ToS, main menu |
| `/menu` | everyone | Main menu |
| `/help` | everyone | Setup guides per platform |
| `/voucher` | everyone | Redeem a voucher |
| `/createbot` | everyone | Launch your own branded bot |
| `/admin` | admins | Admin panel |

## Security

- Never commit `.env` files or `02-seed.sql`: they hold tokens and passwords.
- If a token leaks, revoke it: BotFather `/revoke`, a new API token in Remnawave and CryptoBot.
- Do not expose Postgres to the internet.

## License

[MIT](LICENSE)

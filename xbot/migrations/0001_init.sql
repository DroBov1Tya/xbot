-- xbot schema v2.
-- Applied by the binary on startup (sqlx migrations). Data from a v1 database
-- is moved with scripts/migrate_v1_to_v2.sh.

-- ─── Users ───────────────────────────────────────────────────────────────────

CREATE TABLE users (
    id            BIGSERIAL PRIMARY KEY,
    tg_id         BIGINT NOT NULL UNIQUE,
    username      TEXT,
    full_name     TEXT,
    lang          TEXT NOT NULL DEFAULT 'en' CHECK (lang IN ('en', 'ru')),
    balance_usd   NUMERIC(12, 2) NOT NULL DEFAULT 0 CHECK (balance_usd >= 0),
    is_admin      BOOLEAN NOT NULL DEFAULT false,
    is_banned     BOOLEAN NOT NULL DEFAULT false,
    trial_used    BOOLEAN NOT NULL DEFAULT false,
    tos_accepted  BOOLEAN NOT NULL DEFAULT false,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- ─── Plans ───────────────────────────────────────────────────────────────────

-- `code` is what buttons refer to; ids are kept from v1 so old data still matches.
CREATE TABLE plans (
    id             INT PRIMARY KEY,
    code           TEXT NOT NULL UNIQUE,
    name           TEXT NOT NULL,
    duration_days  INT NOT NULL CHECK (duration_days > 0),
    traffic_bytes  BIGINT NOT NULL CHECK (traffic_bytes >= 0),
    price_usd      NUMERIC(12, 2) NOT NULL CHECK (price_usd > 0),
    is_active      BOOLEAN NOT NULL DEFAULT true,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);

INSERT INTO plans (id, code, name, duration_days, traffic_bytes, price_usd) VALUES
    (1, 'month', '1 месяц / 100GB',   30,  100::BIGINT  * 1024 * 1024 * 1024,  3.00),
    (2, 'three', '3 месяца / 300GB',  90,  300::BIGINT  * 1024 * 1024 * 1024,  8.55),
    (3, 'six',   '6 месяцев / 600GB', 180, 600::BIGINT  * 1024 * 1024 * 1024, 15.84),
    (4, 'year',  '12 месяцев / 1TB',  365, 1024::BIGINT * 1024 * 1024 * 1024, 29.52),
    (5, '3day',  '3 дня / 10GB',      3,   10::BIGINT   * 1024 * 1024 * 1024,  1.00),
    (6, 'week',  '1 неделя / 30GB',   7,   30::BIGINT   * 1024 * 1024 * 1024,  2.00);

-- ─── Bots ────────────────────────────────────────────────────────────────────

CREATE TABLE tg_bots (
    id                  BIGSERIAL PRIMARY KEY,
    bot_uuid            UUID NOT NULL UNIQUE DEFAULT gen_random_uuid(),
    bot_name            TEXT NOT NULL,
    bot_token           TEXT NOT NULL UNIQUE,
    owner_id            BIGINT REFERENCES users(id) ON DELETE SET NULL,
    -- Share of every sale credited to the owner's balance.
    owner_pct           INT NOT NULL DEFAULT 50 CHECK (owner_pct BETWEEN 0 AND 100),
    -- The bot from BOT_TOKEN: it issues Stars invoices for every bot.
    is_main             BOOLEAN NOT NULL DEFAULT false,
    allow_multiple_bot  BOOLEAN NOT NULL DEFAULT true,
    start_text          TEXT,
    -- Custom logo bytes (migrated from v1) and the Telegram file id once uploaded.
    logo                BYTEA,
    logo_file_id        TEXT,
    is_banned           BOOLEAN NOT NULL DEFAULT false,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX tg_bots_single_main ON tg_bots (is_main) WHERE is_main;

CREATE TABLE bot_plan_prices (
    bot_uuid   UUID NOT NULL REFERENCES tg_bots(bot_uuid) ON DELETE CASCADE,
    plan_id    INT NOT NULL REFERENCES plans(id) ON DELETE CASCADE,
    price_usd  NUMERIC(12, 2) NOT NULL CHECK (price_usd > 0),
    PRIMARY KEY (bot_uuid, plan_id)
);

CREATE TABLE bot_users (
    bot_uuid     UUID NOT NULL REFERENCES tg_bots(bot_uuid) ON DELETE CASCADE,
    user_id      BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    last_active  TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (bot_uuid, user_id)
);

CREATE INDEX bot_users_user_id ON bot_users (user_id, last_active DESC);

-- ─── Referrals ───────────────────────────────────────────────────────────────

CREATE TABLE referrals (
    id           BIGSERIAL PRIMARY KEY,
    referrer_id  BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    referee_id   BIGINT NOT NULL UNIQUE REFERENCES users(id) ON DELETE CASCADE,
    bonus_days   INT NOT NULL CHECK (bonus_days >= 0),
    -- Set on the referee's first payment, when the referrer gets the bonus days.
    activated    BOOLEAN NOT NULL DEFAULT false,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (referrer_id <> referee_id)
);

CREATE INDEX referrals_referrer_id ON referrals (referrer_id);

-- ─── Subscriptions ───────────────────────────────────────────────────────────

-- One row per user; active while expires_at is in the future.
CREATE TABLE subscriptions (
    id              BIGSERIAL PRIMARY KEY,
    user_id         BIGINT NOT NULL UNIQUE REFERENCES users(id) ON DELETE CASCADE,
    plan_id         INT REFERENCES plans(id) ON DELETE SET NULL,
    rw_username     TEXT NOT NULL UNIQUE,
    rw_short_uuid   TEXT,
    sub_url         TEXT NOT NULL,
    expires_at      TIMESTAMPTZ NOT NULL,
    -- Expiry reminders already sent for the current period: 0 none, 1 three days, 2 one day.
    reminder_stage  SMALLINT NOT NULL DEFAULT 0 CHECK (reminder_stage BETWEEN 0 AND 2),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX subscriptions_expires_at ON subscriptions (expires_at);

-- ─── Payments ────────────────────────────────────────────────────────────────

-- Lifecycle:
--   pending ─▶ confirmed ─▶ activating ─▶ paid
--      │           ▲             │
--      ▼           └── retry ────┘
--   expired
-- `confirmed` means the money arrived; it is retried until the subscription is active.
CREATE TABLE invoices (
    id                   BIGSERIAL PRIMARY KEY,
    user_id              BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    bot_uuid             UUID NOT NULL REFERENCES tg_bots(bot_uuid) ON DELETE CASCADE,
    plan_id              INT REFERENCES plans(id) ON DELETE SET NULL,
    provider             TEXT NOT NULL CHECK (provider IN ('cryptobot', 'stars')),
    -- CryptoBot invoice id, or telegram_payment_charge_id for Stars.
    provider_invoice_id  TEXT NOT NULL,
    amount_usd           NUMERIC(12, 2) NOT NULL CHECK (amount_usd >= 0),
    asset                TEXT NOT NULL,
    asset_amount         NUMERIC(30, 12),
    status               TEXT NOT NULL DEFAULT 'pending'
                         CHECK (status IN ('pending', 'confirmed', 'activating', 'paid', 'expired')),
    activation_attempts  INT NOT NULL DEFAULT 0,
    last_error           TEXT,
    expires_at           TIMESTAMPTZ,
    paid_at              TIMESTAMPTZ,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (provider, provider_invoice_id)
);

CREATE INDEX invoices_open ON invoices (status) WHERE status IN ('pending', 'confirmed', 'activating');
CREATE INDEX invoices_bot_paid ON invoices (bot_uuid) WHERE status = 'paid';

-- Balance ledger: every change of users.balance_usd has a row here.
CREATE TABLE transactions (
    id           BIGSERIAL PRIMARY KEY,
    user_id      BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    bot_uuid     UUID REFERENCES tg_bots(bot_uuid) ON DELETE SET NULL,
    invoice_id   BIGINT REFERENCES invoices(id) ON DELETE SET NULL,
    amount_usd   NUMERIC(12, 2) NOT NULL,
    tx_type      TEXT NOT NULL
                 CHECK (tx_type IN ('referral_share', 'owner_share', 'migration', 'adjustment')),
    description  TEXT,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- A retried activation can never credit the same share twice.
    UNIQUE (invoice_id, tx_type)
);

CREATE INDEX transactions_user_id ON transactions (user_id);

-- ─── Vouchers ────────────────────────────────────────────────────────────────

CREATE TABLE vouchers (
    id             SERIAL PRIMARY KEY,
    code           TEXT NOT NULL UNIQUE,
    duration_days  INT NOT NULL CHECK (duration_days > 0),
    max_uses       INT NOT NULL DEFAULT 1 CHECK (max_uses > 0),
    used_count     INT NOT NULL DEFAULT 0 CHECK (used_count >= 0),
    expires_at     TIMESTAMPTZ,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (used_count <= max_uses)
);

CREATE TABLE voucher_uses (
    id          BIGSERIAL PRIMARY KEY,
    voucher_id  INT NOT NULL REFERENCES vouchers(id) ON DELETE CASCADE,
    user_id     BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    used_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (voucher_id, user_id)
);

-- ─── Rates ───────────────────────────────────────────────────────────────────

-- USD price of one unit; 'XTR' is one Telegram Star.
CREATE TABLE crypto_rates (
    ticker      TEXT PRIMARY KEY,
    usd_price   NUMERIC(30, 12) NOT NULL CHECK (usd_price > 0),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

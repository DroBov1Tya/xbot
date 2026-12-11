-- Schema of xbot v1, kept as the reference for migrate_v1_to_v2.sql.
-- New installs do not use it: the binary applies migrations/ on start.

CREATE TABLE plans (
    id              SERIAL PRIMARY KEY,
    name            TEXT NOT NULL,
    duration_days   INT NOT NULL,
    traffic_bytes   BIGINT,
    price           NUMERIC(10, 2),
    is_active       BOOLEAN NOT NULL DEFAULT true,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE users (
    id              BIGSERIAL PRIMARY KEY,
    uuid       TEXT NOT NULL UNIQUE,
    tg_id           BIGINT NOT NULL UNIQUE,
    balance         NUMERIC(10, 2) NOT NULL DEFAULT 0,
    username        TEXT,
    full_name       TEXT,
    lang            TEXT NOT NULL DEFAULT 'en',
    is_banned       BOOLEAN NOT NULL DEFAULT false,
    is_admin        BOOLEAN NOT NULL DEFAULT false,
    trial_used      BOOLEAN NOT NULL DEFAULT false,
    tos_accepted    BOOLEAN NOT NULL DEFAULT false,
    referrer_id     BIGINT REFERENCES users(id) ON DELETE SET NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE tg_bots (
    id          SERIAL PRIMARY KEY,
    bot_uuid   TEXT NOT NULL UNIQUE,
    bot_name    TEXT,
    bot_token   TEXT NOT NULL UNIQUE,
    owner_uid    TEXT REFERENCES users(uuid) ON DELETE SET NULL,
    owner_pct   INT NOT NULL DEFAULT 50, --Процент с продаж владельцу
    allow_multiple_bot BOOLEAN NOT NULL DEFAULT true,
    settings    JSONB,
    is_banned   BOOLEAN NOT NULL DEFAULT false,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE bot_plan_prices (
    bot_uuid TEXT NOT NULL REFERENCES tg_bots(bot_uuid) ON DELETE CASCADE,
    plan_id       INT NOT NULL REFERENCES plans(id) ON DELETE CASCADE,
    price         NUMERIC(10, 2) NOT NULL,
    PRIMARY KEY (bot_uuid, plan_id)
);

CREATE TABLE referrals (
    id          BIGSERIAL PRIMARY KEY,
    referrer_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    referee_id  BIGINT NOT NULL UNIQUE REFERENCES users(id) ON DELETE CASCADE,
    bonus_days  INT NOT NULL DEFAULT 3,
    activated   BOOLEAN NOT NULL DEFAULT false,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE subscriptions (
    id              BIGSERIAL PRIMARY KEY,
    user_id         BIGINT NOT NULL UNIQUE REFERENCES users(id) ON DELETE CASCADE,
    plan_id         INT REFERENCES plans(id) ON DELETE SET NULL,
    rw_username     TEXT NOT NULL UNIQUE,
    sub_url         TEXT NOT NULL UNIQUE,
    rw_uuid         TEXT,
    status          TEXT NOT NULL DEFAULT 'active',
    expires_at      TIMESTAMPTZ,
    notified_expiry BOOLEAN NOT NULL DEFAULT false,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE invoices (
    id                  BIGSERIAL PRIMARY KEY,
    user_id             BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    bot_uuid TEXT NOT NULL REFERENCES tg_bots(bot_uuid) ON DELETE CASCADE,
    plan_id             INT REFERENCES plans(id) ON DELETE SET NULL,
    provider            TEXT NOT NULL,
    provider_invoice_id TEXT NOT NULL,
    amount              NUMERIC(10, 2) NOT NULL,
    currency            TEXT NOT NULL DEFAULT 'RUB',
    status              TEXT NOT NULL DEFAULT 'pending',
    expires_at          TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE transactions (
    id          BIGSERIAL PRIMARY KEY,
    user_id     BIGINT NOT NULL REFERENCES users(tg_id) ON DELETE CASCADE,
    bot_uuid TEXT NOT NULL,
    amount      FLOAT NOT NULL,
    tx_type     TEXT NOT NULL,
    description TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE vouchers (
    id              SERIAL PRIMARY KEY,
    code            TEXT NOT NULL UNIQUE,
    duration_days   INT NOT NULL,
    max_uses        INT NOT NULL DEFAULT 1,
    used_count      INT NOT NULL DEFAULT 0,
    expires_at      TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE voucher_uses (
    id          BIGSERIAL PRIMARY KEY,
    voucher_id  INT NOT NULL REFERENCES vouchers(id) ON DELETE CASCADE,
    user_id     BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    used_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(voucher_id, user_id) 
);

CREATE TABLE crypto_rates (
    id         SERIAL PRIMARY KEY,
    ticker     TEXT NOT NULL UNIQUE,
    usd_price  FLOAT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE bot_users (
    bot_uuid TEXT NOT NULL REFERENCES tg_bots(bot_uuid) ON DELETE CASCADE,
    tg_id       BIGINT NOT NULL REFERENCES users(tg_id) ON DELETE CASCADE,
    last_active   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (bot_uuid, tg_id)
);

INSERT INTO plans (name, duration_days, traffic_bytes, price, is_active)
VALUES
    ('1 месяц / 100GB',   30,  100::BIGINT  * 1024 * 1024 * 1024,  3.00, true),
    ('3 месяца / 300GB',  90,  300::BIGINT  * 1024 * 1024 * 1024,  8.55, true),
    ('6 месяцев / 600GB', 180, 600::BIGINT  * 1024 * 1024 * 1024, 15.84, true),
    ('12 месяцев / 1TB',  365, 1024::BIGINT * 1024 * 1024 * 1024, 29.52, true);

INSERT INTO plans (id, name, duration_days, traffic_bytes, price, is_active)
VALUES
    (5, '3 дня / 10GB',   3,  10::BIGINT * 1024 * 1024 * 1024, 1.00, true),
    (6, '1 неделя / 30GB', 7, 30::BIGINT * 1024 * 1024 * 1024, 2.00, true);

SELECT setval('plans_id_seq', (SELECT MAX(id) FROM plans));

CREATE INDEX idx_users_tg_id ON users(tg_id);
CREATE INDEX idx_subscriptions_user_id ON subscriptions(user_id);
CREATE INDEX idx_subscriptions_expires_at ON subscriptions(expires_at);
CREATE INDEX idx_invoices_provider ON invoices(provider, provider_invoice_id);
CREATE INDEX idx_transactions_user_id ON transactions(user_id);
CREATE INDEX idx_crypto_rates_ticker ON crypto_rates(ticker);
CREATE INDEX idx_bot_users_bot_id ON bot_users(bot_uuid);

CREATE TABLE plans (
    id              SERIAL PRIMARY KEY,
    name            TEXT NOT NULL,
    duration_days   INT NOT NULL,
    traffic_bytes   BIGINT,
    price           FLOAT,  -- 150.00
    is_active       BOOLEAN NOT NULL DEFAULT true,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);


CREATE TABLE users (
    id              BIGSERIAL PRIMARY KEY,
    tg_id           BIGINT NOT NULL UNIQUE,
    username        TEXT,
    full_name       TEXT,
    lang            TEXT NOT NULL DEFAULT 'en',
    is_banned       BOOLEAN NOT NULL DEFAULT false,
    is_admin        BOOLEAN NOT NULL DEFAULT false,
    trial_used      BOOLEAN NOT NULL DEFAULT false,
    referrer_id     BIGINT REFERENCES users(id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE referrals (
    id          BIGSERIAL PRIMARY KEY,
    referrer_id BIGINT NOT NULL REFERENCES users(id),
    referee_id  BIGINT NOT NULL UNIQUE REFERENCES users(id),  -- UNIQUE здесь
    bonus_days  INT NOT NULL DEFAULT 7,
    activated   BOOLEAN NOT NULL DEFAULT false,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE subscriptions (
    id                  BIGSERIAL PRIMARY KEY,
    user_id          BIGINT NOT NULL  UNIQUE REFERENCES users(id),
    plan_id             INT REFERENCES plans(id),
    rw_username         TEXT NOT NULL UNIQUE,
    sub_url             TEXT Not NULL UNIQUE,
    rw_uuid             TEXT,
    status              TEXT NOT NULL DEFAULT 'active',
    expires_at          TIMESTAMPTZ,
    notified_expiry     BOOLEAN NOT NULL DEFAULT false,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE invoices (
    id                  BIGSERIAL PRIMARY KEY,
    user_id             BIGINT NOT NULL REFERENCES users(id),
    plan_id             INT REFERENCES plans(id),
    provider            TEXT NOT NULL,
    provider_invoice_id TEXT NOT NULL,
    amount              DECIMAL(10,2) NOT NULL,
    currency            TEXT NOT NULL DEFAULT 'RUB',
    status              TEXT NOT NULL DEFAULT 'pending',
    expires_at          TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE vouchers (
    id              SERIAL PRIMARY KEY,
    code            TEXT NOT NULL UNIQUE,
    discount_type   TEXT NOT NULL,
    value           INT NOT NULL,
    max_uses        INT NOT NULL DEFAULT 1,
    used_count      INT NOT NULL DEFAULT 0,
    expires_at      TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- История использования ваучеров
CREATE TABLE voucher_uses (
    id          BIGSERIAL PRIMARY KEY,
    voucher_id  INT NOT NULL REFERENCES vouchers(id),
    user_id     BIGINT NOT NULL REFERENCES users(id),
    used_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(voucher_id, user_id) 
);

CREATE TABLE crypto_rates (
    id         SERIAL PRIMARY KEY,
    ticker     TEXT NOT NULL UNIQUE,
    usd_price  FLOAT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE tg_bots (
    id         SERIAL PRIMARY KEY,
    bot_name    TEXT,
    bot_token   TEXT,
    is_banned   BOOLEAN
);

INSERT INTO plans (name, duration_days, traffic_bytes, price, is_active)
VALUES
    ('1 месяц / 100GB',   30,  100::BIGINT  * 1024 * 1024 * 1024,  5.00, true),
    ('3 месяца / 300GB',  90,  300::BIGINT  * 1024 * 1024 * 1024, 13.50, true),
    ('6 месяцев / 600GB', 180, 600::BIGINT  * 1024 * 1024 * 1024, 24.00, true),
    ('12 месяцев / 1TB',  365, 1024::BIGINT * 1024 * 1024 * 1024, 42.00, true);



-- Индексы для быстрого поиска
CREATE INDEX idx_users_tg_id ON users(tg_id);
CREATE INDEX idx_subscriptions_user_id ON subscriptions(user_id);
CREATE INDEX idx_subscriptions_expires_at ON subscriptions(expires_at);
CREATE INDEX idx_invoices_provider ON invoices(provider, provider_invoice_id);
CREATE INDEX idx_crypto_rates_ticker ON crypto_rates(ticker);

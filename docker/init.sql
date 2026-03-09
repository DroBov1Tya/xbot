CREATE TABLE plans (
    id              SERIAL PRIMARY KEY,
    name            TEXT NOT NULL,           -- "1 месяц / 100GB"
    duration_days   INT NOT NULL,            -- 30
    traffic_bytes   BIGINT,                  -- NULL = безлимит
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

-- Подписки (связка юзер <-> панель Remnawave)
CREATE TABLE subscriptions (
    id                  BIGSERIAL PRIMARY KEY,
    user_id          BIGINT NOT NULL  UNIQUE REFERENCES users(id),
    plan_id             INT REFERENCES plans(id),
    rw_username         TEXT NOT NULL UNIQUE, -- логин в Remnawave (tg_12345_abc)
    rw_uuid             UUID,                 -- UUID клиента в панели
    status              TEXT NOT NULL DEFAULT 'active', -- active/expired/frozen
    expires_at          TIMESTAMPTZ,
    notified_expiry     BOOLEAN NOT NULL DEFAULT false, -- отправили ли уже уведомление
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Инвойсы (универсальные, под любую платёжку)
CREATE TABLE invoices (
    id                  BIGSERIAL PRIMARY KEY,
    user_id             BIGINT NOT NULL REFERENCES users(id),
    plan_id             INT REFERENCES plans(id),
    provider            TEXT NOT NULL,           -- 'cryptobot' | 'stars' | 'yoomoney'
    provider_invoice_id TEXT NOT NULL,           -- ID счета в самой платёжке
    amount              DECIMAL(10,2) NOT NULL,
    currency            TEXT NOT NULL DEFAULT 'RUB',
    status              TEXT NOT NULL DEFAULT 'pending', -- pending/paid/expired/failed
    expires_at          TIMESTAMPTZ,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Ваучеры (почти то же самое, чуть почищено)
CREATE TABLE vouchers (
    id              SERIAL PRIMARY KEY,
    code            TEXT NOT NULL UNIQUE,
    discount_type   TEXT NOT NULL,              -- 'days' | 'percent' | 'balance'
    value           INT NOT NULL,     -- кол-во дней или % скидки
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
    ticker     TEXT NOT NULL UNIQUE,  -- "BTC", "LTC", "TON"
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

/*============================[Xui bớt DATABASE MODEL]============================| */

CREATE TABLE users (
    id              serial PRIMARY KEY,
    tgid            TEXT,
    is_banned       boolean NOT NULL DEFAULT false,
    is_admin        boolean NOT NULL DEFAULT false,
    subscription    BIGINT,
    lang            TEXT NOT NULL DEFAULT 'en',
    config_limit    INT NOT NULL DEFAULT 10
);

CREATE TABLE servers (
    id          serial PRIMARY KEY,
    hostname    TEXT,
    port        TEXT,
    username    TEXT,
    passwd      TEXT,
    country     TEXT,
    web_user    TEXT,
    web_pass    TEXT,
    web_path    TEXT,
    is_alive    boolean,
    created_at  TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE TABLE vouchers (
    id              SERIAL PRIMARY KEY,
    code            VARCHAR(50) NOT NULL UNIQUE, -- Уникальный код ваучера
    discount_type   VARCHAR(20) NOT NULL, -- Например, 'subscription' для подписки
    duration        BIGINT NOT NULL, -- Количество месяцев для подписки
    is_used         BOOLEAN NOT NULL, -- Флаг, указывающий, использован ли ваучер
    created_at      TIMESTAMP NOT NULL DEFAULT NOW(),
    expires_at      BIGINT -- Дата окончания действия ваучера
);

CREATE TABLE cryptobot_invoices (
    id                      SERIAL PRIMARY KEY,
    tgid                    TEXT,
    invoice_id              TEXT,
    invoice_hash            TEXT,
    currency_type           TEXT,
    asset                   TEXT,
    amount                  TEXT,
    invoice_description     TEXT,
    invoice_status          TEXT,
    created_at              TEXT,
    expiration_date         TEXT
);

CREATE TABLE monero_invoices (
    id                      SERIAL PRIMARY KEY,
    tgid                    TEXT,
    amount                  DECIMAL(12,8) NOT NULL,
    order_subwallet_id      INT UNIQUE NOT NULL,
    order_subwallet_address TEXT,
    order_description       TEXT,
    order_status            TEXT,
    order_ttl               BIGINT,
    created_at              TIMESTAMP NOT NULL DEFAULT NOW()
);

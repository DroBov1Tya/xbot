/*============================[Xui bớt DATABASE MODEL]============================| */

CREATE TABLE users (
    id              serial PRIMARY KEY,
    tgid            TEXT,
    is_banned       boolean NOT NULL DEFAULT true,
    is_admin        boolean NOT NULL DEFAULT false,
    sub             BIGINT, /* Unix time для окончания подписки */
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
    created_at      BIGINT,
    expires_at      BIGINT -- Дата окончания действия ваучера
);

CREATE TABLE invoices (
    id                      SERIAL PRIMARY KEY,
    tgid                    TEXT,
    invoice_id              INT,
    invoice_hash            TEXT,
    currency_type           TEXT,
    asset                   TEXT,
    amount                  TEXT,
    invoice_description     TEXT,
    invoice_status          TEXT,
    created_at              TEXT,
    expiration_date         TEXT
);


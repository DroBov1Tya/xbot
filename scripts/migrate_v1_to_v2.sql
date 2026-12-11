-- Moves all data from a v1 xbot database into an empty v2 database.
--
-- Run it with scripts/migrate_v1_to_v2.sh; it sets these psql variables:
--   old_host, old_port, old_db, old_user, old_password
--   skip_bot_ids  comma-separated v1 tg_bots.id not to carry over (dead tokens), may be empty
-- The v2 schema must already exist (`xbot migrate`) and hold no users.
-- The v1 database is only read. Everything is copied in one transaction.

\set ON_ERROR_STOP on

-- ─── Attach the v1 database as schema `legacy` ───────────────────────────────

CREATE EXTENSION IF NOT EXISTS postgres_fdw;
DROP SCHEMA IF EXISTS legacy CASCADE;
DROP SERVER IF EXISTS xbot_legacy CASCADE;

CREATE SERVER xbot_legacy FOREIGN DATA WRAPPER postgres_fdw
    OPTIONS (host :'old_host', port :'old_port', dbname :'old_db');
CREATE USER MAPPING FOR CURRENT_USER SERVER xbot_legacy
    OPTIONS (user :'old_user', password :'old_password');

CREATE SCHEMA legacy;
IMPORT FOREIGN SCHEMA public FROM SERVER xbot_legacy INTO legacy;

BEGIN;

-- Bots left behind, e.g. with a revoked token. Their rows stay in the v1 backup.
CREATE TEMP TABLE skip_bots ON COMMIT DROP AS
SELECT bot_uuid FROM legacy.tg_bots
WHERE id = ANY (string_to_array(NULLIF(:'skip_bot_ids', ''), ',')::INT[]);

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM users) THEN
        RAISE EXCEPTION 'target database already has users: migrate into a fresh database';
    END IF;
END $$;

-- ─── Plans: ids are kept, codes follow the v1 seed ───────────────────────────

INSERT INTO plans (id, code, name, duration_days, traffic_bytes, price_usd, is_active, created_at)
SELECT
    p.id,
    CASE p.id
        WHEN 1 THEN 'month' WHEN 2 THEN 'three' WHEN 3 THEN 'six'
        WHEN 4 THEN 'year'  WHEN 5 THEN '3day'  WHEN 6 THEN 'week'
        ELSE 'plan_' || p.id
    END,
    p.name,
    p.duration_days,
    COALESCE(p.traffic_bytes, 0),
    GREATEST(COALESCE(p.price, 0.01), 0.01),
    p.is_active,
    p.created_at
FROM legacy.plans p
ON CONFLICT (id) DO UPDATE
    SET name          = EXCLUDED.name,
        duration_days = EXCLUDED.duration_days,
        traffic_bytes = EXCLUDED.traffic_bytes,
        price_usd     = EXCLUDED.price_usd,
        is_active     = EXCLUDED.is_active;

-- ─── Users: ids are kept so every reference stays valid ─────────────────────

INSERT INTO users (id, tg_id, username, full_name, lang, balance_usd,
                   is_admin, is_banned, trial_used, tos_accepted, created_at)
SELECT
    u.id, u.tg_id, u.username, u.full_name,
    CASE WHEN u.lang = 'ru' THEN 'ru' ELSE 'en' END,
    GREATEST(u.balance, 0),
    u.is_admin, u.is_banned, u.trial_used, u.tos_accepted, u.created_at
FROM legacy.users u;

-- Opening balances, so that users.balance_usd always equals the ledger.
INSERT INTO transactions (user_id, amount_usd, tx_type, description)
SELECT u.id, u.balance, 'migration', 'balance carried over from v1'
FROM legacy.users u
WHERE u.balance > 0;

-- ─── Bots ────────────────────────────────────────────────────────────────────

INSERT INTO tg_bots (id, bot_uuid, bot_name, bot_token, owner_id, owner_pct,
                     allow_multiple_bot, start_text, logo, is_banned, created_at)
SELECT
    b.id,
    b.bot_uuid::UUID,
    COALESCE(b.bot_name, 'bot_' || b.id),
    b.bot_token,
    owner.id,
    LEAST(GREATEST(b.owner_pct, 0), 100),
    b.allow_multiple_bot,
    NULLIF(b.settings ->> 'start_text', ''),
    decode(NULLIF(b.settings ->> 'bot_logo_base64', ''), 'base64'),
    b.is_banned,
    b.created_at
FROM legacy.tg_bots b
LEFT JOIN legacy.users owner ON owner.uuid = b.owner_uid
WHERE b.bot_uuid NOT IN (SELECT bot_uuid FROM skip_bots);

INSERT INTO bot_plan_prices (bot_uuid, plan_id, price_usd)
SELECT bpp.bot_uuid::UUID, bpp.plan_id, bpp.price
FROM legacy.bot_plan_prices bpp
WHERE bpp.price > 0
  AND bpp.bot_uuid NOT IN (SELECT bot_uuid FROM skip_bots);

INSERT INTO bot_users (bot_uuid, user_id, last_active)
SELECT bu.bot_uuid::UUID, u.id, bu.last_active
FROM legacy.bot_users bu
JOIN legacy.users u ON u.tg_id = bu.tg_id
WHERE bu.bot_uuid NOT IN (SELECT bot_uuid FROM skip_bots);

-- ─── Referrals & subscriptions ───────────────────────────────────────────────

INSERT INTO referrals (id, referrer_id, referee_id, bonus_days, activated, created_at)
SELECT r.id, r.referrer_id, r.referee_id, GREATEST(r.bonus_days, 0), r.activated, r.created_at
FROM legacy.referrals r
WHERE r.referrer_id <> r.referee_id;

INSERT INTO subscriptions (id, user_id, plan_id, rw_username, rw_short_uuid, sub_url,
                           expires_at, created_at)
SELECT s.id, s.user_id, s.plan_id, s.rw_username, s.rw_uuid, s.sub_url,
       COALESCE(s.expires_at, now()), s.created_at
FROM legacy.subscriptions s;

-- ─── Payments ────────────────────────────────────────────────────────────────

-- v1 stored crypto amounts in asset units for some rows; USD is taken from the
-- bot's plan price for anything that was not paid in USD-pegged units.
INSERT INTO invoices (id, user_id, bot_uuid, plan_id, provider, provider_invoice_id,
                      amount_usd, asset, status, expires_at, paid_at, created_at)
SELECT DISTINCT ON (i.provider, i.provider_invoice_id)
    i.id,
    i.user_id,
    i.bot_uuid::UUID,
    i.plan_id,
    i.provider,
    i.provider_invoice_id,
    CASE
        WHEN i.currency IN ('USDT', 'XTR') THEN i.amount
        ELSE COALESCE(bpp.price, p.price, i.amount)
    END,
    i.currency,
    CASE
        WHEN i.status = 'paid' THEN 'paid'
        WHEN i.status IN ('confirmed', 'activating') THEN 'confirmed'
        WHEN i.status = 'pending' AND (i.expires_at IS NULL OR i.expires_at > now()) THEN 'pending'
        ELSE 'expired'
    END,
    i.expires_at,
    CASE WHEN i.status IN ('paid', 'confirmed', 'activating') THEN i.created_at END,
    i.created_at
FROM legacy.invoices i
LEFT JOIN legacy.bot_plan_prices bpp ON bpp.bot_uuid = i.bot_uuid AND bpp.plan_id = i.plan_id
LEFT JOIN legacy.plans p ON p.id = i.plan_id
WHERE i.provider IN ('cryptobot', 'stars')
  AND i.bot_uuid NOT IN (SELECT bot_uuid FROM skip_bots)
ORDER BY i.provider, i.provider_invoice_id, i.id;

-- New rows below take ids from the sequence: move it past the copied ones.
SELECT setval('invoices_id_seq', GREATEST((SELECT COALESCE(max(id), 0) FROM invoices), 1));

-- Before invoices recorded Stars, a Stars payment was a 'TelegramStars' transaction.
INSERT INTO invoices (user_id, bot_uuid, provider, provider_invoice_id, amount_usd,
                      asset, status, paid_at, created_at)
SELECT u.id, t.bot_uuid::UUID, 'stars', 'legacy-tx-' || t.id,
       round(t.amount::NUMERIC, 2), 'XTR', 'paid', t.created_at, t.created_at
FROM legacy.transactions t
JOIN legacy.users u ON u.tg_id = t.user_id
JOIN tg_bots b ON b.bot_uuid = t.bot_uuid::UUID
WHERE t.tx_type = 'TelegramStars'
ON CONFLICT (provider, provider_invoice_id) DO NOTHING;

-- ─── Vouchers & rates ────────────────────────────────────────────────────────

INSERT INTO vouchers (id, code, duration_days, max_uses, used_count, expires_at, created_at)
SELECT v.id, v.code, v.duration_days, GREATEST(v.max_uses, 1),
       LEAST(v.used_count, GREATEST(v.max_uses, 1)), v.expires_at, v.created_at
FROM legacy.vouchers v;

INSERT INTO voucher_uses (id, voucher_id, user_id, used_at)
SELECT vu.id, vu.voucher_id, vu.user_id, vu.used_at
FROM legacy.voucher_uses vu;

INSERT INTO crypto_rates (ticker, usd_price, updated_at)
SELECT c.ticker, c.usd_price, c.updated_at
FROM legacy.crypto_rates c
WHERE c.usd_price > 0;

-- ─── Sequences continue after the copied ids ─────────────────────────────────

SELECT setval('users_id_seq',          GREATEST((SELECT COALESCE(max(id), 0) FROM users), 1));
SELECT setval('tg_bots_id_seq',        GREATEST((SELECT COALESCE(max(id), 0) FROM tg_bots), 1));
SELECT setval('referrals_id_seq',      GREATEST((SELECT COALESCE(max(id), 0) FROM referrals), 1));
SELECT setval('subscriptions_id_seq',  GREATEST((SELECT COALESCE(max(id), 0) FROM subscriptions), 1));
SELECT setval('invoices_id_seq',       GREATEST((SELECT COALESCE(max(id), 0) FROM invoices), 1));
SELECT setval('vouchers_id_seq',       GREATEST((SELECT COALESCE(max(id), 0) FROM vouchers), 1));
SELECT setval('voucher_uses_id_seq',   GREATEST((SELECT COALESCE(max(id), 0) FROM voucher_uses), 1));

-- ─── Report ──────────────────────────────────────────────────────────────────

SELECT t.name AS "table", t.v1, t.v2, CASE WHEN t.v1 = t.v2 THEN 'ok' ELSE 'CHECK' END AS result
FROM (VALUES
    ('users',         (SELECT count(*) FROM legacy.users),         (SELECT count(*) FROM users)),
    ('tg_bots',       (SELECT count(*) FROM legacy.tg_bots WHERE bot_uuid NOT IN (SELECT bot_uuid FROM skip_bots)),
                      (SELECT count(*) FROM tg_bots)),
    ('bot_users',     (SELECT count(*) FROM legacy.bot_users WHERE bot_uuid NOT IN (SELECT bot_uuid FROM skip_bots)),
                      (SELECT count(*) FROM bot_users)),
    ('invoices',      (SELECT count(*) FROM legacy.invoices WHERE bot_uuid NOT IN (SELECT bot_uuid FROM skip_bots)),
                      (SELECT count(*) FROM invoices WHERE provider_invoice_id NOT LIKE 'legacy-tx-%')),
    ('referrals',     (SELECT count(*) FROM legacy.referrals),     (SELECT count(*) FROM referrals)),
    ('subscriptions', (SELECT count(*) FROM legacy.subscriptions), (SELECT count(*) FROM subscriptions)),
    ('vouchers',      (SELECT count(*) FROM legacy.vouchers),      (SELECT count(*) FROM vouchers)),
    ('voucher_uses',  (SELECT count(*) FROM legacy.voucher_uses),  (SELECT count(*) FROM voucher_uses)),
    ('balance_usd',   (SELECT COALESCE(sum(GREATEST(balance, 0)), 0) FROM legacy.users),
                      (SELECT COALESCE(sum(balance_usd), 0) FROM users))
) AS t(name, v1, v2);

COMMIT;

-- ─── Detach ──────────────────────────────────────────────────────────────────

DROP SCHEMA legacy CASCADE;
DROP SERVER xbot_legacy CASCADE;

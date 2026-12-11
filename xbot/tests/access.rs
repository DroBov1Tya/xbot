//! Access control, vouchers, trials, referrals and reminders against a real Postgres.

mod common;

use common::*;
use sqlx::PgPool;

use xbot::app::database::{referrals, subscriptions, user as db_user};
use xbot::app::services::bot_service;
use xbot::app::services::subscription_service::{self, TrialOutcome};
use xbot::app::services::vouchers_service::{self, Redeem};

const OWNER: i64 = 1;
const STRANGER: i64 = 2;

#[sqlx::test(migrator = "xbot::app::database::postgres::MIGRATOR")]
async fn only_owner_and_admins_manage_a_bot(pool: PgPool) {
    let h = harness(pool).await;
    let pool = &h.ctx.pool;
    user(pool, OWNER).await;
    user(pool, STRANGER).await;
    db_user::sync_admins(&[ADMIN_TG], pool).await.unwrap();
    let bot = bot(pool, OWNER, 50).await;

    assert!(
        bot_service::can_manage_bot(&h.ctx, bot, OWNER)
            .await
            .unwrap()
    );
    assert!(
        bot_service::can_manage_bot(&h.ctx, bot, ADMIN_TG)
            .await
            .unwrap()
    );
    assert!(
        !bot_service::can_manage_bot(&h.ctx, bot, STRANGER)
            .await
            .unwrap()
    );
    // Unknown users are denied, not an error.
    assert!(
        !bot_service::can_manage_bot(&h.ctx, bot, 424242)
            .await
            .unwrap()
    );
}

#[sqlx::test(migrator = "xbot::app::database::postgres::MIGRATOR")]
async fn admin_ids_are_the_only_source_of_admin_rights(pool: PgPool) {
    user(&pool, 5).await;
    sqlx::query("UPDATE users SET is_admin = true WHERE tg_id = 5")
        .execute(&pool)
        .await
        .unwrap();

    db_user::sync_admins(&[7, 8], &pool).await.unwrap();

    assert!(!db_user::is_admin(5, &pool).await.unwrap(), "demoted");
    assert!(
        db_user::is_admin(7, &pool).await.unwrap(),
        "created as admin"
    );
    assert!(db_user::is_admin(8, &pool).await.unwrap());
}

#[sqlx::test(migrator = "xbot::app::database::postgres::MIGRATOR")]
async fn single_use_voucher_survives_concurrent_redemption(pool: PgPool) {
    let h = harness(pool).await;
    mount_panel_ok(&h.panel).await;
    let pool = &h.ctx.pool;
    for tg in [10, 11, 12] {
        user(pool, tg).await;
    }
    let code = vouchers_service::create_voucher(&h.ctx, 7).await.unwrap();

    let (a, b, c) = tokio::join!(
        vouchers_service::redeem(&h.ctx, 10, &code),
        vouchers_service::redeem(&h.ctx, 11, &code),
        vouchers_service::redeem(&h.ctx, 12, &code),
    );
    let activated = [a, b, c]
        .into_iter()
        .filter(|r| matches!(r, Ok(Redeem::Activated(_))))
        .count();
    assert_eq!(activated, 1);

    let used: i32 = sqlx::query_scalar("SELECT used_count FROM vouchers WHERE code = $1")
        .bind(&code)
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(used, 1);

    assert!(matches!(
        vouchers_service::redeem(&h.ctx, 10, "NOPE").await.unwrap(),
        Redeem::Invalid
    ));
}

#[sqlx::test(migrator = "xbot::app::database::postgres::MIGRATOR")]
async fn voucher_is_not_consumed_when_the_panel_fails(pool: PgPool) {
    let h = harness(pool).await;
    mount_panel_down(&h.panel).await;
    let pool = &h.ctx.pool;
    user(pool, 10).await;
    let code = vouchers_service::create_voucher(&h.ctx, 7).await.unwrap();

    assert!(vouchers_service::redeem(&h.ctx, 10, &code).await.is_err());

    let used: i32 = sqlx::query_scalar("SELECT used_count FROM vouchers WHERE code = $1")
        .bind(&code)
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(used, 0);
}

#[sqlx::test(migrator = "xbot::app::database::postgres::MIGRATOR")]
async fn trial_is_granted_once(pool: PgPool) {
    let h = harness(pool).await;
    mount_panel_ok(&h.panel).await;
    user(&h.ctx.pool, 20).await;

    let (a, b) = tokio::join!(
        subscription_service::activate_trial(&h.ctx, 20),
        subscription_service::activate_trial(&h.ctx, 20),
    );
    let activated = [a.unwrap(), b.unwrap()]
        .into_iter()
        .filter(|o| matches!(o, TrialOutcome::Activated(_)))
        .count();
    assert_eq!(activated, 1);
}

#[sqlx::test(migrator = "xbot::app::database::postgres::MIGRATOR")]
async fn trial_is_given_back_when_the_panel_fails(pool: PgPool) {
    let h = harness(pool).await;
    mount_panel_down(&h.panel).await;
    user(&h.ctx.pool, 20).await;

    assert!(
        subscription_service::activate_trial(&h.ctx, 20)
            .await
            .is_err()
    );
    let used: bool = sqlx::query_scalar("SELECT trial_used FROM users WHERE tg_id = 20")
        .fetch_one(&h.ctx.pool)
        .await
        .unwrap();
    assert!(!used);
}

#[sqlx::test(migrator = "xbot::app::database::postgres::MIGRATOR")]
async fn only_new_users_can_be_referred(pool: PgPool) {
    let h = harness(pool).await;
    mount_panel_ok(&h.panel).await;
    let pool = &h.ctx.pool;
    for tg in [30, 31, 32] {
        user(pool, tg).await;
    }

    // An existing customer cannot be attached to a referrer later.
    subscription_service::add_days(&h.ctx, 32, 5).await.unwrap();
    assert!(!referrals::create(30, 32, 7, pool).await.unwrap());

    assert!(!referrals::create(30, 30, 7, pool).await.unwrap(), "self");
    assert!(referrals::create(30, 31, 7, pool).await.unwrap());
    assert!(
        !referrals::create(32, 31, 7, pool).await.unwrap(),
        "already referred"
    );
}

#[sqlx::test(migrator = "xbot::app::database::postgres::MIGRATOR")]
async fn each_reminder_threshold_fires_once(pool: PgPool) {
    let h = harness(pool).await;
    let pool = &h.ctx.pool;
    user(pool, OWNER).await;
    let bot = bot(pool, OWNER, 50).await;

    for (tg, hours) in [(40, 60), (41, 12), (42, 24 * 10)] {
        let id = user(pool, tg).await;
        sqlx::query("INSERT INTO bot_users (bot_uuid, user_id) VALUES ($1, $2)")
            .bind(bot)
            .bind(id)
            .execute(pool)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO subscriptions (user_id, rw_username, sub_url, expires_at) \
             VALUES ($1, $2, 'u', now() + make_interval(hours => $3))",
        )
        .bind(id)
        .bind(format!("tg_{tg}"))
        .bind(hours)
        .execute(pool)
        .await
        .unwrap();
    }

    let due = subscriptions::due_reminders(pool).await.unwrap();
    let mut stages: Vec<(i64, i16)> = due.iter().map(|r| (r.tg_id, r.stage)).collect();
    stages.sort();
    assert_eq!(stages, vec![(40, 1), (41, 2)]);

    for r in &due {
        subscriptions::set_reminder_stage(r.subscription_id, r.stage, pool)
            .await
            .unwrap();
    }
    assert!(subscriptions::due_reminders(pool).await.unwrap().is_empty());
}

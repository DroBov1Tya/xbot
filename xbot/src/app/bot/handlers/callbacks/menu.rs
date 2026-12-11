use std::sync::Arc;

use anyhow::{Error, Result};
use teloxide::{
    prelude::*,
    types::{CallbackQuery, ParseMode},
};
use tracing::{error, info};

use crate::app::bot::handlers::buttons::menu;
use crate::app::bot::runner::{AppState, MyBot};
use crate::app::bot::utils::media;
use crate::app::bot::utils::{register::resolve_callback, text};
use crate::app::database::{bot as db_bot, referrals, subscriptions, user as db_user};
use crate::app::domain::{Lang, Platform};
use crate::app::utils::notify;

// Handlers

pub async fn open(bot: MyBot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    media::send_main_menu(&bot, &state, &ctx.user).await?;
    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn back(bot: MyBot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    media::edit_main_menu(&bot, &state, &ctx.user, ctx.message_id).await?;
    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn account(bot: MyBot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.lang;

    let expires_at = subscriptions::active_until(ctx.user.tg_id, &state.ctx.pool).await?;

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::account(lang, expires_at))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::account_menu(lang))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn create_bot_info(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.lang;

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::create_bot_info(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::create_bot_menu(lang))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn help(bot: MyBot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.lang;
    let config = &state.ctx.config;

    let support_url = url::Url::parse(&config.support_url())?;
    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::help(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::help_platforms(
            lang,
            support_url,
            config.tos_url.clone(),
        ))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn help_platform(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
    platform: Platform,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.lang;

    let caption = match platform {
        Platform::Windows => text::help_windows(lang),
        Platform::Mac => text::help_mac(lang),
        Platform::Ios => text::help_ios(lang),
        Platform::Android => text::help_android(lang),
    };

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::help_platform_footer(lang, platform))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn accept_tos(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(mut ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.lang;

    db_user::set_tos_accepted(ctx.user.tg_id, &state.ctx.pool).await?;
    ctx.user.tos_accepted = true;

    let is_owner = state.bot_info.owner_id == Some(ctx.user.user_id);
    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::welcome(lang, state.ctx.config.trial_days))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::main_menu(
            lang,
            ctx.user.trial_used,
            is_owner,
            state.ctx.config.trial_days,
            state.webapp_url(),
        ))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn set_language(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
    lang: Lang,
) -> Result<(), Error> {
    let Some(mut ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };

    db_user::set_language(ctx.user.tg_id, lang, &state.ctx.pool).await?;
    ctx.user.lang = lang;

    media::edit_main_menu(&bot, &state, &ctx.user, ctx.message_id).await?;
    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn delete(bot: MyBot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    bot.delete_message(ctx.user.chat_id, ctx.message_id).await?;
    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn referrals(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.lang;
    let pool = &state.ctx.pool;
    let config = &state.ctx.config;

    let ref_link = format!(
        "https://t.me/{}?start=ref_{}",
        state.bot_info.bot_name, ctx.user.tg_id
    );

    let (stats, user, allow_multibot) = match tokio::try_join!(
        referrals::stats(ctx.user.tg_id, pool),
        db_user::get_by_tg_id(ctx.user.tg_id, pool),
        db_bot::allows_clones(state.bot_info.bot_uuid, pool),
    ) {
        Ok((stats, Some(user), allow)) => (stats, user, allow),
        Ok((_, None, _)) => return Ok(()),
        Err(e) => {
            error!("referrals tg_id={} err={:#}", ctx.user.tg_id, e);
            bot.answer_callback_query(query.id)
                .text(text::generic_error(lang))
                .show_alert(true)
                .await?;
            return Ok(());
        }
    };

    let caption = text::referral_menu(
        lang,
        &text::ReferralMenu {
            ref_count: stats.ref_count,
            bonus_days_earned: stats.bonus_days,
            ref_link: &ref_link,
            balance: user.balance_usd,
            bonus_days: config.referral_bonus_days,
            referral_pct: config.referral_pct,
            support_username: &config.support_username,
        },
    );

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::referral_menu(lang, &ref_link, allow_multibot))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

/// Payouts are manual: the request goes to the admins with everything they need.
pub async fn withdraw(bot: MyBot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.lang;
    let tg_id = ctx.user.tg_id;

    let Some(user) = db_user::get_by_tg_id(tg_id, &state.ctx.pool).await? else {
        return Ok(());
    };

    let reply = if user.balance_usd <= rust_decimal::Decimal::ZERO {
        text::withdraw_empty(lang)
    } else if state.withdraw_cooldown.contains_key(&tg_id) {
        text::withdraw_already_requested(lang)
    } else {
        state.withdraw_cooldown.insert(tg_id, ()).await;
        let username = query
            .from
            .username
            .as_deref()
            .map(|u| format!("@{u}"))
            .unwrap_or_else(|| "—".into());
        notify::notify_admins(
            &state.ctx,
            &format!(
                "💸 Заявка на вывод\n\nПользователь: {} (tg_id {})\nБаланс: ${:.2}\nБот: @{}",
                username, tg_id, user.balance_usd, state.bot_info.bot_name
            ),
        )
        .await;
        info!(
            "💸 Заявка на вывод tg_id={} баланс={}",
            tg_id, user.balance_usd
        );
        text::withdraw_requested(lang, &state.ctx.config.support_username)
    };

    bot.answer_callback_query(query.id)
        .text(reply)
        .show_alert(true)
        .await?;
    Ok(())
}

use teloxide::{prelude::*, types::CallbackQuery};
use tracing::{info};

pub async fn handle_callback_query(bot: Bot, query: CallbackQuery) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    info!("🛠 Обработка callback'а: {:?}", query);

    if let Some(message) = query.message {
        bot.send_message(message.chat().id, "🔘 Кнопка нажата!").await?;
    } else {
        info!("⚠️ Нет сообщения в callback-запросе");
    }

    Ok(())
}

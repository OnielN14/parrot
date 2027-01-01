use serenity::{all::CommandInteraction, client::Context};

use crate::{
    errors::ParrotError,
    guild::settings::{GuildSettings, GuildSettingsMap, guild_save_lock},
    messaging::message::ParrotMessage,
    utils::create_response,
};

pub async fn repeat_queue(
    ctx: &Context,
    interaction: &mut CommandInteraction,
) -> Result<(), ParrotError> {
    let guild_id = interaction.guild_id.unwrap();
    let save_lock = guild_save_lock(ctx, guild_id).await;
    let _save_lock = save_lock.lock().await;

    let (is_queue_loop, settings_snapshot) = {
        let mut data = ctx.data.write().await;
        let settings = data.get_mut::<GuildSettingsMap>().unwrap();

        let guild_setting = settings
            .entry(guild_id)
            .or_insert_with(|| GuildSettings::new(guild_id));
        guild_setting.toggle_queue_loop();

        (guild_setting.queue_loop, guild_setting.clone())
    };

    settings_snapshot.save().await?;
    drop(_save_lock);

    let response = if is_queue_loop {
        ParrotMessage::LoopEnable
    } else {
        ParrotMessage::LoopDisable
    };

    create_response(&ctx.http, interaction, response).await
}

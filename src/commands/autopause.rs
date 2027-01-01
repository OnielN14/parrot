use crate::{
    errors::ParrotError,
    guild::settings::{GuildSettings, GuildSettingsMap, guild_save_lock},
    messaging::message::ParrotMessage,
    utils::create_response,
};
use serenity::{all::CommandInteraction, client::Context};

pub async fn autopause(
    ctx: &Context,
    interaction: &mut CommandInteraction,
) -> Result<(), ParrotError> {
    let guild_id = interaction.guild_id.unwrap();
    let save_lock = guild_save_lock(ctx, guild_id).await;
    let _save_lock = save_lock.lock().await;

    let (is_autopause_enabled, settings_snapshot) = {
        let mut data = ctx.data.write().await;
        let settings = data.get_mut::<GuildSettingsMap>().unwrap();

        let guild_settings = settings
            .entry(guild_id)
            .or_insert_with(|| GuildSettings::new(guild_id));
        guild_settings.toggle_autopause();

        (guild_settings.autopause, guild_settings.clone())
    };

    settings_snapshot.save().await?;
    drop(_save_lock);

    let response = if is_autopause_enabled {
        ParrotMessage::AutopauseOn
    } else {
        ParrotMessage::AutopauseOff
    };

    create_response(&ctx.http, interaction, response).await
}

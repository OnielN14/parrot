use crate::{
    commands::skip::{create_skip_response, force_skip_top_track},
    connection::get_voice_channel_for_user,
    errors::{ParrotError, verify},
    guild::cache::GuildCacheMap,
    messaging::message::ParrotMessage,
    utils::create_response,
};
use serenity::{
    all::{CommandInteraction, GuildId},
    client::Context,
    prelude::{Mentionable, RwLock, TypeMap},
};
use std::{collections::HashSet, sync::Arc};

pub async fn voteskip(
    ctx: &Context,
    interaction: &mut CommandInteraction,
) -> Result<(), ParrotError> {
    let guild_id = interaction.guild_id.unwrap();
    let bot_channel_id = get_voice_channel_for_user(
        &ctx.cache.guild(guild_id).unwrap(),
        &ctx.cache.current_user().id,
    )
    .unwrap();
    let manager = songbird::get(ctx).await.unwrap();
    let call = manager.get(guild_id).unwrap();

    {
        let handler = call.lock().await;
        let queue = handler.queue();

        verify(!queue.is_empty(), ParrotError::NothingPlaying)?;
    }

    let vote_count = {
        let mut data = ctx.data.write().await;
        let cache_map = data.get_mut::<GuildCacheMap>().unwrap();

        let cache = cache_map.entry(guild_id).or_default();
        cache.current_skip_votes.insert(interaction.user.id);

        cache.current_skip_votes.len()
    };

    let guild_users = ctx.cache.guild(guild_id).unwrap().voice_states.clone();
    let channel_guild_users = guild_users
        .into_values()
        .filter(|v| v.channel_id.unwrap() == bot_channel_id);
    let skip_threshold = channel_guild_users.count() / 2;

    if vote_count >= skip_threshold {
        let current_track = {
            let handler = call.lock().await;
            let queue = handler.queue();
            force_skip_top_track(queue)?;

            queue.current()
        };
        create_skip_response(ctx, interaction, current_track, 1).await
    } else {
        create_response(
            &ctx.http,
            interaction,
            ParrotMessage::VoteSkip {
                mention: interaction.user.id.mention(),
                missing: skip_threshold - vote_count,
            },
        )
        .await
    }
}

pub async fn forget_skip_votes(data: &Arc<RwLock<TypeMap>>, guild_id: GuildId) -> Option<()> {
    let mut data = data.write().await;

    let cache_map = data.get_mut::<GuildCacheMap>()?;
    let cache = cache_map.get_mut(&guild_id)?;
    cache.current_skip_votes = HashSet::new();

    Some(())
}

use crate::{
    errors::{ParrotError, verify},
    messaging::message::ParrotMessage,
    utils::{create_response, get_track_metadata},
};
use serenity::{all::CommandInteraction, client::Context};
use songbird::tracks::{TrackHandle, TrackQueue};
use std::cmp::min;

pub async fn skip(ctx: &Context, interaction: &mut CommandInteraction) -> Result<(), ParrotError> {
    let guild_id = interaction.guild_id.unwrap();
    let manager = songbird::get(ctx).await.unwrap();
    let call = manager.get(guild_id).unwrap();

    let args = interaction.data.options.clone();
    let to_skip = match args.first() {
        Some(arg) => arg.value.as_i64().unwrap() as usize,
        None => 1,
    };

    let (current_track, tracks_to_skip) = {
        let handler = call.lock().await;
        let queue = handler.queue();

        verify(!queue.is_empty(), ParrotError::NothingPlaying)?;

        let tracks_to_skip = min(to_skip, queue.len());

        queue.modify_queue(|v| {
            v.drain(1..tracks_to_skip);
        });

        force_skip_top_track(queue)?;

        (queue.current(), tracks_to_skip)
    };
    create_skip_response(ctx, interaction, current_track, tracks_to_skip).await
}

pub async fn create_skip_response(
    ctx: &Context,
    interaction: &mut CommandInteraction,
    current_track: Option<TrackHandle>,
    tracks_to_skip: usize,
) -> Result<(), ParrotError> {
    match current_track {
        Some(track) => {
            let metadata = get_track_metadata(&track);

            create_response(
                &ctx.http,
                interaction,
                ParrotMessage::SkipTo {
                    title: metadata.title.unwrap(),
                    url: metadata.source_url.unwrap(),
                },
            )
            .await
        }
        None => {
            if tracks_to_skip > 1 {
                create_response(&ctx.http, interaction, ParrotMessage::SkipAll).await
            } else {
                create_response(&ctx.http, interaction, ParrotMessage::Skip).await
            }
        }
    }
}

// this is an odd sequence of commands to ensure the queue is properly updated
// apparently, skipping/stopping a track takes a while to remove it from the queue
// also, manually removing tracks doesn't trigger the next track to play
// so first, stop the top song, manually remove it and then resume playback
pub fn force_skip_top_track(queue: &TrackQueue) -> Result<Vec<TrackHandle>, ParrotError> {
    queue
        .current()
        .ok_or(ParrotError::NothingPlaying)?
        .stop()
        .ok();
    let _ = queue.dequeue(0);
    queue.resume().ok();

    Ok(queue.current_queue())
}

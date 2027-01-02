use serenity::{
    Error,
    all::{
        CommandInteraction, CreateEmbedAuthor, CreateEmbedFooter, CreateInteractionResponse,
        CreateInteractionResponseMessage, EditInteractionResponse,
    },
    builder::CreateEmbed,
    http::{Http, HttpError},
    model::channel::Message,
};
use songbird::{input::AuxMetadata, tracks::TrackHandle};
use std::{sync::Arc, time::Duration};
use url::Url;

use crate::{errors::ParrotError, messaging::message::ParrotMessage};

pub async fn create_response(
    http: &Arc<Http>,
    interaction: &mut CommandInteraction,
    message: ParrotMessage,
) -> Result<(), ParrotError> {
    let embed = CreateEmbed::default().description(format!("{message}"));
    create_embed_response(http, interaction, embed).await
}

pub async fn create_response_text(
    http: &Arc<Http>,
    interaction: &mut CommandInteraction,
    content: &str,
) -> Result<(), ParrotError> {
    let embed = CreateEmbed::default().description(content);
    create_embed_response(http, interaction, embed).await
}

pub async fn edit_response(
    http: &Arc<Http>,
    interaction: &mut CommandInteraction,
    message: ParrotMessage,
) -> Result<Message, ParrotError> {
    let embed = CreateEmbed::default().description(format!("{message}"));
    edit_embed_response(http, interaction, embed).await
}

pub async fn edit_response_text(
    http: &Arc<Http>,
    interaction: &mut CommandInteraction,
    content: &str,
) -> Result<Message, ParrotError> {
    let embed = CreateEmbed::default().description(content);
    edit_embed_response(http, interaction, embed).await
}

pub async fn create_embed_response(
    http: &Arc<Http>,
    interaction: &mut CommandInteraction,
    embed: CreateEmbed,
) -> Result<(), ParrotError> {
    match interaction
        .create_response(
            &http,
            CreateInteractionResponse::Message(
                CreateInteractionResponseMessage::new().add_embed(embed.clone()),
            ),
        )
        .await
        .map_err(Into::into)
    {
        Ok(val) => Ok(val),
        Err(err) => match err {
            ParrotError::Serenity(ref serenity_error) => match **serenity_error {
                Error::Http(HttpError::UnsuccessfulRequest(ref req)) => match req.error.code {
                    40060 => edit_embed_response(http, interaction, embed)
                        .await
                        .map(|_| ()),
                    _ => Err(err),
                },
                _ => Err(err),
            },
            _ => Err(err),
        },
    }
}

pub async fn edit_embed_response(
    http: &Arc<Http>,
    interaction: &mut CommandInteraction,
    embed: CreateEmbed,
) -> Result<Message, ParrotError> {
    interaction
        .edit_response(&http, EditInteractionResponse::new().add_embed(embed))
        .await
        .map_err(Into::into)
}

pub fn get_track_metadata(track: &TrackHandle) -> AuxMetadata {
    track.data::<AuxMetadata>().as_ref().clone()
}

pub async fn create_now_playing_embed(track: &TrackHandle) -> Result<CreateEmbed, ParrotError> {
    let mut embed = CreateEmbed::default();
    let metadata = get_track_metadata(track);

    embed = embed
        .author(CreateEmbedAuthor::new(format!(
            "{}",
            ParrotMessage::NowPlaying
        )))
        .title(
            metadata
                .title
                .unwrap_or("Track doesn't have title".to_owned()),
        )
        .url(metadata.source_url.clone().unwrap());

    let position = get_human_readable_timestamp(Some(track.get_info().await.unwrap().position));
    let duration = get_human_readable_timestamp(metadata.duration);

    embed = embed.field("Progress", format!(">>> {} / {}", position, duration), true);

    embed = match metadata.channel {
        Some(channel) => embed.field("Channel", format!(">>> {}", channel), true),
        None => embed.field("Channel", ">>> N/A", true),
    };

    embed = embed.thumbnail(metadata.thumbnail.unwrap());

    let source_url = metadata.source_url.unwrap();

    let (footer_text, footer_icon_url) = get_footer_info(&source_url);

    Ok(embed.footer(CreateEmbedFooter::new(footer_text).icon_url(footer_icon_url)))
}

pub fn create_track_error_embed(
    track: &TrackHandle,
    reason: Option<String>,
) -> Result<CreateEmbed, ParrotError> {
    let metadata = get_track_metadata(track);

    let title = metadata
        .title
        .clone()
        .unwrap_or_else(|| "Unknown Track".into());

    let mut embed = CreateEmbed::new()
        .author(CreateEmbedAuthor::new(format!(
            "{}",
            ParrotMessage::PlaybackFailed
        )))
        .title(title)
        .description("Skipped. Unable to play this track");

    if let Some(reason) = reason {
        embed = embed.footer(CreateEmbedFooter::new(reason));
    }

    if let Some(url) = metadata.source_url {
        embed = embed.url(url);
    }

    if let Some(thumbnail) = metadata.thumbnail {
        embed = embed.thumbnail(thumbnail);
    }

    Ok(embed)
}

pub fn get_footer_info(url: &str) -> (String, String) {
    let url_data = Url::parse(url).unwrap();
    let domain = url_data.host_str().unwrap();

    // remove www prefix because it looks ugly
    let domain = domain.replace("www.", "");

    (
        format!("Streaming via {}", domain),
        format!("https://www.google.com/s2/favicons?domain={}", domain),
    )
}

pub fn get_human_readable_timestamp(duration: Option<Duration>) -> String {
    match duration {
        Some(duration) if duration == Duration::MAX => "∞".to_string(),
        Some(duration) => {
            let seconds = duration.as_secs() % 60;
            let minutes = (duration.as_secs() / 60) % 60;
            let hours = duration.as_secs() / 3600;

            if hours < 1 {
                format!("{:02}:{:02}", minutes, seconds)
            } else {
                format!("{}:{:02}:{:02}", hours, minutes, seconds)
            }
        }
        None => "∞".to_string(),
    }
}

pub fn compare_domains(domain: &str, subdomain: &str) -> bool {
    subdomain == domain || subdomain.ends_with(domain)
}

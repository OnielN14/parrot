use lazy_static::lazy_static;
use serde::{Deserialize, Serialize};
use serenity::{all::Context, model::id::GuildId, prelude::TypeMapKey};
use std::{
    collections::{HashMap, HashSet},
    env,
    fs::{OpenOptions, create_dir_all},
    io::{BufReader, BufWriter, Write},
    sync::Arc,
};
use tokio::sync::Mutex;

use crate::errors::ParrotError;

const DEFAULT_SETTINGS_PATH: &str = "data/settings";
const DEFAULT_ALLOWED_DOMAINS: [&str; 1] = ["youtube.com"];

lazy_static! {
    static ref SETTINGS_PATH: String =
        env::var("SETTINGS_PATH").unwrap_or(DEFAULT_SETTINGS_PATH.to_string());
}

#[derive(Deserialize, Serialize, Clone)]
pub struct GuildSettings {
    pub guild_id: GuildId,
    pub autopause: bool,
    pub allowed_domains: HashSet<String>,
    pub banned_domains: HashSet<String>,
    pub queue_loop: bool,
}

impl GuildSettings {
    pub fn new(guild_id: GuildId) -> GuildSettings {
        let allowed_domains: HashSet<String> = DEFAULT_ALLOWED_DOMAINS
            .iter()
            .map(|d| d.to_string())
            .collect();

        GuildSettings {
            guild_id,
            autopause: false,
            queue_loop: false,
            allowed_domains,
            banned_domains: HashSet::new(),
        }
    }

    pub fn get_config_path(&self) -> String {
        format!("{}/{}.json", SETTINGS_PATH.as_str(), self.guild_id)
    }

    pub async fn load(&mut self) -> Result<(), ParrotError> {
        let path = self.get_config_path();

        let data = tokio::task::spawn_blocking(move || {
            let file = match OpenOptions::new().read(true).open(path) {
                Ok(file) => file,
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
                Err(err) => return Err(err.into()),
            };

            let reader = BufReader::new(file);
            let data = serde_json::from_reader::<_, GuildSettings>(reader)?;
            Ok::<Option<GuildSettings>, ParrotError>(Some(data))
        })
        .await
        .map_err(|err| ParrotError::IO(err.into()))??;

        if let Some(data) = data {
            *self = data;
        }
        Ok(())
    }

    pub async fn save(&self) -> Result<(), ParrotError> {
        let settings = self.clone();
        let path = self.get_config_path();

        tokio::task::spawn_blocking(move || {
            create_dir_all(SETTINGS_PATH.as_str())?;

            let file = OpenOptions::new()
                .write(true)
                .truncate(true)
                .create(true)
                .open(path)?;

            let mut writer = BufWriter::new(file);
            serde_json::to_writer(&mut writer, &settings)?;
            writer.flush()?;

            Ok::<_, ParrotError>(())
        })
        .await
        .map_err(|err| ParrotError::IO(err.into()))??;
        Ok(())
    }

    pub fn toggle_autopause(&mut self) {
        self.autopause = !self.autopause;
    }

    pub fn toggle_queue_loop(&mut self) {
        self.queue_loop = !self.queue_loop;
    }

    pub fn set_allowed_domains(&mut self, allowed_str: &str) {
        let allowed = allowed_str
            .split(';')
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect();

        self.allowed_domains = allowed;
    }

    pub fn set_banned_domains(&mut self, banned_str: &str) {
        let banned = banned_str
            .split(';')
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect();

        self.banned_domains = banned;
    }

    pub fn update_domains(&mut self) {
        if !self.allowed_domains.is_empty() && !self.banned_domains.is_empty() {
            self.banned_domains.clear();
        }

        if self.allowed_domains.is_empty() && self.banned_domains.is_empty() {
            self.allowed_domains.insert(String::from("youtube.com"));
            self.banned_domains.clear();
        }
    }
}

pub struct GuildSettingsMap;

impl TypeMapKey for GuildSettingsMap {
    type Value = HashMap<GuildId, GuildSettings>;
}

pub struct GuildSaveLocksMap;

impl TypeMapKey for GuildSaveLocksMap {
    type Value = HashMap<GuildId, Arc<Mutex<()>>>;
}

pub async fn guild_save_lock(ctx: &Context, guild_id: GuildId) -> Arc<Mutex<()>> {
    {
        let data = ctx.data.read().await;
        if let Some(lock) = data
            .get::<GuildSaveLocksMap>()
            .and_then(|locks| locks.get(&guild_id))
            .cloned()
        {
            return lock;
        }
    }

    let mut data = ctx.data.write().await;
    data.get_mut::<GuildSaveLocksMap>()
        .unwrap()
        .entry(guild_id)
        .or_insert_with(|| Arc::new(Mutex::new(())))
        .clone()
}

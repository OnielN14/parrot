use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, atomic::AtomicUsize},
};

use serenity::{
    model::{
        channel::Message,
        id::{GuildId, UserId},
    },
    prelude::TypeMapKey,
};

type QueueMessage = (Message, Arc<AtomicUsize>);

#[derive(Default)]
pub struct GuildCache {
    pub queue_messages: Vec<QueueMessage>,
    pub current_skip_votes: HashSet<UserId>,
}

pub struct GuildCacheMap;

impl TypeMapKey for GuildCacheMap {
    type Value = HashMap<GuildId, GuildCache>;
}

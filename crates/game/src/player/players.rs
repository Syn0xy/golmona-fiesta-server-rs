use crate::player::{Player, PlayerId};

pub type Players = id_pooler::Registry<PlayerId, Player>;

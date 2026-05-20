//! Module to represent a player
use crate::space::SpaceId;

pub struct Player {
    name: String,                // The player's name
    crnt_space: Option<SpaceId>, // The player's current space
}

impl Player {
    // Build a new Player object
    pub fn new(name: String) -> Self {
        Self {
            name,
            crnt_space: None,
        }
    }
}

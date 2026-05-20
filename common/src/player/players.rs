//! Module to represent the game's players
use std::collections::HashMap;

use crate::player::{Player, PlayerId};

pub struct Players {
    inner: HashMap<PlayerId, Player>, // The Map that associate an id to a player
}

impl Players {
    // Add a new player with the given name to the map
    pub fn add(&mut self, id: PlayerId, name: String) {
        self.inner.insert(id, Player::new(name));
    }

    // Get a player with a given player's id
    pub fn get(&self, player_id: &PlayerId) -> Option<&Player> {
        self.inner.get(player_id)
    }

    // Get a player with a given player's id (mutable object)
    pub fn get_mut(&mut self, player_id: &PlayerId) -> Option<&mut Player> {
        self.inner.get_mut(player_id)
    }

    // Remove a player with a given player's id
    pub fn remove(&mut self, player_id: &PlayerId) -> Option<Player> {
        self.inner.remove(player_id)
    }
}

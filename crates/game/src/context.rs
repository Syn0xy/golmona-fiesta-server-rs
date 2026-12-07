use crate::{
    player::{PlayerId, Players},
    space::{SpaceId, Spaces},
};

#[derive(Default)]
pub struct GolmonaFiestaContext {
    _players: Players,
    _spaces: Spaces,
    _player_spaces: std::collections::HashMap<PlayerId, SpaceId>,
    _players_space: std::collections::HashMap<SpaceId, Vec<PlayerId>>,
}

impl GolmonaFiestaContext {
    pub fn new() -> Self {
        Self {
            _players: Players::new(),
            _spaces: Spaces::new(),

            _player_spaces: std::collections::HashMap::new(),
            _players_space: std::collections::HashMap::new(),
        }
    }
}

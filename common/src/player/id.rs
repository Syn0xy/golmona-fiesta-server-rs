//! Module ro represents a player's id
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlayerId(u8);

impl PlayerId {
    // Get the object's id
    pub fn get(self) -> u8 {
        self.0
    }

    // Get the id that follow the object's id
    // It will return None if the object's id has raise the u8 limit
    pub fn next(self) -> Option<Self> {
        self.0.checked_add(1).map(Self)
    }
}

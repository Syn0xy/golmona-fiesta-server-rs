//! Module to represents a player's id
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlayerId(u8);

impl PlayerId {
    // Get the object's id
    pub fn get(self) -> u8 {
        self.0
    }
}

impl<I: Into<u8>> From<I> for PlayerId {
    fn from(id: I) -> Self {
        Self(id.into())
    }
}

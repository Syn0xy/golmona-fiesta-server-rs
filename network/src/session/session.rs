use std::time::Instant;

use crate::session::SessionId;

pub struct Session {
    pub(super) id: SessionId,
    pub(super) last_seen: Instant,
}

impl Session {
    pub fn new(id: SessionId, last_seen: Instant) -> Self {
        Self { id, last_seen }
    }

    pub fn id(&self) -> SessionId {
        self.id
    }

    pub fn set_last_seen(&mut self, last_seen: Instant) {
        self.last_seen = last_seen;
    }
}

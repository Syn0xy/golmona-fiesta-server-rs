use std::{
    collections::HashMap,
    net::SocketAddr,
    time::{Duration, Instant},
};

use crate::session::{Session, SessionId};

pub struct Sessions {
    capacity: usize,
    by_addr: HashMap<SocketAddr, Session>,
    by_id: HashMap<SessionId, SocketAddr>,
    next: Option<SessionId>,
    free: Vec<SessionId>,
}

impl Sessions {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            by_addr: Default::default(),
            by_id: Default::default(),
            next: Some(Default::default()),
            free: Default::default(),
        }
    }

    fn next_id(&mut self) -> Option<SessionId> {
        if let Some(id) = self.free.pop() {
            return Some(id);
        }

        let id = self.next?;
        self.next = id.next();
        Some(id)
    }

    pub fn get(&self, addr: &SocketAddr) -> Option<&Session> {
        self.by_addr.get(addr)
    }

    pub fn get_mut(&mut self, addr: &SocketAddr) -> Option<&mut Session> {
        self.by_addr.get_mut(addr)
    }

    pub fn peer_of(&self, id: SessionId) -> Option<SocketAddr> {
        self.by_id.get(&id).copied()
    }

    pub fn iter(&self) -> impl Iterator<Item = (SessionId, SocketAddr)> {
        self.by_id.iter().map(|(id, addr)| (*id, *addr))
    }

    pub fn get_or_insert(&mut self, addr: SocketAddr) -> Option<SessionId> {
        if let Some(session) = self.by_addr.get(&addr) {
            return Some(session.id);
        }

        if self.by_addr.len() >= self.capacity {
            return None;
        }

        let id = self.next_id()?;
        self.by_addr.insert(addr, Session::new(id, Instant::now()));
        self.by_id.insert(id, addr);
        Some(id)
    }

    pub fn remove(&mut self, addr: SocketAddr) -> Option<SessionId> {
        let session = self.by_addr.remove(&addr)?;
        self.by_id.remove(&session.id)?;
        self.free.insert(0, session.id);
        Some(session.id)
    }

    pub fn remove_inactive_sessions(&mut self, timeout: Duration) -> Vec<SessionId> {
        let now = Instant::now();

        self.by_addr
            .iter()
            .filter(|(_, session)| (now - session.last_seen) >= timeout)
            .map(|(_, session)| session.id)
            .collect()
    }
}

use id_pooler::BitIdPooler;

use crate::{
    event::Scope,
    peer::{Peer, PeerId},
};

#[derive(Debug)]
pub enum RegistryError {
    NoIdAvailable,
}

pub struct PeerRegistry {
    ids: BitIdPooler<PeerId>,
    by_id: std::collections::HashMap<PeerId, core::net::SocketAddr>,
    by_addr: std::collections::HashMap<core::net::SocketAddr, (PeerId, Peer)>,
}

impl PeerRegistry {
    pub fn new() -> Self {
        Self {
            ids: BitIdPooler::new(),
            by_id: std::collections::HashMap::new(),
            by_addr: std::collections::HashMap::new(),
        }
    }

    pub fn peers<'a>(&'a self, scope: Scope) -> Box<dyn Iterator<Item = &'a Peer> + 'a> {
        match scope {
            Scope::All => Box::new(self.by_addr.values().map(|(_, peer)| peer)),
            Scope::Only(peer_id) => Box::new(
                self.by_id
                    .get(&peer_id)
                    .and_then(|addr| self.by_addr.get(addr))
                    .map(|(_, peer)| peer)
                    .into_iter(),
            ),
            Scope::Except(peer_id) => Box::new(
                self.by_addr
                    .values()
                    .filter(move |(id, _)| *id != peer_id)
                    .map(|(_, peer)| peer),
            ),
        }
    }

    pub fn get_peer_mut(&mut self, id: &PeerId) -> Option<&mut Peer> {
        let addr = self.by_id.get(id)?;
        let (_, peer) = self.by_addr.get_mut(addr)?;
        Some(peer)
    }

    pub fn insert_peer(
        &mut self,
        addr: core::net::SocketAddr,
        peer: Peer,
    ) -> Result<PeerId, RegistryError> {
        if let Some((id, _)) = self.by_addr.get(&addr) {
            return Ok(*id);
        }

        let id = self.ids.acquire().ok_or(RegistryError::NoIdAvailable)?;
        self.by_id.insert(id, addr);
        self.by_addr.insert(addr, (id, peer));
        Ok(id)
    }

    pub fn remove_peer(&mut self, id: PeerId) -> Option<Peer> {
        let addr = self.by_id.remove(&id)?;
        let (id, peer) = self.by_addr.remove(&addr)?;

        self.ids.release(id);
        Some(peer)
    }
}

impl Default for PeerRegistry {
    fn default() -> Self {
        Self::new()
    }
}

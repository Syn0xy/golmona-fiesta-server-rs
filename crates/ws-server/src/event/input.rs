use crate::peer::PeerId;

pub trait InboundEvent: serde::de::DeserializeOwned + Send + Sync {}

impl<T: serde::de::DeserializeOwned + Send + Sync> InboundEvent for T {}

#[derive(Debug)]
pub enum Inbound<T: InboundEvent> {
    Connected { peer_id: PeerId },
    Disconnected { peer_id: PeerId },
    Data { peer_id: PeerId, event: T },
}

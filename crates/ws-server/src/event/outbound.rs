use crate::{event::Scope, peer::PeerId};

pub trait OutboundEvent: serde::Serialize {}

impl<T: serde::Serialize> OutboundEvent for T {}

pub struct Outbound<T: OutboundEvent> {
    pub(crate) to: Scope,
    pub(crate) event: T,
}

pub trait IntoOutbound<T: OutboundEvent> {
    fn to_all(self) -> Outbound<T>;
    fn only(self, peer_id: PeerId) -> Outbound<T>;
    fn except(self, peer_id: PeerId) -> Outbound<T>;
}

trait IntoOutboundExt<T: OutboundEvent> {
    fn into_outbound(self, to: Scope) -> Outbound<T>;
}

impl<T: OutboundEvent> IntoOutbound<T> for T {
    fn to_all(self) -> Outbound<T> {
        self.into_outbound(Scope::All)
    }

    fn only(self, peer_id: PeerId) -> Outbound<T> {
        self.into_outbound(Scope::Only(peer_id))
    }

    fn except(self, peer_id: PeerId) -> Outbound<T> {
        self.into_outbound(Scope::Except(peer_id))
    }
}

impl<T: OutboundEvent> IntoOutboundExt<T> for T {
    fn into_outbound(self, to: Scope) -> Outbound<T> {
        Outbound { to, event: self }
    }
}

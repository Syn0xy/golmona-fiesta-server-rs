use ws_server::{WsServer, event::InboundEvent};

use crate::{RoomContext, RoomState};

pub struct Room<E: InboundEvent, C: RoomContext<E>> {
    context: C,
    server: WsServer<E>,
    _state: RoomState,
}

impl<E: InboundEvent + 'static, C: RoomContext<E>> Room<E, C> {
    pub fn new(context: C, server: WsServer<E>) -> Self {
        Self {
            context,
            server,
            _state: RoomState::Waiting,
        }
    }

    pub fn stop(&self) {
        self.server.stop();
    }
}

impl<E: InboundEvent + 'static, C: RoomContext<E> + Default> Room<E, C> {
    pub fn default_context(server: WsServer<E>) -> Self {
        Self::new(C::default(), server)
    }
}

impl<E: InboundEvent, C: RoomContext<E>> RoomContext<E> for Room<E, C> {
    fn on_event(&mut self, event: &E) {
        self.context.on_event(event);
    }
}

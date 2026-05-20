use crate::session::SessionId;

pub enum NetworkEvent {
    Connected { id: SessionId, name: String },
    Disconnected { id: SessionId },
    Data { id: SessionId, payload: Vec<u8> },
}

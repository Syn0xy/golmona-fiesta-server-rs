type WsMessage = tokio_tungstenite::tungstenite::Message;

pub struct Peer {
    pub events_tx: tokio::sync::mpsc::UnboundedSender<WsMessage>,
}

impl Peer {
    pub fn send(&self, msg: WsMessage) -> bool {
        self.events_tx.send(msg).is_ok()
    }
}

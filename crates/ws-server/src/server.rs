use futures_util::{SinkExt, StreamExt};

use crate::{
    event::{Inbound, InboundEvent, Outbound, OutboundEvent},
    peer::{Peer, PeerRegistryHandle},
};

type WsMessage = tokio_tungstenite::tungstenite::Message;

pub struct WsServer<EI: InboundEvent> {
    local_addr: std::net::SocketAddr,
    peers: PeerRegistryHandle,
    events_rx: tokio::sync::mpsc::UnboundedReceiver<Inbound<EI>>,
    shutdown: tokio_util::sync::CancellationToken,
}

impl<EI: InboundEvent + 'static> WsServer<EI> {
    pub async fn bind(addr: impl tokio::net::ToSocketAddrs) -> std::io::Result<Self> {
        let listener = tokio::net::TcpListener::bind(addr).await?;
        let local_addr = listener.local_addr()?;
        let peers = PeerRegistryHandle::new();

        let (events_tx, events_rx) = tokio::sync::mpsc::unbounded_channel();
        let shutdown = tokio_util::sync::CancellationToken::new();

        tokio::spawn(run(listener, peers.clone(), events_tx, shutdown.clone()));

        Ok(WsServer {
            local_addr,
            peers,
            events_rx,
            shutdown,
        })
    }

    pub async fn bind_ephemeral(ip: impl Into<std::net::IpAddr>) -> std::io::Result<Self> {
        Self::bind((ip.into(), 0)).await
    }

    pub fn local_addr(&self) -> std::net::SocketAddr {
        self.local_addr
    }

    pub fn stop(&self) {
        self.shutdown.cancel();
    }

    pub async fn recv(&mut self) -> Option<Inbound<EI>> {
        self.events_rx.recv().await
    }

    pub async fn send<T: OutboundEvent>(&self, outbound: Outbound<T>) -> bool {
        let json = serde_json::to_string(&outbound.event)
            .expect("outbound event should serialize to JSON");
        let msg = WsMessage::text(json);

        self.peers
            .lock()
            .await
            .peers(outbound.to)
            .fold(false, |acc, peer| peer.send(msg.clone()) | acc)
    }
}

impl<EI: InboundEvent> Drop for WsServer<EI> {
    fn drop(&mut self) {
        self.shutdown.cancel();
    }
}

async fn run<EI: InboundEvent + 'static>(
    listener: tokio::net::TcpListener,
    peers: PeerRegistryHandle,
    events_tx: tokio::sync::mpsc::UnboundedSender<Inbound<EI>>,
    shutdown: tokio_util::sync::CancellationToken,
) {
    while let Some(res) = shutdown.run_until_cancelled(listener.accept()).await {
        match res {
            Ok((stream, addr)) => {
                tokio::spawn(serve_connection(
                    stream,
                    addr,
                    peers.clone(),
                    events_tx.clone(),
                    shutdown.child_token(),
                ));
            }
            Err(e) => log::error!("accept failed: {e}"),
        }
    }
}

async fn serve_connection<EI: InboundEvent>(
    stream: tokio::net::TcpStream,
    addr: core::net::SocketAddr,
    peers: PeerRegistryHandle,
    events_tx: tokio::sync::mpsc::UnboundedSender<Inbound<EI>>,
    shutdown: tokio_util::sync::CancellationToken,
) {
    let ws = match tokio_tungstenite::accept_async(stream).await {
        Ok(ws) => ws,
        Err(e) => return log::warn!("handshake failed with {addr}: {e}"),
    };
    let (mut sink, mut source) = ws.split();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let peer = Peer { events_tx: tx };

    let Ok(peer_id) = peers.lock().await.insert_peer(addr, peer) else {
        return log::warn!("no peer id available, rejecting {addr}");
    };

    log::debug!("{addr} connected as {peer_id:?}");

    let _ = events_tx.send(Inbound::Connected { peer_id });

    let shutdown_clone = shutdown.clone();

    tokio::spawn(async move {
        while let Some(Some(msg)) = shutdown_clone.run_until_cancelled(rx.recv()).await {
            if sink.send(msg).await.is_err() {
                break;
            }
        }

        let _ = sink.close().await;
    });

    while let Some(Some(Ok(msg))) = shutdown.run_until_cancelled(source.next()).await {
        let parsed = match &msg {
            WsMessage::Text(bytes) => serde_json::from_str::<EI>(bytes.as_str()),
            WsMessage::Binary(bytes) => serde_json::from_slice::<EI>(bytes),
            WsMessage::Close(_) => break,
            _ => continue,
        };

        match parsed {
            Ok(event) => {
                let _ = events_tx.send(Inbound::Data { peer_id, event });
            }
            Err(e) => log::warn!("invalid message from {addr}: {e}"),
        }
    }

    peers.lock().await.remove_peer(peer_id);
    let _ = events_tx.send(Inbound::Disconnected { peer_id });
}

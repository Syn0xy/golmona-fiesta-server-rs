use std::{net::SocketAddr, time::Instant};

use tokio::{net::UdpSocket, sync::mpsc};

use crate::{
    event::NetworkEvent,
    packet::{self, PacketType},
    session::Sessions,
};

async fn send(socket: &UdpSocket, addr: SocketAddr, kind: PacketType, payload: &[u8]) {
    let packet = packet::encode(kind, payload);
    let _ = socket.send_to(&packet, addr).await;
}

pub async fn on_datagram(
    socket: &UdpSocket,
    sessions: &mut Sessions,
    message: &[u8],
    addr: SocketAddr,
    event_tx: &mpsc::UnboundedSender<NetworkEvent>,
) {
    let (kind, payload) = match packet::decode(message) {
        Ok(packet) => packet,
        Err(e) => {
            eprintln!("{addr}: malformed packet ({e})");
            return;
        }
    };

    match kind {
        PacketType::Hello => on_hello(socket, sessions, addr, &payload, event_tx).await,
        PacketType::Bye => on_bye(sessions, addr, event_tx).await,
        PacketType::Data => on_data(socket, sessions, addr, payload, event_tx).await,
        PacketType::Pong => on_pong(sessions, addr).await,
        PacketType::HelloAck | PacketType::Ping | PacketType::Error => {
            on_unexpected(socket, addr, kind).await;
        }
    }
}

async fn on_hello(
    socket: &UdpSocket,
    sessions: &mut Sessions,
    addr: SocketAddr,
    payload: &[u8],
    event_tx: &mpsc::UnboundedSender<NetworkEvent>,
) {
    let Some(id) = sessions.get_or_insert(addr) else {
        send(socket, addr, PacketType::Error, b"serveur full").await;
        return;
    };

    println!("{addr} -> new session {id}");

    let _ = event_tx.send(NetworkEvent::Connected {
        id,
        name: String::from_utf8_lossy(payload).to_string(),
    });

    send(socket, addr, PacketType::HelloAck, &id.get().to_be_bytes()).await;
}

async fn on_bye(
    sessions: &mut Sessions,
    addr: SocketAddr,
    event_tx: &mpsc::UnboundedSender<NetworkEvent>,
) {
    if let Some(id) = sessions.remove(addr) {
        eprintln!("{addr} session {id} closed");
        let _ = event_tx.send(NetworkEvent::Disconnected { id });
    }
}

async fn on_data(
    socket: &UdpSocket,
    sessions: &mut Sessions,
    addr: SocketAddr,
    payload: Vec<u8>,
    event_tx: &mpsc::UnboundedSender<NetworkEvent>,
) {
    let Some(session) = sessions.get(&addr) else {
        send(socket, addr, PacketType::Error, b"unknow session").await;
        return;
    };

    let _ = event_tx.send(NetworkEvent::Data {
        id: session.id(),
        payload,
    });
}

async fn on_pong(sessions: &mut Sessions, addr: SocketAddr) {
    if let Some(session) = sessions.get_mut(&addr) {
        session.set_last_seen(Instant::now());
    }
}

async fn on_unexpected(socket: &UdpSocket, addr: SocketAddr, kind: PacketType) {
    eprintln!("{addr}: unexpected {kind:?} from client");
    send(socket, addr, PacketType::Error, b"Tu dis de la merde").await;
}

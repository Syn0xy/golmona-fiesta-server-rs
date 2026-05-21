use tokio::net::UdpSocket;

use crate::{
    packet::{self, PacketType},
    session::{SessionId, Sessions},
};

pub enum Command {
    Send {
        to: SessionId,
        payload: Vec<u8>,
    },
    Broadcast {
        skip: Option<SessionId>,
        payload: Vec<u8>,
    },
}

pub async fn on_command(socket: &UdpSocket, sessions: &Sessions, command: Command) {
    match command {
        Command::Send { to, payload } => {
            if let Some(addr) = sessions.addr_of(to) {
                let packet = packet::encode(PacketType::Data, &payload);
                let _ = socket.send_to(&packet, addr);
            }
        }
        Command::Broadcast { skip, payload } => {
            let packet = packet::encode(PacketType::Data, &payload);

            for (id, addr) in sessions.iter() {
                if Some(id) != skip {
                    let _ = socket.send_to(&packet, addr);
                }
            }
        }
    }
}

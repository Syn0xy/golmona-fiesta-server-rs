use tokio::net::UdpSocket;

use crate::session::{SessionId, Sessions};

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
        Command::Send { to, payload } => {}
        Command::Broadcast { skip, payload } => todo!(),
    }
}

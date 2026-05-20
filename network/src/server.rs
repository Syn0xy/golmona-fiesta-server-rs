use std::io;

use tokio::{net::UdpSocket, sync::mpsc};

use crate::{
    ServerConfig,
    command::{self, Command},
    datagram,
    event::NetworkEvent,
    session::Sessions,
};

pub struct ServerHandle {
    pub event_rx: mpsc::UnboundedReceiver<NetworkEvent>,
    pub command_tx: mpsc::UnboundedSender<Command>,
}

pub async fn run(config: ServerConfig) -> io::Result<ServerHandle> {
    let socket = UdpSocket::bind(config.bind_addr).await?;
    let mut sessions = Sessions::new(config.max_sessions);
    let mut buf = Vec::with_capacity(config.buffer_size);

    let (event_tx, event_rx) = mpsc::unbounded_channel::<NetworkEvent>();
    let (command_tx, mut command_rx) = mpsc::unbounded_channel::<Command>();

    tokio::spawn(async move {
        loop {
            let (len, addr) = socket.recv_from(&mut buf).await.unwrap();

            let message = &buf[..len];

            datagram::on_datagram(&socket, &mut sessions, message, addr, &event_tx).await;

            if let Some(cmd) = command_rx.recv().await {
                command::on_command(&socket, &sessions, cmd).await;
            }
        }
    });

    Ok(ServerHandle {
        event_rx,
        command_tx,
    })
}

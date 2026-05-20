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

    println!("bound on {}", config.bind_addr);

    tokio::spawn(async move {
        loop {
            tokio::select! {
                res = socket.recv_from(&mut buf) => match res {
                    Ok((len, addr)) => {
                        datagram::on_datagram(&socket, &mut sessions, &buf[..len], addr, &event_tx).await;
                    }
                    Err(e) => eprintln!("recv_from failed: {e}")
                },

                Some(cmd) = command_rx.recv() => {
                    command::on_command(&socket, &sessions, cmd).await;
                }
            }
        }
    });

    Ok(ServerHandle {
        event_rx,
        command_tx,
    })
}

use std::{io, net::ToSocketAddrs, time::Duration};

use network::ServerConfig;

#[tokio::main]
async fn main() -> io::Result<()> {
    let mut handle = network::start(ServerConfig {
        bind_addr: "127.0.0.1:3000".to_socket_addrs().unwrap().next().unwrap(),
        buffer_size: 1024,
        session_timeout: Duration::from_secs(5),
        max_sessions: 4,
    })
    .await?;

    loop {
        while let Some(event) = handle.event_rx.recv().await {
            println!("received: {:?}", event);
        }
    }
}

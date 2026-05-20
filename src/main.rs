use std::{io, net::ToSocketAddrs, time::Duration};

use network::ServerConfig;

fn get_bind_addr_args(mut args: std::env::Args) -> Option<(String, u16)> {
    let addr = args.nth(1)?;
    let port = args.next()?.parse::<u16>().ok()?;

    Some((addr, port))
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let Some(bind_addr) = get_bind_addr_args(std::env::args()) else {
        eprintln!(
            "Adresse de bind manquante.\n\
            Usage: server <ADRESSE> <PORT>\n\
            Exemple: server 0.0.0.0 3000"
        );
        return Ok(());
    };

    let mut handle = network::start(ServerConfig {
        bind_addr: bind_addr.to_socket_addrs().unwrap().next().unwrap(),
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

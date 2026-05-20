use std::{net::SocketAddr, time::Duration};

pub struct ServerConfig {
    pub bind_addr: SocketAddr,
    pub buffer_size: usize,
    pub session_timeout: Duration,
    pub max_sessions: usize,
}

use game::context::GolmonaFiestaContext;
use id_pooler::AsId;
use rooms::{Room, Rooms};
use ws_server::{
    WsServer,
    event::{Inbound, IntoOutbound},
};

use crate::event::{peer, server};

pub struct App {
    rooms: Rooms<peer::PeerEvent, GolmonaFiestaContext>,
}

impl App {
    pub fn new() -> Self {
        Self {
            rooms: Rooms::new(),
        }
    }

    pub fn setup_log(self, level: log::LevelFilter) -> Self {
        env_logger::builder().filter_level(level).init();
        self
    }
}

impl App {
    pub async fn run(&mut self, bind_addr: impl tokio::net::ToSocketAddrs) -> std::io::Result<()> {
        let mut server = WsServer::bind(bind_addr).await?;
        let rooms = &mut self.rooms;

        log::info!("server listening on {}", server.local_addr());

        loop {
            let Some(inbound) = server.recv().await else {
                log::error!("server event channel closed, shutting down");
                break Ok(());
            };

            log::debug!("{:?}", inbound);

            match inbound {
                Inbound::Connected { peer_id } => {
                    log::info!("{peer_id:?} connected");

                    let player_id = peer_id;
                    let player_name = format!("player({:?})", peer_id.as_raw_id());

                    server
                        .send(
                            server::PlayerEvent::PlayerConnected {
                                player_id,
                                player_name,
                            }
                            .to_all(),
                        )
                        .await;
                }
                Inbound::Disconnected { peer_id } => {
                    log::info!("{peer_id:?} disconnected");

                    server
                        .send(
                            server::PlayerEvent::PlayerDisconnected { player_id: peer_id }.to_all(),
                        )
                        .await;
                }
                Inbound::Data { peer_id, event } => {
                    let _player_id = peer_id;

                    match event {
                        peer::PeerEvent::Room(event) => match event {
                            peer::RoomEvent::CreateRoom => {
                                log::debug!("request create room");

                                let room_server = match WsServer::bind_ephemeral(
                                    server.local_addr().ip(),
                                )
                                .await
                                {
                                    Ok(s) => s,
                                    Err(e) => {
                                        log::error!("failed to bind room server: {e}");
                                        continue;
                                    }
                                };

                                let room_addr = room_server.local_addr();
                                let room = Room::default_context(room_server);
                                let Some(room_id) = rooms.insert(room) else {
                                    log::warn!(
                                        "no room id available, rejecting create from {peer_id:?}"
                                    );
                                    continue;
                                };

                                log::info!(
                                    "room {room_id:?} created on {room_addr} by {peer_id:?}"
                                );

                                server
                                    .send(
                                        server::RoomEvent::RoomCreated { room_id, room_addr }
                                            .to_all(),
                                    )
                                    .await;
                            }
                            peer::RoomEvent::DeleteRoom(room_id) => {
                                if let Some(room) = rooms.remove(room_id) {
                                    log::info!("room {room_id:?} deleted by {peer_id:?}");
                                    room.stop();
                                } else {
                                    log::warn!(
                                        "delete requested for unknown room {room_id:?} by {peer_id:?}"
                                    );
                                }
                            }
                            peer::RoomEvent::JoinRoom(room_id) => {
                                log::warn!("join room not implemented yet ({room_id:?})");
                            }
                        },
                    }
                }
            }
        }
    }
}

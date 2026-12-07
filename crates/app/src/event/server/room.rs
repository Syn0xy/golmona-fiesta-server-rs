use rooms::RoomId;

#[derive(serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomEvent {
    RoomCreated {
        room_id: RoomId,
        room_addr: std::net::SocketAddr,
    },
}

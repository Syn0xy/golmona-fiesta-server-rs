use rooms::RoomId;

#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "snake_case")]
pub enum RoomEvent {
    CreateRoom,
    DeleteRoom(RoomId),
    JoinRoom(RoomId),
}

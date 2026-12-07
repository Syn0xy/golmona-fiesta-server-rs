use rooms::RoomId;

#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "snake_case")]
pub enum EI_RoomEvent {
    CreateRoom,
    DeleteRoom(RoomId),
    JoinRoom(RoomId),
}

mod room;

pub use room::*;

#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "snake_case")]
pub enum PeerEvent {
    Room(room::EI_RoomEvent),
}

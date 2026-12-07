use ws_server::peer::PeerId;

#[derive(serde::Serialize)]
#[serde(tag = "kind", content = "data")]
#[serde(rename_all = "snake_case")]
pub enum EO_PlayerEvent {
    PlayerConnected {
        player_id: PeerId,
        player_name: String,
    },
    PlayerDisconnected {
        player_id: PeerId,
    },
}

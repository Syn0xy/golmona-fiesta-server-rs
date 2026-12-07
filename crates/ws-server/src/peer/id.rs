use id_pooler::{AsId, RawId};

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PeerId(RawId);

impl AsId for PeerId {
    fn as_raw_id(&self) -> RawId {
        self.0
    }

    fn from_raw_id(raw: RawId) -> Self {
        Self(raw)
    }
}

use id_pooler::{AsId, RawId};

#[derive(PartialEq, Eq)]
pub struct SpaceId(RawId);

impl AsId for SpaceId {
    fn as_raw_id(&self) -> RawId {
        self.0
    }

    fn from_raw_id(raw: RawId) -> Self {
        Self(raw)
    }
}

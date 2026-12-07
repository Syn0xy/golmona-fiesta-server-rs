use id_pooler::{AsId, RawId};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlayerId(RawId);

impl AsId for PlayerId {
    fn as_raw_id(&self) -> RawId {
        self.0
    }

    fn from_raw_id(raw: RawId) -> Self {
        Self(raw)
    }
}

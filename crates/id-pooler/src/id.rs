type IdType = u32;

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RawId(IdType);

pub trait AsId: Eq + Sized {
    fn as_raw_id(&self) -> RawId;
    fn from_raw_id(raw: RawId) -> Self;
    fn from_default() -> Self {
        Self::from_raw_id(RawId(IdType::default()))
    }
}

impl RawId {
    pub(crate) fn new(id: IdType) -> Self {
        Self(id)
    }

    pub(crate) fn inner(self) -> IdType {
        self.0
    }

    pub(crate) fn next(&self) -> Option<Self> {
        self.0.checked_add(1).map(Self)
    }
}

impl std::fmt::Debug for RawId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

use crate::space::{Space, SpaceId};

pub type Spaces = id_pooler::Registry<SpaceId, Box<dyn Space>>;

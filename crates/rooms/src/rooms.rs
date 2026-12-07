use crate::{Room, RoomId};

pub type Rooms<E, C> = id_pooler::Registry<RoomId, Room<E, C>>;

use crate::peer::PeerId;

#[derive(Debug)]
pub enum Scope {
    All,
    Only(PeerId),
    Except(PeerId),
}

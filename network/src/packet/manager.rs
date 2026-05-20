use crate::packet::{PacketType, error::DecodeError};

pub(super) type MagicType = u16;

const MAGIC: MagicType = 0xC0DE;
const MAGIC_SIZE: usize = size_of::<MagicType>();
const KIND_SIZE: usize = size_of::<PacketType>();
const HEADER_SIZE: usize = MAGIC_SIZE + KIND_SIZE;

pub fn encode(kind: PacketType, payload: &[u8]) -> Vec<u8> {
    let mut buf = Vec::with_capacity(HEADER_SIZE + payload.len());
    buf.extend_from_slice(&MAGIC.to_le_bytes());
    buf.push(kind as u8);
    buf.extend_from_slice(payload);
    buf
}

pub fn decode(message: &[u8]) -> Result<(PacketType, Vec<u8>), DecodeError> {
    if message.len() < HEADER_SIZE {
        return Err(DecodeError::Short(message.len()));
    }

    let magic = MagicType::from_le_bytes(message[..MAGIC_SIZE].try_into().unwrap());

    if magic != MAGIC {
        return Err(DecodeError::BadMagic(magic));
    }

    let kind = message[MAGIC_SIZE];

    Ok((PacketType::try_from(kind)?, message[HEADER_SIZE..].to_vec()))
}

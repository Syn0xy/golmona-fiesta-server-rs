use num_enum::TryFromPrimitiveError;

use crate::packet::{MagicType, PacketType};

#[derive(thiserror::Error, Debug)]
pub enum DecodeError {
    #[error("datagram too short ({0} bytes)")]
    Short(usize),
    #[error("bad magic 0x{0:04X}")]
    BadMagic(MagicType),
    #[error("unknow kind 0x{0:02X}")]
    UnknowType(u8),
}

impl From<TryFromPrimitiveError<PacketType>> for DecodeError {
    fn from(e: TryFromPrimitiveError<PacketType>) -> Self {
        DecodeError::UnknowType(e.number)
    }
}

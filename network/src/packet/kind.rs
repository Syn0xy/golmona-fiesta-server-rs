#[repr(u8)]
#[derive(Debug, num_enum::TryFromPrimitive)]
pub enum PacketType {
    Hello = 0x01,
    HelloAck = 0x02,
    Bye = 0x03,
    Data = 0x10,
    Ping = 0x20,
    Pong = 0x21,
    Error = 0xFF,
}

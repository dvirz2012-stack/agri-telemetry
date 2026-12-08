#![cfg_attr(not(test), no_std)]

mod crc;
mod decode;
mod encode;

const SYNC_BYTE_0: u8 = 0xAA;
const SYNC_BYTE_1: u8 = 0x55;

const PAYLOAD_LEN: u8 = 10;
pub const FRAME_LEN: usize = 16;

const TYPE_READING: u8 = 0x01;

pub use crc::crc16_ccitt_false;
pub use decode::DecodeError;
pub use decode::Decoder;
pub use decode::decode_frame;
pub use encode::EncodeError;
pub use encode::Reading;
pub use encode::encode_reading;

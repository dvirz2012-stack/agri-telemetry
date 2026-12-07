#![cfg_attr(not(test), no_std)]
extern crate alloc;

mod crc;
mod decode;
mod encode;

const SYNC_BYTE_1: u8 = 0xAA;
const SYNC_BYTE_2: u8 = 0x55;

const PAYLOAD_LEN: u8 = 10;
pub const FRAME_LEN: usize = 16;

const TYPE_READING: u8 = 0x01;

pub use crc::crc16_ccitt_false;
pub use encode::EncodeError;
pub use encode::Reading;
pub use encode::encode_reading;

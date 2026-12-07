use crate::crc::crc16_ccitt_false;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reading {
    pub zone_id: u8,
    pub uptime_ms: u32,
    pub temp_centi_c: i16,
    pub humidity_centi_pct: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    OutputBufferTooSmall,
}

pub fn encode_reading(seq: u8) {}

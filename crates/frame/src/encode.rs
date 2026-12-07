use crate::crc::crc16_ccitt_false;
use crate::{FRAME_LEN, PAYLOAD_LEN, SYNC_BYTE_0, SYNC_BYTE_1, TYPE_READING};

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

/// Writes one frame into buffer[0..16], leaves bytes after 16 untouched,
/// returns Ok(16), or returns OutputBufferTooSmall
/// in case the `buffer` is shorter than `FRAME_LEN`.
pub fn encode_reading(seq: u8, reading: &Reading, buffer: &mut [u8]) -> Result<usize, EncodeError> {
    if buffer.len() < FRAME_LEN {
        return Err(EncodeError::OutputBufferTooSmall);
    }
    buffer[0] = SYNC_BYTE_0;
    buffer[1] = SYNC_BYTE_1;
    buffer[2] = PAYLOAD_LEN;
    buffer[3] = seq;
    buffer[4] = TYPE_READING;
    buffer[5] = reading.zone_id;
    buffer[6..10].copy_from_slice(&reading.uptime_ms.to_le_bytes());
    buffer[10..12].copy_from_slice(&reading.temp_centi_c.to_le_bytes());
    buffer[12..14].copy_from_slice(&reading.humidity_centi_pct.to_le_bytes());
    let crc = crc16_ccitt_false(&buffer[2..14]);
    buffer[14..16].copy_from_slice(&crc.to_le_bytes());
    Ok(FRAME_LEN)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn worked_example() {
        let reading = Reading {
            zone_id: 0,
            uptime_ms: 60_000,
            temp_centi_c: 2715,
            humidity_centi_pct: 6420,
        };

        let mut buf = [0u8; 16];
        let res = encode_reading(7, &reading, &mut buf);

        assert_eq!(res, Ok(16));
        assert_eq!(
            buf,
            [
                0xAA, 0x55, 0x0A, 0x07, 0x01, 0x00, 0x60, 0xEA, 0x00, 0x00, 0x9B, 0x0A, 0x14, 0x19,
                0xB8, 0xEA
            ]
        );
    }

    #[test]
    fn ex1_fridge() {
        let reading = Reading {
            zone_id: 1,
            uptime_ms: 62_000,
            temp_centi_c: 425,
            humidity_centi_pct: 8130,
        };

        let mut buf = [0u8; 16];
        let res = encode_reading(8, &reading, &mut buf);
        assert_eq!(res, Ok(16));
        assert_eq!(
            buf,
            [
                0xAA, 0x55, 0x0A, 0x08, 0x01, 0x01, 0x30, 0xF2, 0x00, 0x00, 0xA9, 0x01, 0xC2, 0x1F,
                0x2D, 0x0B
            ]
        );
    }

    #[test]
    fn negative_temp() {
        let reading = Reading {
            zone_id: 0,
            uptime_ms: 60_000,
            temp_centi_c: -350,
            humidity_centi_pct: 6420,
        };

        let mut buf = [0u8; 16];
        let res = encode_reading(7, &reading, &mut buf);
        assert_eq!(res, Ok(16));
        assert_eq!(buf[10..12], [0xA2, 0xFE]);
    }

    #[test]
    fn buffer_too_small() {
        let reading = Reading {
            zone_id: 0,
            uptime_ms: 60_000,
            temp_centi_c: -350,
            humidity_centi_pct: 6420,
        };

        let mut buf = [0u8; 15];
        let res = encode_reading(7, &reading, &mut buf);
        assert_eq!(res, Err(EncodeError::OutputBufferTooSmall));
        assert_eq!(buf, [0u8; 15]);
    }
}

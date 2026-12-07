use crate::Reading;
use crate::crc16_ccitt_false;
use crate::{FRAME_LEN, PAYLOAD_LEN, SYNC_BYTE_0, SYNC_BYTE_1, TYPE_READING};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    TooShort,
    BadSync,
    BadLen,
    BadCrc,
    UnknownMsgType,
}

pub fn decode_frame(frame: &[u8]) -> Result<(u8, Reading), DecodeError> {
    if frame.len() < FRAME_LEN {
        return Err(DecodeError::TooShort);
    }
    if frame[0] != SYNC_BYTE_0 || frame[1] != SYNC_BYTE_1 {
        return Err(DecodeError::BadSync);
    }
    if frame[2] != PAYLOAD_LEN {
        return Err(DecodeError::BadLen);
    }
    let crc = crc16_ccitt_false(&frame[2..14]);
    if u16::from_le_bytes([frame[14], frame[15]]) != crc {
        return Err(DecodeError::BadCrc);
    }
    if frame[4] != TYPE_READING {
        return Err(DecodeError::UnknownMsgType);
    }
    // Length checked above (>= FRAME_LEN), so these fixed-size conversions cannot fail.
    Ok((
        frame[3],
        Reading {
            zone_id: frame[5],
            uptime_ms: u32::from_le_bytes(frame[6..10].try_into().unwrap()),
            temp_centi_c: i16::from_le_bytes(frame[10..12].try_into().unwrap()),
            humidity_centi_pct: u16::from_le_bytes(frame[12..14].try_into().unwrap()),
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encode_reading;
    const WORKED_EXAMPLE: [u8; 16] = [
        0xAA, 0x55, 0x0A, 0x07, 0x01, 0x00, 0x60, 0xEA, 0x00, 0x00, 0x9B, 0x0A, 0x14, 0x19, 0xB8,
        0xEA,
    ];
    #[test]
    fn decodes_worked_example() {
        let res = decode_frame(&WORKED_EXAMPLE);
        assert_eq!(
            res,
            Ok((
                7,
                Reading {
                    zone_id: 0,
                    uptime_ms: 60_000,
                    temp_centi_c: 2715,
                    humidity_centi_pct: 6420
                }
            ))
        );
    }

    #[test]
    fn round_trip() {
        let reading = Reading {
            zone_id: 1,
            uptime_ms: 62_000,
            temp_centi_c: 425,
            humidity_centi_pct: 8130,
        };

        let mut buf = [0u8; 16];
        let encoded_len = encode_reading(8, &reading, &mut buf);
        assert_eq!(encoded_len, Ok(16));
        let decoded_frame = decode_frame(&buf);

        assert_eq!(decoded_frame, Ok((8, reading)));
    }

    #[test]
    fn bad_crc() {
        let mut buf = WORKED_EXAMPLE;

        buf[10] ^= 0x01;
        let res = decode_frame(&buf);

        assert_eq!(res, Err(DecodeError::BadCrc));
    }

    #[test]
    fn too_short() {
        let res = decode_frame(&WORKED_EXAMPLE[..15]);
        assert_eq!(res, Err(DecodeError::TooShort));
    }

    #[test]
    fn very_short() {
        let res = decode_frame(&WORKED_EXAMPLE[..3]);
        assert_eq!(res, Err(DecodeError::TooShort));
    }

    #[test]
    fn bad_sync_second_byte() {
        let mut buf = WORKED_EXAMPLE;
        buf[1] = 0x00;
        let res = decode_frame(&buf);
        assert_eq!(res, Err(DecodeError::BadSync));
    }
}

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

#[derive(Debug)]
pub struct Decoder {
    buf: [u8; FRAME_LEN],
    len: usize,
}

impl Default for Decoder {
    fn default() -> Self {
        Self::new()
    }
}

impl Decoder {
    pub fn new() -> Self {
        Self {
            buf: [0u8; FRAME_LEN],
            len: 0,
        }
    }

    pub fn push(&mut self, byte: u8) -> Option<Result<(u8, Reading), DecodeError>> {
        match self.len {
            0 => {
                if byte == SYNC_BYTE_0 {
                    self.buf[0] = byte;
                    self.len += 1;
                }
                None
            }
            1 => {
                if byte == SYNC_BYTE_1 {
                    self.buf[1] = byte;
                    self.len = 2;
                } else if byte == SYNC_BYTE_0 {
                    self.len = 1;
                } else {
                    self.len = 0;
                }
                None
            }
            _ => {
                self.buf[self.len] = byte;
                self.len += 1;
                if self.len < FRAME_LEN {
                    return None;
                }
                let res = decode_frame(&self.buf);
                self.len = 0;
                if res.is_err() {
                    let old = self.buf;
                    for b in old[1..].iter() {
                        self.push(*b);
                    }
                }
                Some(res)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encode_reading;
    fn worked_reading() -> Reading {
        Reading {
            zone_id: 0,
            uptime_ms: 60_000,
            temp_centi_c: 2715,
            humidity_centi_pct: 6420,
        }
    }
    fn feed(dec: &mut Decoder, bytes: &[u8]) -> Vec<Result<(u8, Reading), DecodeError>> {
        let mut res = Vec::new();
        for &byte in bytes {
            if let Some(r) = dec.push(byte) {
                res.push(r);
            }
        }
        res
    }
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

    #[test]
    fn single_frame() {
        let mut dec = Decoder::new();
        assert_eq!(
            feed(&mut dec, &WORKED_EXAMPLE),
            vec![Ok((7, worked_reading()))]
        )
    }

    #[test]
    fn back_to_back() {
        let mut dec = Decoder::new();
        assert_eq!(
            feed(&mut dec, &WORKED_EXAMPLE),
            vec![Ok((7, worked_reading()))]
        );

        assert_eq!(
            feed(&mut dec, &WORKED_EXAMPLE),
            vec![Ok((7, worked_reading()))]
        )
    }

    #[test]
    fn garbage_before() {
        let mut dec = Decoder::new();
        let mut r = feed(&mut dec, &[0x00, 0x13, 0xFF, 0xAA, 0x42]);
        r.extend(feed(&mut dec, &WORKED_EXAMPLE));
        assert_eq!(r, vec![Ok((7, worked_reading()))]);
    }

    #[test]
    fn bit_flip_then_good() {
        let mut dec = Decoder::new();
        let mut bad = WORKED_EXAMPLE;
        bad[10] ^= 0x01;
        let mut r = feed(&mut dec, &bad);
        r.extend(feed(&mut dec, &WORKED_EXAMPLE));
        assert_eq!(r, vec![Err(DecodeError::BadCrc), Ok((7, worked_reading()))]);
    }

    #[test]
    fn truncated_then_good() {
        let mut dec = Decoder::new();
        let mut r = feed(&mut dec, &WORKED_EXAMPLE[..10]);
        r.extend(feed(&mut dec, &WORKED_EXAMPLE));
        assert_eq!(r.last(), Some(&Ok((7, worked_reading()))));
        assert_eq!(r.iter().filter(|x| x.is_ok()).count(), 1);
    }

    #[test]
    fn false_sync() {
        let mut dec = Decoder::new();
        let mut r = feed(&mut dec, &[0xAA, 0x55]);
        r.extend(feed(&mut dec, &WORKED_EXAMPLE));
        assert_eq!(r.last(), Some(&Ok((7, worked_reading()))));
        assert_eq!(r.iter().filter(|x| x.is_ok()).count(), 1);
    }
}

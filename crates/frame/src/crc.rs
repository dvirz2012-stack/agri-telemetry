// CRC-16/CCITT-FALSE: poly 0x1021, init 0xFFFF, no reflection, no final XOR.
// Check value: "123456789" → 0x29B1.
pub fn crc16_ccitt_false(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &byte in data {
        crc ^= (byte as u16) << 8;
        for _ in 0..8 {
            if crc & 0x8000 != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_check_value() {
        assert_eq!(crc16_ccitt_false(b"123456789"), 0x29B1);
    }

    #[test]
    fn example_frame_crc() {
        let data: [u8; 12] = [
            0x0A, 0x07, 0x01, 0x00, 0x60, 0xEA, 0x00, 0x00, 0x9B, 0x0A, 0x14, 0x19,
        ];
        assert_eq!(crc16_ccitt_false(&data), 0xEAB8);
    }
}

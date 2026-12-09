//! The crate is a no_std decoder for DHT11 data, no hardware, only logic.
#![cfg_attr(not(test), no_std)]

/// The error happens whenever the received checksum byte doesn't match the low 8 bits of the sum
/// of bytes 0-3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dht11Error {
    Checksum,
}

/// Checks the given high-pulse width: ~70 us = 1, ~26-28 us = 0, 50 sits between them, so it
/// returns `true` if the high-pulse is 1.
pub fn bit_from_high_us(us: u32) -> bool {
    us > 50
}

/// Turns the bits into an organized array of bytes, where the MSB is first, which is the order
/// that the sensor transmits.
pub fn bits_to_bytes(bits: &[bool; 40]) -> [u8; 5] {
    let mut out = [0u8; 5];
    for (i, &bit) in bits.iter().enumerate() {
        if bit {
            let byte = i / 8;
            let pos_in_byte = i % 8;
            let mask = 0x80 >> pos_in_byte;
            out[byte] |= mask;
        }
    }
    out
}

/// Verifies the checksum and decodes 5 raw DHT11 bytes.
///
/// Returns `(temp_centi_c, humidity_centi_pct)`: temperature in 0.01 °C and
/// humidity in 0.01 %RH, the same units as `frame::Reading`. Example: (2750, 6400) = 27.5 °C, 64 %.
///
/// # Errors
/// `Dht11Error::Checksum`                           
pub fn parse(bytes: [u8; 5]) -> Result<(i16, u16), Dht11Error> {
    let sum = bytes[0]
        .wrapping_add(bytes[1])
        .wrapping_add(bytes[2])
        .wrapping_add(bytes[3]);
    if sum != bytes[4] {
        return Err(Dht11Error::Checksum);
    }
    let humidity = bytes[0] as u16 * 100 + bytes[1] as u16 * 10;
    let temp = bytes[2] as i16 * 100 + bytes[3] as i16 * 10;
    Ok((temp, humidity))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_example() {
        assert_eq!(parse([64, 0, 27, 5, 96]), Ok((2750, 6400)));
    }

    #[test]
    fn bad_checksum() {
        assert_eq!(parse([64, 0, 27, 5, 97]), Err(Dht11Error::Checksum));
    }

    #[test]
    fn checksum_wraps() {
        // ? = 200 + 0 + 60 + 0 = 260, hex(260) = 0x104, low_8_bits(0x104) = 0x04 = 0x4
        assert_eq!(parse([200, 0, 60, 0, 0x4]), Ok((6000, 20000)))
    }

    #[test]
    fn short_pulse_is_zero() {
        assert!(!bit_from_high_us(26));
    }

    #[test]
    fn long_pulse_is_one() {
        assert!(bit_from_high_us(70));
    }

    #[test]
    fn bits_msb_first() {
        let mut bits = [false; 40];
        bits[1] = true;
        assert_eq!(bits_to_bytes(&bits), [0x40, 0, 0, 0, 0]);
    }
}

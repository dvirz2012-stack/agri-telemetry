//! The firmware-side DHT11 driver. It hands decoding to the `dht11` crate, and bit-bangs the timing.
use dht11::{bit_from_high_us, bits_to_bytes, parse};
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::{InputPin, OutputPin};
use hal::{Timer, timer::CopyableTimer0};
use rp235x_hal as hal;

/// Longest DHT11 pulse is ~80 µs (sensor response); 100 adds ~20 µs margin.
const PULSE_TIMEOUT_US: u64 = 100;

/// Reads one temperature/humidity sample from a DHT11. Blocking.
///
/// Pin requirements: Open-drain + external pull-up; set_high releases the line, set_low pulls it.
/// Start signal → sensor response → 40 data bits
///
/// Returns `(temp, humidity)` in 0.01 units, same as [`dht11::parse`].
///
/// Call at most once every 2 s, and wait ≥1 s after power-up before the
/// first call; otherwise expect `Timeout`. Blocks ~25 ms per call.
///
/// # Errors
///  - [`ReadError::Timeout`]: If a pulse never ended, or some component is loose/disconnected.
///  - [`ReadError::Checksum`]: When the parsing results in a checksum error
///    if bits were misread.
///
/// # Example
/// ```ignore
/// delay.delay_ms(1000); // sensor warm-up
/// let (temp, hum) = read_dht11(&mut pin, &mut delay, timer)?;
/// ```
pub fn read_dht11(
    pin: &mut (impl InputPin + OutputPin),
    delay: &mut impl DelayNs,
    timer: Timer<CopyableTimer0>,
) -> Result<(i16, u16), ReadError> {
    pin.set_low().unwrap();
    delay.delay_ms(20);
    pin.set_high().unwrap();
    wait_while(pin, timer, true, PULSE_TIMEOUT_US)?;
    wait_while(pin, timer, false, PULSE_TIMEOUT_US)?;
    wait_while(pin, timer, true, PULSE_TIMEOUT_US)?;

    let mut bits = [false; 40];
    for bit in bits.iter_mut() {
        wait_while(pin, timer, false, PULSE_TIMEOUT_US)?;
        let high_us = wait_while(pin, timer, true, PULSE_TIMEOUT_US)?;
        *bit = bit_from_high_us(high_us as u32);
    }
    parse(bits_to_bytes(&bits)).map_err(|_| ReadError::Checksum)
}

/// Waits for the pin to leave `level`: the level to wait out (`true` = high).
///
/// Returns the width of the pulse, i.e. how long the pin stayed at `level` in µs.
///
/// # Errors
/// - [`ReadError::Timeout`]: The pin stayed at `level` longer than `timeout_us`.
fn wait_while(
    pin: &mut impl InputPin,
    timer: Timer<CopyableTimer0>,
    level: bool,
    timeout_us: u64,
) -> Result<u64, ReadError> {
    let start = timer.get_counter().ticks();
    loop {
        let now = timer.get_counter().ticks();
        let elapsed = now - start;
        if elapsed > timeout_us {
            return Err(ReadError::Timeout);
        }
        // RP2350 GPIO reads are infallible, so unwrap can't panic.
        let is_high = pin.is_high().unwrap();
        if is_high != level {
            return Ok(elapsed);
        }
    }
}

/// Error types for reading temperature/humidity samples from a DHT11.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadError {
    /// When a pulse never ended, or a problem in the hardware connecting.
    Timeout,

    /// When the summing of the first 4 bytes is incorrect, or when bits are misread.
    Checksum,
}

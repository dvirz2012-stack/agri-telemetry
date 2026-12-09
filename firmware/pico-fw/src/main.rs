#![no_std]
#![no_main]

use core::fmt::Write;
use defmt::*;
use defmt_rtt as _;
use embedded_hal::digital::{InputPin, OutputPin};
use frame::{Reading, encode_reading};
use hal::fugit::RateExtU32;
use hal::gpio::{FunctionI2C, Pin, PullUp};
use hd44780_driver::{Cursor, CursorBlink, Display, DisplayMode, HD44780};
use heapless::String;
use panic_probe as _;
use rp235x_hal::clocks::init_clocks_and_plls;
use rp235x_hal::gpio::InOutPin;
use rp235x_hal::{self as hal, entry};
use rp235x_hal::{Clock, pac};

const ZONE_ID: u8 = 1;

mod dht;
#[unsafe(link_section = ".start_block")]
#[used]
pub static IMAGE_DEF: hal::block::ImageDef = hal::block::ImageDef::secure_exe();

#[entry]
fn main() -> ! {
    info!("Program start");
    let mut pac = pac::Peripherals::take().unwrap();
    let core = cortex_m::Peripherals::take().unwrap();
    let mut watchdog = hal::Watchdog::new(pac.WATCHDOG);
    let sio = hal::Sio::new(pac.SIO);

    let external_xtal_freq_hz = 12_000_000u32;
    let clocks = init_clocks_and_plls(
        external_xtal_freq_hz,
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    )
    .ok()
    .unwrap();

    let mut delay = cortex_m::delay::Delay::new(core.SYST, clocks.system_clock.freq().to_Hz());

    let pins = hal::gpio::Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );

    let mut led = pins.gpio3.into_push_pull_output();
    let mut trig = pins.gpio16.into_push_pull_output();
    let mut echo = pins.gpio17.into_floating_input();
    let mut buzzer = pins.gpio18.into_push_pull_output();

    let sda_pin: Pin<_, FunctionI2C, PullUp> = pins.gpio6.reconfigure();
    let scl_pin: Pin<_, FunctionI2C, PullUp> = pins.gpio7.reconfigure();

    let i2c = hal::I2C::i2c1(
        pac.I2C1,
        sda_pin,
        scl_pin,
        100.kHz(),
        &mut pac.RESETS,
        &clocks.system_clock,
    );

    let mut lcd = HD44780::new_i2c(i2c, 0x27, &mut delay).unwrap();
    lcd.reset(&mut delay).unwrap();
    lcd.clear(&mut delay).unwrap();
    lcd.set_display_mode(
        DisplayMode {
            display: Display::On,
            cursor_visibility: Cursor::Invisible,
            cursor_blink: CursorBlink::Off,
        },
        &mut delay,
    )
    .unwrap();

    let mut dht_pin = InOutPin::new(pins.gpio15);

    let mut seq: u8 = 0;
    let mut buf: [u8; frame::FRAME_LEN] = [0u8; frame::FRAME_LEN];
    let timer = hal::Timer::new_timer0(pac.TIMER0, &mut pac.RESETS, &clocks);
    let mut tick: u32 = 0;
    let mut last_dht: Option<Result<(i16, u16), dht::ReadError>> = None;
    delay.delay_ms(1000);

    loop {
        if tick.is_multiple_of(8) {
            let res = dht::read_dht11(&mut dht_pin, &mut delay, timer);
            if let Ok((t, h)) = res {
                let reading = Reading {
                    zone_id: ZONE_ID,
                    // Timer ticks are µs → /1000 = ms since boot; `as u32` wraps after ~49.7 days.
                    uptime_ms: (timer.get_counter().ticks() / 1000u64) as u32,
                    temp_centi_c: t,
                    humidity_centi_pct: h,
                };

                // encode_reading only returns OutputBufferTooSmall, we initialized buf to
                // be [0u8; frame::FRAME_LEN]. that's the exact size it should be,
                // so unwrapping is acceptable here.
                encode_reading(seq, &reading, &mut buf).unwrap();
                seq = seq.wrapping_add(1);
            }
            last_dht = Some(res);
        }
        tick = tick.wrapping_add(1);
        let mut text: String<32> = String::new();

        trig.set_high().unwrap();
        delay.delay_us(10);
        trig.set_low().unwrap();

        let distance_cm: Option<u32> = 'measure: {
            let wait_start = timer.get_counter().ticks();
            while echo.is_low().unwrap() {
                if timer.get_counter().ticks() - wait_start > 30_000 {
                    break 'measure None;
                }
            }

            let pulse_start = timer.get_counter().ticks();

            while echo.is_high().unwrap() {
                if timer.get_counter().ticks() - pulse_start > 30_000 {
                    break 'measure None;
                }
            }

            let pulse_us = timer.get_counter().ticks() - pulse_start;
            Some((pulse_us / 58) as u32)
        };

        lcd.clear(&mut delay).unwrap();
        lcd.set_cursor_pos(0, &mut delay).unwrap();

        match distance_cm {
            Some(cm) if cm < 10 => {
                // core::write!(text, "Distance: {} cm", cm).unwrap();
                // lcd.write_str(&text, &mut delay).unwrap();
                led.set_high().unwrap();
                buzzer.set_high().unwrap();
            }
            Some(_) => {
                // core::write!(text, "Far: {} cm", cm).unwrap();
                // lcd.write_str(&text, &mut delay).unwrap();
                led.set_low().unwrap();
                buzzer.set_low().unwrap();
            }
            None => {
                // lcd.write_str("No echo", &mut delay).unwrap();
                led.set_low().unwrap();
                buzzer.set_low().unwrap();
            }
        }

        // TEMP: debug view of frame header, replaced by USB serial in W2.5
        for &b in &buf[0..4] {
            core::write!(text, "{:02X}", b).unwrap();
        }
        lcd.write_str(&text, &mut delay).unwrap();

        lcd.set_cursor_pos(0x40, &mut delay).unwrap();
        let mut text2: String<32> = String::new();
        match last_dht {
            Some(Ok((t, h))) => {
                core::write!(text2, "T:{}.{}C H:{}%", t / 100, (t % 100) / 10, h / 100).unwrap();
                lcd.write_str(&text2, &mut delay).unwrap();
            }
            Some(Err(dht::ReadError::Timeout)) => {
                core::write!(text2, "DHT Timeout").unwrap();
                lcd.write_str(&text2, &mut delay).unwrap();
            }
            Some(Err(dht::ReadError::Checksum)) => {
                core::write!(text2, "DHT Checksum").unwrap();
                lcd.write_str(&text2, &mut delay).unwrap();
            }
            None => {
                core::write!(text2, "DHT Wait").unwrap();
                lcd.write_str(&text2, &mut delay).unwrap();
            }
        }
        delay.delay_ms(250);
    }
}

#[unsafe(link_section = ".bi_entries")]
#[used]
pub static PICOTOOL_ENTRIES: [rp235x_hal::binary_info::EntryAddr; 5] = [
    rp235x_hal::binary_info::rp_cargo_bin_name!(),
    rp235x_hal::binary_info::rp_cargo_version!(),
    rp235x_hal::binary_info::rp_program_description!(c"RP2350 Template"),
    rp235x_hal::binary_info::rp_cargo_homepage_url!(),
    rp235x_hal::binary_info::rp_program_build_attribute!(),
];

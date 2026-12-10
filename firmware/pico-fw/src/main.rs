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
use usb_device::{class_prelude::*, prelude::*};
use usbd_serial::SerialPort;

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

    // USB CDC serial: carries encoded frames to the Mac.
    let usb_bus = UsbBusAllocator::new(hal::usb::UsbBus::new(
        pac.USB,
        pac.USB_DPRAM,
        clocks.usb_clock,
        true, // force VBUS detect: the board doesn't wire VBUS sensing to the USB block
        &mut pac.RESETS,
    ));

    let mut serial = SerialPort::new(&usb_bus);

    // 0x16c0:0x27dd is a shared test VID/PID: fine for a prototype, not for a product.
    let mut usb_dev = UsbDeviceBuilder::new(&usb_bus, UsbVidPid(0x16c0, 0x27dd))
        .strings(&[StringDescriptors::default()
            .manufacturer("agri-telemetry")
            .product("pico-fw")
            .serial_number("AGRI-0001")])
        .unwrap()
        .device_class(2) // 2 = CDC (USB-IF class code)
        .build();

    // DHT11 needs ≥2 s between reads; +500 ms margin. Also covers the power-up warm-up.
    const DHT_INTERVAL_MS: u64 = 2500;

    // The interval for the sensor and LCD updating.
    const FAST_TASK_INTERVAL_MS: u64 = 250;

    let mut last_dht_ms: u64 = 0;
    let mut last_fast_task_ms: u64 = 0;
    let mut last_dht: Option<Result<(i16, u16), dht::ReadError>> = None;

    loop {
        usb_dev.poll(&mut [&mut serial]);
        let now_ms = timer.get_counter().ticks() / 1000;

        if now_ms - last_dht_ms >= DHT_INTERVAL_MS {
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

                // best-effort: if no host is reading, drop this frame.
                let _ = serial.write(&buf);
                seq = seq.wrapping_add(1);
            }
            last_dht = Some(res);
            last_dht_ms = now_ms;
        }

        if now_ms - last_fast_task_ms >= FAST_TASK_INTERVAL_MS {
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
                    led.set_high().unwrap();
                    buzzer.set_high().unwrap();
                }
                _ => {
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
                    core::write!(text2, "T:{}.{}C H:{}%", t / 100, (t % 100) / 10, h / 100)
                        .unwrap();
                }
                Some(Err(dht::ReadError::Timeout)) => core::write!(text2, "DHT Timeout").unwrap(),
                Some(Err(dht::ReadError::Checksum)) => core::write!(text2, "DHT Checksum").unwrap(),
                None => core::write!(text2, "DHT Wait").unwrap(),
            }
            lcd.write_str(&text2, &mut delay).unwrap();

            last_fast_task_ms = now_ms;
        }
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

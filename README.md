# agri-telemetry

A prototype temperature/humidity monitoring system for the pantry and fridge: a Raspberry Pi Pico 2 W streams sensor readings
to a macOS app that shows live conditions, estimates each item's remaining freshness, and alerts when conditions risk spoilage. 
Goal: reduce household food waste caused by poor storage. Problem and evidence: [PROBLEM.md](docs/PROBLEM.md). 

## Status

- **Commit 2f49826,  firmware/pico-fw/src/main.rs:** Shows the loop and logic for the RP2350 with an ultrasonic distance sensor that alarms with a buzzer and an LED for objects within 10 centimeters,
  while displaying the distance from objects in an LCD screen.
- **`crates/frame/`:** `no_std` Rust library for the Pico → app wire protocol:
  CRC-16/CCITT-FALSE, frame encoder, and single-frame decoder, covered by 12 unit tests. Streaming decoder in progress. Format: [frame spec](docs/frame-spec.md).
- **Next:** streaming decoder, USB serial streaming from the Pico, SHT31 fridge sensor, and the macOS app (live conditions, freshness estimates, alerts).

## Repository layout

| Path | What's there |
|---|---|
| `crates/frame/` | `no_std` Rust library shared by firmware and host: frame encoding and decoding |
| `firmware/pico-fw/` | Rust firmware for the RP2350: reads the ultrasonic sensor, drives the LCD, buzzer and LED. See [its README](firmware/pico-fw/README.md) |
| `hardware/` | Breadboard wiring and pin connections, parts order list. See [wiring](hardware/README.md) |
| `docs/` | Problem definition and related work, frame spec, decision records |

## Build & test

    cargo test -p frame

Flashing the Pico (build → UF2 → BOOTSEL): see [firmware/pico-fw/README.md](firmware/pico-fw/README.md).

## Docs

- [Problem definition](docs/PROBLEM.md)
- [Frame spec](docs/frame-spec.md)
- [Decision records](docs/decisions/)

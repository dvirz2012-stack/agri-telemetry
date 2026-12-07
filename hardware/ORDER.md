# Hardware order — Dec 2026

| Priority | Item | Must-have spec | Why | Qty | Link | Price |
|---|---|---|---|---|---|---|
| 1 | USB-C PD charger + USB-C cable | ≥ 20 W | Replace the lost MacBook charger — blocks all Swift work | 1 | | |
| 2 | Digital multimeter | Basic DC voltage + continuity | Would have found this week's rail bugs in minutes | 1 | | |
| 3 | SHT31 temp/humidity module (e.g. "SHT31-D breakout") | I2C, 3.3 V compatible | Fridge zone: ±0.3 °C vs the DHT11's ±2 °C. Shares the LCD's I2C bus | 1 | | |
| 4 | Magnetic door contact (e.g. "MC-38") | Wired reed switch + magnet | Detect the fridge door left open | 1 | | |
| 5 | USB-C to micro-USB **data** cable | Must say "data", not charge-only | Connect the Pico to the MacBook (USB-C only) | 1 | | |
| 6 | Solid-core hookup wire | 22 AWG, not stranded; red, black + 1 signal colour | Cut-to-length breadboard wiring | 1 set | | |
| 7 | Wire stripper / cutter | Rated for 22 AWG | Required to use solid-core wire | 1 | | |
| 8 | Full-size breadboard | 830 points | One board per zone (pantry / fridge) | 2 | | |

## Notes
- SHT31 default I2C address is 0x44 — no conflict with the LCD (0x27 or 0x3F).
- Priority 1 is the most urgent: without it, no SSC app code can be written.
- Wiring colour rule: red = power, black = GND, other colours = signals.
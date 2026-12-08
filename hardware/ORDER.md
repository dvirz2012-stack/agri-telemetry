# Hardware order — December 2026

Ranked by priority. **Where** says where to buy: items that block this week's work, or where a cheap part is a safety risk, are bought locally.

| # | Item | Spec | Qty | Where | Why | Price | Link |
|---|---|---|---|---|---|---|---|
| 1 | USB-C ↔ micro-USB **data** cable | Must carry data, not charge-only | 1 | **Local** | Connects the Pico 2 W to the MacBook. Blocks W2.5 (Mac as host). | | |
| 2 | USB-C PD charger + cable | ≥ 20 W, reputable brand | 1 | **Local** | Replaces the lost MacBook charger. A temporary one works for now; no-name chargers are a fire/damage risk. | | |
| 3 | SHT31 temperature/humidity module | I2C, 3.3 V compatible | **2** | AliExpress | Fridge zone. More accurate than the DHT11. Shares the LCD's I2C bus. Two units so they can be checked against each other. | | |
| 4 | Soldering kit | Adjustable-temperature iron (~60 W), stand, 0.6–0.8 mm rosin-core solder, cleaning sponge/brass wool, safety glasses | 1 | Local or AliExpress | The SHT31 header pins ship unsoldered. First use with an adult present. | | |
| 5 | Digital multimeter | DC voltage + continuity | 1 | AliExpress | Would have caught the rail bugs (3.3 V into the 5 V rail, missing ground). | | |
| 6 | Magnetic door contact (MC-38 style) | Wired reed switch + magnet | 1 | AliExpress | Detects an open fridge door. | | |
| 7 | 22 AWG solid-core hookup wire | Red, black, and one signal colour | 1 set | AliExpress | Clean breadboard wiring. | | |
| 8 | Wire stripper/cutter | Rated for 22 AWG | 1 | AliExpress | For the wire above. | | |
| 9 | Full-size breadboards | 830-point | 2 | AliExpress | One each for the pantry and fridge zones. | | |

## Notes

- **SHT31 address:** default **0x44** (AD pin unconnected), which doesn't conflict with the LCD's 0x27 / 0x3F.
- **Verify each SHT31 on arrival:**
  1. Answers at I2C address 0x44.
  2. Returns a serial number (genuine Sensirion parts do; many clones don't).
  3. The two units agree within about ±0.5 °C side by side.
- **Wiring colours:** red = power, black = ground, any other colour = signal.
- **Soldering safety:** the tip runs at about 350 °C. Always use the stand, work somewhere ventilated, wear the glasses, and have an adult present the first time.
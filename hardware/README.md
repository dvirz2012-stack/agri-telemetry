# Hardware — Pico 2 W (RP2350)

## Power rails
| Rail | Source | Notes |
|---|---|---|
| Red (right) | 3V3 — pin 36 | 3.3 V only. Never connect VBUS/VSYS here |
| Blue (right) | GND — pin 23 | |
| Blue (left) | not connected | Unused — not GND |

## HC-SR04 ultrasonic distance sensor
| Sensor | Pico | Notes |
|---|---|---|
| VCC | pin 40 (VBUS, 5 V) | |
| GND | pin 3 | |
| Trig | pin 21 (GP16) | |
| Echo | pin 22 (GP17) | Divider: Echo → 1 kΩ → GP17 → 2 × 1 kΩ → GND (pin 33). 5 V → ~3.3 V |

## LED
GP3 (pin 5) → 1 kΩ → LED anode; cathode → GND (pin 8)

## Active buzzer — S8050 NPN low-side switch
| Part | Connection |
|---|---|
| Base | 1 kΩ ← GP18 (pin 24) |
| Emitter | Blue rail (GND) |
| Collector | Buzzer − |
| Buzzer + | Red rail (3.3 V) |

## 1602 LCD (I2C backpack)
| LCD pin | Pico | Notes |
|---|---|---|
| SDA | pin 9 (GP6) | I2C1 SDA |
| SCL | pin 10 (GP7) | I2C1 SCL |
| GND | pin 28 | |
| VDD | VSYS (pin 39) → 1N4148 (stripe toward LCD) → VDD | ~4.0–4.4 V. Reason: <your reason> |

I2C address: <0x27 or 0x3F — check your code>

## DHT11
| Sensor | Pico | Notes |
|---     |---   | ---   |
| GND    | Blue Rail (GND) |       |
| VCC    | Red Rail (3V3)|       |
| DATA   | GP15 (pin 20) | 10 kΩ pull-up: Left leg to VCC row, Right leg to DATA row.       |
| N/C    | —            | Not connected     |


## Rules learned
- A series resistor alone does not lower voltage — use a divider.
- A rail is only power or GND if a wire connects it to a supply pin. Its color means nothing.
- Never put two unrelated connections in the same breadboard row.
- Never tie 3V3 into a 5 V net — the supplies fight and the Pico browns out.
- RP2350 digital GPIOs are 5 V-tolerant while powered; ADC pins (GP26–28) are not.
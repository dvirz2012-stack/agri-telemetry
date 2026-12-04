# Hardware — Pico 2 W (RP2350)

## HC-SR04 ultrasonic distance sensor

| Sensor | Pico pin | Notes |
|---|---|---|
| VCC | 40 (VBUS, 5 V) | |
| GND | 3 (GND) | |
| Trig | 21 (GP16) | |
| Echo | 22 (GP17) | 5 V → 3.3 V divider: 3 × 1 kΩ (1 top, 2 to GND) |

## LED
GP3 (pin 5) → 1 kΩ → LED → GND

## Active buzzer (S8050 low-side switch)
| Part | Connection |
|---|---|
| GP18 (pin 24) | 1 kΩ → S8050 base |
| Emitter | GND rail |
| Collector | Buzzer − |
| Buzzer + | Red rail (5 V — confirm source) |

## Rules learned
- A series resistor alone does not lower voltage — use a divider.
- Never connect 3V3 (pin 36) to a 5 V rail.
# Frame Spec v1

## Frame layout
| Offset | Size | Field | Value / rule |
|---|---|---|---|
| 0 | 1 | sync0 | 0xAA |
| 1 | 1 | sync1 | 0x55 |
| 2 | 1 | len   | payload length (bytes) |
| 3 | 1 | seq   | increments per frame, wraps 255 → 0 |
| 4 | len | payload | see below |
| 4+len | 2 | crc | CRC-16/CCITT-FALSE over len+seq+payload, little-endian |

## Payload: reading (msg_type 0x01)
| Offset | Size | Field | Type | Unit |
|---|---|---|---|---|
| 0 | 1 | msg_type | u8 | 0x01 |
| 1 | 1 | zone_id | u8 | 0 pantry, 1 fridge |
| 2 | 4 | uptime_ms | u32 LE | ms since boot |
| 6 | 2 | temp | i16 LE | 0.01 °C |
| 8 | 2 | humidity | u16 LE | 0.01 %RH |

## Decisions
### 1. Sync bytes: 0xAA 0x55
**Why:** Sync bytes signal the start of a new frame, so we need to choose Sync bytes that have a rare pattern.
``0xAA = 10101010`` and ``0x55 = 01010101``, those patterns are rare (about 1 in 65,536 byte positions in random data) in a packet/payload, so with them, we can signal a start of a new frame. In case that a frame projects 0xAA followed by 0x55 in the middle of a payload, the decoder hits a false start, the CRC check fails, drop it, skip that byte, and keep scanning.

### 2. len: u8
**Why:** Our payloads usually go for 10 bytes of data, a u8 len can describe payloads of up to 255 bytes. That can hold room for future message types. A u16 len would add 1 extra byte to every frame (about 6% of a 16-byte frame) for a range we'd never use.

### 3. seq: wraps 255 → 0
**Why:**``seq`` is used for detecting lost frames. the receiver expects ``last + 1``, and ``wrapping_sub`` gives the exact gap where frames were lost. (for example, 1u8.wrapping_sub(254) = 3, so 2 frames were lost (255 and 0)).
``seq`` is u8, and it's enough. Each frame increments seq by 1. A u8 has 256 values (0–255), so the count repeats every 256 frames. that's 8.5 minutes at one frame per 2 seconds (256 frames * 2 = 512).
In worst-case scenarios, like when the cable is unplugged for 10 minutes (or a gap longer than 256 frames), it can wrap around and look small. ``uptime_ms`` catches that, a large jump in time means a large outage, and a jump backwards means the Pico rebooted. If ``seq``
would've been u16 or u32, it would cost 1-3 more bytes per frame, just to duplicate what ``uptime_ms`` already does.

### 4. CRC-16/CCITT-FALSE over len + seq + payload
**Why:**
- **Detection, not correction:** the CRC detects frames corrupted in transit
  (e.g. a flipped bit turning 27.15 °C into 155.43 °C). A bad frame is dropped;
  there is no retransmission — the Pico only sends, and the gap shows up via `seq`.
- **CRC instead of a simple checksum:** a sum can miss errors that cancel out
  (+1 in one byte, −1 in another). A CRC catches them, detects every burst error
  up to 16 bits long, all single-bit errors, and any odd number of flipped bits.
- **16 bits instead of 8:** a random corruption slips past a CRC-8 about 1 in 256
  times, but past a CRC-16 only about 1 in 65,536 — for just 1 extra byte per frame.
- **Coverage:** the sync bytes are a fixed constant the decoder already matched
  exactly, so including them adds nothing. `len`, `seq` and the payload carry
  information — a corrupted `len` would make the decoder read the wrong number of
  bytes, a corrupted `seq` would give false lost-frame counts — so they must be covered.
- **A named standard:** the Rust firmware and the Swift app must compute the exact
  same value. CCITT-FALSE pins every parameter (poly 0x1021, init 0xFFFF), and its
  known test vector ("123456789" → 0x29B1) lets both implementations prove they're
  correct before they ever talk to each other.

### 5. Byte order: little-endian
**Why:**
- **What it means:** multi-byte numbers are sent least significant byte first.
  Example: 2715 = 0x0A9B is sent as `9B 0A`. The bits inside each byte never
  change — only the order of the bytes.
- **Native on both ends:** the RP2350 (Cortex-M33) and Apple silicon are both
  little-endian.
- **No byte-swapping:** because the wire order matches both CPUs, `to_le_bytes()`
  / `from_le_bytes()` compile to a plain memory copy on each side.
- **Why not big-endian ("network byte order"):** it would force a byte swap on
  every multi-byte field on both the Pico and the Mac, with no benefit — nothing
  in this system talks to an external network protocol that requires it.

## Known limits
- uptime_ms (u32) wraps after ~49.7 days

## Worked example
- ``AA 55 0A 07 01 00 60 EA 00 00 9B 0A 14 19 B8 EA`` 

- Breakdown of this frame: ``AA`` followed by ``55``: sync-bytes signaling the start of a new frame.

**Header:**
- ``0A``: the length of the payload (``len``).
- ``07``: sequence number = 7; +1 per frame, wraps 255→0 (``seq``).

**Payload:**
- ``01``: the ``msg_type`` (In our case, reading: 1).
- ``00``: the zone ID ``zone_id`` (In our case, pantry: 0).
- ``60 EA 00 00``: ``uptime_ms`` stored in little-endian order (originally 0x0000EA60 → 60_000 ms → 60 s).
- ``9B 0A``: ``temp`` stored in little-endian order (originally 0x0A9B, which is 2715 → 27.15 °C).
- ``14 19``: ``humidity`` stored in little-endian order (originally 0x1914, which is 6420 → 64.20%RH).
- ``B8 EA``: CRC-16/CCITT-FALSE over the 12 bytes 0A…19 (len+seq+payload, not the sync bytes) = 0xEAB8, sent LE (``crc``). 

## Decoder rules
- Bad CRC → drop the frame and resume scanning at the byte **after the `0xAA`**,
  not after the whole frame — otherwise a real frame hidden inside could be skipped
- uptime_ms jumps forward far more than expected → long outage
- seq gap → count it as dropped frames (use wrapping_sub)
- uptime_ms goes backwards → the Pico rebooted; reset the expected seq
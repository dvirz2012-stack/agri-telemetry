# 0001 - Firmware toolchain

**Decision:** rp235x-hal (blocking), picotool UF2 flashing, build in WSL. 

**Why:** Our comparison here is between rp235x-hal and embassy.
 - Flashing: picotool + UF2 via BOOTSEL, so no debug probe is needed.
 - rp235x-hal has no async runtime, it is blocking. Code runs top to bottom: set_high(), delay, is_low(). You can see exactly what the chip is doing, with no executor or tasks hiding it, that makes it better for learning how the hardware actually behaves. While embassy is better for projects that juggle multiple concurrent tasks and benefit from non-blocking I/O.
 - And with that, rp235x-hal is close to the hardware, you set up clocks, pins, and timers yourself, when embassy does that for you, which genuinely helps with our learning of hardware.
 - Embassy makes it easier though, since it gets most things ready for you, Tasks yield at ``await`` points, and in that time the executor runs other tasks, when rp235x-hal is a blocking HAL with minimal abstraction which suits learning the hardware first, giving clarity and foundation for a first project.


**WSL:** 
 - Windows Smart App Control blocks the unsigned executables Cargo builds (os error 4551), Building in WSL2 avoids it without disabling a security feature.

**Rejected:** 
 - embassy, the async executor, adds abstraction we don't need yet.

**Revisit when:** 
 - firmware must run sensor polling, buzzer timing and USB serial concurrently (W2.5) and blocking code gets messy.
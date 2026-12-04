# 0001 - Firmware toolchain

**Decision:** rp235x-hal (blocking), picotool UF2 flashing, build in WSL. 

**Why:** Our comparison here is between rp235x-hal and embassy.
rp235x-hal has no async runtime, it is Blocking. Code runs top to bottom: set_high(), delay, is_low(). You can see exactly what the chip is doing, with no executor or tasks hiding it, That makes it better for learning how the hardware actually behaves. While embassy is better for projects that juggle multiple concurrent tasks and benefit from non-blocking I/O.

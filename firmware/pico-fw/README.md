# Build Loop for finishing projects:

## Commands
``
    cargo build --release
``
→
``
    picotool uf2 convert target/thumbv8m.main-none-eabihf/release/pico-fw -t elf PROJECT_NAME.uf2
``
→
``
    explorer.exe . // to open the file and copy it to the Raspberry Pi's disk.
``

## Connecting the Raspberry Pi
 - Connect the USB to the computer.
 - Hold the BOOTSEL button and insert the USB into the Raspberry Pi.
 - Release the button and enjoy!

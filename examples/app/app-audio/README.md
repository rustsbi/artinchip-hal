# App Audio

Application image booted by [`app-bootloader`](../app-bootloader). It mounts the
first FAT partition of an SD card via `AsyncSdmc` and `hadris`, decodes
`TEST.WAV` from the root directory with `nanoaudio`, and streams mono 16-bit PCM
to the internal Audio Codec over zero-copy GPDMA ping-pong buffering.

## Wiring

| Signal | D13x | D21x |
|:--|:--|:--|
| SDMC1 CLK / CMD | PC2, PC3 | PC2, PC3 |
| SDMC1 DAT0..DAT3 | PC1, PC0, PC5, PC4 | PC1, PC0, PC5, PC4 |
| SDMC1 DET | PC6 | PC6 |
| Audio DSPK1 | PE12 | PE11 |
| Amplifier enable (`PA_SHDN`, active-low) | PA4 | PA7 |

Console: UART0 (PA0 TX, PA1 RX).

## Build

The board presets in [`boards/`](../../../boards/README.md) describe the image;
from the workspace root:

```bash
# D13x / SPI-NOR
cargo run -p aicfwc -- --board d13x-nor --app app-audio --build

# D21x / SPI-NAND
cargo run -p aicfwc -- --board d21x-nand --app app-audio --build
```

Output:

```text
target/riscv32imafc-unknown-none-elf/release/app-audio-out/app-audio.img
target/riscv64gc-unknown-none-elf/release/app-audio-out/app-audio.img
```

## Expected output

```text
[INFO] app-audio: playing TEST.WAV from SDMC1 over Audio Codec DSPK1
[INFO] app-audio: SD card 30436 MiB, 50000 kHz
[INFO] app-audio: WAV 16000 Hz, 1ch, 226090 ms
[INFO] app-audio: waiting 5 s
[INFO] app-audio: playing
[INFO] app-audio: done
```

## Notes

- `TEST.WAV` must be mono or stereo (stereo is downmixed to mono) at a hardware
  sample rate supported by the codec: 8000, 11025, 12000, 16000, 22050, 24000,
  32000, 44100, or 48000 Hz.
- Playback timing is controlled by `START_DELAY_SECS` (default `5`) and
  `PLAY_DURATION_SECS` (default `-1`, play to end of file) in `src/main.rs`.

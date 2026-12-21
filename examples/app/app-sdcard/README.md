# App SD Card

Application image booted by [`app-bootloader`](../app-bootloader). It identifies
the SD card on SDMC1, mounts the first FAT partition with `hadris` 3.0, and
benchmarks 2 MiB file write / read / verify in 256 KiB chunks (3 rounds).

Two driver paths are selected at build time:

- default: interrupt-driven `AsyncSdmc` with a 4-slot write-back cache;
- `sync-sd`: blocking `BlockingSdmc` with an optional read-ahead buffer.

## Wiring

| Signal | Pin |
|:--|:--|
| SDMC1 CLK / CMD | PC2, PC3 |
| SDMC1 DAT0..DAT3 | PC1, PC0, PC5, PC4 |
| SDMC1 DET | PC6 |

Console: UART0 (PA0 TX, PA1 RX).

## Build

The board presets in [`boards/`](../../../boards/README.md) describe the image;
from the workspace root:

```bash
# D13x / SPI-NOR (async)
cargo run -p aicfwc -- --board d13x-nor --app app-sdcard --build

# D21x / SPI-NAND (async)
cargo run -p aicfwc -- --board d21x-nand --app app-sdcard --build
```

Output:

```text
target/<target>/release/app-sdcard-out/app-sdcard.img
```

To build and pack the blocking (`sync-sd`) variant after the boot chain has been
built once:

```bash
# D13x
cargo build -p app-sdcard --target riscv32imafc-unknown-none-elf --release --no-default-features --features d13x,sync-sd
cargo run -p aicfwc -- --board d13x-nor --app app-sdcard --out-dir target/riscv32imafc-unknown-none-elf/release/app-sdcard-sync-out

# D21x
cargo build -p app-sdcard --target riscv64gc-unknown-none-elf --release --no-default-features --features d21x,sync-sd
cargo run -p aicfwc -- --board d21x-nand --app app-sdcard --out-dir target/riscv64gc-unknown-none-elf/release/app-sdcard-sync-out
```

## Expected output

```text
[INFO] Welcome to app-sdcard by artinchip-hal🦀!
[INFO] Clock 50000 kHz, async mode
[INFO] Card size: 29.72 GiB, Format: FAT32, Cluster: 32 KiB
[INFO] File write : 13.xx MiB/s
[INFO] File read  : 21.xx MiB/s
[INFO] File verify: OK
[INFO] Done
```

## Notes

- Requires an MBR or GPT partition table with a FAT12/FAT16/FAT32 partition
  (exFAT, NTFS, and superfloppy layouts are not supported).
- On D13x the app links into PSRAM (`0x4070_0000`); on D21x it links into DRAM
  (`0x4200_0000`).

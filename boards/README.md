# Board presets

Each `boards/*.toml` is the single source of truth for one board: chip,
Cargo target, media, AIC.FW metadata, partition table, boot chain and
applications. `aicfwc` and the firmware `build.rs` scripts both read it.

| Preset | Chip | Target | Media |
|:--|:--|:--|:--|
| [`d13x-nor.toml`](d13x-nor.toml) | D13x (RV32 E907) | `riscv32imafc-unknown-none-elf` | SPI-NOR |
| [`d13x-nor-quad-dma.toml`](d13x-nor-quad-dma.toml) | D13x (RV32 E907) | `riscv32imafc-unknown-none-elf` | SPI-NOR, quad + DMA |
| [`d21x-nand.toml`](d21x-nand.toml) | D21x (RV64 C906) | `riscv64gc-unknown-none-elf` | SPI-NAND |
| [`d21x-nand-quad-dma.toml`](d21x-nand-quad-dma.toml) | D21x (RV64 C906) | `riscv64gc-unknown-none-elf` | SPI-NAND, quad + DMA |
| [`d211b-demov2.toml`](d211b-demov2.toml) | D21x (RV64 C906) | `riscv64gc-unknown-none-elf` | SPI-NAND + SD-card SBI (`sd-sbi`) |

## Packaging

```bash
cargo run -p aicfwc -- --board d13x-nor --bootloader --build
cargo run -p aicfwc -- --board d13x-nor --app app-blinky --build
cargo run -p aicfwc -- --board d13x-nor --app app-audio --build
cargo run -p aicfwc -- --board d21x-nand --bootloader --build
cargo run -p aicfwc -- --board d21x-nand --app app-blinky --build
cargo run -p aicfwc -- --board d21x-nand --app app-audio --build
cargo run -p aicfwc -- --board d211b-demov2 --bootloader --build
```

`--build` builds the packages the image needs; without it already-built
artifacts are packed. Output goes to `<target-dir>/<triple>/<profile>/<app>-out/`.

`app-sdcard` and `app-audio` are declared by `d13x-nor` and `d21x-nand`; the
`*-quad-dma` presets only declare `app-blinky`.

Out-of-tree presets: `--toml <file>`, or `AICFW_BOARDS_DIR` for `--board`.
Components use `features` for their own package and optional `pbp_features`
for `pbp_package`; the latter defaults to `features`.

Manual `app-bootloader` / `pbp-common` Cargo builds use the chip default
preset (`d13x-nor`, `d21x-nand`) unless `AICFW_PRESET` names another board
or preset path. `aicfwc --build` sets that variable automatically.

The schema and validation rules are in [`aicfwc/src/preset.rs`](../aicfwc/src/preset.rs)
and `aicfwc/src/preset/`.

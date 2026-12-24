//! Generic SD/block-device FAT `fw_dynamic` SBI boot path.
//!
//! This module is intentionally chip-agnostic: SoC-specific memory defaults,
//! SD controller initialization, and pre-OS clock setup are provided by the
//! active chip module through [`platform::SbiPlatform`].
//!
//! When `feature = "sd-sbi"` is enabled, `Role::Boot` takes this path directly
//! instead of the on-flash M-mode application boot path:
//! 1. Scans MBR/GPT partitions on the supplied [`SyncBlockDevice`] for a FAT
//!    volume (FAT12 / FAT16 / FAT32 / EFI System Partition) and mounts it
//!    read-only.
//! 2. Optionally parses `/boot.cfg` (`key = value`) for custom filenames, load
//!    addresses, or `dram_size` override; otherwise uses
//!    [`platform::SbiPlatform::LAYOUT`].
//! 3. Resolves DRAM capacity from hardware detection, `/boot.cfg`, and the DTB
//!    `/memory` node, then streams the SBI binary, Flattened Device Tree (DTB),
//!    and S-mode payload into validated physical DRAM.
//! 4. Validates the FDT header (`0xd00dfeed` + `totalsize`) and inspects the
//!    optional RISC-V Linux `Image` header (`RSC\x05`).
//! 5. Unmounts FAT, releases USB and the SD controller, prepares SoC clocks via
//!    [`platform::SbiPlatform::prepare_os_clocks`], publishes
//!    [`FwDynamicInfo`](artinchip_hal::system::FwDynamicInfo) v2, and
//!    transfers control via [`system::jump_to_sbi`].
//!
//! On any missing media or invalid boot artifact, logs the failure, resets the
//! SD controller, and halts cleanly. This is a dedicated S-mode boot path: it
//! does not fall back to the on-flash M-mode application.
//!
//! Module layout:
//! - [`platform`]: [`MemRange`], [`SbiMemoryLayout`], [`SbiPlatform`] trait.
//! - [`config`]: `/boot.cfg` parsing and load-target validation (`BootSpec`).
//! - [`fat`]: partition/FAT plumbing and validated DRAM streaming helpers.
//! - [`fdt`]: `/memory` size lookup from a loaded DTB.
//! - [`stage`]: the staging orchestration and `boot_from_block_device` entry.

mod config;
mod fat;
mod fdt;
mod platform;
mod stage;

pub use platform::{MemRange, SbiMemoryLayout, SbiPlatform};
pub use stage::boot_from_block_device;

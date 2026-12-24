//! FAT volume discovery, file streaming into DRAM, and image-header checks.
//!
//! Every write to DRAM goes through [`load_file_to_dram`], which re-checks the
//! destination chunk against the DRAM window, the running bootloader
//! reservation, and every previously staged image before the copy. DTB and
//! RISC-V Linux `Image` headers are validated after streaming.

use core::ops::ControlFlow;

use artinchip_hal::types::DmaBuffer;
use artinchip_rt::sync::StaticSlot;
use hadris::fat::embedded::MountToken;
use hadris::fat::embedded::sync::Fat as SyncFat;
use hadris::fs::OpenOptions;
use hadris::part::gpt::types as gpt_types;
use hadris::part::{MbrType, Partition as PartEntry, PartitionKind, sync as part};
use hadris::storage::sync::BlockDevice as SyncBlockDevice;
use log::{info, warn};

use super::fdt::FDT_MAGIC;
use super::platform::MemRange;

/// Minimum FDT v17 header size.
const FDT_MIN_HEADER_BYTES: usize = 40;

/// RISC-V Linux `Image` header constants (`Documentation/riscv/boot-image-header.rst`).
const LINUX_RISCV_HEADER_MIN_BYTES: usize = 64;
const LINUX_RISCV_MAGIC_LEGACY: &[u8; 8] = b"RISCV\0\0\0";
const LINUX_RISCV_MAGIC2: &[u8; 4] = b"RSC\x05";

/// DMA-aligned file streaming buffer (64 KiB per FAT read).
const STAGING_BYTES: usize = 64 * 1024;

static STAGING_BUF: StaticSlot<DmaBuffer<STAGING_BYTES>> = StaticSlot::new(DmaBuffer::new());

/// Typed errors returned while streaming a boot file from FAT into DRAM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LoadError {
    NotFound,
    FatRead,
    Empty,
    SizeOverflow,
    ExceedsSlotLimit,
    AddressOverflow,
    OutsideDram,
    OverlapsBootloader,
    OverlapsImage,
}

impl core::fmt::Display for LoadError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::NotFound => "file not found",
            Self::FatRead => "FAT read error",
            Self::Empty => "file is empty",
            Self::SizeOverflow => "file size overflow",
            Self::ExceedsSlotLimit => "file exceeds slot limit",
            Self::AddressOverflow => "destination address overflow",
            Self::OutsideDram => "destination outside configured DRAM",
            Self::OverlapsBootloader => "destination overlaps running bootloader",
            Self::OverlapsImage => "destination overlaps another boot image or SBI reserve",
        })
    }
}

/// Returns `true` for MBR/GPT partition types a FAT volume may live on.
pub(super) fn is_fat_partition(part: &PartEntry) -> bool {
    match part.kind() {
        PartitionKind::Mbr(ty) => matches!(
            ty,
            MbrType::FAT12
                | MbrType::FAT16_SMALL
                | MbrType::FAT16
                | MbrType::FAT32
                | MbrType::FAT32_LBA
                | MbrType::FAT16_LBA
                | MbrType::EFI_SYSTEM
        ),
        PartitionKind::Gpt(guid) => guid == gpt_types::BASIC_DATA || guid == gpt_types::EFI_SYSTEM,
        _ => false,
    }
}

/// Mounted FAT volume type used by the boot path: a FAT over a partition window.
pub(super) type MountedFat<'mount, D> = SyncFat<'mount, hadris::storage::Partition<D>, 4>;

/// Open the first FAT partition found on `card` and hand it to `f`.
///
/// The closure receives the mounted (read-only) FAT volume plus the staging
/// buffer, and its result is returned after a clean unmount.
pub(super) fn with_mounted_fat<D, T>(
    mut card: D,
    f: impl FnOnce(&mut MountedFat<'_, D>, &mut [u8]) -> Result<T, &'static str>,
) -> Result<T, &'static str>
where
    D: SyncBlockDevice,
{
    let mut fat_entry = None;
    if let Err(err) = part::scan(&mut card, |entry| {
        if is_fat_partition(&entry) {
            fat_entry = Some(entry);
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    }) {
        warn!("sbi-boot: partition scan failed ({err})");
        return Err("partition scan failed");
    }

    let Some(entry) = fat_entry else {
        return Err("no FAT partition on storage device");
    };

    let window = part::open(card, &entry).map_err(|err| {
        warn!("sbi-boot: failed to open FAT partition ({err})");
        "failed to open FAT partition"
    })?;

    let mut token = MountToken::new();
    let mut fat = SyncFat::mount(window, &mut token).map_err(|err| {
        warn!("sbi-boot: failed to mount FAT volume ({err})");
        "failed to mount FAT volume"
    })?;

    let fs_info = fat.info();
    info!(
        "sbi-boot: mounted {:?} volume (cluster {} B)",
        fs_info.kind(),
        fs_info.cluster_size()
    );

    let staging = STAGING_BUF.take().as_mut_slice();
    let result = f(&mut fat, staging);
    let _ = fat.unmount();
    result
}

/// Read an optional small UTF-8 file from the FAT root directory.
///
/// Returns `Err` when the file exists but cannot be read completely into `buf`.
pub(super) fn read_optional_text<D>(
    fat: &mut SyncFat<'_, D, 4>,
    name: &str,
    buf: &mut [u8],
) -> Result<Option<usize>, &'static str>
where
    D: SyncBlockDevice,
{
    let root = fat.root();
    let Ok(file) = fat.open(root, name, OpenOptions::new().read()) else {
        return Ok(None);
    };
    let mut total = 0usize;
    let result = loop {
        if total == buf.len() {
            let mut extra = [0u8; 1];
            break match fat.read(&file, &mut extra) {
                Ok(0) => Ok(Some(total)),
                Ok(_) => Err("boot.cfg exceeds the 2048-byte limit"),
                Err(_) => Err("failed to read boot.cfg"),
            };
        }
        match fat.read(&file, &mut buf[total..]) {
            Ok(0) => break Ok(Some(total)),
            Ok(n) => total += n,
            Err(_) => break Err("failed to read boot.cfg"),
        }
    };
    let _ = fat.close(file);
    result
}

/// Open, stream, and close a file from the FAT root directory into DRAM.
#[allow(clippy::too_many_arguments)]
pub(super) fn load_file_to_dram<D>(
    fat: &mut SyncFat<'_, D, 4>,
    name: &str,
    dst_addr: usize,
    max_len: usize,
    dram: MemRange,
    bootloader_reserved: MemRange,
    occupied: &[MemRange],
    staging: &mut [u8],
) -> Result<usize, LoadError>
where
    D: SyncBlockDevice,
{
    let root = fat.root();
    let file = fat
        .open(root, name, OpenOptions::new().read())
        .map_err(|_| LoadError::NotFound)?;

    let result = (|| -> Result<usize, LoadError> {
        let mut total = 0usize;
        loop {
            let n = match fat.read(&file, staging) {
                Ok(0) => break,
                Ok(n) => n,
                Err(_) => return Err(LoadError::FatRead),
            };

            let new_total = total.checked_add(n).ok_or(LoadError::SizeOverflow)?;
            if new_total > max_len {
                return Err(LoadError::ExceedsSlotLimit);
            }

            let chunk_range = dst_addr
                .checked_add(total)
                .and_then(|start| MemRange::from_len(start, n))
                .ok_or(LoadError::AddressOverflow)?;
            if !chunk_range.within(dram) {
                return Err(LoadError::OutsideDram);
            }
            if chunk_range.overlaps(bootloader_reserved) {
                return Err(LoadError::OverlapsBootloader);
            }
            if occupied.iter().any(|r| chunk_range.overlaps(*r)) {
                return Err(LoadError::OverlapsImage);
            }

            // SAFETY: `chunk_range` is verified inside initialized DRAM, disjoint
            // from the running bootloader and every other reserved/loaded image.
            unsafe {
                core::ptr::copy_nonoverlapping(staging.as_ptr(), chunk_range.start as *mut u8, n);
            }
            total = new_total;
        }

        if total == 0 {
            return Err(LoadError::Empty);
        }
        Ok(total)
    })();

    let _ = fat.close(file);
    result
}

/// Validate a Flattened Device Tree (DTB) header in DRAM.
pub(super) fn validate_dtb(
    addr: usize,
    loaded_len: usize,
    max_dtb_bytes: usize,
) -> Result<usize, &'static str> {
    if loaded_len < FDT_MIN_HEADER_BYTES {
        return Err("DTB smaller than 40-byte header");
    }
    // SAFETY: Caller loaded `loaded_len >= 40` bytes into validated DRAM at `addr`.
    let header = unsafe { core::slice::from_raw_parts(addr as *const u8, FDT_MIN_HEADER_BYTES) };
    let magic = u32::from_be_bytes([header[0], header[1], header[2], header[3]]);
    if magic != FDT_MAGIC {
        return Err("invalid FDT magic (expected 0xd00dfeed)");
    }
    let totalsize = u32::from_be_bytes([header[4], header[5], header[6], header[7]]) as usize;
    if totalsize < FDT_MIN_HEADER_BYTES || totalsize > loaded_len || totalsize > max_dtb_bytes {
        return Err("invalid FDT totalsize");
    }
    Ok(totalsize)
}

/// Inspect the optional RISC-V Linux `Image` boot header (`magic2 = "RSC\x05"`).
///
/// Returns the header `image_size` when the payload is a Linux Image, so the
/// caller can reserve the decompressed/runtime span. Non-Linux S-mode payloads
/// (e.g. RT-Thread Smart, ArceOS, U-Boot S-mode, seL4) are still booted after a
/// diagnostic warning.
pub(super) fn inspect_payload_header(addr: usize, loaded_len: usize) -> Option<usize> {
    if loaded_len < LINUX_RISCV_HEADER_MIN_BYTES {
        warn!("sbi-boot: payload smaller than 64 bytes; booting as raw S-mode binary");
        return None;
    }
    // SAFETY: Caller loaded `loaded_len >= 64` bytes into validated DRAM at `addr`.
    let hdr =
        unsafe { core::slice::from_raw_parts(addr as *const u8, LINUX_RISCV_HEADER_MIN_BYTES) };
    let text_offset = u64::from_le_bytes([
        hdr[8], hdr[9], hdr[10], hdr[11], hdr[12], hdr[13], hdr[14], hdr[15],
    ]);
    let image_size = u64::from_le_bytes([
        hdr[16], hdr[17], hdr[18], hdr[19], hdr[20], hdr[21], hdr[22], hdr[23],
    ]);
    let magic = &hdr[0x30..0x38];
    let magic2 = &hdr[0x38..0x3C];

    if magic2 == LINUX_RISCV_MAGIC2 || magic == LINUX_RISCV_MAGIC_LEGACY {
        info!(
            "sbi-boot: verified RISC-V Linux Image (text_offset={:#x}, image_size={} KiB)",
            text_offset,
            image_size / 1024
        );
        usize::try_from(image_size).ok().filter(|&size| size != 0)
    } else {
        warn!(
            "sbi-boot: payload lacks Linux RISC-V header ('RSC\\x05'); booting as generic S-mode OS"
        );
        None
    }
}

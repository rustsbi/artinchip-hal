//! Types shared across the `sd-sbi` boot path submodules.
//!
//! [`MemRange`] models the half-open physical intervals used for overlap
//! checking; [`SbiMemoryLayout`] is the chip-provided default DRAM plan; and
//! [`SbiPlatform`] is the single seam a new ArtInChip chip family implements
//! to enable `feature = "sd-sbi"`.

use artinchip_hal::cmu::{ClockTree, Cmu};

/// Half-open physical address interval `[start, end)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemRange {
    pub start: usize,
    pub end: usize,
}

impl MemRange {
    /// Construct `[start, end)`.
    pub const fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    /// Construct `[start, start + len)` with overflow checking.
    pub const fn from_len(start: usize, len: usize) -> Option<Self> {
        match start.checked_add(len) {
            Some(end) => Some(Self { start, end }),
            None => None,
        }
    }

    /// Returns `true` if `self` lies completely inside `bounds`.
    pub const fn within(self, bounds: Self) -> bool {
        self.start >= bounds.start && self.end <= bounds.end && self.start <= self.end
    }

    /// Returns `true` if `self` and `other` share at least one byte.
    pub const fn overlaps(self, other: Self) -> bool {
        self.start < other.end && other.start < self.end
    }
}

/// Static DRAM layout and default boot filenames provided by a chip module.
#[derive(Clone, Copy, Debug)]
pub struct SbiMemoryLayout {
    /// Physical base address of DRAM.
    pub dram_base: usize,
    /// Default physical DRAM size in bytes (overridable via `dram_size` in `/boot.cfg`).
    pub default_dram_size: usize,
    /// Physical DRAM window reserved for the updater staging slot and running bootloader.
    pub bootloader_reserved: MemRange,
    /// 4 KiB-aligned address where [`FwDynamicInfo`](artinchip_hal::system::FwDynamicInfo) v2 is written.
    pub dynamic_info_addr: usize,
    /// Default load address of the next-stage S-mode payload (2 MiB-aligned).
    pub default_kernel_addr: usize,
    /// Default load address of the Flattened Device Tree Blob (4 KiB-aligned).
    pub default_dtb_addr: usize,
    /// Default load address of the SBI firmware image (4 KiB-aligned).
    pub default_sbi_addr: usize,
    /// Runtime footprint reserved for the SBI firmware (text + data + BSS + heap + stack).
    pub sbi_runtime_reserve: usize,
    /// Maximum file size accepted for the S-mode payload.
    pub max_kernel_bytes: usize,
    /// Maximum file size accepted for the DTB.
    pub max_dtb_bytes: usize,
    /// Maximum on-disk file size accepted for the SBI binary.
    pub max_sbi_bytes: usize,
    /// Default SBI firmware filename in the FAT root directory.
    pub default_sbi_file: &'static str,
    /// Default DTB filename in the FAT root directory.
    pub default_dtb_file: &'static str,
    /// Default S-mode payload filename in the FAT root directory.
    pub default_kernel_file: &'static str,
}

/// Chip-specific memory layout and hardware hand-off hooks for the SD-SBI boot
/// path.
///
/// Implementing this trait in a SoC module (e.g. `crate::d21x`) is all that is
/// required to enable `feature = "sd-sbi"` on a new ArtInChip chip family.
pub trait SbiPlatform {
    /// Default DRAM layout and filenames for this chip/board.
    const LAYOUT: SbiMemoryLayout;

    /// Boot hart ID passed to SBI in `a0` and recorded in
    /// [`FwDynamicInfo::boot_hart`](artinchip_hal::system::FwDynamicInfo).
    const BOOT_HART_ID: usize = 0;

    /// Configure SoC bus clocks/PLLs expected by the next-stage S-mode OS before
    /// handing off to SBI.
    fn prepare_os_clocks(clocks: &ClockTree, cmu: &mut Cmu) {
        let _ = (clocks, cmu);
    }

    /// Reset and gate the SD/storage controller used during boot probing so the
    /// next-stage OS initializes it cleanly.
    fn release_sd_controller(cmu: &mut Cmu);
}

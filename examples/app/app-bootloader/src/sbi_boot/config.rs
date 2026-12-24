//! `/boot.cfg` parsing and boot-target validation.
//!
//! [`BootSpec`] starts from the chip-provided [`SbiMemoryLayout`] defaults and
//! accepts optional `key = value` overrides from the FAT root directory, then
//! [`BootSpec::validate`] proves alignment, DRAM containment, and non-overlap
//! of every reserved window before any byte is streamed into DRAM.

use heapless::String;
use log::warn;

use super::platform::{MemRange, SbiMemoryLayout};

/// Alignment requirements enforced on `boot.cfg` load addresses.
pub(super) const PAGE_ALIGN: usize = 4 * 1024;
pub(super) const KERNEL_ALIGN: usize = 2 * 1024 * 1024;

/// Size of the `fw_dynamic` v2 hand-off reservation window (one 4 KiB page).
pub(super) const DYNAMIC_INFO_WINDOW_BYTES: usize = 4 * 1024;

/// Resolved boot filenames, load addresses, and DRAM bounds (defaults + optional `/boot.cfg`).
pub(super) struct BootSpec {
    pub(super) sbi_file: String<64>,
    pub(super) dtb_file: String<64>,
    pub(super) kernel_file: String<64>,
    pub(super) sbi_addr: usize,
    pub(super) dtb_addr: usize,
    pub(super) kernel_addr: usize,
    pub(super) dram_size: usize,
    pub(super) dram_size_overridden: bool,
}

impl BootSpec {
    pub(super) fn from_layout(layout: &SbiMemoryLayout) -> Self {
        let mut sbi_file = String::new();
        let mut dtb_file = String::new();
        let mut kernel_file = String::new();
        let _ = sbi_file.push_str(layout.default_sbi_file);
        let _ = dtb_file.push_str(layout.default_dtb_file);
        let _ = kernel_file.push_str(layout.default_kernel_file);
        Self {
            sbi_file,
            dtb_file,
            kernel_file,
            sbi_addr: layout.default_sbi_addr,
            dtb_addr: layout.default_dtb_addr,
            kernel_addr: layout.default_kernel_addr,
            dram_size: layout.default_dram_size,
            dram_size_overridden: false,
        }
    }

    /// Apply optional `key = value` overrides from `/boot.cfg`.
    pub(super) fn apply_config(&mut self, text: &str) -> Result<(), &'static str> {
        for raw_line in text.lines() {
            let line = raw_line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let Some((raw_key, raw_val)) = line.split_once('=') else {
                return Err("malformed boot.cfg line");
            };
            let key = raw_key.trim();
            let val = raw_val.trim().trim_matches('"');
            match key {
                "sbi" => set_name(&mut self.sbi_file, val)?,
                "dtb" => set_name(&mut self.dtb_file, val)?,
                "kernel" => set_name(&mut self.kernel_file, val)?,
                "sbi_addr" => self.sbi_addr = parse_usize(val).ok_or("invalid boot.cfg integer")?,
                "dtb_addr" => self.dtb_addr = parse_usize(val).ok_or("invalid boot.cfg integer")?,
                "kernel_addr" => {
                    self.kernel_addr = parse_usize(val).ok_or("invalid boot.cfg integer")?
                }
                "dram_size" => {
                    self.dram_size = parse_usize(val).ok_or("invalid boot.cfg integer")?;
                    self.dram_size_overridden = true;
                }
                _ => warn!("sbi-boot: unknown boot.cfg key {key:?}"),
            }
        }
        Ok(())
    }

    /// Clamp the working DRAM size to hardware / DTB limits.
    pub(super) fn constrain_dram_size(
        &mut self,
        hardware_bytes: Option<usize>,
        dtb_bytes: Option<usize>,
    ) -> Result<(), &'static str> {
        if let Some(hardware) = hardware_bytes {
            if hardware == 0 {
                return Err("detected DRAM size is zero");
            }
            if self.dram_size > hardware {
                if self.dram_size_overridden {
                    return Err("boot.cfg dram_size exceeds detected DRAM");
                }
                self.dram_size = hardware;
            }
        }
        if let Some(dtb) = dtb_bytes {
            if dtb == 0 {
                return Err("DTB memory size is zero");
            }
            if dtb < self.dram_size {
                self.dram_size = dtb;
            }
        }
        if self.dram_size == 0 {
            return Err("dram_size must be non-zero");
        }
        Ok(())
    }

    /// Validate alignment, DRAM containment, and non-overlap of configured targets.
    pub(super) fn validate(&self, layout: &SbiMemoryLayout) -> Result<MemRange, &'static str> {
        if self.dram_size == 0 {
            return Err("dram_size must be non-zero");
        }
        let dram = MemRange::from_len(layout.dram_base, self.dram_size)
            .ok_or("dram_base + dram_size overflow")?;

        if !self.sbi_addr.is_multiple_of(PAGE_ALIGN) {
            return Err("sbi_addr must be 4 KiB aligned");
        }
        if !self.dtb_addr.is_multiple_of(PAGE_ALIGN) {
            return Err("dtb_addr must be 4 KiB aligned");
        }
        if !self.kernel_addr.is_multiple_of(KERNEL_ALIGN) {
            return Err("kernel_addr must be 2 MiB aligned");
        }
        if self.sbi_file.is_empty() || self.dtb_file.is_empty() || self.kernel_file.is_empty() {
            return Err("boot filenames must not be empty");
        }

        let sbi_slot = MemRange::from_len(self.sbi_addr, layout.sbi_runtime_reserve)
            .ok_or("sbi_addr + sbi_runtime_reserve overflow")?;
        if !sbi_slot.within(dram) {
            return Err("SBI runtime slot extends outside DRAM");
        }
        if sbi_slot.overlaps(layout.bootloader_reserved) {
            return Err("SBI runtime slot overlaps running bootloader");
        }

        let dyn_range = MemRange::from_len(layout.dynamic_info_addr, DYNAMIC_INFO_WINDOW_BYTES)
            .ok_or("dynamic_info_addr overflow")?;
        if !dyn_range.within(dram) || dyn_range.overlaps(layout.bootloader_reserved) {
            return Err("dynamic_info_addr outside usable DRAM");
        }
        if sbi_slot.overlaps(dyn_range) {
            return Err("SBI runtime slot overlaps fw_dynamic record");
        }

        let dtb_slot = MemRange::from_len(self.dtb_addr, layout.max_dtb_bytes)
            .ok_or("dtb_addr + max_dtb_bytes overflow")?;
        if !dtb_slot.within(dram) {
            return Err("DTB slot extends outside DRAM");
        }
        if dtb_slot.overlaps(layout.bootloader_reserved)
            || dtb_slot.overlaps(sbi_slot)
            || dtb_slot.overlaps(dyn_range)
        {
            return Err("DTB slot overlaps a reserved boot window");
        }

        let kernel_slot = MemRange::from_len(self.kernel_addr, layout.max_kernel_bytes)
            .ok_or("kernel_addr + max_kernel_bytes overflow")?;
        if !kernel_slot.within(dram) {
            return Err("kernel slot extends outside DRAM");
        }
        if kernel_slot.overlaps(layout.bootloader_reserved)
            || kernel_slot.overlaps(sbi_slot)
            || kernel_slot.overlaps(dyn_range)
            || kernel_slot.overlaps(dtb_slot)
        {
            return Err("kernel slot overlaps a reserved boot window");
        }

        Ok(dram)
    }
}

fn set_name(dst: &mut String<64>, value: &str) -> Result<(), &'static str> {
    let value = value.trim_start_matches('/');
    if value.is_empty()
        || value.len() > 64
        || value.contains('/')
        || value.contains('\\')
        || value == "."
        || value == ".."
    {
        return Err("boot.cfg filename must be a FAT root basename");
    }
    dst.clear();
    dst.push_str(value)
        .map_err(|_| "boot.cfg filename must be a FAT root basename")
}

fn parse_usize(s: &str) -> Option<usize> {
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        usize::from_str_radix(hex, 16).ok()
    } else {
        s.parse::<usize>().ok()
    }
}

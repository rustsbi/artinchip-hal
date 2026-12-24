//! Staging orchestration: SBI + DTB + S-mode payload hand-off sequence.

use artinchip_hal::cmu::{ClockTree, Cmu};
use artinchip_hal::system::{self, FwDynamicInfo};
use artinchip_hal::usbdrd::device::UsbDev;
use hadris::fat::embedded::sync::Fat as SyncFat;
use hadris::storage::sync::BlockDevice as SyncBlockDevice;
use log::{error, info};

use super::config::{BootSpec, DYNAMIC_INFO_WINDOW_BYTES};
use super::fat::{load_file_to_dram, read_optional_text, validate_dtb, with_mounted_fat};
use super::fdt::memory_size;
use super::platform::{MemRange, SbiMemoryLayout, SbiPlatform};

/// Optional root-directory configuration file name.
const DEFAULT_CFG_FILE: &str = "boot.cfg";
/// Maximum accepted `/boot.cfg` size (loaded into the shared staging buffer).
const MAX_CONFIG_BYTES: usize = 2048;
/// Temporary DTB window used to read `/memory` before the final layout is known.
const DTB_PROBE_ALIGN: usize = 2 * 1024 * 1024;

/// Validated boot images staged in DRAM and ready for SBI hand-off.
struct PreparedBoot {
    sbi_addr: usize,
    sbi_len: usize,
    dtb_addr: usize,
    dtb_totalsize: usize,
    kernel_addr: usize,
    kernel_len: usize,
}

/// Load `/boot.cfg` (if present) into `staging` and apply its overrides to `spec`.
fn apply_boot_cfg<D>(
    fat: &mut SyncFat<'_, D, 4>,
    spec: &mut BootSpec,
    staging: &mut [u8],
) -> Result<(), &'static str>
where
    D: SyncBlockDevice,
{
    let Some(cfg_len) =
        read_optional_text(fat, DEFAULT_CFG_FILE, &mut staging[..MAX_CONFIG_BYTES])?
    else {
        return Ok(());
    };
    let text =
        core::str::from_utf8(&staging[..cfg_len]).map_err(|_| "boot.cfg is not valid UTF-8")?;
    info!("sbi-boot: applying /{DEFAULT_CFG_FILE} ({cfg_len} bytes)");
    spec.apply_config(text)
}

/// Load the DTB into a temporary DRAM window, then parse `/memory`.
fn probe_dtb_memory<D>(
    fat: &mut SyncFat<'_, D, 4>,
    spec: &BootSpec,
    layout: &SbiMemoryLayout,
    hardware_dram: MemRange,
    staging: &mut [u8],
) -> Result<Option<usize>, &'static str>
where
    D: SyncBlockDevice,
{
    let probe_addr = layout.dram_base;
    if !probe_addr.is_multiple_of(DTB_PROBE_ALIGN) {
        return Err("DRAM base is not 2 MiB aligned");
    }
    let dtb_len = load_file_to_dram(
        fat,
        &spec.dtb_file,
        probe_addr,
        layout.max_dtb_bytes,
        hardware_dram,
        layout.bootloader_reserved,
        &[],
        staging,
    )
    .map_err(|err| {
        error!("sbi-boot: failed to probe /{}: {err}", spec.dtb_file);
        "failed to load DTB"
    })?;
    let totalsize = validate_dtb(probe_addr, dtb_len, layout.max_dtb_bytes).map_err(|err| {
        error!("sbi-boot: invalid DTB /{}: {err}", spec.dtb_file);
        "invalid DTB header"
    })?;
    Ok(memory_size(probe_addr, totalsize))
}

/// Load SBI firmware, then DTB, then the S-mode payload into validated DRAM.
fn stage_images<D>(
    fat: &mut SyncFat<'_, D, 4>,
    spec: &BootSpec,
    layout: &SbiMemoryLayout,
    dram: MemRange,
    dyn_range: MemRange,
    staging: &mut [u8],
) -> Result<PreparedBoot, &'static str>
where
    D: SyncBlockDevice,
{
    let sbi_len = load_file_to_dram(
        fat,
        &spec.sbi_file,
        spec.sbi_addr,
        layout.max_sbi_bytes,
        dram,
        layout.bootloader_reserved,
        &[dyn_range],
        staging,
    )
    .map_err(|err| {
        error!("sbi-boot: failed to load /{}: {err}", spec.sbi_file);
        "failed to load SBI firmware"
    })?;

    let sbi_reserved_len = sbi_len.max(layout.sbi_runtime_reserve);
    let sbi_range =
        MemRange::from_len(spec.sbi_addr, sbi_reserved_len).ok_or("SBI runtime range overflow")?;
    info!(
        "sbi-boot: loaded /{} ({} bytes, reserve {} KiB) -> {:#010x}",
        spec.sbi_file,
        sbi_len,
        sbi_reserved_len / 1024,
        spec.sbi_addr
    );

    let dtb_len = load_file_to_dram(
        fat,
        &spec.dtb_file,
        spec.dtb_addr,
        layout.max_dtb_bytes,
        dram,
        layout.bootloader_reserved,
        &[dyn_range, sbi_range],
        staging,
    )
    .map_err(|err| {
        error!("sbi-boot: failed to load /{}: {err}", spec.dtb_file);
        "failed to load DTB"
    })?;
    let dtb_totalsize =
        validate_dtb(spec.dtb_addr, dtb_len, layout.max_dtb_bytes).map_err(|err| {
            error!("sbi-boot: invalid DTB /{}: {err}", spec.dtb_file);
            "invalid DTB header"
        })?;
    let dtb_range = MemRange::from_len(spec.dtb_addr, dtb_len).ok_or("DTB range overflow")?;
    info!(
        "sbi-boot: loaded /{} ({} bytes, totalsize={}) -> {:#010x}",
        spec.dtb_file, dtb_len, dtb_totalsize, spec.dtb_addr
    );

    let kernel_len = load_file_to_dram(
        fat,
        &spec.kernel_file,
        spec.kernel_addr,
        layout.max_kernel_bytes,
        dram,
        layout.bootloader_reserved,
        &[dyn_range, sbi_range, dtb_range],
        staging,
    )
    .map_err(|err| {
        error!("sbi-boot: failed to load /{}: {err}", spec.kernel_file);
        "failed to load S-mode payload"
    })?;
    info!(
        "sbi-boot: loaded /{} ({} bytes) -> {:#010x}",
        spec.kernel_file, kernel_len, spec.kernel_addr
    );
    if let Some(image_size) = super::fat::inspect_payload_header(spec.kernel_addr, kernel_len) {
        let runtime = image_size.max(kernel_len);
        let kernel_runtime =
            MemRange::from_len(spec.kernel_addr, runtime).ok_or("kernel image_size overflow")?;
        if !kernel_runtime.within(dram)
            || kernel_runtime.overlaps(layout.bootloader_reserved)
            || kernel_runtime.overlaps(sbi_range)
            || kernel_runtime.overlaps(dtb_range)
            || kernel_runtime.overlaps(dyn_range)
        {
            return Err("Linux Image runtime span overlaps a reserved boot window");
        }
    }

    Ok(PreparedBoot {
        sbi_addr: spec.sbi_addr,
        sbi_len,
        dtb_addr: spec.dtb_addr,
        dtb_totalsize,
        kernel_addr: spec.kernel_addr,
        kernel_len,
    })
}

/// Mount the first FAT partition on `card` and stage SBI + DTB + S-mode payload in DRAM.
fn stage_from_fat<P, D>(
    card: D,
    hardware_bytes: Option<usize>,
) -> Result<PreparedBoot, &'static str>
where
    P: SbiPlatform,
    D: SyncBlockDevice,
{
    with_mounted_fat(card, |fat, staging| {
        let layout = &P::LAYOUT;
        let mut spec = BootSpec::from_layout(layout);
        apply_boot_cfg(fat, &mut spec, staging)?;

        // Keep the temporary DTB probe inside detected DRAM before `/memory` is known.
        let probe_bytes = match hardware_bytes {
            Some(0) => return Err("detected DRAM size is zero"),
            Some(hardware) => spec.dram_size.min(hardware),
            None => spec.dram_size,
        };
        let probe_dram = MemRange::from_len(layout.dram_base, probe_bytes)
            .ok_or("dram_base + dram_size overflow")?;
        let dtb_bytes = probe_dtb_memory(fat, &spec, layout, probe_dram, staging)?;
        if let Some(dtb_bytes) = dtb_bytes {
            info!(
                "sbi-boot: DTB memory size {} MiB",
                dtb_bytes / (1024 * 1024)
            );
        }
        spec.constrain_dram_size(hardware_bytes, dtb_bytes)?;
        info!(
            "sbi-boot: using DRAM window {:#010x}..{:#010x}",
            layout.dram_base,
            layout.dram_base.saturating_add(spec.dram_size)
        );

        let dram = spec.validate(layout)?;
        let dyn_range = MemRange::from_len(layout.dynamic_info_addr, DYNAMIC_INFO_WINDOW_BYTES)
            .ok_or("dynamic_info_addr overflow")?;
        stage_images(fat, &spec, layout, dram, dyn_range, staging)
    })
}

/// Stage SBI + DTB + S-mode payload from `card` and hand off to SBI.
///
/// Never returns: hands off to SBI on success, or logs the error, resets the SD
/// controller, and halts on failure.
pub fn boot_from_block_device<P, D>(
    card: D,
    mut usb_dev: UsbDev,
    clocks: &ClockTree,
    cmu: &mut Cmu,
    hardware_dram_bytes: Option<usize>,
) -> !
where
    P: SbiPlatform,
    D: SyncBlockDevice,
{
    let prepared = match stage_from_fat::<P, D>(card, hardware_dram_bytes) {
        Ok(prepared) => prepared,
        Err(reason) => {
            error!("sbi-boot: cannot boot ({reason}), halting");
            P::release_sd_controller(cmu);
            system::halt()
        }
    };

    usb_dev.release(cmu);
    P::release_sd_controller(cmu);
    P::prepare_os_clocks(clocks, cmu);

    let dynamic_info_addr = P::LAYOUT.dynamic_info_addr;
    let dynamic_info = FwDynamicInfo::new_supervisor(prepared.kernel_addr, P::BOOT_HART_ID);
    // SAFETY: `dynamic_info_addr` was validated within DRAM and disjoint from
    // the bootloader, SBI runtime slot, DTB, and kernel payload.
    unsafe {
        dynamic_info.write_to(dynamic_info_addr);
    }

    info!("sbi-boot: handing off to SBI (fw_dynamic v2):");
    info!(
        "  SBI entry    : {:#010x} ({} bytes)",
        prepared.sbi_addr, prepared.sbi_len
    );
    info!(
        "  DTB (a1)     : {:#010x} ({} bytes)",
        prepared.dtb_addr, prepared.dtb_totalsize
    );
    info!("  Dynamic (a2) : {:#010x}", dynamic_info_addr);
    info!(
        "  Next stage   : {:#010x} (S-mode, {} bytes)",
        prepared.kernel_addr, prepared.kernel_len
    );

    // SAFETY: All boot images are validated in DRAM, peripherals are cleanly
    // released, and `jump_to_sbi` flushes caches and prepares core CSRs.
    unsafe {
        system::jump_to_sbi(
            prepared.sbi_addr,
            P::BOOT_HART_ID,
            prepared.dtb_addr,
            dynamic_info_addr,
        );
    }
}

//! Loader bring-up and hand-over.
//!
//! Covers both ArtInChip's native `"AIC "` loader chain ([`boot_from`],
//! [`boot_loader`], [`jump_to`]) and standard RISC-V OpenSBI / RustSBI
//! `fw_dynamic` v2 hand-off ([`FwDynamicInfo`], [`NextMode`], [`jump_to_sbi`]).

use core::convert::Infallible;
use core::sync::atomic::{Ordering, fence};

use super::image::{self, Error, Loader, ReadAt};
use crate::cache::dcache_clean_invalidate_range;

/// Privilege mode encoded in [`FwDynamicInfo::next_mode`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum NextMode {
    /// RISC-V User mode (U-mode).
    User = 0,
    /// RISC-V Supervisor mode (S-mode, used by Linux, RT-Thread Smart, ArceOS, U-Boot).
    Supervisor = 1,
    /// RISC-V Machine mode (M-mode).
    Machine = 3,
}

/// OpenSBI / RustSBI `fw_dynamic` v2 boot hand-off record passed in `a2`.
///
/// Binary layout matches `struct fw_dynamic_info` (`FW_DYNAMIC_INFO_VERSION_2`)
/// from the OpenSBI / RustSBI `fw_dynamic` specification on both RV32 and RV64.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct FwDynamicInfo {
    /// Magic signature (`0x4942_534f`, little-endian ASCII `"OSBI"`).
    pub magic: usize,
    /// Structure version (`2`).
    pub version: usize,
    /// Entry physical address of the next boot stage (e.g. Linux `Image`).
    pub next_addr: usize,
    /// Target privilege mode of the next stage (`0` = U, `1` = S, `3` = M).
    pub next_mode: usize,
    /// Implementation-specific SBI firmware options (`0` = default).
    pub options: usize,
    /// Preferred cold-boot hart ID ([`Self::BOOT_HART_ANY`] lets any hart boot).
    pub boot_hart: usize,
}

const _: () = assert!(core::mem::size_of::<FwDynamicInfo>() == 6 * core::mem::size_of::<usize>());

impl FwDynamicInfo {
    /// Standard OpenSBI / RustSBI `fw_dynamic` magic (`"OSBI"`).
    pub const MAGIC: usize = 0x4942_534f;
    /// Structure version 2 (includes `boot_hart`).
    pub const VERSION_2: usize = 2;
    /// Sentinel value allowing any available hart to perform cold boot.
    pub const BOOT_HART_ANY: usize = usize::MAX;

    /// Construct a `fw_dynamic` v2 record targeting `next_mode` at `next_addr`.
    pub const fn new(next_addr: usize, next_mode: NextMode, boot_hart: usize) -> Self {
        Self {
            magic: Self::MAGIC,
            version: Self::VERSION_2,
            next_addr,
            next_mode: next_mode as usize,
            options: 0,
            boot_hart,
        }
    }

    /// Construct a `fw_dynamic` v2 record targeting S-mode (Linux, RTOS, or U-Boot).
    pub const fn new_supervisor(next_addr: usize, boot_hart: usize) -> Self {
        Self::new(next_addr, NextMode::Supervisor, boot_hart)
    }

    /// Write this record to `dst` in RAM and clean/invalidate its cache line(s).
    ///
    /// # Panics
    /// Panics if `dst` is null or not aligned to `align_of::<Self>()`.
    ///
    /// # Safety
    /// `dst` must point to writable RAM outside live Rust allocations and must
    /// remain intact until the SBI firmware finishes reading it.
    pub unsafe fn write_to(self, dst: usize) {
        assert!(
            dst != 0 && dst.is_multiple_of(core::mem::align_of::<Self>()),
            "FwDynamicInfo destination address must be non-null and word-aligned"
        );
        unsafe {
            (dst as *mut Self).write_volatile(self);
            fence(Ordering::SeqCst);
            dcache_clean_invalidate_range(dst, core::mem::size_of::<Self>());
        }
    }
}

/// Spin forever after an unrecoverable boot-chain failure.
pub fn halt() -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Resolve, copy and jump to the AIC loader at `base` in `src`; never returns on
/// success.
///
/// # Safety
/// `base` must point at a valid AIC container whose loader load address is
/// writable, executable RAM.
pub unsafe fn boot_from(
    src: &mut impl ReadAt,
    base: u32,
    boot_param: u32,
    private_addr: *const u8,
    private_len: u32,
) -> Result<Infallible, Error> {
    let loader = image::resolve(src, base)?;
    unsafe { boot_loader(src, &loader, boot_param, private_addr, private_len) }
}

/// Copy a resolved `loader` and jump to it.
///
/// # Safety
/// See [`boot_from`].
pub unsafe fn boot_loader(
    src: &mut impl ReadAt,
    loader: &Loader,
    boot_param: u32,
    private_addr: *const u8,
    private_len: u32,
) -> Result<Infallible, Error> {
    image::load(src, loader)?;
    unsafe { dcache_clean_invalidate_range(loader.dst as usize, loader.length as usize) };
    unsafe { jump_to(loader.entry, boot_param, private_addr, private_len) }
}

/// Jump to an AIC boot-chain image at `entry` after flushing and disabling
/// caches and masking interrupts.
///
/// Caches are cleaned then disabled, the state the boot chain wants at hand-over;
/// interrupts are masked too, since `mstatus.MIE` and interrupt controller enables
/// survive the jump and the next image must not take one through this vector table.
///
/// # Safety
/// `entry` must point at executable code; this never returns.
#[cfg(any(target_arch = "riscv32", target_arch = "riscv64"))]
pub unsafe fn jump_to(entry: u32, boot_param: u32, private_addr: *const u8, private_len: u32) -> ! {
    unsafe {
        hand_off(
            HandOff::Aic,
            entry as usize,
            boot_param as usize,
            private_addr as usize,
            private_len as usize,
        )
    }
}

/// Non-RISC-V (host) stub: the boot chain is unreachable there.
///
/// # Safety
/// Never call this off the RISC-V boot chain.
#[cfg(not(any(target_arch = "riscv32", target_arch = "riscv64")))]
pub unsafe fn jump_to(
    _entry: u32,
    _boot_param: u32,
    _private_addr: *const u8,
    _private_len: u32,
) -> ! {
    unreachable!("jump_to is only implemented for RISC-V");
}

/// Hand off from an M-mode bootloader to an M-mode RISC-V SBI firmware
/// (e.g. unmodified upstream RustSBI or OpenSBI).
///
/// Passes `(a0 = hart_id, a1 = fdt_addr, a2 = dynamic_info_addr)` per the
/// `fw_dynamic` convention, masks interrupts, flushes caches, and applies any
/// active SoC pre-SBI core setup (XuanTie C906 CSRs and PLIC delegation on
/// `feature = "d21x"`).
///
/// # Safety
/// - `sbi_entry` must point to a valid SBI binary in executable RAM.
/// - `fdt_addr` must point to a valid FDT (or `0` if embedded in SBI).
/// - `dynamic_info_addr` must be `0` or point to an initialized [`FwDynamicInfo`].
/// - Never returns.
#[cfg(any(target_arch = "riscv32", target_arch = "riscv64"))]
pub unsafe fn jump_to_sbi(
    sbi_entry: usize,
    hart_id: usize,
    fdt_addr: usize,
    dynamic_info_addr: usize,
) -> ! {
    unsafe {
        hand_off(
            HandOff::Sbi,
            sbi_entry,
            hart_id,
            fdt_addr,
            dynamic_info_addr,
        )
    }
}

/// Non-RISC-V (host) stub: the SBI hand-off is unreachable there.
///
/// # Safety
/// Never call this off the RISC-V boot chain.
#[cfg(not(any(target_arch = "riscv32", target_arch = "riscv64")))]
pub unsafe fn jump_to_sbi(
    _sbi_entry: usize,
    _hart_id: usize,
    _fdt_addr: usize,
    _dynamic_info_addr: usize,
) -> ! {
    unreachable!("jump_to_sbi is only implemented for RISC-V");
}

/// Hand-off policy shared by [`jump_to`] and [`jump_to_sbi`].
#[cfg(any(target_arch = "riscv32", target_arch = "riscv64"))]
#[derive(Clone, Copy)]
enum HandOff {
    /// Native AIC loader: flush and disable I/D caches before jumping.
    Aic,
    /// OpenSBI / RustSBI `fw_dynamic`: clear `mie`/`mip`, keep caches enabled,
    /// and apply SoC-specific core/PLIC preparation for S-mode hand-off.
    Sbi,
}

#[cfg(any(target_arch = "riscv32", target_arch = "riscv64"))]
unsafe fn hand_off(mode: HandOff, entry: usize, a0: usize, a1: usize, a2: usize) -> ! {
    use xuantie_riscv::asm::{dcache_ciall, icache_iall};
    use xuantie_riscv::register::mhcr;

    unsafe {
        riscv::interrupt::disable();
        dcache_ciall();
        icache_iall();
        fence(Ordering::SeqCst);
        riscv::asm::fence_i();

        match mode {
            HandOff::Aic => {
                mhcr::clear_ie();
                mhcr::clear_de();
            }
            HandOff::Sbi => {
                core::arch::asm!("csrw mie, zero", "csrw mip, zero");

                #[cfg(target_arch = "riscv64")]
                {
                    core::arch::asm!("csrw satp, zero");
                    riscv::asm::sfence_vma_all();
                }

                // D21x (XuanTie C906): keep caches on, enable the T-Head ISA
                // and CLINT CSRs, and delegate PLIC access to S-mode. MAEE is
                // left untouched so SBI firmware can reconcile it with Svpbmt.
                #[cfg(all(target_arch = "riscv64", feature = "d21x"))]
                prepare_d21x_sbi_handoff();

                fence(Ordering::SeqCst);
                riscv::asm::fence_i();
            }
        }

        core::arch::asm!(
            "jr t0",
            in("a0") a0,
            in("a1") a1,
            in("a2") a2,
            in("t0") entry,
            options(noreturn, nomem, nostack),
        );
    }
}

/// Prepare a D21x C906 hart for SBI firmware.
///
/// # Safety
/// Must run in M-mode with interrupts masked, immediately before jumping to SBI.
#[cfg(all(target_arch = "riscv64", feature = "d21x"))]
unsafe fn prepare_d21x_sbi_handoff() {
    use core::sync::atomic::{Ordering, fence};
    use xuantie_riscv::register::{mhcr, mhint, mxstatus};

    /// D21x T-Head PLIC supervisor-access control register.
    const D21X_PLIC_CTRL: usize = 0x201f_fffc;

    unsafe {
        (D21X_PLIC_CTRL as *mut u32).write_volatile(1);
        fence(Ordering::SeqCst);

        mxstatus::set_theadisaee();
        mxstatus::set_clintee();
        mxstatus::set_ucme();
        mxstatus::set_mm();

        mhcr::set_ie();
        mhcr::set_de();
        mhcr::set_wa();
        mhcr::set_rs();
        mhcr::set_bpe();
        mhcr::set_btb();

        mhint::set_dpld();
        mhint::set_amr(mhint::AMR::After3Lines);
        mhint::set_ipld();
        mhint::set_iwpe();
        mhint::set_d_dis(mhint::PrefN::SixteenLines);
    }
}

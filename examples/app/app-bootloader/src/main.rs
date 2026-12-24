//! Second-stage bootloader and `USBUPG` firmware upgrade agent.
//!
//! Module layout:
//! - [`layout`]: on-flash partition table (generated from the board preset).
//! - [`storage`]: media-specific upgrade storage (`nor` / `nand` feature).
//! - [`d13x`] / [`d21x`]: chip wiring ([`BootChip`] impls, plus
//!   [`SbiPlatform`](sbi_boot::SbiPlatform) under `sd-sbi`).
//! - [`sbi_boot`]: chip-agnostic SD-card FAT `fw_dynamic` SBI boot path.
//! - [`flash_boot`]: on-flash M-mode application boot path.
//! - [`upgrade`]: USBUPG host-driven firmware upgrade agent.
#![no_std]
#![no_main]

#[cfg(all(feature = "d13x", feature = "d21x"))]
compile_error!("select exactly one chip feature: `d13x` or `d21x`");
#[cfg(not(any(feature = "d13x", feature = "d21x")))]
compile_error!("select a chip feature: `d13x` or `d21x`");
#[cfg(all(feature = "sd-sbi", not(feature = "d21x")))]
compile_error!("feature `sd-sbi` requires a chip with S-mode SBI boot support (currently `d21x`)");

#[cfg(feature = "d13x")]
mod d13x;
#[cfg(feature = "d21x")]
mod d21x;
mod flash_boot;
mod layout;
#[cfg(feature = "sd-sbi")]
mod sbi_boot;
mod storage;
mod upgrade;

use core::convert::Infallible;

use artinchip_hal::aic_upg::{AicUpgBuffers, StorageBackend};
use artinchip_hal::bind_interrupts;
use artinchip_hal::cmu::{ClockTree, Cmu};
#[cfg(feature = "dma")]
use artinchip_hal::dma::Dma;
use artinchip_hal::gtc::{CntFreq, GtcExt as _, TimerDelay};
use artinchip_hal::interrupt::InterruptSource as _;
use artinchip_hal::interrupt::typelevel::USB_DEV;
use artinchip_hal::qspi::{Qspi, QspiConfig, QuadSpiBus};
use artinchip_hal::sys_cfg::SocSysCfg;
use artinchip_hal::system::{self, Role};
use artinchip_hal::uart::{UartConfig, uart_logger_init};
use artinchip_hal::usbdrd::UsbPads;
use artinchip_hal::usbdrd::device::{UsbDev, UsbDevInterrupt};
use artinchip_hal::wdog::Wdog;
use artinchip_rt::sync::StaticSlot;
use artinchip_rt::{Peripherals, boot_entry, default_clk_tree, prelude::*};
use embedded_hal::digital::OutputPin;
use log::{debug, error};

#[cfg(feature = "d13x")]
use artinchip_rt::soc::d13x::GpioBPads;
#[cfg(feature = "d21x")]
use artinchip_rt::soc::d21x::GpioBPads;
#[cfg(feature = "d13x")]
use d13x::Board;
#[cfg(feature = "d21x")]
use d21x::Board;

use crate::storage::Storage;

bind_interrupts!(struct Irqs {
    USB_DEV => UsbDevInterrupt;
});

#[panic_handler]
fn panic(panic_info: &core::panic::PanicInfo) -> ! {
    error!("app-bootloader: PANIC: {panic_info}");
    system::halt()
}

/// Host-visible staging buffer size (`GET_MEM_BUF` / `WRITE`).
const SCRATCH_SIZE: usize = 4 * 1024;

/// Cache-line-aligned DMA/staging buffer (64 bytes covers both D13x and D21x).
#[repr(align(64))]
pub(crate) struct DmaBuf<const N: usize>(pub(crate) [u8; N]);

static SCRATCH: StaticSlot<DmaBuf<SCRATCH_SIZE>> = StaticSlot::new(DmaBuf([0; SCRATCH_SIZE]));
static UPG_BUFFERS: StaticSlot<AicUpgBuffers> = StaticSlot::new(AicUpgBuffers::new());

/// Session deadline policy for the USB upgrade loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostPolicy {
    /// Wait up to `ms` milliseconds for a host upgrade command, then try booting flash.
    Window { ms: u32 },
    /// Serve the host indefinitely with no timeout.
    Unbounded,
}

/// BootROM arguments forwarded to the booted application in `a0`/`a1`/`a2`.
#[derive(Clone, Copy)]
pub struct AppArguments<'a> {
    pub boot_param: BootParam,
    pub private: &'a [u8],
}

/// Hardware and storage handles passed to [`upgrade::upgrade_role`].
pub struct UpgradeContext<'a, St: StorageBackend, PAD: UsbPads<0> + 'static> {
    pub storage: &'a mut St,
    pub usb: UsbDev,
    pub pads: PAD,
    pub tick: TimerDelay<'static>,
    pub cmu: &'a mut Cmu,
    pub syscfg: &'a mut SocSysCfg,
    pub wdog: Wdog,
}

/// Chip-specific QSPI bus/pin mapping and USB hand-over hooks.
pub trait BootChip {
    /// QSPI bus built by the chip module, including any DMA wrapper.
    type Bus: QuadSpiBus + 'static;
    /// Chip-select pin driven by the flash driver.
    type Cs: OutputPin<Error = Infallible> + 'static;

    const HOST_POLICY: HostPolicy;

    fn init_bus(
        qspi0: Qspi<0>,
        gpiob: GpioBPads,
        #[cfg(feature = "dma")] dma: Dma,
        clocks: &ClockTree,
        cmu: &mut Cmu,
        config: QspiConfig,
    ) -> (Self::Bus, Self::Cs);

    fn before_usb(usb: &mut UsbDev, cmu: &mut Cmu) {
        let _ = (usb, cmu);
    }

    fn app_args(boot_param: BootParam, private: &[u8]) -> AppArguments<'_>;
}

/// Media storage type for chip `C`; `nor` / `nand` decides the flash driver.
pub type BoardStorage<C> = Storage<<C as BootChip>::Bus, <C as BootChip>::Cs>;

/// Boot an application from flash (`nor` / `nand` media).
#[cfg(not(feature = "sd-sbi"))]
fn boot_role<St: StorageBackend>(
    storage: &mut St,
    mut usb: UsbDev,
    cmu: &mut Cmu,
    args: AppArguments<'_>,
) -> ! {
    usb.release(cmu);

    let loader = {
        let mut src = flash_boot::StorageRead(storage);
        flash_boot::find_boot_app(&mut src)
    };
    let Some(loader) = loader else {
        error!("app-bootloader: No bootable app");
        system::halt();
    };
    let mut src = flash_boot::StorageRead(storage);
    // SAFETY: `find_boot_app` resolved a valid AIC payload.
    unsafe { flash_boot::boot_app(&mut src, &loader, &args) }
}

fn run<C: BootChip>(boot_param: BootParam, private_data: &[u8]) -> ! {
    #[cfg(feature = "sd-sbi")]
    let _ = private_data;
    USB_DEV::disable();

    let mut p = Peripherals::take();
    let clocks = default_clk_tree();

    let uart0_tx = p.gpioa.pa0.into_uart0_tx();
    let uart0_rx = p.gpioa.pa1.into_uart0_rx();
    let _uart0 = uart_logger_init(
        p.uart0,
        uart0_tx,
        uart0_rx,
        UartConfig::default(),
        &clocks,
        &mut p.cmu,
    )
    .ok();

    let tick = p.gtc.new_timer_delay(CntFreq::Freq4M, &mut p.cmu);
    let role = system::role();
    debug!("app-bootloader: Role {role:?}");

    // Dedicated SD-card SBI + S-mode OS boot path: skips on-flash QSPI app
    // bring-up completely so flash-app booting and SBI booting stay decoupled.
    #[cfg(feature = "sd-sbi")]
    if role == Role::Boot {
        d21x::boot_sbi(
            p.sdmc1, p.gpioc, p.usb_dev, tick, &clocks, &mut p.cmu, &mut p.sid,
        );
    }

    let scratch = &mut SCRATCH.take().0;
    let (bus, cs) = C::init_bus(
        p.qspi0,
        p.gpiob,
        #[cfg(feature = "dma")]
        p.dma,
        &clocks,
        &mut p.cmu,
        storage::qspi_config(),
    );
    let mut storage = storage::init(bus, cs, tick, boot_param, scratch);

    #[cfg(not(feature = "sd-sbi"))]
    if role == Role::Boot {
        boot_role(
            &mut storage,
            p.usb_dev,
            &mut p.cmu,
            C::app_args(boot_param, private_data),
        );
    }

    let dm = p.gpiou.pu0.into_usb0_dm();
    let dp = p.gpiou.pu1.into_usb0_dp();
    upgrade::upgrade_role::<C, _>(upgrade::UpgradeContext {
        storage: &mut storage,
        usb: p.usb_dev,
        pads: (dm, dp),
        tick,
        cmu: &mut p.cmu,
        syscfg: &mut p.syscfg,
        wdog: p.wdog,
    })
}

#[boot_entry]
fn app_main(boot_param: BootParam, private_data: &[u8]) -> ! {
    // Deliberately skip `check_startup()`: PA0 is handled one stage earlier by
    // `pbp-common`, whereas probing a held BOOT key here would bounce a host-driven
    // RAM upgrade session back into the BootROM mid-burn.
    run::<Board>(boot_param, private_data)
}

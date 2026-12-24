//! USBUPG firmware-upgrade agent (`Role::Upgrade`).
//!
//! Serves the AiBurn host over USB device mode for a policy-defined window,
//! then either resets through the watchdog (host-requested) or falls back to
//! booting a flash app / staying in upgrade mode.

use core::cell::Cell;

use artinchip_hal::aic_upg::{AicUpgUsb, Engine};
use artinchip_hal::cmu::Cmu;
use artinchip_hal::interrupt::InterruptSource as _;
use artinchip_hal::interrupt::typelevel::USB_DEV;
use artinchip_hal::system;
use artinchip_hal::usbdrd::{UsbConfig, UsbPads};
use artinchip_hal::wdog::{Wdog, WdogExt as _};
use embassy_futures::block_on;
use log::{debug, error};

use crate::flash_boot::{StorageRead, boot_app, find_boot_app};
use crate::layout::PARTITION_TABLE;

pub use crate::UpgradeContext;
use crate::{AppArguments, BootChip, BootParam, HostPolicy, Irqs, UPG_BUFFERS, storage};

/// GTC ticks per millisecond at `CntFreq::Freq4M`.
const TICKS_PER_MS: u64 = 4_000;

/// Reset the chip through the watchdog so the BootROM restarts the flash boot
/// chain this session just wrote, rather than jumping into the old RAM copy.
fn reset_board(wdog: Wdog, cmu: &mut Cmu) -> ! {
    let mut wdog = wdog.new_driver(cmu);
    // CLR < IRQ < RST: RST is the threshold that resets the chip.
    wdog.configure_scene_and_apply(0, 0, 1, 2);
    loop {
        core::hint::spin_loop();
    }
}

pub fn upgrade_role<C, PAD>(
    mut ctx: UpgradeContext<'_, storage::Storage<<C as BootChip>::Bus, <C as BootChip>::Cs>, PAD>,
) -> !
where
    C: BootChip,
    PAD: UsbPads<0> + 'static,
{
    USB_DEV::disable();
    C::before_usb(&mut ctx.usb, ctx.cmu);

    let buffers = UPG_BUFFERS.take();
    let usb_config = UsbConfig::default();
    let mut upg = match AicUpgUsb::new(
        ctx.usb, ctx.pads, usb_config, Irqs, buffers, ctx.cmu, ctx.syscfg,
    ) {
        Ok(upg) => upg,
        Err(err) => {
            error!("app-bootloader: USB controller init failed: {err:?}");
            system::halt()
        }
    };

    let mut engine = Engine::new(ctx.storage, PARTITION_TABLE);
    match C::HOST_POLICY {
        HostPolicy::Window { ms } => {
            let deadline = ctx.tick.get_tick() + u64::from(ms) * TICKS_PER_MS;
            let seen_host = Cell::new(false);
            let tick = ctx.tick;
            block_on(upg.run(&mut engine, |eng| {
                if eng.host_upgrading() {
                    seen_host.set(true);
                }
                !seen_host.get() && tick.get_tick() >= deadline
            }));
        }
        HostPolicy::Unbounded => {
            block_on(upg.run(&mut engine, |_| false));
        }
    }

    let empty_args = AppArguments {
        boot_param: BootParam::from_raw(0),
        private: &[],
    };

    if engine.reset_requested() {
        debug!("app-bootloader: Host asked to reset, resetting the board");
        drop(engine);
        upg.deinit(ctx.cmu);
        reset_board(ctx.wdog, ctx.cmu);
    }

    if matches!(C::HOST_POLICY, HostPolicy::Window { .. }) {
        drop(engine);
        block_on(upg.disconnect());

        let loader = {
            let mut src = StorageRead(ctx.storage);
            find_boot_app(&mut src)
        };
        if let Some(loader) = loader {
            upg.deinit(ctx.cmu);
            let mut src = StorageRead(ctx.storage);
            // SAFETY: `find_boot_app` resolved a valid AIC payload.
            unsafe { boot_app(&mut src, &loader, &empty_args) }
        }

        debug!("app-bootloader: Nothing to boot, staying in upgrade mode");
        let mut engine = Engine::new(ctx.storage, PARTITION_TABLE);
        block_on(upg.run(&mut engine, |_| false));
    }

    debug!("app-bootloader: Upgrade session ended without reset, halting");
    system::halt()
}

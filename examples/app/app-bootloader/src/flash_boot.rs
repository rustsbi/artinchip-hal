//! On-flash M-mode application boot (`Role::Boot`, `nor` / `nand` media).
//!
//! Locates a valid AIC image behind the bootloader partition, copies it into
//! RAM, and jumps to its entry point with the BootROM-provided arguments.

use artinchip_hal::aic_upg::StorageBackend;
use artinchip_hal::cache::dcache_clean_invalidate_range;
use artinchip_hal::system::{self, Error as ImageError, ReadAt};
use log::{debug, error};

use crate::AppArguments;
use crate::layout::{BOOT_APP, FLASH_LAYOUT};

/// Partition containing the bootloader itself (`[[partition]]` in `boards/*.toml`).
const BOOTLOADER_PARTITION: &str = "bootloader";

/// [`ReadAt`] adapter over a `StorageBackend`.
pub(super) struct StorageRead<'a>(pub(super) &'a mut dyn StorageBackend);

impl ReadAt for StorageRead<'_> {
    fn read_at(&mut self, offset: u32, buf: &mut [u8]) -> Result<(), ImageError> {
        if self.0.read(u64::from(offset), buf) == buf.len() {
            Ok(())
        } else {
            Err(ImageError::Read)
        }
    }
}

/// Boot an application, if one is present after the bootloader partition.
///
/// With `app` named in the board preset, only that AIC image is accepted;
/// otherwise the first valid image after the bootloader wins.
pub(super) fn find_boot_app(src: &mut impl ReadAt) -> Option<system::Loader> {
    let candidates = FLASH_LAYOUT
        .iter()
        .skip_while(|partition| partition.name != BOOTLOADER_PARTITION)
        .skip(1);

    for partition in candidates {
        let Ok(loader) = system::resolve(src, partition.offset as u32) else {
            // An empty or non-image partition (e.g. `data`) is normal, not an
            // error: keep looking.
            continue;
        };

        if !BOOT_APP.is_empty() && loader.name() != Some(BOOT_APP) {
            debug!(
                "app-bootloader: {} holds {:?}, want {BOOT_APP:?}",
                partition.name,
                loader.name().unwrap_or("<unnamed>")
            );
            continue;
        }
        return Some(loader);
    }

    if BOOT_APP.is_empty() {
        debug!("app-bootloader: No bootable app image, staying in upgrade mode");
    } else {
        debug!("app-bootloader: No app named {BOOT_APP:?}, staying in upgrade mode");
    }
    None
}

/// Copy `loader` into RAM, flush caches, and jump to its entry point.
///
/// # Safety
/// `loader` must describe a valid AIC payload targeting writable, executable RAM.
pub(super) unsafe fn boot_app(
    src: &mut impl ReadAt,
    loader: &system::Loader,
    args: &AppArguments<'_>,
) -> ! {
    if let Err(err) = system::load(src, loader) {
        error!("app-bootloader: App copy failed: {err:?}, halting");
        system::halt();
    }
    unsafe { dcache_clean_invalidate_range(loader.dst as usize, loader.length as usize) };
    debug!(
        "app-bootloader: Booting app {:?} @ {:#x}",
        loader.name().unwrap_or("<unnamed>"),
        loader.entry
    );
    let (private_addr, private_len) = if args.private.is_empty() {
        (core::ptr::null(), 0)
    } else {
        (args.private.as_ptr(), args.private.len() as u32)
    };
    unsafe {
        system::jump_to(
            loader.entry,
            args.boot_param.as_raw(),
            private_addr,
            private_len,
        )
    }
}

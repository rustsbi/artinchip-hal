//! Blocking SDMC read/write benchmark path (`sync-sd` feature).
//!
//! Same FAT file benchmark as the async path, with [`BlockingSdmc`] and `hadris`'s
//! synchronous block device.

use core::ops::ControlFlow;

use artinchip_hal::cmu::{ClockTree, Cmu};
use artinchip_hal::gtc::TimerDelay;
use artinchip_hal::prelude::*;
use artinchip_hal::sdmc::{BLOCK_SIZE, Hertz, Sdmc, SdmcConfig, SdmcError, SdmcPads};
use artinchip_hal::types::DmaBuffer;
use artinchip_rt::sync::StaticSlot;
use hadris::ErrorKind;
use hadris::fat::embedded::MountToken;
use hadris::fat::embedded::sync::Fat as SyncFat;
use hadris::fs::OpenOptions;
use hadris::part::sync as part;
use hadris::storage::sync::BlockDevice as SyncBlockDevice;
use log::{error, info};

use crate::common::{
    CARD_CLOCK_HZ, CHUNK, FILE_NAME, ROUNDS, Rate, Sample, WRITE_BYTES, elapsed, fat_kind_name,
    is_fat_partition,
};

/// Enable the blocking read-ahead buffer (off by default; flip to benchmark it).
const ENABLE_READ_AHEAD: bool = false;

/// Read-ahead buffer: 32 blocks in two 16-block lines (both FAT copies resident).
const READ_AHEAD_BYTES: usize = 32 * BLOCK_SIZE;
static READ_AHEAD_BUFFER: StaticSlot<DmaBuffer<READ_AHEAD_BYTES>> =
    StaticSlot::new(DmaBuffer::new());

/// Identify the card and run the FAT file benchmark.
pub(crate) fn run<PADS>(
    sdmc: Sdmc<1>,
    pads: PADS,
    delay: TimerDelay<'_>,
    clocks: &ClockTree,
    cmu: &mut Cmu,
    pattern: &[u8],
    buffer: &mut [u8],
) -> Result<(), SdmcError>
where
    PADS: SdmcPads<1>,
{
    let clock = delay;
    let mut card = sdmc.new_blocking(
        pads,
        SdmcConfig {
            clock: Hertz(CARD_CLOCK_HZ),
            ..SdmcConfig::default()
        },
        delay,
        clocks,
        cmu,
    )?;
    info!("Clock {} kHz, sync mode", card.clock().0 / 1000);
    if ENABLE_READ_AHEAD {
        card.load_buffer(READ_AHEAD_BUFFER.take());
    }

    let total = u64::from(card.block_count());
    let mut found = None;
    if let Err(err) = part::scan(&mut card, |entry| {
        if is_fat_partition(&entry) {
            found = Some(entry);
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    }) {
        error!("fs: cannot scan partition table: {err}");
        return Ok(());
    }
    let Some(entry) = found else {
        error!("fs: no FAT partition found");
        return Ok(());
    };
    let window = match part::open(card, &entry) {
        Ok(window) => window,
        Err(err) => {
            error!("fs: cannot open FAT partition: {err}");
            return Ok(());
        }
    };

    let mut token = MountToken::new();
    let mut fat = match SyncFat::mount(window, &mut token) {
        Ok(fat) => fat,
        Err(err) => {
            error!("fs: sync cannot mount the FAT volume: {err}");
            return Err(SdmcError::UnsupportedCard);
        }
    };
    let info = fat.info();
    let gib_x100 = (total * 512 * 100) / (1024 * 1024 * 1024);
    info!(
        "Card size: {}.{:02} GiB, Format: {}, Cluster: {} KiB",
        gib_x100 / 100,
        gib_x100 % 100,
        fat_kind_name(info.kind()),
        info.cluster_size() / 1024
    );

    let (writes, reads, rounds) = benchmark(&mut fat, pattern, buffer, clock);
    if rounds == ROUNDS {
        info!("File write : {}", Rate::average(writes));
        info!("File read  : {}", Rate::average(reads));
        info!("File verify: OK");
    }

    match fat.unmount() {
        Ok(_window) => Ok(()),
        Err(err) => {
            error!("fs: sync cannot unmount the FAT volume: {err}");
            Err(SdmcError::UnsupportedCard)
        }
    }
}

/// Run [`ROUNDS`] write/read/verify rounds and collect the samples.
#[inline(never)]
fn benchmark<'m, D>(
    fat: &mut SyncFat<'m, D, 4>,
    pattern: &[u8],
    buffer: &mut [u8],
    clock: TimerDelay<'_>,
) -> ([Sample; ROUNDS], [Sample; ROUNDS], usize)
where
    D: SyncBlockDevice,
{
    let root = fat.root();
    let mut writes = [Sample::default(); ROUNDS];
    let mut reads = [Sample::default(); ROUNDS];
    let mut rounds = 0;
    for round in 0..ROUNDS {
        // A crashed earlier run can leave the file with a broken chain.
        let _ = fat.remove_file(root, FILE_NAME);
        match file_benchmark(fat, pattern, buffer, clock) {
            Ok((write, read)) => {
                writes[round] = write;
                reads[round] = read;
                rounds += 1;
            }
            Err(err) => {
                error!("file benchmark failed: {err}");
                break;
            }
        }
    }
    (writes, reads, rounds)
}

/// Write the file, then read it back and verify it against `pattern`.
#[inline(never)]
fn file_benchmark<'m, D>(
    fat: &mut SyncFat<'m, D, 4>,
    pattern: &[u8],
    buffer: &mut [u8],
    clock: TimerDelay<'_>,
) -> Result<(Sample, Sample), hadris::Error<D::Error>>
where
    D: SyncBlockDevice,
{
    let root = fat.root();
    let file = fat.open(
        root,
        FILE_NAME,
        OpenOptions::new().write().create().truncate(),
    )?;
    let start_tick = clock.get_tick();
    let mut written = 0u64;
    while written < WRITE_BYTES {
        let len = CHUNK.min((WRITE_BYTES - written) as usize);
        let n = fat.write(&file, &pattern[..len])?;
        if n == 0 {
            return Err(ErrorKind::Io.into());
        }
        written += n as u64;
    }
    let write = Sample {
        bytes: written,
        ticks: elapsed(start_tick, clock),
    };
    fat.flush(&file)?;
    fat.close(file)?;

    let file = fat.open(root, FILE_NAME, OpenOptions::new().read())?;
    let mut ticks = 0u64;
    let mut read = 0u64;
    loop {
        let start_tick = clock.get_tick();
        let n = fat.read(&file, &mut buffer[..CHUNK])?;
        ticks += elapsed(start_tick, clock);
        if n == 0 {
            break;
        }
        let mut at = (read as usize) % pattern.len();
        let mut done = 0;
        while done < n {
            let take = (pattern.len() - at).min(n - done);
            if buffer[done..done + take] != pattern[at..at + take] {
                fat.close(file)?;
                return Err(ErrorKind::Corrupt.into());
            }
            done += take;
            at = 0;
        }
        read += n as u64;
    }
    fat.close(file)?;
    if let Err(err) = fat.remove_file(root, FILE_NAME) {
        error!("cannot remove {FILE_NAME}: {err}");
    }
    Ok((write, Sample { bytes: read, ticks }))
}

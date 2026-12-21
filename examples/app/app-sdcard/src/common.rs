//! Shared test content of the two app-sdcard paths: both run the same 2 MiB /
//! 256 KiB chunk file benchmark, only the block device differs.

use artinchip_hal::gtc::{CntFreq, TimerDelay};
use artinchip_hal::types::DmaBuffer;
use artinchip_rt::sync::StaticSlot;
use hadris::fat::FatKind;
use hadris::part::gpt::types as gpt_types;
use hadris::part::{MbrType, Partition as PartEntry, PartitionKind};

pub(crate) use artinchip_hal::sdmc::MAX_CLOCK_HZ as CARD_CLOCK_HZ;

pub(crate) const ROUNDS: usize = 3;

pub(crate) const WRITE_BYTES: u64 = 2 * 1024 * 1024;

pub(crate) const CHUNK: usize = 256 * 1024;

pub(crate) const FILE_NAME: &str = "SPEED.TMP";

pub(crate) const NS_PER_TICK: u64 = 1_000_000_000 / CntFreq::Freq4M.hz() as u64;

pub(crate) static FILE_BUFFER: StaticSlot<DmaBuffer<CHUNK>> = StaticSlot::new(DmaBuffer::new());
pub(crate) static PATTERN_BUFFER: StaticSlot<DmaBuffer<CHUNK>> = StaticSlot::new(DmaBuffer::new());

pub(crate) fn fill_pattern(pattern: &mut [u8]) {
    for (index, byte) in pattern.iter_mut().enumerate() {
        *byte = (index & 0xff) as u8;
    }
}

/// One measured transfer: bytes moved and elapsed GTC ticks.
#[derive(Clone, Copy, Default)]
pub(crate) struct Sample {
    pub(crate) bytes: u64,
    pub(crate) ticks: u64,
}

/// Rate in MiB/s with two decimals.
pub(crate) struct Rate {
    bytes: u64,
    ticks: u64,
}

impl Rate {
    pub(crate) fn average<const N: usize>(samples: [Sample; N]) -> Self {
        Self {
            bytes: samples.iter().map(|sample| sample.bytes).sum(),
            ticks: samples.iter().map(|sample| sample.ticks).sum(),
        }
    }
}

impl core::fmt::Display for Rate {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let numerator = self.bytes.saturating_mul(1_000_000_000);
        let denominator = self
            .ticks
            .max(1)
            .saturating_mul(NS_PER_TICK)
            .saturating_mul(1024 * 1024);
        let hundredths = numerator.saturating_mul(100) / denominator;
        write!(f, "{}.{:02} MiB/s", hundredths / 100, hundredths % 100)
    }
}

pub(crate) fn elapsed(start: u64, clock: TimerDelay<'_>) -> u64 {
    clock.get_tick().wrapping_sub(start)
}

pub(crate) fn is_fat_partition(part: &PartEntry) -> bool {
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

pub(crate) fn fat_kind_name(kind: FatKind) -> &'static str {
    match kind {
        FatKind::Fat12 => "FAT12",
        FatKind::Fat16 => "FAT16",
        FatKind::Fat32 => "FAT32",
        _ => "FAT",
    }
}

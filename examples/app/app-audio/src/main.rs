//! WAV player on the internal Audio Codec.
//!
//! Reads `TEST.WAV` from the first FAT partition of the SD card via
//! `AsyncSdmc`, decodes it to 16-bit mono with [`nanoaudio`], and streams it
//! to the Audio Codec via zero-copy GPDMA ping-pong buffering.

#![no_std]
#![no_main]

mod wav;

use core::ops::ControlFlow;

use artinchip_hal::audio::AudioConfig;
use artinchip_hal::bind_interrupts;
use artinchip_hal::gtc::CntFreq;
use artinchip_hal::prelude::*;
use artinchip_hal::sdmc::{AsyncSdmcHandler, Hertz, MAX_CLOCK_HZ, SdmcConfig, SdmcError};
use artinchip_hal::types::PingPongBuffer;
use artinchip_hal::uart::{UartConfig, uart_logger_init};
use artinchip_rt::embassy_time::Timer;
use artinchip_rt::sync::StaticSlot;
use artinchip_rt::{Peripherals, app_entry, default_clk_tree, prelude::*};
use hadris::fat::embedded::async_::Fat as AsyncFat;
use hadris::fat::embedded::{MountToken, Options};
use hadris::fs::OpenOptions;
use hadris::part::async_ as part;
use hadris::part::gpt::types as gpt_types;
use hadris::part::{MbrType, Partition as PartEntry, PartitionKind};
use log::{error, info};
use nanoaudio::Error as NanoError;
use panic_halt as _;

use crate::wav::WavStream;

bind_interrupts!(struct Irqs {
    SDMC1 => AsyncSdmcHandler<1>;
});

pub(crate) const HALF_SAMPLES: usize = 2048;

const WAV_FILE: &str = "TEST.WAV";
const AUDIO_VOLUME_PERCENT: u8 = 70;
const START_DELAY_SECS: u64 = 5;
const PLAY_DURATION_SECS: i32 = -1;
const DMA_POLL_US: u64 = 500;

static PING_PONG: StaticSlot<PingPongBuffer<i16, HALF_SAMPLES>> =
    StaticSlot::new(PingPongBuffer::new(0));

#[derive(Debug)]
pub(crate) enum AppError {
    Sdmc(SdmcError),
    Fat(hadris::Error<SdmcError>),
    Mount,
    Wav(NanoError),
    SampleRate(u32),
    Format(&'static str),
}

impl core::fmt::Display for AppError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Sdmc(err) => write!(f, "SD card: {err}"),
            Self::Fat(err) => write!(f, "filesystem: {err}"),
            Self::Mount => f.write_str("cannot mount the FAT volume"),
            Self::Wav(err) => write!(f, "WAV: {err}"),
            Self::SampleRate(rate) => write!(f, "unsupported WAV sample rate {rate} Hz"),
            Self::Format(reason) => f.write_str(reason),
        }
    }
}

impl From<SdmcError> for AppError {
    fn from(err: SdmcError) -> Self {
        Self::Sdmc(err)
    }
}

impl From<hadris::Error<SdmcError>> for AppError {
    fn from(err: hadris::Error<SdmcError>) -> Self {
        Self::Fat(err)
    }
}

impl From<NanoError> for AppError {
    fn from(err: NanoError) -> Self {
        Self::Wav(err)
    }
}

#[app_entry]
async fn app_main() {
    if let Err(err) = run().await {
        error!("app-audio: {err}");
    }

    loop {
        Timer::after_secs(60).await;
    }
}

async fn run() -> Result<(), AppError> {
    let mut p = Peripherals::take();
    let clocks = default_clk_tree();

    let tx = p.gpioa.pa0.into_uart0_tx();
    let rx = p.gpioa.pa1.into_uart0_rx();
    let _console =
        uart_logger_init(p.uart0, tx, rx, UartConfig::default(), &clocks, &mut p.cmu).ok();
    info!("app-audio: playing {WAV_FILE} from SDMC1 over Audio Codec DSPK1");

    #[cfg(feature = "d21x")]
    let mut amp = p.gpioa.pa7.into_pull_up_output();
    #[cfg(not(feature = "d21x"))]
    let mut amp = p.gpioa.pa4.into_pull_up_output();
    amp.set_high().ok();

    let delay = p.gtc.new_timer_delay(CntFreq::Freq4M, &mut p.cmu);
    let _det = p.gpioc.pc6.into_sdmc1_det();
    let pads = (
        p.gpioc.pc2.into_sdmc1_clk(),
        p.gpioc.pc3.into_sdmc1_cmd(),
        p.gpioc.pc1.into_sdmc1_dat0(),
        p.gpioc.pc0.into_sdmc1_dat1(),
        p.gpioc.pc5.into_sdmc1_dat2(),
        p.gpioc.pc4.into_sdmc1_dat3(),
    );
    let mut card = p
        .sdmc1
        .new_async(
            pads,
            SdmcConfig {
                clock: Hertz(MAX_CLOCK_HZ),
                ..SdmcConfig::default()
            },
            delay,
            &clocks,
            &mut p.cmu,
            Irqs,
        )
        .await?;
    let card_info = card.info();
    info!(
        "app-audio: SD card {} MiB, {} kHz",
        card_info.capacity_bytes() / (1024 * 1024),
        card_info.clock.0 / 1000
    );

    let mut found = None;
    part::scan(&mut card, |entry| {
        if is_fat_partition(&entry) {
            found = Some(entry);
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    })
    .await?;
    let Some(entry) = found else {
        return Err(AppError::Format("no FAT partition found"));
    };
    let window = part::open(card, &entry)?;

    let mut token = MountToken::new();
    let mut fat = match AsyncFat::mount_with(window, &mut token, Options::new().read_only()).await {
        Ok(fat) => fat,
        Err(err) => {
            error!("app-audio: cannot mount the FAT volume: {err}");
            return Err(AppError::Mount);
        }
    };

    let root = fat.root();
    let file = fat.open(root, WAV_FILE, OpenOptions::new().read()).await?;

    let mut stream = WavStream::open(&mut fat, &file).await?;
    info!(
        "app-audio: WAV {} Hz, {}ch, {} ms",
        stream.sample_rate(),
        stream.channels(),
        stream.duration_ms()
    );

    #[cfg(feature = "d21x")]
    let spk = p.gpioe.pe11.into_audio_spk1();
    #[cfg(not(feature = "d21x"))]
    let spk = p.gpioe.pe12.into_audio_spk1();
    let mut audio = p.audio.new_driver(
        spk,
        AudioConfig {
            sample_rate: stream.sample_rate(),
            volume: AUDIO_VOLUME_PERCENT,
            pdm: false,
            differential: false,
        },
        &clocks,
        &mut p.cmu,
    );
    let mut dma = p.dma.split(&mut p.cmu).ch0;
    let pp = PING_PONG.take();

    let mut remaining = play_limit_samples(stream.sample_rate(), PLAY_DURATION_SECS);
    let first_cap = next_chunk_len(remaining);
    if first_cap == 0 {
        info!("app-audio: done");
        return Ok(());
    }
    let Some(first) = stream
        .fill_half(&mut fat, &file, &mut pp.fill_mut()[..first_cap])
        .await?
    else {
        return Err(AppError::Format("TEST.WAV contains no PCM samples"));
    };
    if let Some(left) = remaining.as_mut() {
        *left = left.saturating_sub(first as u64);
    }
    pp.commit(first);

    if START_DELAY_SECS > 0 {
        info!("app-audio: waiting {START_DELAY_SECS} s");
        Timer::after_secs(START_DELAY_SECS).await;
    }

    amp.set_low().ok();
    audio.start();
    audio.play_dma(&mut dma, pp.active());
    info!("app-audio: playing");

    loop {
        let cap = next_chunk_len(remaining);
        let next = if cap == 0 {
            None
        } else {
            match stream
                .fill_half(&mut fat, &file, &mut pp.fill_mut()[..cap])
                .await
            {
                Ok(Some(n)) => {
                    if let Some(left) = remaining.as_mut() {
                        *left = left.saturating_sub(n as u64);
                    }
                    Some(n)
                }
                Ok(None) => None,
                Err(err) => {
                    error!("app-audio: decode error: {err}");
                    None
                }
            }
        };

        while dma.is_busy() {
            Timer::after_micros(DMA_POLL_US).await;
        }

        let Some(samples) = next else {
            break;
        };
        pp.commit(samples);
        audio.play_dma(&mut dma, pp.active());
    }

    Timer::after_millis(30).await;
    audio.stop();
    amp.set_high().ok();
    info!("app-audio: done");
    Ok(())
}

const fn play_limit_samples(sample_rate: u32, duration_secs: i32) -> Option<u64> {
    if duration_secs < 0 {
        None
    } else {
        Some(sample_rate as u64 * duration_secs as u64)
    }
}

const fn next_chunk_len(remaining: Option<u64>) -> usize {
    match remaining {
        Some(left) => {
            if left < HALF_SAMPLES as u64 {
                left as usize
            } else {
                HALF_SAMPLES
            }
        }
        None => HALF_SAMPLES,
    }
}

fn is_fat_partition(part: &PartEntry) -> bool {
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

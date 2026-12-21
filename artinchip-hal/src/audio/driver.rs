//! Audio Codec driver.

use core::mem::{size_of, size_of_val};
use core::ptr::addr_of;

use embedded_time::rate::Hertz;

use super::config::{AudioConfig, encode_rate};
use super::instance::Audio;
use super::pad::AudioSpk;
use super::register::*;
use crate::cache::dcache_clean_invalidate_range;
use crate::cmu::{ClockTree, Cmu};
use crate::dma::{
    BurstSize, ChConfig, ChMode, DataWidth, DmaChannel, DmaId, DmaTask, HandshakeMode,
};

#[cfg(feature = "d21x")]
const D21X_DRAM_BASE: usize = 0x4000_0000;

fn mem_dma_id(addr: usize) -> u8 {
    #[cfg(feature = "d21x")]
    {
        if addr >= D21X_DRAM_BASE {
            DmaId::Dram.raw()
        } else {
            DmaId::Sram.raw()
        }
    }
    #[cfg(not(feature = "d21x"))]
    {
        let _ = addr;
        DmaId::Sram.raw()
    }
}

#[repr(C, align(64))]
struct AlignedDmaTask(DmaTask);

const fn dvc_gain(percent: u8) -> u8 {
    assert!(percent <= 100, "volume percent must be 0..=100");
    if percent == 0 {
        return 0;
    }
    let offset = ((100 - percent as u32) * 4 + 2) / 5;
    (0xA0 - offset) as u8
}

/// Audio Codec driver.
pub struct AudioDriver<'a, SPK> {
    reg: &'a RegisterBlock,
    spk: SPK,
    config: AudioConfig,
    task: AlignedDmaTask,
    active_len: usize,
    paused_at: usize,
    dma_armed: bool,
    paused: bool,
}

impl<'a, SPK: AudioSpk> AudioDriver<'a, SPK> {
    /// Create the driver and configure the Audio Codec clocks.
    pub fn new(
        reg: &'a RegisterBlock,
        spk: SPK,
        config: AudioConfig,
        clocks: &ClockTree,
        cmu: &mut Cmu,
    ) -> Self {
        const { assert!(SPK::CHANNEL <= 1, "invalid audio speaker channel") };
        assert!(
            config.volume <= 100,
            "AudioConfig::volume must be a percentage in 0..=100"
        );
        let (_, clock, serial_div) =
            encode_rate(config.sample_rate).expect("unsupported AudioConfig::sample_rate");

        #[cfg(feature = "d21x")]
        let clk_div = {
            let _ = serial_div;
            let module_freq = match clock {
                AudioClock::Clock24_576K => 24_576_000u32,
                AudioClock::Clock22_5792K => 22_579_200u32,
            };
            clocks.configure_pll_fra1(cmu, Hertz(module_freq * 20));
            19u8
        };
        #[cfg(not(feature = "d21x"))]
        let clk_div = {
            let _ = (clock, clocks);
            let serial = &cmu.register_block().clock_audio_serial;
            unsafe {
                serial.modify(|v| v.set_serial_clk_div(serial_div));
            }
            0u8
        };

        let clk = &cmu.register_block().clock_audio;
        unsafe {
            clk.modify(|v| v.set_module_clk_div(clk_div).enable_module_clk());
            clk.modify(|v| v.enable_bus_clk());
            clk.modify(|v| v.enable_module_reset());
        }
        for _ in 0..100_000 {
            core::hint::spin_loop();
        }
        unsafe {
            clk.modify(|v| v.disable_module_reset());
        }

        let this = Self {
            reg,
            spk,
            config,
            task: AlignedDmaTask(DmaTask {
                cfg: ChConfig::zeroed(),
                src: 0,
                dst: 0,
                len: 0,
                delay: 0,
                p_next: 0,
                mode: ChMode::zeroed(),
                v_next: None,
            }),
            active_len: 0,
            paused_at: 0,
            dma_armed: false,
            paused: false,
        };

        this.reset();
        this
    }

    fn reset(&self) {
        let reg = self.reg;
        unsafe {
            reg.globe_ctrl.modify(|v| v.assert_reset());
        }
        for _ in 0..10_000 {
            core::hint::spin_loop();
        }
        unsafe {
            reg.globe_ctrl.modify(|v| v.release_reset());
            reg.txfifo_ctrl.modify(|v| v.flush());
        }
    }

    /// Start playback.
    pub fn start(&mut self) {
        self.configure_tx();
    }

    /// Stop playback.
    pub fn stop(&mut self) {
        let reg = self.reg;
        unsafe {
            reg.globe_ctrl.modify(|v| v.disable_tx());
            reg.fifo_int_en.modify(|v| v.disable_audout_drq());
            reg.txfifo_ctrl.modify(|v| v.flush());
            reg.tx_pwm_ctrl.modify(|v| {
                if SPK::CHANNEL == 1 {
                    v.disable_pwm1().disable_pdm1()
                } else {
                    v.disable_pwm0().disable_pdm0()
                }
            });
        }
    }

    /// Set the playback volume in percent (`0..=100`) and apply it immediately.
    pub fn set_volume(&mut self, percent: u8) {
        assert!(percent <= 100, "volume percent must be 0..=100");
        self.config.volume = percent;
        self.apply_volume();
    }

    /// Get the current playback volume in percent (`0..=100`).
    pub const fn volume(&self) -> u8 {
        self.config.volume
    }

    /// Configured hardware sample rate in Hz.
    pub const fn sample_rate(&self) -> Hertz {
        Hertz(self.config.sample_rate)
    }

    /// Write mono 16-bit PCM samples, blocking while the TXFIFO is full.
    pub fn write(&mut self, samples: &[i16]) {
        for &sample in samples {
            self.push_blocking(sample);
        }
    }

    /// Start a zero-copy GPDMA transfer of mono 16-bit PCM into the TXFIFO.
    ///
    /// `samples` must remain valid and unmodified at its memory address until
    /// `dma.is_busy()` becomes `false` or [`AudioDriver::pause`] is called.
    pub fn play_dma<const D: u8>(&mut self, dma: &mut DmaChannel<'_, D>, samples: &[i16]) {
        while dma.is_busy() {
            core::hint::spin_loop();
        }
        self.paused = false;
        self.paused_at = 0;
        self.active_len = samples.len();
        if samples.is_empty() {
            self.dma_armed = false;
            return;
        }
        unsafe {
            dcache_clean_invalidate_range(samples.as_ptr() as usize, size_of_val(samples));
        }
        self.arm_txfifo_dma(dma, samples);
        self.dma_armed = true;
    }

    /// Pause playback and record the position within the active DMA buffer.
    pub fn pause<const D: u8>(&mut self, dma: &mut DmaChannel<'_, D>) {
        if self.paused {
            return;
        }
        if self.dma_armed {
            dma.pause();
            let left = dma.bcnt_left() as usize;
            let total_bytes = self.active_len * size_of::<i16>();
            let played = total_bytes.saturating_sub(left) / size_of::<i16>();
            self.paused_at = played.min(self.active_len);
            dma.stop();
        } else {
            self.paused_at = self.active_len;
        }
        self.stop();
        self.paused = true;
    }

    /// Resume a paused playback from the remainder of the active DMA buffer.
    pub fn resume<const D: u8>(&mut self, dma: &mut DmaChannel<'_, D>, samples: &[i16]) {
        if !self.paused {
            return;
        }
        self.start();
        if self.paused_at < samples.len() {
            let rem = &samples[self.paused_at..];
            unsafe {
                dcache_clean_invalidate_range(rem.as_ptr() as usize, size_of_val(rem));
            }
            self.arm_txfifo_dma(dma, rem);
            self.dma_armed = true;
        } else {
            self.dma_armed = false;
        }
        self.paused = false;
    }

    /// Physical address of the TXFIFO data register, for DMA.
    fn tx_fifo_addr(&self) -> u32 {
        self.fifo_ptr() as u32
    }

    /// Returns the number of free entries in the TXFIFO.
    pub fn tx_space(&self) -> u8 {
        self.reg.fifo_status.read().txfifo_space()
    }

    /// Stop playback and release the Audio Codec handle and speaker pad.
    pub fn free(mut self) -> (Audio, SPK) {
        self.stop();
        (Audio::__new(self.reg as *const RegisterBlock), self.spk)
    }

    fn configure_tx(&mut self) {
        let reg = self.reg;
        let (fs, clock, _) =
            encode_rate(self.config.sample_rate).expect("unsupported AudioConfig::sample_rate");

        unsafe {
            reg.tx_playback_ctrl.modify(|v| {
                v.set_sample_rate(fs)
                    .set_clock(clock)
                    .set_adout_shift(0x3)
                    .enable_interface()
                    .enable_channel0()
                    .enable_channel1()
            });
            reg.tx_sdm_ctrl.modify(|v| {
                if SPK::CHANNEL == 1 {
                    v.set_gain(0x11011).enable_channel1()
                } else {
                    v.set_gain(0x11011).enable_channel0()
                }
            });
            reg.tx_mixer_ctrl.modify(|v| {
                if SPK::CHANNEL == 1 {
                    v.set_mix0_path(0x2).set_mix1_path(0x1)
                } else {
                    v.set_mix0_path(0x1).set_mix1_path(0x2)
                }
            });
            reg.fade_ctrl0.modify(|v| {
                if SPK::CHANNEL == 1 {
                    v.set_max_volume(0x80)
                        .set_step(0x40)
                        .enable()
                        .enable_channel1()
                        .disable_channel0()
                } else {
                    v.set_max_volume(0x80)
                        .set_step(0x40)
                        .enable()
                        .enable_channel0()
                        .disable_channel1()
                }
            });
            reg.fade_ctrl1
                .modify(|v| v.set_max_volume(0x7FFF).set_target_volume(0x7FFF));
            reg.tx_pwm_ctrl.modify(|v| {
                let v = v.enable_fade1().enable_fade0();
                if SPK::CHANNEL == 1 {
                    let v = v.enable_pwm1();
                    let v = if self.config.pdm {
                        v.enable_pdm1()
                    } else {
                        v.disable_pdm1()
                    };
                    if self.config.differential {
                        v.enable_differential1()
                    } else {
                        v.disable_differential1()
                    }
                } else {
                    let v = v.enable_pwm0();
                    let v = if self.config.pdm {
                        v.enable_pdm0()
                    } else {
                        v.disable_pdm0()
                    };
                    if self.config.differential {
                        v.enable_differential0()
                    } else {
                        v.disable_differential0()
                    }
                }
            });
            reg.txfifo_ctrl
                .modify(|v| v.enable_channel0().disable_channel1());
            reg.globe_ctrl.modify(|v| v.enable_tx());
            reg.fifo_int_en.modify(|v| v.enable_audout_drq());
        }
        self.apply_volume();
    }

    fn apply_volume(&mut self) {
        let gain = dvc_gain(self.config.volume);
        unsafe {
            self.reg.tx_dvc3_4_ctrl.modify(|v| {
                if SPK::CHANNEL == 1 {
                    v.enable_dvc4().set_dvc4_gain(gain)
                } else {
                    v.enable_dvc3().set_dvc3_gain(gain)
                }
            });
        }
    }

    fn fifo_ptr(&self) -> *mut u16 {
        addr_of!(self.reg.txfifo_data) as *mut u16
    }

    fn push_blocking(&self, sample: i16) {
        while self.tx_space() == 0 {
            core::hint::spin_loop();
        }
        unsafe {
            core::ptr::write_volatile(self.fifo_ptr(), sample as u16);
        }
    }

    fn arm_txfifo_dma<const D: u8>(&mut self, dma: &mut DmaChannel<'_, D>, samples: &[i16]) {
        self.task.0 = DmaTask {
            cfg: ChConfig::zeroed()
                .set_src_data_width(DataWidth::Bits16)
                .enable_src_addr_inc()
                .set_src_burst(BurstSize::Burst8)
                .set_src_dev(mem_dma_id(samples.as_ptr() as usize))
                .set_snk_data_width(DataWidth::Bits16)
                .disable_snk_addr_inc()
                .set_snk_burst(BurstSize::Burst1)
                .set_snk_dev(DmaId::AudioDmic.raw()),
            src: samples.as_ptr() as u32,
            dst: self.tx_fifo_addr(),
            len: size_of_val(samples) as u32,
            delay: DmaTask::DEFAULT_DELAY,
            p_next: DmaTask::TASK_END,
            mode: ChMode::zeroed().set_snk_mode(HandshakeMode::Handshake),
            v_next: None,
        };

        unsafe {
            dcache_clean_invalidate_range(addr_of!(self.task.0) as usize, size_of::<DmaTask>());
        }

        dma.start(&self.task.0);
        dma.disable_all_irq();
    }
}

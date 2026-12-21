//! Audio Codec register blocks and registers.

use volatile_register::{RO, RW, WO};

/// Audio Codec register block.
#[repr(C)]
pub struct RegisterBlock {
    /// DMIC interface control (`RX_DMIC_IF_CTL`).
    #[doc(alias = "RX_DMIC_IF_CTL")]
    pub rx_dmic_if_ctrl: RW<RxDmicIfCtrl>,
    /// RX HPF control (`RX_HPF1&2_CTL`).
    #[doc(alias = "RX_HPF1&2_CTL")]
    pub rx_hpf1_2_ctrl: RW<RxHpfCtrl>,
    /// RX HPF1 coefficient (`RX_HPF1_COEFF`).
    #[doc(alias = "RX_HPF1_COEFF")]
    pub rx_hpf1_coeff: RW<u32>,
    /// RX HPF2 coefficient (`RX_HPF2_COEFF`).
    #[doc(alias = "RX_HPF2_COEFF")]
    pub rx_hpf2_coeff: RW<u32>,
    /// RX HPF1 gain (`RX_HPF1_GAIN`).
    #[doc(alias = "RX_HPF1_GAIN")]
    pub rx_hpf1_gain: RW<u32>,
    /// RX HPF2 gain (`RX_HPF2_GAIN`).
    #[doc(alias = "RX_HPF2_GAIN")]
    pub rx_hpf2_gain: RW<u32>,
    /// RX digital volume control 1/2 (`RX_DVC1&2_CTL`).
    #[doc(alias = "RX_DVC1&2_CTL")]
    pub rx_dvc1_2_ctrl: RW<RxDvcCtrl>,
    /// TX mixer control (`TX_MIXER_CTL`).
    #[doc(alias = "TX_MIXER_CTL")]
    pub tx_mixer_ctrl: RW<TxMixerCtrl>,
    /// TX digital volume control 3/4 (`TX_DVC3&4_CTL`).
    #[doc(alias = "TX_DVC3&4_CTL")]
    pub tx_dvc3_4_ctrl: RW<TxDvcCtrl>,
    /// TX playback control (`TX_PLAYBACK_CTL`).
    #[doc(alias = "TX_PLAYBACK_CTL")]
    pub tx_playback_ctrl: RW<TxPlaybackCtrl>,
    /// TX sigma-delta control (`TX_SDM_CTL`).
    #[doc(alias = "TX_SDM_CTL")]
    pub tx_sdm_ctrl: RW<TxSdmCtrl>,
    /// TX PWM control (`TX_PWM_CTL`).
    #[doc(alias = "TX_PWM_CTL")]
    pub tx_pwm_ctrl: RW<TxPwmCtrl>,
    /// DMIC RXFIFO control (`DMIC_RXFIFO_CTL`).
    #[doc(alias = "DMIC_RXFIFO_CTL")]
    pub dmic_rxfifo_ctrl: RW<DmicRxFifoCtrl>,
    /// TXFIFO control (`TXFIFO_CTL`).
    #[doc(alias = "TXFIFO_CTL")]
    pub txfifo_ctrl: RW<TxFifoCtrl>,
    /// FIFO interrupt enable (`FIFO_INT_EN`).
    #[doc(alias = "FIFO_INT_EN")]
    pub fifo_int_en: RW<FifoInterruptEnable>,
    /// FIFO status (`FIFO_STA`).
    #[doc(alias = "FIFO_STA")]
    pub fifo_status: RO<FifoStatus>,
    /// DMIC RXFIFO data (`DMIC_RXFIFO_DATA`).
    #[doc(alias = "DMIC_RXFIFO_DATA")]
    pub dmic_rxfifo_data: RO<u32>,
    /// DMIC RX data count (`DMIC_RX_CNT`).
    #[doc(alias = "DMIC_RX_CNT")]
    pub dmic_rx_cnt: RO<u32>,
    /// TXFIFO data (`TXFIFO_DATA`).
    #[doc(alias = "TXFIFO_DATA")]
    pub txfifo_data: WO<u32>,
    /// TX data count (`TX_CNT`).
    #[doc(alias = "TX_CNT")]
    pub tx_cnt: RO<u32>,
    _reserved0: [u8; 0x08],
    /// Fade control 0 (`FADE_CTL0`).
    #[doc(alias = "FADE_CTL0")]
    pub fade_ctrl0: RW<FadeCtrl0>,
    /// Fade control 1 (`FADE_CTL1`).
    #[doc(alias = "FADE_CTL1")]
    pub fade_ctrl1: RW<FadeCtrl1>,
    /// Global control (`GLOBE_CTL`).
    #[doc(alias = "GLOBE_CTL")]
    pub globe_ctrl: RW<GlobeCtrl>,
    _reserved1: [u8; 0x0C],
    /// ADC interface control (`ADC_IF_CTRL`).
    #[doc(alias = "ADC_IF_CTRL")]
    pub adc_if_ctrl: RW<AdcIfCtrl>,
    /// ADC HPF0 control (`ADC_HPF0_CTRL`).
    #[doc(alias = "ADC_HPF0_CTRL")]
    pub adc_hpf0_ctrl: RW<AdcHpfCtrl>,
    _reserved2: [u8; 0x08],
    /// ADC digital volume control 0 (`ADC_DVC0_CTRL`).
    #[doc(alias = "ADC_DVC0_CTRL")]
    pub adc_dvc0_ctrl: RW<AdcDvcCtrl>,
    /// ADC RXFIFO control (`ADC_RXFIFO_CTRL`).
    #[doc(alias = "ADC_RXFIFO_CTRL")]
    pub adc_rxfifo_ctrl: RW<AdcRxFifoCtrl>,
    /// ADC RXFIFO interrupt enable (`ADC_RXFIFO_INT_EN`).
    #[doc(alias = "ADC_RXFIFO_INT_EN")]
    pub adc_rxfifo_int_en: RW<AdcRxFifoInterruptEnable>,
    /// ADC RXFIFO status (`ADC_RXFIFO_STA`).
    #[doc(alias = "ADC_RXFIFO_STA")]
    pub adc_rxfifo_status: RO<u32>,
    /// ADC RXFIFO data (`ADC_RXFIFO_DATA`).
    #[doc(alias = "ADC_RXFIFO_DATA")]
    pub adc_rxfifo_data: RO<u32>,
    /// ADC RXFIFO data count (`ADC_RXFIFO_DATA_CNT`).
    #[doc(alias = "ADC_RXFIFO_DATA_CNT")]
    pub adc_rxfifo_data_cnt: RO<u32>,
    _reserved3: [u8; 0x08],
    /// ADC control 1 (`ADC_CTL1`).
    #[doc(alias = "ADC_CTL1")]
    pub adc_ctrl1: RW<AdcCtrl1>,
    /// ADC control 2 (`ADC_CTL2`).
    #[doc(alias = "ADC_CTL2")]
    pub adc_ctrl2: RW<AdcCtrl2>,
    _reserved4: [u8; 0x54],
    /// Version (`VERSION`).
    #[doc(alias = "VERSION")]
    pub version: RO<u32>,
}

/// Audio module clock source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AudioClock {
    /// 24.576 MHz.
    Clock24_576K = 0,
    /// 22.5792 MHz.
    Clock22_5792K = 1,
}

/// DMIC RXFIFO delay.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DmicDelay {
    /// 5 ms.
    Ms5 = 0,
    /// 10 ms.
    Ms10 = 1,
    /// 20 ms.
    Ms20 = 2,
    /// 30 ms.
    Ms30 = 3,
}

/// DMIC oversampling ratio.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DmicOversampling {
    /// OSR 128.
    Div128 = 0,
    /// OSR 64.
    Div64 = 1,
}

/// DMIC interface control.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct RxDmicIfCtrl(u32);

#[rustfmt::skip]
impl RxDmicIfCtrl {
    const ADOUT_SHIFT_EN: u32 = 0x1<<15;
    const ADOUT_SHIFT: u32 = 0x7<<12;
    const DMIC_RX_DLT: u32 = 0x3<<10;
    const DMIC_RX_DLT_EN: u32 = 0x1<<9;
    const DMIC_OSR: u32 = 0x1<<8;
    const EN_DEC2_FLT: u32 = 0x1<<7;
    const EN_DEC1_FLT: u32 = 0x1<<6;
    const DATA_SWAP: u32 = 0x1<<5;
    const IF_EN: u32 = 0x1<<4;
    const FS_DMIC_IN: u32 = 0x7<<1;
    const RX_CLK_FRE: u32 = 0x1<<0;

    /// Enable ADOUT shift (`ADOUT_SHIFT_EN`).
    #[doc(alias = "ADOUT_SHIFT_EN")]
    #[inline]
    pub const fn enable_adout_shift(self) -> Self {
        Self(self.0 | Self::ADOUT_SHIFT_EN)
    }
    /// Disable ADOUT shift.
    #[inline]
    pub const fn disable_adout_shift(self) -> Self {
        Self(self.0 & !Self::ADOUT_SHIFT_EN)
    }
    /// Check whether ADOUT shift is enabled.
    #[inline]
    pub const fn is_adout_shift_enabled(self) -> bool {
        (self.0 & Self::ADOUT_SHIFT_EN) != 0
    }
    /// Set ADOUT shift (`ADOUT_SHIFT`).
    #[doc(alias = "ADOUT_SHIFT")]
    #[inline]
    pub const fn set_adout_shift(self, shift: u8) -> Self {
        Self((self.0 & !Self::ADOUT_SHIFT) | (Self::ADOUT_SHIFT & ((shift as u32) << 12)))
    }
    /// Get ADOUT shift.
    #[inline]
    pub const fn adout_shift(self) -> u8 {
        ((self.0 & Self::ADOUT_SHIFT) >> 12) as u8
    }
    /// Set RX delay (`DMIC_RX_DLT`).
    #[doc(alias = "DMIC_RX_DLT")]
    #[inline]
    pub const fn set_rx_delay(self, delay: DmicDelay) -> Self {
        Self((self.0 & !Self::DMIC_RX_DLT) | (Self::DMIC_RX_DLT & ((delay as u32) << 10)))
    }
    /// Get RX delay.
    #[inline]
    pub const fn rx_delay(self) -> DmicDelay {
        match (self.0 & Self::DMIC_RX_DLT) >> 10 {
            0 => DmicDelay::Ms5,
            1 => DmicDelay::Ms10,
            2 => DmicDelay::Ms20,
            _ => DmicDelay::Ms30,
        }
    }
    /// Enable RX delay (`DMIC_RX_DLT_EN`).
    #[doc(alias = "DMIC_RX_DLT_EN")]
    #[inline]
    pub const fn enable_rx_delay(self) -> Self {
        Self(self.0 | Self::DMIC_RX_DLT_EN)
    }
    /// Disable RX delay.
    #[inline]
    pub const fn disable_rx_delay(self) -> Self {
        Self(self.0 & !Self::DMIC_RX_DLT_EN)
    }
    /// Check whether RX delay is enabled.
    #[inline]
    pub const fn is_rx_delay_enabled(self) -> bool {
        (self.0 & Self::DMIC_RX_DLT_EN) != 0
    }
    /// Set oversampling (`DMIC_OSR`).
    #[doc(alias = "DMIC_OSR")]
    #[inline]
    pub const fn set_oversampling(self, oversampling: DmicOversampling) -> Self {
        Self((self.0 & !Self::DMIC_OSR) | (Self::DMIC_OSR & ((oversampling as u32) << 8)))
    }
    /// Get oversampling.
    #[inline]
    pub const fn oversampling(self) -> DmicOversampling {
        match (self.0 & Self::DMIC_OSR) >> 8 {
            0 => DmicOversampling::Div128,
            _ => DmicOversampling::Div64,
        }
    }
    /// Enable decimator2 (`EN_DEC2_FLT`).
    #[doc(alias = "EN_DEC2_FLT")]
    #[inline]
    pub const fn enable_decimator2(self) -> Self {
        Self(self.0 | Self::EN_DEC2_FLT)
    }
    /// Disable decimator2.
    #[inline]
    pub const fn disable_decimator2(self) -> Self {
        Self(self.0 & !Self::EN_DEC2_FLT)
    }
    /// Check whether decimator2 is enabled.
    #[inline]
    pub const fn is_decimator2_enabled(self) -> bool {
        (self.0 & Self::EN_DEC2_FLT) != 0
    }
    /// Enable decimator1 (`EN_DEC1_FLT`).
    #[doc(alias = "EN_DEC1_FLT")]
    #[inline]
    pub const fn enable_decimator1(self) -> Self {
        Self(self.0 | Self::EN_DEC1_FLT)
    }
    /// Disable decimator1.
    #[inline]
    pub const fn disable_decimator1(self) -> Self {
        Self(self.0 & !Self::EN_DEC1_FLT)
    }
    /// Check whether decimator1 is enabled.
    #[inline]
    pub const fn is_decimator1_enabled(self) -> bool {
        (self.0 & Self::EN_DEC1_FLT) != 0
    }
    /// Enable data swap (`DATA_SWAP`).
    #[doc(alias = "DATA_SWAP")]
    #[inline]
    pub const fn enable_data_swap(self) -> Self {
        Self(self.0 | Self::DATA_SWAP)
    }
    /// Disable data swap.
    #[inline]
    pub const fn disable_data_swap(self) -> Self {
        Self(self.0 & !Self::DATA_SWAP)
    }
    /// Check whether data swap is enabled.
    #[inline]
    pub const fn is_data_swap_enabled(self) -> bool {
        (self.0 & Self::DATA_SWAP) != 0
    }
    /// Enable interface (`IF_EN`).
    #[doc(alias = "IF_EN")]
    #[inline]
    pub const fn enable_interface(self) -> Self {
        Self(self.0 | Self::IF_EN)
    }
    /// Disable interface.
    #[inline]
    pub const fn disable_interface(self) -> Self {
        Self(self.0 & !Self::IF_EN)
    }
    /// Check whether interface is enabled.
    #[inline]
    pub const fn is_interface_enabled(self) -> bool {
        (self.0 & Self::IF_EN) != 0
    }
    /// Set sample rate (`FS_DMIC_IN`).
    #[doc(alias = "FS_DMIC_IN")]
    #[inline]
    pub const fn set_sample_rate(self, value: u8) -> Self {
        Self((self.0 & !Self::FS_DMIC_IN) | (Self::FS_DMIC_IN & ((value as u32) << 1)))
    }
    /// Get sample rate.
    #[inline]
    pub const fn sample_rate(self) -> u8 {
        ((self.0 & Self::FS_DMIC_IN) >> 1) as u8
    }
    /// Set clock (`RX_CLK_FRE`).
    #[doc(alias = "RX_CLK_FRE")]
    #[inline]
    pub const fn set_clock(self, clock: AudioClock) -> Self {
        Self((self.0 & !Self::RX_CLK_FRE) | (Self::RX_CLK_FRE & (clock as u32)))
    }
    /// Get clock.
    #[inline]
    pub const fn clock(self) -> AudioClock {
        match self.0 & Self::RX_CLK_FRE {
            0 => AudioClock::Clock24_576K,
            _ => AudioClock::Clock22_5792K,
        }
    }
}

/// RX HPF control.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct RxHpfCtrl(u32);

#[rustfmt::skip]
impl RxHpfCtrl {
    const HPF2_EN: u32 = 0x1<<1;
    const HPF1_EN: u32 = 0x1<<0;

    /// Enable hpf2 (`HPF2_EN`).
    #[doc(alias = "HPF2_EN")]
    #[inline]
    pub const fn enable_hpf2(self) -> Self {
        Self(self.0 | Self::HPF2_EN)
    }
    /// Disable hpf2.
    #[inline]
    pub const fn disable_hpf2(self) -> Self {
        Self(self.0 & !Self::HPF2_EN)
    }
    /// Check whether hpf2 is enabled.
    #[inline]
    pub const fn is_hpf2_enabled(self) -> bool {
        (self.0 & Self::HPF2_EN) != 0
    }
    /// Enable hpf1 (`HPF1_EN`).
    #[doc(alias = "HPF1_EN")]
    #[inline]
    pub const fn enable_hpf1(self) -> Self {
        Self(self.0 | Self::HPF1_EN)
    }
    /// Disable hpf1.
    #[inline]
    pub const fn disable_hpf1(self) -> Self {
        Self(self.0 & !Self::HPF1_EN)
    }
    /// Check whether hpf1 is enabled.
    #[inline]
    pub const fn is_hpf1_enabled(self) -> bool {
        (self.0 & Self::HPF1_EN) != 0
    }
}

/// RX digital volume control 1/2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct RxDvcCtrl(u32);

#[rustfmt::skip]
impl RxDvcCtrl {
    const DVC2_GAIN: u32 = 0xFF<<24;
    const DVC1_GAIN: u32 = 0xFF<<16;
    const DVC2_EN: u32 = 0x1<<1;
    const DVC1_EN: u32 = 0x1<<0;

    /// Set DVC2 gain (`DVC2_GAIN`).
    #[doc(alias = "DVC2_GAIN")]
    #[inline]
    pub const fn set_dvc2_gain(self, gain: u8) -> Self {
        Self((self.0 & !Self::DVC2_GAIN) | (Self::DVC2_GAIN & ((gain as u32) << 24)))
    }
    /// Get DVC2 gain.
    #[inline]
    pub const fn dvc2_gain(self) -> u8 {
        ((self.0 & Self::DVC2_GAIN) >> 24) as u8
    }
    /// Set DVC1 gain (`DVC1_GAIN`).
    #[doc(alias = "DVC1_GAIN")]
    #[inline]
    pub const fn set_dvc1_gain(self, gain: u8) -> Self {
        Self((self.0 & !Self::DVC1_GAIN) | (Self::DVC1_GAIN & ((gain as u32) << 16)))
    }
    /// Get DVC1 gain.
    #[inline]
    pub const fn dvc1_gain(self) -> u8 {
        ((self.0 & Self::DVC1_GAIN) >> 16) as u8
    }
    /// Enable DVC2 (`DVC2_EN`).
    #[doc(alias = "DVC2_EN")]
    #[inline]
    pub const fn enable_dvc2(self) -> Self {
        Self(self.0 | Self::DVC2_EN)
    }
    /// Disable DVC2.
    #[inline]
    pub const fn disable_dvc2(self) -> Self {
        Self(self.0 & !Self::DVC2_EN)
    }
    /// Check whether DVC2 is enabled.
    #[inline]
    pub const fn is_dvc2_enabled(self) -> bool {
        (self.0 & Self::DVC2_EN) != 0
    }
    /// Enable DVC1 (`DVC1_EN`).
    #[doc(alias = "DVC1_EN")]
    #[inline]
    pub const fn enable_dvc1(self) -> Self {
        Self(self.0 | Self::DVC1_EN)
    }
    /// Disable DVC1.
    #[inline]
    pub const fn disable_dvc1(self) -> Self {
        Self(self.0 & !Self::DVC1_EN)
    }
    /// Check whether DVC1 is enabled.
    #[inline]
    pub const fn is_dvc1_enabled(self) -> bool {
        (self.0 & Self::DVC1_EN) != 0
    }
}

/// TX mixer control.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct TxMixerCtrl(u32);

#[rustfmt::skip]
impl TxMixerCtrl {
    const MIX0_EN: u32 = 0x1<<31;
    const MIX1_EN: u32 = 0x1<<30;
    const MIX1_GAIN: u32 = 0x1F<<24;
    const MIX0_GAIN: u32 = 0x1F<<16;
    const MIX1_PATH: u32 = 0x1F<<8;
    const MIX0_PATH: u32 = 0x1F;

    /// Enable MIX0 (`MIX0_EN`).
    #[doc(alias = "MIX0_EN")]
    #[inline]
    pub const fn enable_mix0(self) -> Self {
        Self(self.0 | Self::MIX0_EN)
    }
    /// Disable MIX0.
    #[inline]
    pub const fn disable_mix0(self) -> Self {
        Self(self.0 & !Self::MIX0_EN)
    }
    /// Check whether MIX0 is enabled.
    #[inline]
    pub const fn is_mix0_enabled(self) -> bool {
        (self.0 & Self::MIX0_EN) != 0
    }
    /// Enable MIX1 (`MIX1_EN`).
    #[doc(alias = "MIX1_EN")]
    #[inline]
    pub const fn enable_mix1(self) -> Self {
        Self(self.0 | Self::MIX1_EN)
    }
    /// Disable MIX1.
    #[inline]
    pub const fn disable_mix1(self) -> Self {
        Self(self.0 & !Self::MIX1_EN)
    }
    /// Check whether MIX1 is enabled.
    #[inline]
    pub const fn is_mix1_enabled(self) -> bool {
        (self.0 & Self::MIX1_EN) != 0
    }
    /// Set MIX1 gain (`MIX1_GAIN`).
    #[doc(alias = "MIX1_GAIN")]
    #[inline]
    pub const fn set_mix1_gain(self, gain: u8) -> Self {
        Self((self.0 & !Self::MIX1_GAIN) | (Self::MIX1_GAIN & ((gain as u32) << 24)))
    }
    /// Get MIX1 gain.
    #[inline]
    pub const fn mix1_gain(self) -> u8 {
        ((self.0 & Self::MIX1_GAIN) >> 24) as u8
    }
    /// Set MIX0 gain (`MIX0_GAIN`).
    #[doc(alias = "MIX0_GAIN")]
    #[inline]
    pub const fn set_mix0_gain(self, gain: u8) -> Self {
        Self((self.0 & !Self::MIX0_GAIN) | (Self::MIX0_GAIN & ((gain as u32) << 16)))
    }
    /// Get MIX0 gain.
    #[inline]
    pub const fn mix0_gain(self) -> u8 {
        ((self.0 & Self::MIX0_GAIN) >> 16) as u8
    }
    /// Set MIX1 path (`MIX1_PATH`).
    #[doc(alias = "MIX1_PATH")]
    #[inline]
    pub const fn set_mix1_path(self, path: u8) -> Self {
        Self((self.0 & !Self::MIX1_PATH) | (Self::MIX1_PATH & ((path as u32) << 8)))
    }
    /// Get MIX1 path.
    #[inline]
    pub const fn mix1_path(self) -> u8 {
        ((self.0 & Self::MIX1_PATH) >> 8) as u8
    }
    /// Set MIX0 path (`MIX0_PATH`).
    #[doc(alias = "MIX0_PATH")]
    #[inline]
    pub const fn set_mix0_path(self, path: u8) -> Self {
        Self((self.0 & !Self::MIX0_PATH) | (Self::MIX0_PATH & (path as u32)))
    }
    /// Get MIX0 path.
    #[inline]
    pub const fn mix0_path(self) -> u8 {
        (self.0 & Self::MIX0_PATH) as u8
    }
}

/// TX digital volume control 3/4.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct TxDvcCtrl(u32);

#[rustfmt::skip]
impl TxDvcCtrl {
    const DVC4_GAIN: u32 = 0xFF<<24;
    const DVC3_GAIN: u32 = 0xFF<<16;
    const DVC4_EN: u32 = 0x1<<1;
    const DVC3_EN: u32 = 0x1<<0;

    /// Set DVC4 gain (`DVC4_GAIN`).
    #[doc(alias = "DVC4_GAIN")]
    #[inline]
    pub const fn set_dvc4_gain(self, gain: u8) -> Self {
        Self((self.0 & !Self::DVC4_GAIN) | (Self::DVC4_GAIN & ((gain as u32) << 24)))
    }
    /// Get DVC4 gain.
    #[inline]
    pub const fn dvc4_gain(self) -> u8 {
        ((self.0 & Self::DVC4_GAIN) >> 24) as u8
    }
    /// Set DVC3 gain (`DVC3_GAIN`).
    #[doc(alias = "DVC3_GAIN")]
    #[inline]
    pub const fn set_dvc3_gain(self, gain: u8) -> Self {
        Self((self.0 & !Self::DVC3_GAIN) | (Self::DVC3_GAIN & ((gain as u32) << 16)))
    }
    /// Get DVC3 gain.
    #[inline]
    pub const fn dvc3_gain(self) -> u8 {
        ((self.0 & Self::DVC3_GAIN) >> 16) as u8
    }
    /// Enable DVC4 (`DVC4_EN`).
    #[doc(alias = "DVC4_EN")]
    #[inline]
    pub const fn enable_dvc4(self) -> Self {
        Self(self.0 | Self::DVC4_EN)
    }
    /// Disable DVC4.
    #[inline]
    pub const fn disable_dvc4(self) -> Self {
        Self(self.0 & !Self::DVC4_EN)
    }
    /// Check whether DVC4 is enabled.
    #[inline]
    pub const fn is_dvc4_enabled(self) -> bool {
        (self.0 & Self::DVC4_EN) != 0
    }
    /// Enable DVC3 (`DVC3_EN`).
    #[doc(alias = "DVC3_EN")]
    #[inline]
    pub const fn enable_dvc3(self) -> Self {
        Self(self.0 | Self::DVC3_EN)
    }
    /// Disable DVC3.
    #[inline]
    pub const fn disable_dvc3(self) -> Self {
        Self(self.0 & !Self::DVC3_EN)
    }
    /// Check whether DVC3 is enabled.
    #[inline]
    pub const fn is_dvc3_enabled(self) -> bool {
        (self.0 & Self::DVC3_EN) != 0
    }
}

/// TX playback control.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct TxPlaybackCtrl(u32);

#[rustfmt::skip]
impl TxPlaybackCtrl {
    const DLT: u32 = 0x1<<12;
    const ADOUT_SHIFT: u32 = 0x7<<8;
    const IF_CH1_EN: u32 = 0x1<<6;
    const IF_CH0_EN: u32 = 0x1<<5;
    const IF_EN: u32 = 0x1<<4;
    const FS_OUT: u32 = 0x7<<1;
    const CLK: u32 = 0x1<<0;

    /// Enable DLT (`DLT`).
    #[doc(alias = "DLT")]
    #[inline]
    pub const fn enable_dlt(self) -> Self {
        Self(self.0 | Self::DLT)
    }
    /// Disable DLT.
    #[inline]
    pub const fn disable_dlt(self) -> Self {
        Self(self.0 & !Self::DLT)
    }
    /// Check whether DLT is enabled.
    #[inline]
    pub const fn is_dlt_enabled(self) -> bool {
        (self.0 & Self::DLT) != 0
    }
    /// Set ADOUT shift (`ADOUT_SHIFT`).
    #[doc(alias = "ADOUT_SHIFT")]
    #[inline]
    pub const fn set_adout_shift(self, shift: u8) -> Self {
        Self((self.0 & !Self::ADOUT_SHIFT) | (Self::ADOUT_SHIFT & ((shift as u32) << 8)))
    }
    /// Get ADOUT shift.
    #[inline]
    pub const fn adout_shift(self) -> u8 {
        ((self.0 & Self::ADOUT_SHIFT) >> 8) as u8
    }
    /// Enable channel1 (`IF_CH1_EN`).
    #[doc(alias = "IF_CH1_EN")]
    #[inline]
    pub const fn enable_channel1(self) -> Self {
        Self(self.0 | Self::IF_CH1_EN)
    }
    /// Disable channel1.
    #[inline]
    pub const fn disable_channel1(self) -> Self {
        Self(self.0 & !Self::IF_CH1_EN)
    }
    /// Check whether channel1 is enabled.
    #[inline]
    pub const fn is_channel1_enabled(self) -> bool {
        (self.0 & Self::IF_CH1_EN) != 0
    }
    /// Enable channel0 (`IF_CH0_EN`).
    #[doc(alias = "IF_CH0_EN")]
    #[inline]
    pub const fn enable_channel0(self) -> Self {
        Self(self.0 | Self::IF_CH0_EN)
    }
    /// Disable channel0.
    #[inline]
    pub const fn disable_channel0(self) -> Self {
        Self(self.0 & !Self::IF_CH0_EN)
    }
    /// Check whether channel0 is enabled.
    #[inline]
    pub const fn is_channel0_enabled(self) -> bool {
        (self.0 & Self::IF_CH0_EN) != 0
    }
    /// Enable interface (`IF_EN`).
    #[doc(alias = "IF_EN")]
    #[inline]
    pub const fn enable_interface(self) -> Self {
        Self(self.0 | Self::IF_EN)
    }
    /// Disable interface.
    #[inline]
    pub const fn disable_interface(self) -> Self {
        Self(self.0 & !Self::IF_EN)
    }
    /// Check whether interface is enabled.
    #[inline]
    pub const fn is_interface_enabled(self) -> bool {
        (self.0 & Self::IF_EN) != 0
    }
    /// Set sample rate (`FS_OUT`).
    #[doc(alias = "FS_OUT")]
    #[inline]
    pub const fn set_sample_rate(self, value: u8) -> Self {
        Self((self.0 & !Self::FS_OUT) | (Self::FS_OUT & ((value as u32) << 1)))
    }
    /// Get sample rate.
    #[inline]
    pub const fn sample_rate(self) -> u8 {
        ((self.0 & Self::FS_OUT) >> 1) as u8
    }
    /// Set clock (`CLK`).
    #[doc(alias = "CLK")]
    #[inline]
    pub const fn set_clock(self, clock: AudioClock) -> Self {
        Self((self.0 & !Self::CLK) | (Self::CLK & (clock as u32)))
    }
    /// Get clock.
    #[inline]
    pub const fn clock(self) -> AudioClock {
        match self.0 & Self::CLK {
            0 => AudioClock::Clock24_576K,
            _ => AudioClock::Clock22_5792K,
        }
    }
}

/// TX sigma-delta control.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct TxSdmCtrl(u32);

#[rustfmt::skip]
impl TxSdmCtrl {
    const GAIN: u32 = 0xFFFFFF<<8;
    const CH1_EN: u32 = 0x1<<1;
    const CH0_EN: u32 = 0x1<<0;

    /// Set SDM gain (`GAIN`).
    #[doc(alias = "GAIN")]
    #[inline]
    pub const fn set_gain(self, gain: u32) -> Self {
        Self((self.0 & !Self::GAIN) | (Self::GAIN & (gain << 8)))
    }
    /// Get SDM gain.
    #[inline]
    pub const fn gain(self) -> u32 {
        (self.0 & Self::GAIN) >> 8
    }
    /// Enable channel1 (`CH1_EN`).
    #[doc(alias = "CH1_EN")]
    #[inline]
    pub const fn enable_channel1(self) -> Self {
        Self(self.0 | Self::CH1_EN)
    }
    /// Disable channel1.
    #[inline]
    pub const fn disable_channel1(self) -> Self {
        Self(self.0 & !Self::CH1_EN)
    }
    /// Check whether channel1 is enabled.
    #[inline]
    pub const fn is_channel1_enabled(self) -> bool {
        (self.0 & Self::CH1_EN) != 0
    }
    /// Enable channel0 (`CH0_EN`).
    #[doc(alias = "CH0_EN")]
    #[inline]
    pub const fn enable_channel0(self) -> Self {
        Self(self.0 | Self::CH0_EN)
    }
    /// Disable channel0.
    #[inline]
    pub const fn disable_channel0(self) -> Self {
        Self(self.0 & !Self::CH0_EN)
    }
    /// Check whether channel0 is enabled.
    #[inline]
    pub const fn is_channel0_enabled(self) -> bool {
        (self.0 & Self::CH0_EN) != 0
    }
}

/// TX PWM control.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct TxPwmCtrl(u32);

#[rustfmt::skip]
impl TxPwmCtrl {
    const PWM1_FADE_EN: u32 = 0x1<<7;
    const PDM1_EN: u32 = 0x1<<6;
    const PWM1_DIFEN: u32 = 0x1<<5;
    const PWM1_EN: u32 = 0x1<<4;
    const PWM0_FADE_EN: u32 = 0x1<<3;
    const PDM0_EN: u32 = 0x1<<2;
    const PWM0_DIFEN: u32 = 0x1<<1;
    const PWM0_EN: u32 = 0x1<<0;

    /// Enable fade1 (`PWM1_FADE_EN`).
    #[doc(alias = "PWM1_FADE_EN")]
    #[inline]
    pub const fn enable_fade1(self) -> Self {
        Self(self.0 | Self::PWM1_FADE_EN)
    }
    /// Disable fade1.
    #[inline]
    pub const fn disable_fade1(self) -> Self {
        Self(self.0 & !Self::PWM1_FADE_EN)
    }
    /// Check whether fade1 is enabled.
    #[inline]
    pub const fn is_fade1_enabled(self) -> bool {
        (self.0 & Self::PWM1_FADE_EN) != 0
    }
    /// Enable PDM1 (`PDM1_EN`).
    #[doc(alias = "PDM1_EN")]
    #[inline]
    pub const fn enable_pdm1(self) -> Self {
        Self(self.0 | Self::PDM1_EN)
    }
    /// Disable PDM1.
    #[inline]
    pub const fn disable_pdm1(self) -> Self {
        Self(self.0 & !Self::PDM1_EN)
    }
    /// Check whether PDM1 is enabled.
    #[inline]
    pub const fn is_pdm1_enabled(self) -> bool {
        (self.0 & Self::PDM1_EN) != 0
    }
    /// Enable differential1 (`PWM1_DIFEN`).
    #[doc(alias = "PWM1_DIFEN")]
    #[inline]
    pub const fn enable_differential1(self) -> Self {
        Self(self.0 | Self::PWM1_DIFEN)
    }
    /// Disable differential1.
    #[inline]
    pub const fn disable_differential1(self) -> Self {
        Self(self.0 & !Self::PWM1_DIFEN)
    }
    /// Check whether differential1 is enabled.
    #[inline]
    pub const fn is_differential1_enabled(self) -> bool {
        (self.0 & Self::PWM1_DIFEN) != 0
    }
    /// Enable PWM1 (`PWM1_EN`).
    #[doc(alias = "PWM1_EN")]
    #[inline]
    pub const fn enable_pwm1(self) -> Self {
        Self(self.0 | Self::PWM1_EN)
    }
    /// Disable PWM1.
    #[inline]
    pub const fn disable_pwm1(self) -> Self {
        Self(self.0 & !Self::PWM1_EN)
    }
    /// Check whether PWM1 is enabled.
    #[inline]
    pub const fn is_pwm1_enabled(self) -> bool {
        (self.0 & Self::PWM1_EN) != 0
    }
    /// Enable fade0 (`PWM0_FADE_EN`).
    #[doc(alias = "PWM0_FADE_EN")]
    #[inline]
    pub const fn enable_fade0(self) -> Self {
        Self(self.0 | Self::PWM0_FADE_EN)
    }
    /// Disable fade0.
    #[inline]
    pub const fn disable_fade0(self) -> Self {
        Self(self.0 & !Self::PWM0_FADE_EN)
    }
    /// Check whether fade0 is enabled.
    #[inline]
    pub const fn is_fade0_enabled(self) -> bool {
        (self.0 & Self::PWM0_FADE_EN) != 0
    }
    /// Enable PDM0 (`PDM0_EN`).
    #[doc(alias = "PDM0_EN")]
    #[inline]
    pub const fn enable_pdm0(self) -> Self {
        Self(self.0 | Self::PDM0_EN)
    }
    /// Disable PDM0.
    #[inline]
    pub const fn disable_pdm0(self) -> Self {
        Self(self.0 & !Self::PDM0_EN)
    }
    /// Check whether PDM0 is enabled.
    #[inline]
    pub const fn is_pdm0_enabled(self) -> bool {
        (self.0 & Self::PDM0_EN) != 0
    }
    /// Enable differential0 (`PWM0_DIFEN`).
    #[doc(alias = "PWM0_DIFEN")]
    #[inline]
    pub const fn enable_differential0(self) -> Self {
        Self(self.0 | Self::PWM0_DIFEN)
    }
    /// Disable differential0.
    #[inline]
    pub const fn disable_differential0(self) -> Self {
        Self(self.0 & !Self::PWM0_DIFEN)
    }
    /// Check whether differential0 is enabled.
    #[inline]
    pub const fn is_differential0_enabled(self) -> bool {
        (self.0 & Self::PWM0_DIFEN) != 0
    }
    /// Enable PWM0 (`PWM0_EN`).
    #[doc(alias = "PWM0_EN")]
    #[inline]
    pub const fn enable_pwm0(self) -> Self {
        Self(self.0 | Self::PWM0_EN)
    }
    /// Disable PWM0.
    #[inline]
    pub const fn disable_pwm0(self) -> Self {
        Self(self.0 & !Self::PWM0_EN)
    }
    /// Check whether PWM0 is enabled.
    #[inline]
    pub const fn is_pwm0_enabled(self) -> bool {
        (self.0 & Self::PWM0_EN) != 0
    }
}

/// DMIC RXFIFO control.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct DmicRxFifoCtrl(u32);

#[rustfmt::skip]
impl DmicRxFifoCtrl {
    const FLUSH: u32 = 0x1<<31;
    const CH1_EN: u32 = 0x1<<1;
    const CH0_EN: u32 = 0x1<<0;

    /// Flush FIFO (`FLUSH`).
    #[doc(alias = "FLUSH")]
    #[inline]
    pub const fn flush(self) -> Self {
        Self(self.0 | Self::FLUSH)
    }
    /// Enable channel1 (`CH1_EN`).
    #[doc(alias = "CH1_EN")]
    #[inline]
    pub const fn enable_channel1(self) -> Self {
        Self(self.0 | Self::CH1_EN)
    }
    /// Disable channel1.
    #[inline]
    pub const fn disable_channel1(self) -> Self {
        Self(self.0 & !Self::CH1_EN)
    }
    /// Check whether channel1 is enabled.
    #[inline]
    pub const fn is_channel1_enabled(self) -> bool {
        (self.0 & Self::CH1_EN) != 0
    }
    /// Enable channel0 (`CH0_EN`).
    #[doc(alias = "CH0_EN")]
    #[inline]
    pub const fn enable_channel0(self) -> Self {
        Self(self.0 | Self::CH0_EN)
    }
    /// Disable channel0.
    #[inline]
    pub const fn disable_channel0(self) -> Self {
        Self(self.0 & !Self::CH0_EN)
    }
    /// Check whether channel0 is enabled.
    #[inline]
    pub const fn is_channel0_enabled(self) -> bool {
        (self.0 & Self::CH0_EN) != 0
    }
}

/// TXFIFO control.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct TxFifoCtrl(u32);

#[rustfmt::skip]
impl TxFifoCtrl {
    const FLUSH: u32 = 0x1<<31;
    const CH1_EN: u32 = 0x1<<1;
    const CH0_EN: u32 = 0x1<<0;

    /// Flush FIFO (`FLUSH`).
    #[doc(alias = "FLUSH")]
    #[inline]
    pub const fn flush(self) -> Self {
        Self(self.0 | Self::FLUSH)
    }
    /// Enable channel1 (`CH1_EN`).
    #[doc(alias = "CH1_EN")]
    #[inline]
    pub const fn enable_channel1(self) -> Self {
        Self(self.0 | Self::CH1_EN)
    }
    /// Disable channel1.
    #[inline]
    pub const fn disable_channel1(self) -> Self {
        Self(self.0 & !Self::CH1_EN)
    }
    /// Check whether channel1 is enabled.
    #[inline]
    pub const fn is_channel1_enabled(self) -> bool {
        (self.0 & Self::CH1_EN) != 0
    }
    /// Enable channel0 (`CH0_EN`).
    #[doc(alias = "CH0_EN")]
    #[inline]
    pub const fn enable_channel0(self) -> Self {
        Self(self.0 | Self::CH0_EN)
    }
    /// Disable channel0.
    #[inline]
    pub const fn disable_channel0(self) -> Self {
        Self(self.0 & !Self::CH0_EN)
    }
    /// Check whether channel0 is enabled.
    #[inline]
    pub const fn is_channel0_enabled(self) -> bool {
        (self.0 & Self::CH0_EN) != 0
    }
}

/// FIFO interrupt enable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct FifoInterruptEnable(u32);

#[rustfmt::skip]
impl FifoInterruptEnable {
    const AUDOUT_DRQ_EN: u32 = 0x1<<7;
    const DMICIN_DRQ_EN: u32 = 0x1<<3;

    /// Enable AUDOUT DRQ (`AUDOUT_DRQ_EN`).
    #[doc(alias = "AUDOUT_DRQ_EN")]
    #[inline]
    pub const fn enable_audout_drq(self) -> Self {
        Self(self.0 | Self::AUDOUT_DRQ_EN)
    }
    /// Disable AUDOUT DRQ.
    #[inline]
    pub const fn disable_audout_drq(self) -> Self {
        Self(self.0 & !Self::AUDOUT_DRQ_EN)
    }
    /// Check whether AUDOUT DRQ is enabled.
    #[inline]
    pub const fn is_audout_drq_enabled(self) -> bool {
        (self.0 & Self::AUDOUT_DRQ_EN) != 0
    }
    /// Enable DMICIN DRQ (`DMICIN_DRQ_EN`).
    #[doc(alias = "DMICIN_DRQ_EN")]
    #[inline]
    pub const fn enable_dmicin_drq(self) -> Self {
        Self(self.0 | Self::DMICIN_DRQ_EN)
    }
    /// Disable DMICIN DRQ.
    #[inline]
    pub const fn disable_dmicin_drq(self) -> Self {
        Self(self.0 & !Self::DMICIN_DRQ_EN)
    }
    /// Check whether DMICIN DRQ is enabled.
    #[inline]
    pub const fn is_dmicin_drq_enabled(self) -> bool {
        (self.0 & Self::DMICIN_DRQ_EN) != 0
    }
}

/// FIFO status.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct FifoStatus(u32);

#[rustfmt::skip]
impl FifoStatus {
    const TXFIFO_SPACE: u32 = 0xFF<<16;

    /// Get TXFIFO space (`TXFIFO_SPACE`).
    #[doc(alias = "TXFIFO_SPACE")]
    #[inline]
    pub const fn txfifo_space(self) -> u8 {
        ((self.0 & Self::TXFIFO_SPACE) >> 16) as u8
    }
}

/// Fade control 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct FadeCtrl0(u32);

#[rustfmt::skip]
impl FadeCtrl0 {
    const MAX_VOL: u32 = 0xFF<<16;
    const STEP: u32 = 0xFF<<8;
    const CH1_EN: u32 = 0x1<<2;
    const CH0_EN: u32 = 0x1<<1;
    const EN: u32 = 0x1<<0;

    /// Set maximum volume (`MAX_VOL`).
    #[doc(alias = "MAX_VOL")]
    #[inline]
    pub const fn set_max_volume(self, volume: u8) -> Self {
        Self((self.0 & !Self::MAX_VOL) | (Self::MAX_VOL & ((volume as u32) << 16)))
    }
    /// Get maximum volume.
    #[inline]
    pub const fn max_volume(self) -> u8 {
        ((self.0 & Self::MAX_VOL) >> 16) as u8
    }
    /// Set fade step (`STEP`).
    #[doc(alias = "STEP")]
    #[inline]
    pub const fn set_step(self, step: u8) -> Self {
        Self((self.0 & !Self::STEP) | (Self::STEP & ((step as u32) << 8)))
    }
    /// Get fade step.
    #[inline]
    pub const fn step(self) -> u8 {
        ((self.0 & Self::STEP) >> 8) as u8
    }
    /// Enable channel1 (`CH1_EN`).
    #[doc(alias = "CH1_EN")]
    #[inline]
    pub const fn enable_channel1(self) -> Self {
        Self(self.0 | Self::CH1_EN)
    }
    /// Disable channel1.
    #[inline]
    pub const fn disable_channel1(self) -> Self {
        Self(self.0 & !Self::CH1_EN)
    }
    /// Check whether channel1 is enabled.
    #[inline]
    pub const fn is_channel1_enabled(self) -> bool {
        (self.0 & Self::CH1_EN) != 0
    }
    /// Enable channel0 (`CH0_EN`).
    #[doc(alias = "CH0_EN")]
    #[inline]
    pub const fn enable_channel0(self) -> Self {
        Self(self.0 | Self::CH0_EN)
    }
    /// Disable channel0.
    #[inline]
    pub const fn disable_channel0(self) -> Self {
        Self(self.0 & !Self::CH0_EN)
    }
    /// Check whether channel0 is enabled.
    #[inline]
    pub const fn is_channel0_enabled(self) -> bool {
        (self.0 & Self::CH0_EN) != 0
    }
    /// Get enable (`EN`).
    #[doc(alias = "EN")]
    #[inline]
    pub const fn enable(self) -> Self {
        Self(self.0 | Self::EN)
    }
    /// Get disable.
    #[inline]
    pub const fn disable(self) -> Self {
        Self(self.0 & !Self::EN)
    }
    /// Check whether enabled is enabled.
    #[inline]
    pub const fn is_enabled(self) -> bool {
        (self.0 & Self::EN) != 0
    }
}

/// Fade control 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct FadeCtrl1(u32);

#[rustfmt::skip]
impl FadeCtrl1 {
    const MAX_VOL: u32 = 0x7FFF<<16;
    const TARGET_VOL: u32 = 0x7FFF;

    /// Set max volume (`MAX_VOL`).
    #[doc(alias = "MAX_VOL")]
    #[inline]
    pub const fn set_max_volume(self, volume: u16) -> Self {
        Self((self.0 & !Self::MAX_VOL) | (Self::MAX_VOL & ((volume as u32) << 16)))
    }
    /// Get max volume.
    #[inline]
    pub const fn max_volume(self) -> u16 {
        ((self.0 & Self::MAX_VOL) >> 16) as u16
    }
    /// Set target volume (`TARGET_VOL`).
    #[doc(alias = "TARGET_VOL")]
    #[inline]
    pub const fn set_target_volume(self, volume: u16) -> Self {
        Self((self.0 & !Self::TARGET_VOL) | (Self::TARGET_VOL & (volume as u32)))
    }
    /// Get target volume.
    #[inline]
    pub const fn target_volume(self) -> u16 {
        (self.0 & Self::TARGET_VOL) as u16
    }
}

/// Global control.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct GlobeCtrl(u32);

#[rustfmt::skip]
impl GlobeCtrl {
    const GLB_RST: u32 = 0x1<<2;
    const TX_GLBEN: u32 = 0x1<<1;
    const RX_GLBEN: u32 = 0x1<<0;

    /// Assert global reset (`GLB_RST`).
    #[doc(alias = "GLB_RST")]
    #[inline]
    pub const fn assert_reset(self) -> Self {
        Self(self.0 | Self::GLB_RST)
    }
    /// Release global reset.
    #[inline]
    pub const fn release_reset(self) -> Self {
        Self(self.0 & !Self::GLB_RST)
    }
    /// Check whether reset asserted.
    #[inline]
    pub const fn is_reset_asserted(self) -> bool {
        (self.0 & Self::GLB_RST) != 0
    }
    /// Enable TX (`TX_GLBEN`).
    #[doc(alias = "TX_GLBEN")]
    #[inline]
    pub const fn enable_tx(self) -> Self {
        Self(self.0 | Self::TX_GLBEN)
    }
    /// Disable TX.
    #[inline]
    pub const fn disable_tx(self) -> Self {
        Self(self.0 & !Self::TX_GLBEN)
    }
    /// Check whether TX is enabled.
    #[inline]
    pub const fn is_tx_enabled(self) -> bool {
        (self.0 & Self::TX_GLBEN) != 0
    }
    /// Enable RX (`RX_GLBEN`).
    #[doc(alias = "RX_GLBEN")]
    #[inline]
    pub const fn enable_rx(self) -> Self {
        Self(self.0 | Self::RX_GLBEN)
    }
    /// Disable RX.
    #[inline]
    pub const fn disable_rx(self) -> Self {
        Self(self.0 & !Self::RX_GLBEN)
    }
    /// Check whether RX is enabled.
    #[inline]
    pub const fn is_rx_enabled(self) -> bool {
        (self.0 & Self::RX_GLBEN) != 0
    }
}

/// ADC interface control.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct AdcIfCtrl(u32);

#[rustfmt::skip]
impl AdcIfCtrl {
    const FILT_SEL: u32 = 0x1<<16;
    const ADOUT_SHIFT_EN: u32 = 0x1<<15;
    const ADOUT_SHIFT: u32 = 0x7<<12;
    const ADC_RX_DLT: u32 = 0x1<<10;
    const ADC_RX_DLT_EN: u32 = 0x1<<9;
    const EN_DEC0: u32 = 0x1<<6;
    const FS_ADC_IN: u32 = 0x7<<1;
    const RX_CLK_FRE: u32 = 0x1<<0;

    /// Set filter select (`FILT_SEL`).
    #[doc(alias = "FILT_SEL")]
    #[inline]
    pub const fn set_filter_select(self, selected: bool) -> Self {
        if selected {
            Self(self.0 | Self::FILT_SEL)
        } else {
            Self(self.0 & !Self::FILT_SEL)
        }
    }
    /// Get filter select.
    #[inline]
    pub const fn filter_select(self) -> bool {
        (self.0 & Self::FILT_SEL) != 0
    }
    /// Enable ADOUT shift (`ADOUT_SHIFT_EN`).
    #[doc(alias = "ADOUT_SHIFT_EN")]
    #[inline]
    pub const fn enable_adout_shift(self) -> Self {
        Self(self.0 | Self::ADOUT_SHIFT_EN)
    }
    /// Disable ADOUT shift.
    #[inline]
    pub const fn disable_adout_shift(self) -> Self {
        Self(self.0 & !Self::ADOUT_SHIFT_EN)
    }
    /// Check whether ADOUT shift is enabled.
    #[inline]
    pub const fn is_adout_shift_enabled(self) -> bool {
        (self.0 & Self::ADOUT_SHIFT_EN) != 0
    }
    /// Set ADOUT shift (`ADOUT_SHIFT`).
    #[doc(alias = "ADOUT_SHIFT")]
    #[inline]
    pub const fn set_adout_shift(self, shift: u8) -> Self {
        Self((self.0 & !Self::ADOUT_SHIFT) | (Self::ADOUT_SHIFT & ((shift as u32) << 12)))
    }
    /// Get ADOUT shift.
    #[inline]
    pub const fn adout_shift(self) -> u8 {
        ((self.0 & Self::ADOUT_SHIFT) >> 12) as u8
    }
    /// Set RX delay (`ADC_RX_DLT`).
    #[doc(alias = "ADC_RX_DLT")]
    #[inline]
    pub const fn set_rx_delay(self, delayed: bool) -> Self {
        if delayed {
            Self(self.0 | Self::ADC_RX_DLT)
        } else {
            Self(self.0 & !Self::ADC_RX_DLT)
        }
    }
    /// Get RX delay.
    #[inline]
    pub const fn rx_delay(self) -> bool {
        (self.0 & Self::ADC_RX_DLT) != 0
    }
    /// Enable RX delay (`ADC_RX_DLT_EN`).
    #[doc(alias = "ADC_RX_DLT_EN")]
    #[inline]
    pub const fn enable_rx_delay(self) -> Self {
        Self(self.0 | Self::ADC_RX_DLT_EN)
    }
    /// Disable RX delay.
    #[inline]
    pub const fn disable_rx_delay(self) -> Self {
        Self(self.0 & !Self::ADC_RX_DLT_EN)
    }
    /// Check whether RX delay is enabled.
    #[inline]
    pub const fn is_rx_delay_enabled(self) -> bool {
        (self.0 & Self::ADC_RX_DLT_EN) != 0
    }
    /// Enable decimator0 (`EN_DEC0`).
    #[doc(alias = "EN_DEC0")]
    #[inline]
    pub const fn enable_decimator0(self) -> Self {
        Self(self.0 | Self::EN_DEC0)
    }
    /// Disable decimator0.
    #[inline]
    pub const fn disable_decimator0(self) -> Self {
        Self(self.0 & !Self::EN_DEC0)
    }
    /// Check whether decimator0 is enabled.
    #[inline]
    pub const fn is_decimator0_enabled(self) -> bool {
        (self.0 & Self::EN_DEC0) != 0
    }
    /// Set sample rate (`FS_ADC_IN`).
    #[doc(alias = "FS_ADC_IN")]
    #[inline]
    pub const fn set_sample_rate(self, value: u8) -> Self {
        Self((self.0 & !Self::FS_ADC_IN) | (Self::FS_ADC_IN & ((value as u32) << 1)))
    }
    /// Get sample rate.
    #[inline]
    pub const fn sample_rate(self) -> u8 {
        ((self.0 & Self::FS_ADC_IN) >> 1) as u8
    }
    /// Set clock (`RX_CLK_FRE`).
    #[doc(alias = "RX_CLK_FRE")]
    #[inline]
    pub const fn set_clock(self, clock: AudioClock) -> Self {
        Self((self.0 & !Self::RX_CLK_FRE) | (Self::RX_CLK_FRE & (clock as u32)))
    }
    /// Get clock.
    #[inline]
    pub const fn clock(self) -> AudioClock {
        match self.0 & Self::RX_CLK_FRE {
            0 => AudioClock::Clock24_576K,
            _ => AudioClock::Clock22_5792K,
        }
    }
}

/// ADC HPF control.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct AdcHpfCtrl(u32);

#[rustfmt::skip]
impl AdcHpfCtrl {
    const HPF0_EN: u32 = 0x1<<0;

    /// Enable hpf0 (`HPF0_EN`).
    #[doc(alias = "HPF0_EN")]
    #[inline]
    pub const fn enable_hpf0(self) -> Self {
        Self(self.0 | Self::HPF0_EN)
    }
    /// Disable hpf0.
    #[inline]
    pub const fn disable_hpf0(self) -> Self {
        Self(self.0 & !Self::HPF0_EN)
    }
    /// Check whether hpf0 is enabled.
    #[inline]
    pub const fn is_hpf0_enabled(self) -> bool {
        (self.0 & Self::HPF0_EN) != 0
    }
}

/// ADC digital volume control 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct AdcDvcCtrl(u32);

#[rustfmt::skip]
impl AdcDvcCtrl {
    const DVC0_GAIN: u32 = 0xFF<<16;
    const DVC0_EN: u32 = 0x1<<0;

    /// Set DVC0 gain (`DVC0_GAIN`).
    #[doc(alias = "DVC0_GAIN")]
    #[inline]
    pub const fn set_dvc0_gain(self, gain: u8) -> Self {
        Self((self.0 & !Self::DVC0_GAIN) | (Self::DVC0_GAIN & ((gain as u32) << 16)))
    }
    /// Get DVC0 gain.
    #[inline]
    pub const fn dvc0_gain(self) -> u8 {
        ((self.0 & Self::DVC0_GAIN) >> 16) as u8
    }
    /// Enable DVC0 (`DVC0_EN`).
    #[doc(alias = "DVC0_EN")]
    #[inline]
    pub const fn enable_dvc0(self) -> Self {
        Self(self.0 | Self::DVC0_EN)
    }
    /// Disable DVC0.
    #[inline]
    pub const fn disable_dvc0(self) -> Self {
        Self(self.0 & !Self::DVC0_EN)
    }
    /// Check whether DVC0 is enabled.
    #[inline]
    pub const fn is_dvc0_enabled(self) -> bool {
        (self.0 & Self::DVC0_EN) != 0
    }
}

/// ADC RXFIFO control.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct AdcRxFifoCtrl(u32);

#[rustfmt::skip]
impl AdcRxFifoCtrl {
    const FLUSH: u32 = 0x1<<31;
    const RXTH: u32 = 0xFF<<8;
    const EN: u32 = 0x1<<0;

    /// Flush FIFO (`FLUSH`).
    #[doc(alias = "FLUSH")]
    #[inline]
    pub const fn flush(self) -> Self {
        Self(self.0 | Self::FLUSH)
    }
    /// Set RX threshold (`RXTH`).
    #[doc(alias = "RXTH")]
    #[inline]
    pub const fn set_rx_threshold(self, threshold: u8) -> Self {
        Self((self.0 & !Self::RXTH) | (Self::RXTH & ((threshold as u32) << 8)))
    }
    /// Get RX threshold.
    #[inline]
    pub const fn rx_threshold(self) -> u8 {
        ((self.0 & Self::RXTH) >> 8) as u8
    }
    /// Get enable (`EN`).
    #[doc(alias = "EN")]
    #[inline]
    pub const fn enable(self) -> Self {
        Self(self.0 | Self::EN)
    }
    /// Get disable.
    #[inline]
    pub const fn disable(self) -> Self {
        Self(self.0 & !Self::EN)
    }
    /// Check whether enabled is enabled.
    #[inline]
    pub const fn is_enabled(self) -> bool {
        (self.0 & Self::EN) != 0
    }
}

/// ADC RXFIFO interrupt enable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct AdcRxFifoInterruptEnable(u32);

#[rustfmt::skip]
impl AdcRxFifoInterruptEnable {
    const ADCIN_DRQ_EN: u32 = 0x1<<3;

    /// Enable ADCIN DRQ (`ADCIN_DRQ_EN`).
    #[doc(alias = "ADCIN_DRQ_EN")]
    #[inline]
    pub const fn enable_adcin_drq(self) -> Self {
        Self(self.0 | Self::ADCIN_DRQ_EN)
    }
    /// Disable ADCIN DRQ.
    #[inline]
    pub const fn disable_adcin_drq(self) -> Self {
        Self(self.0 & !Self::ADCIN_DRQ_EN)
    }
    /// Check whether ADCIN DRQ is enabled.
    #[inline]
    pub const fn is_adcin_drq_enabled(self) -> bool {
        (self.0 & Self::ADCIN_DRQ_EN) != 0
    }
}

/// ADC control 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct AdcCtrl1(u32);

#[rustfmt::skip]
impl AdcCtrl1 {
    const MBIAS_EN: u32 = 0x1<<2;
    const PGA_EN: u32 = 0x1<<1;
    const ADC_EN: u32 = 0x1<<0;

    /// Enable MBIAS (`MBIAS_EN`).
    #[doc(alias = "MBIAS_EN")]
    #[inline]
    pub const fn enable_mbias(self) -> Self {
        Self(self.0 | Self::MBIAS_EN)
    }
    /// Disable MBIAS.
    #[inline]
    pub const fn disable_mbias(self) -> Self {
        Self(self.0 & !Self::MBIAS_EN)
    }
    /// Check whether MBIAS is enabled.
    #[inline]
    pub const fn is_mbias_enabled(self) -> bool {
        (self.0 & Self::MBIAS_EN) != 0
    }
    /// Enable PGA (`PGA_EN`).
    #[doc(alias = "PGA_EN")]
    #[inline]
    pub const fn enable_pga(self) -> Self {
        Self(self.0 | Self::PGA_EN)
    }
    /// Disable PGA.
    #[inline]
    pub const fn disable_pga(self) -> Self {
        Self(self.0 & !Self::PGA_EN)
    }
    /// Check whether PGA is enabled.
    #[inline]
    pub const fn is_pga_enabled(self) -> bool {
        (self.0 & Self::PGA_EN) != 0
    }
    /// Enable ADC (`ADC_EN`).
    #[doc(alias = "ADC_EN")]
    #[inline]
    pub const fn enable_adc(self) -> Self {
        Self(self.0 | Self::ADC_EN)
    }
    /// Disable ADC.
    #[inline]
    pub const fn disable_adc(self) -> Self {
        Self(self.0 & !Self::ADC_EN)
    }
    /// Check whether ADC is enabled.
    #[inline]
    pub const fn is_adc_enabled(self) -> bool {
        (self.0 & Self::ADC_EN) != 0
    }
}

/// ADC control 2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct AdcCtrl2(u32);

#[rustfmt::skip]
impl AdcCtrl2 {
    const MBIAS_CTL: u32 = 0xF<<8;
    const PGA_GAIN: u32 = 0xF;

    /// Set MBIAS control (`MBIAS_CTL`).
    #[doc(alias = "MBIAS_CTL")]
    #[inline]
    pub const fn set_mbias_control(self, value: u8) -> Self {
        Self((self.0 & !Self::MBIAS_CTL) | (Self::MBIAS_CTL & ((value as u32) << 8)))
    }
    /// Get MBIAS control.
    #[inline]
    pub const fn mbias_control(self) -> u8 {
        ((self.0 & Self::MBIAS_CTL) >> 8) as u8
    }
    /// Set PGA gain (`PGA_GAIN`).
    #[doc(alias = "PGA_GAIN")]
    #[inline]
    pub const fn set_pga_gain(self, gain: u8) -> Self {
        Self((self.0 & !Self::PGA_GAIN) | (Self::PGA_GAIN & (gain as u32)))
    }
    /// Get PGA gain.
    #[inline]
    pub const fn pga_gain(self) -> u8 {
        (self.0 & Self::PGA_GAIN) as u8
    }
}

#[cfg(test)]
mod tests {
    use super::RegisterBlock;
    use core::mem::offset_of;

    #[test]
    fn register_offsets() {
        assert_eq!(offset_of!(RegisterBlock, rx_dmic_if_ctrl), 0x000);
        assert_eq!(offset_of!(RegisterBlock, rx_hpf1_2_ctrl), 0x004);
        assert_eq!(offset_of!(RegisterBlock, rx_hpf1_coeff), 0x008);
        assert_eq!(offset_of!(RegisterBlock, rx_hpf2_coeff), 0x00C);
        assert_eq!(offset_of!(RegisterBlock, rx_hpf1_gain), 0x010);
        assert_eq!(offset_of!(RegisterBlock, rx_hpf2_gain), 0x014);
        assert_eq!(offset_of!(RegisterBlock, rx_dvc1_2_ctrl), 0x018);
        assert_eq!(offset_of!(RegisterBlock, tx_mixer_ctrl), 0x01C);
        assert_eq!(offset_of!(RegisterBlock, tx_dvc3_4_ctrl), 0x020);
        assert_eq!(offset_of!(RegisterBlock, tx_playback_ctrl), 0x024);
        assert_eq!(offset_of!(RegisterBlock, tx_sdm_ctrl), 0x028);
        assert_eq!(offset_of!(RegisterBlock, tx_pwm_ctrl), 0x02C);
        assert_eq!(offset_of!(RegisterBlock, dmic_rxfifo_ctrl), 0x030);
        assert_eq!(offset_of!(RegisterBlock, txfifo_ctrl), 0x034);
        assert_eq!(offset_of!(RegisterBlock, fifo_int_en), 0x038);
        assert_eq!(offset_of!(RegisterBlock, fifo_status), 0x03C);
        assert_eq!(offset_of!(RegisterBlock, dmic_rxfifo_data), 0x040);
        assert_eq!(offset_of!(RegisterBlock, dmic_rx_cnt), 0x044);
        assert_eq!(offset_of!(RegisterBlock, txfifo_data), 0x048);
        assert_eq!(offset_of!(RegisterBlock, tx_cnt), 0x04C);
        assert_eq!(offset_of!(RegisterBlock, fade_ctrl0), 0x058);
        assert_eq!(offset_of!(RegisterBlock, fade_ctrl1), 0x05C);
        assert_eq!(offset_of!(RegisterBlock, globe_ctrl), 0x060);
        assert_eq!(offset_of!(RegisterBlock, adc_if_ctrl), 0x070);
        assert_eq!(offset_of!(RegisterBlock, adc_hpf0_ctrl), 0x074);
        assert_eq!(offset_of!(RegisterBlock, adc_dvc0_ctrl), 0x080);
        assert_eq!(offset_of!(RegisterBlock, adc_rxfifo_ctrl), 0x084);
        assert_eq!(offset_of!(RegisterBlock, adc_rxfifo_int_en), 0x088);
        assert_eq!(offset_of!(RegisterBlock, adc_rxfifo_status), 0x08C);
        assert_eq!(offset_of!(RegisterBlock, adc_rxfifo_data), 0x090);
        assert_eq!(offset_of!(RegisterBlock, adc_rxfifo_data_cnt), 0x094);
        assert_eq!(offset_of!(RegisterBlock, adc_ctrl1), 0x0A0);
        assert_eq!(offset_of!(RegisterBlock, adc_ctrl2), 0x0A4);
        assert_eq!(offset_of!(RegisterBlock, version), 0x0FC);
        assert_eq!(size_of::<RegisterBlock>(), 0x100);
    }
}

//! Audio Codec configuration.

use super::register::AudioClock;
use crate::cmu::SerialClockDivider;

/// Audio output configuration.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AudioConfig {
    /// Hardware sample rate in Hz (8000, 11025, 12000, 16000, 22050, 24000,
    /// 32000, 44100, or 48000).
    pub sample_rate: u32,
    /// Playback volume in percent, `0..=100` (`0` = mute, `100` = 0 dB).
    pub volume: u8,
    /// Use PDM modulation instead of PWM.
    pub pdm: bool,
    /// Use differential output.
    pub differential: bool,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            sample_rate: 16_000,
            volume: 80,
            pdm: false,
            differential: false,
        }
    }
}

/// Check whether the codec hardware supports `rate` Hz directly.
pub const fn is_supported_sample_rate(rate: u32) -> bool {
    encode_rate(rate).is_some()
}

pub(super) const fn encode_rate(rate: u32) -> Option<(u8, AudioClock, SerialClockDivider)> {
    match rate {
        48_000 => Some((0, AudioClock::Clock24_576K, SerialClockDivider::Div49)),
        32_000 => Some((1, AudioClock::Clock24_576K, SerialClockDivider::Div49)),
        24_000 => Some((2, AudioClock::Clock24_576K, SerialClockDivider::Div49)),
        16_000 => Some((3, AudioClock::Clock24_576K, SerialClockDivider::Div49)),
        12_000 => Some((4, AudioClock::Clock24_576K, SerialClockDivider::Div49)),
        8_000 => Some((5, AudioClock::Clock24_576K, SerialClockDivider::Div49)),
        44_100 => Some((0, AudioClock::Clock22_5792K, SerialClockDivider::Div53)),
        22_050 => Some((2, AudioClock::Clock22_5792K, SerialClockDivider::Div53)),
        11_025 => Some((4, AudioClock::Clock22_5792K, SerialClockDivider::Div53)),
        _ => None,
    }
}

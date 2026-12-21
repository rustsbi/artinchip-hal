//! Audio Codec (AUDIO).
//!
//! Mono 16-bit PCM playback over the internal Audio Codec TXFIFO via blocking
//! PIO ([`AudioDriver::write`]) or zero-copy GPDMA ([`AudioDriver::play_dma`]),
//! with percentage-based DVC volume control and pause/resume support.

mod audio_ext;
mod config;
mod driver;
mod instance;
mod pad;
mod register;

pub use audio_ext::AudioExt;
pub use config::{AudioConfig, is_supported_sample_rate};
pub use driver::AudioDriver;
pub use instance::Audio;
pub use pad::AudioSpk;
pub use register::*;

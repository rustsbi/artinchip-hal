//! Audio Codec extension traits.

use super::config::AudioConfig;
use super::driver::AudioDriver;
use super::pad::AudioSpk;
use crate::cmu::{ClockTree, Cmu};

/// Audio Codec extension.
pub trait AudioExt<'a> {
    /// Create an Audio Codec driver.
    fn new_driver<SPK>(
        self,
        spk: SPK,
        config: AudioConfig,
        clocks: &ClockTree,
        cmu: &mut Cmu,
    ) -> AudioDriver<'a, SPK>
    where
        SPK: AudioSpk;
}

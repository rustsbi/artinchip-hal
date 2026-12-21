//! Audio Codec instance.

use super::audio_ext::AudioExt;
use super::config::AudioConfig;
use super::driver::AudioDriver;
use super::pad::AudioSpk;
use super::register::RegisterBlock;
use crate::cmu::{ClockTree, Cmu};
use core::marker::PhantomData;

/// Audio Codec instance.
pub struct Audio {
    reg: *const RegisterBlock,
    _private: PhantomData<()>,
}

impl Audio {
    /// Create a new Audio Codec instance.
    pub const fn __new(reg: *const RegisterBlock) -> Self {
        Self {
            reg,
            _private: PhantomData,
        }
    }
    /// Get a reference to the register block.
    pub const fn register_block(&self) -> &'static RegisterBlock {
        unsafe { &*self.reg }
    }
}

impl<'a> AudioExt<'a> for Audio {
    fn new_driver<SPK>(
        self,
        spk: SPK,
        config: AudioConfig,
        clocks: &ClockTree,
        cmu: &mut Cmu,
    ) -> AudioDriver<'a, SPK>
    where
        SPK: AudioSpk,
    {
        AudioDriver::new(self.register_block(), spk, config, clocks, cmu)
    }
}

//! Audio Codec pads.

/// Speaker output pad.
pub trait AudioSpk {
    /// Speaker output channel (`0` = DSPK0, `1` = DSPK1).
    const CHANNEL: u8;
}

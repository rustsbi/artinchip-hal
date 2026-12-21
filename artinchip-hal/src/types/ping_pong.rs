//! Cache-line aligned double (ping-pong) buffer.
//!
//! A producer fills one half while a consumer (typically a DMA engine) reads the
//! other half; [`PingPongBuffer::commit`] publishes the freshly filled half and
//! swaps the roles. No half is ever written while the consumer can still be
//! reading it, which is the invariant the audio TX FIFO DMA path relies on.

use core::mem::size_of;

use crate::cache::CACHE_LINE;

/// Cache-line alignment of the whole buffer and its halves.
///
/// 64 bytes covers the D-cache line of every supported SoC (32 bytes on D13x,
/// 64 bytes on D21x), so a cache maintenance pass over one half never touches
/// the other half or unrelated data.
pub const DMA_ALIGN: usize = 64;

// The constant above must cover the D-cache line of every supported SoC, like
// [`crate::types::DmaBuffer`].
const _: () = assert!(DMA_ALIGN.is_multiple_of(CACHE_LINE));

/// Two equally sized blocks used as a producer/consumer double buffer.
///
/// The generic parameter `T` is the element type and `N` the element count of
/// one half. For DMA use, `N * size_of::<T>()` must be a multiple of
/// [`DMA_ALIGN`] and `N * size_of::<T>()` must be non-zero; [`Self::new`]
/// asserts this because otherwise the two halves would share a cache line and a
/// single transfer's cache maintenance could corrupt neighbouring data.
#[repr(C, align(64))]
pub struct PingPongBuffer<T, const N: usize> {
    halves: [[T; N]; 2],
    lengths: [usize; 2],
    active: usize,
}

impl<T: Copy, const N: usize> PingPongBuffer<T, N> {
    /// Create a buffer whose two halves are filled with `value`.
    ///
    /// # Panics
    ///
    /// Panics when one half is empty or not a multiple of [`DMA_ALIGN`] bytes,
    /// because such a layout is not safe to hand to a DMA engine.
    pub const fn new(value: T) -> Self {
        assert!(
            size_of::<[T; N]>() != 0,
            "a ping-pong half must contain at least one element"
        );
        assert!(
            size_of::<[T; N]>().is_multiple_of(DMA_ALIGN),
            "one ping-pong half must be a multiple of the 64-byte cache line"
        );
        Self {
            halves: [[value; N]; 2],
            lengths: [0; 2],
            active: 0,
        }
    }

    /// Index of the idle half, i.e. the half the consumer does not read.
    const fn idle(&self) -> usize {
        self.active ^ 1
    }

    /// The idle half, to be filled by the producer next.
    ///
    /// The consumer keeps reading the active half while this is being written.
    #[inline]
    pub fn fill_mut(&mut self) -> &mut [T; N] {
        &mut self.halves[self.idle()]
    }

    /// Publish the first `len` elements of the idle half and make it active.
    ///
    /// Call this only after the consumer is done with the previously active
    /// half; the call swaps the two roles.
    ///
    /// # Panics
    ///
    /// Panics when `len > N`.
    #[inline]
    pub fn commit(&mut self, len: usize) {
        assert!(len <= N, "ping-pong half length {len} exceeds {N}");
        let idle = self.idle();
        self.lengths[idle] = len;
        self.active = idle;
    }

    /// The active half that the consumer is reading.
    #[inline]
    pub fn active(&self) -> &[T] {
        &self.halves[self.active][..self.lengths[self.active]]
    }

    /// Number of valid elements in the active half.
    #[inline]
    pub const fn active_len(&self) -> usize {
        self.lengths[self.active]
    }

    /// Index (`0` or `1`) of the active half, for diagnostics.
    #[inline]
    pub const fn active_index(&self) -> usize {
        self.active
    }

    /// Byte length of one half, i.e. the value a DMA engine should be given.
    #[inline]
    pub const fn half_bytes(&self) -> usize {
        size_of::<[T; N]>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_starts_idle() {
        let buffer = PingPongBuffer::<i16, 32>::new(0);
        assert_eq!(buffer.active_index(), 0);
        assert_eq!(buffer.active_len(), 0);
        assert!(buffer.active().is_empty());
        assert_eq!(buffer.half_bytes(), 64);
    }

    #[test]
    fn commit_publishes_and_swaps() {
        let mut buffer = PingPongBuffer::<i16, 32>::new(0);
        buffer.fill_mut()[..3].copy_from_slice(&[1, 2, 3]);
        buffer.commit(3);
        assert_eq!(buffer.active_index(), 1);
        assert_eq!(buffer.active(), &[1, 2, 3]);

        // The other half is now the fill side and is independent.
        buffer.fill_mut()[..2].copy_from_slice(&[7, 8]);
        assert_eq!(buffer.active(), &[1, 2, 3]);
        buffer.commit(2);
        assert_eq!(buffer.active_index(), 0);
        assert_eq!(buffer.active(), &[7, 8]);
    }

    #[test]
    fn halves_are_cache_line_separated() {
        let buffer = PingPongBuffer::<u8, 128>::new(0);
        let base = buffer.halves.as_ptr() as usize;
        assert_eq!(base % DMA_ALIGN, 0);
        assert_eq!((base + buffer.half_bytes()) % DMA_ALIGN, 0);
    }

    #[test]
    fn full_half_can_be_committed() {
        let mut buffer = PingPongBuffer::<i16, 32>::new(0);
        buffer.fill_mut().fill(0x1234);
        buffer.commit(32);
        assert_eq!(buffer.active_len(), 32);
        assert!(buffer.active().iter().all(|sample| *sample == 0x1234));
    }

    #[test]
    #[should_panic(expected = "exceeds")]
    fn commit_rejects_too_long_half() {
        let mut buffer = PingPongBuffer::<i16, 32>::new(0);
        buffer.commit(33);
    }

    #[test]
    fn const_new_works() {
        const BUFFER: PingPongBuffer<i16, 32> = PingPongBuffer::new(0);
        assert_eq!(BUFFER.active_len(), 0);
        assert_eq!(BUFFER.half_bytes(), 64);
    }
}

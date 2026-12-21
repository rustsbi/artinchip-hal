//! Streaming WAV header parser and mono PCM decoder over `hadris` + `nanoaudio`.

use artinchip_hal::audio::is_supported_sample_rate;
use artinchip_hal::sdmc::SdmcError;
use artinchip_rt::sync::StaticSlot;
use hadris::fat::embedded::File;
use hadris::fat::embedded::async_::Fat as AsyncFat;
use hadris::io::ErrorType;
use hadris::storage::async_::BlockDevice as AsyncBlockDevice;
use log::warn;
use nanoaudio::codec::{Decoder, WavDecoder};
use nanoaudio::{Error as NanoError, WavHeader};

use crate::{AppError, HALF_SAMPLES};

const INPUT_BUF_BYTES: usize = 4096;
const DECODED_SAMPLES: usize = HALF_SAMPLES * 2;
const LEFTOVER_SAMPLES: usize = HALF_SAMPLES * 2;

static WAV_INPUT: StaticSlot<[u8; INPUT_BUF_BYTES]> = StaticSlot::new([0; INPUT_BUF_BYTES]);
static WAV_DECODED: StaticSlot<[i16; DECODED_SAMPLES]> = StaticSlot::new([0; DECODED_SAMPLES]);
static WAV_LEFTOVER: StaticSlot<[i16; LEFTOVER_SAMPLES]> = StaticSlot::new([0; LEFTOVER_SAMPLES]);

pub(crate) struct WavStream {
    sample_rate: u32,
    channels: usize,
    duration_ms: u64,
    data_left: u64,
    eof: bool,
    finished: bool,
    drained: bool,
    decoder: WavDecoder<i16>,
    input: &'static mut [u8; INPUT_BUF_BYTES],
    input_pos: usize,
    input_len: usize,
    decoded: &'static mut [i16; DECODED_SAMPLES],
    leftover: &'static mut [i16; LEFTOVER_SAMPLES],
    leftover_len: usize,
}

impl WavStream {
    pub(crate) async fn open<D>(
        fat: &mut AsyncFat<'_, D, 4>,
        file: &File<'_>,
    ) -> Result<Self, AppError>
    where
        D: AsyncBlockDevice + ErrorType<Error = SdmcError>,
    {
        let input = WAV_INPUT.take();
        let mut header_len = 0usize;
        let header = loop {
            if header_len == input.len() {
                return Err(AppError::Format(
                    "WAV header is larger than the header buffer",
                ));
            }
            let read = fat.read(file, &mut input[header_len..]).await?;
            if read == 0 {
                return Err(AppError::Format("WAV ends before the data chunk"));
            }
            header_len += read;
            match WavHeader::parse(&input[..header_len]) {
                Ok(header) => break header,
                Err(NanoError::Incomplete) => {}
                Err(err) => return Err(AppError::Wav(err)),
            }
        };

        let channels = header.configuration.channels as usize;
        if channels != 1 && channels != 2 {
            return Err(AppError::Format(
                "only mono or stereo WAV files are supported",
            ));
        }
        let sample_rate = header.configuration.sample_rate;
        if !is_supported_sample_rate(sample_rate) {
            return Err(AppError::SampleRate(sample_rate));
        }
        let data_bytes = u64::from(header.data_size);
        if data_bytes == 0 {
            return Err(AppError::Format("WAV data chunk is empty"));
        }
        if header.data_offset > header_len {
            return Err(AppError::Format(
                "WAV data offset exceeds buffered header length",
            ));
        }

        let buffered = (header_len - header.data_offset).min(data_bytes as usize);
        input.copy_within(header.data_offset..header.data_offset + buffered, 0);
        let decoder = WavDecoder::<i16>::new(&header)?;
        let duration_ms = header.configuration.frames_to_microseconds(header.frames()) / 1000;

        Ok(Self {
            sample_rate,
            channels,
            duration_ms,
            data_left: data_bytes.saturating_sub(buffered as u64),
            eof: false,
            finished: false,
            drained: false,
            decoder,
            input,
            input_pos: 0,
            input_len: buffered,
            decoded: WAV_DECODED.take(),
            leftover: WAV_LEFTOVER.take(),
            leftover_len: 0,
        })
    }

    pub(crate) const fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub(crate) const fn channels(&self) -> usize {
        self.channels
    }

    pub(crate) const fn duration_ms(&self) -> u64 {
        self.duration_ms
    }

    pub(crate) async fn fill_half<D>(
        &mut self,
        fat: &mut AsyncFat<'_, D, 4>,
        file: &File<'_>,
        out: &mut [i16],
    ) -> Result<Option<usize>, AppError>
    where
        D: AsyncBlockDevice + ErrorType<Error = SdmcError>,
    {
        let channels = self.channels;
        let mut filled = 0usize;

        loop {
            if self.leftover_len != 0 {
                let frames = (self.leftover_len / channels).min(out.len() - filled);
                downmix(
                    &self.leftover[..frames * channels],
                    channels,
                    &mut out[filled..filled + frames],
                );
                filled += frames;
                let consumed = frames * channels;
                self.leftover.copy_within(consumed..self.leftover_len, 0);
                self.leftover_len -= consumed;
                if filled == out.len() {
                    return Ok(Some(filled));
                }
                continue;
            }
            if self.drained {
                return Ok(if filled == 0 { None } else { Some(filled) });
            }

            if self.input_pos == self.input_len {
                if !self.eof {
                    self.refill(fat, file).await?;
                    continue;
                }
                if !self.finished {
                    self.decoder.finish();
                    self.finished = true;
                    continue;
                }
                self.drained = true;
                return Ok(if filled == 0 { None } else { Some(filled) });
            }

            let progress = self.decoder.decode(
                &self.input[self.input_pos..self.input_len],
                &mut self.decoded[..],
            )?;
            self.input_pos += progress.consumed;
            if progress.produced != 0 {
                let frames = progress.produced / channels;
                let take = frames.min(out.len() - filled);
                downmix(
                    &self.decoded[..take * channels],
                    channels,
                    &mut out[filled..filled + take],
                );
                filled += take;
                if take < frames {
                    let extra = frames - take;
                    self.leftover[..extra * channels]
                        .copy_from_slice(&self.decoded[take * channels..frames * channels]);
                    self.leftover_len = extra * channels;
                    return Ok(Some(filled));
                }
                if filled == out.len() {
                    return Ok(Some(filled));
                }
                continue;
            }

            if self.eof {
                if !self.finished {
                    self.decoder.finish();
                    self.finished = true;
                    continue;
                }
                self.drained = true;
                return Ok(if filled == 0 { None } else { Some(filled) });
            }
            if !progress.is_stalled() {
                continue;
            }
            let added = self.refill(fat, file).await?;
            if added == 0 && !self.eof && self.input_len == INPUT_BUF_BYTES && self.input_pos == 0 {
                return Err(AppError::Format(
                    "WAV frame is larger than the decode input buffer",
                ));
            }
        }
    }

    async fn refill<D>(
        &mut self,
        fat: &mut AsyncFat<'_, D, 4>,
        file: &File<'_>,
    ) -> Result<usize, AppError>
    where
        D: AsyncBlockDevice + ErrorType<Error = SdmcError>,
    {
        if self.data_left == 0 {
            self.eof = true;
            return Ok(0);
        }
        if self.input_pos != 0 {
            self.input.copy_within(self.input_pos..self.input_len, 0);
            self.input_len -= self.input_pos;
            self.input_pos = 0;
        }
        if self.input_len == INPUT_BUF_BYTES {
            return Ok(0);
        }
        let want = ((INPUT_BUF_BYTES - self.input_len) as u64).min(self.data_left) as usize;
        let read = fat
            .read(file, &mut self.input[self.input_len..self.input_len + want])
            .await?;
        self.input_len += read;
        self.data_left -= read as u64;
        if read == 0 {
            if self.data_left != 0 {
                warn!("app-audio: WAV data ends before the declared chunk size");
            }
            self.eof = true;
        }
        Ok(read)
    }
}

fn downmix(input: &[i16], channels: usize, output: &mut [i16]) {
    for (frame, sample) in output.iter_mut().enumerate() {
        let base = frame * channels;
        let mut sum = 0i32;
        for value in &input[base..base + channels] {
            sum += *value as i32;
        }
        *sample = (sum / channels as i32) as i16;
    }
}

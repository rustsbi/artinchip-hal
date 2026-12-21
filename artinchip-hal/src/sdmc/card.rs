//! SD card protocol engine.
//!
//! [`Card`] implements identification, CSD/CID decoding and block-transfer
//! commands over [`SdHost`]/[`SdHostAsync`], so both drivers share one protocol
//! implementation.
//!
//! `CMD0 -> CMD8 -> CMD55/ACMD41 loop -> CMD2/3/9/7/16 -> ACMD6 (4-bit) ->
//! bus width -> clock -> CMD13`; only a failed `CMD8` or `ACMD6` is recoverable.
//! Reads use up to [`MAX_BLOCKS_PER_TRANSFER`] blocks per command and writes the
//! smaller [`MAX_WRITE_BLOCKS_PER_TRANSFER`] chunk (larger writes were unreliable
//! on the reference boards). Validated on D13x/D21x.

use embedded_hal::delay::DelayNs;
use embedded_time::rate::Hertz;

use super::params::{BLOCK_SIZE_U32, MAX_WRITE_BLOCKS_PER_TRANSFER};
use super::register::BusWidth;
use super::{BLOCK_SIZE, CardInfo, SdmcConfig, SdmcError};

/// Maximum number of 512-byte blocks handled by one read command chunk.
///
/// One chunk is one IDMA descriptor chain, so the limit follows
/// [`MAX_TRANSFER_BYTES`](super::bus::MAX_TRANSFER_BYTES). Writes use the
/// smaller [`MAX_WRITE_BLOCKS_PER_TRANSFER`] chunk limit.
pub(crate) const MAX_BLOCKS_PER_TRANSFER: u16 =
    (super::bus::MAX_TRANSFER_BYTES / BLOCK_SIZE) as u16;

/// Power-up delay before the first command, in milliseconds.
const POWER_UP_DELAY_MS: u32 = 10;

/// Delay between two `ACMD41` attempts, in milliseconds.
const ACMD41_RETRY_DELAY_MS: u32 = 1;

/// Number of `ACMD41` attempts before identification gives up.
const MAX_ACMD41_ATTEMPTS: u32 = 1000;

/// `OCR` bit 31: the card finished its power-up initialization.
const OCR_READY: u32 = 1 << 31;

/// `OCR` bit 30: `HCS` in the `ACMD41` argument, `CCS` in the response.
const OCR_HCS: u32 = 1 << 30;

/// `OCR` voltage window bits for 2.7 V to 3.6 V.
const OCR_VOLTAGE_WINDOW: u32 = 0x00FF_8000;

/// `CMD8` argument check pattern.
const CMD8_CHECK_PATTERN: u32 = 0x1AA;

/// Mask of the check pattern echoed in the `CMD8` response.
const CMD8_PATTERN_MASK: u32 = 0xFFF;

/// `ACMD6` argument selecting four data lines.
const ACMD6_FOUR_BIT: u32 = 2;

/// Bits of an `R1` response that signal a card-side error.
///
/// The reserved bits (18:17) and the state/status field (15:0) are valid after a
/// successful command and are not treated as errors.
const R1_ERROR_MASK: u32 = 0xFFF9_0000;

/// Bit position of the RCA in a `CMD3`/`R6` response.
const RCA_SHIFT: u32 = 16;

// ---------------------------------------------------------------------------
// Host abstraction
// ---------------------------------------------------------------------------

/// Response shape expected for a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ResponseKind {
    None,
    Short,
    Long,
}

/// One SD command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Command {
    index: u8,
    argument: u32,
    response: ResponseKind,
    crc: bool,
    send_init: bool,
    stop: bool,
}

impl Command {
    /// Build a command with CRC checking enabled for responses that have a CRC.
    pub(super) const fn new(index: u8, argument: u32, response: ResponseKind) -> Self {
        Self {
            index,
            argument,
            response,
            crc: !matches!(response, ResponseKind::None),
            send_init: false,
            stop: false,
        }
    }

    /// Disable response CRC checking, as required for the `R3` response of
    /// `ACMD41`.
    const fn without_crc(mut self) -> Self {
        self.crc = false;
        self
    }

    /// Send the 80-clock initialization sequence before the command (`CMD0`).
    const fn send_init(mut self) -> Self {
        self.send_init = true;
        self
    }

    /// Mark this command as a stop-transmission command (`CMD12`).
    pub(super) const fn stop(mut self) -> Self {
        self.stop = true;
        self
    }

    pub(super) const fn index(&self) -> u8 {
        self.index
    }

    pub(super) const fn argument(&self) -> u32 {
        self.argument
    }

    pub(super) const fn response_kind(&self) -> ResponseKind {
        self.response
    }

    pub(super) const fn checks_crc(&self) -> bool {
        self.crc
    }

    pub(super) const fn is_send_init(&self) -> bool {
        self.send_init
    }

    pub(super) const fn is_stop(&self) -> bool {
        self.stop
    }
}

/// Response returned by a host implementation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Response {
    None,
    Short(u32),
    Long([u32; 4]),
}

/// Data phase passed to a host implementation.
#[derive(Debug)]
pub(crate) enum Data<'a> {
    None,
    Read(&'a mut [u8]),
    Write(&'a [u8]),
}

impl Data<'_> {
    /// Buffer length in bytes (zero for [`Data::None`]).
    pub(super) const fn len(&self) -> usize {
        match self {
            Self::None => 0,
            Self::Read(buffer) => buffer.len(),
            Self::Write(buffer) => buffer.len(),
        }
    }

    pub(super) const fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    pub(super) const fn blocks(&self) -> usize {
        self.len() / BLOCK_SIZE
    }
}

/// Blocking host: owns the controller registers, data path, clock and bus width.
pub(crate) trait SdHost {
    /// Execute one command including its data phase (and the stop command).
    fn execute(&mut self, command: Command, data: Data<'_>) -> Result<Response, SdmcError>;

    /// Program the controller bus width.
    fn configure_bus(&mut self, width: BusWidth);

    /// Program the card clock.
    fn configure_clock(&mut self, clock: Hertz);
}

/// Asynchronous, interrupt-driven host implementation.
#[cfg(feature = "interrupts")]
#[allow(async_fn_in_trait)]
pub(crate) trait SdHostAsync {
    /// Execute one command including its data phase over the internal DMA.
    async fn execute(&mut self, command: Command, data: Data<'_>) -> Result<Response, SdmcError>;

    /// Program the controller bus width.
    fn configure_bus(&mut self, width: BusWidth);

    /// Program the card clock.
    fn configure_clock(&mut self, clock: Hertz);
}

// ---------------------------------------------------------------------------
// Identification state machine
// ---------------------------------------------------------------------------

/// One step produced by the identification state machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InitStep {
    Command(Command),
    DelayMs(u32),
    BusWidth(BusWidth),
    Clock(Hertz),
    Complete(CardInfo),
    Failed(SdmcError),
}

/// SD interface version detected by the `CMD8` probe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Version {
    V1,
    V2,
}

/// Current identification state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Idle,
    PowerUpDelay,
    Cmd0,
    Cmd8,
    Acmd41Cmd55,
    Acmd41Cmd41,
    Acmd41Delay,
    Cmd2,
    Cmd3,
    Cmd9,
    Cmd7,
    Cmd16,
    Acmd6Cmd55,
    Acmd6,
    BusWidth,
    Clock,
    Cmd13,
    Complete,
    Failed(SdmcError),
}

/// SD card protocol engine.
pub(crate) struct Card {
    config: SdmcConfig,
    state: State,
    info: Option<CardInfo>,
    ocr: u32,
    rca: u16,
    cid: [u32; 4],
    csd: [u32; 4],
    version: Version,
    attempts: u32,
    negotiated_bus_width: BusWidth,
    high_capacity: bool,
    blocks: u32,
    read_block_len: usize,
}

impl Card {
    /// Create a protocol engine for the given configuration.
    pub(super) const fn new(config: SdmcConfig) -> Self {
        Self {
            config,
            state: State::Idle,
            info: None,
            ocr: 0,
            rca: 0,
            cid: [0; 4],
            csd: [0; 4],
            version: Version::V1,
            attempts: 0,
            negotiated_bus_width: config.bus_width,
            high_capacity: false,
            blocks: 0,
            read_block_len: BLOCK_SIZE,
        }
    }

    /// Information of the identified card.
    pub(super) const fn info(&self) -> Option<CardInfo> {
        self.info
    }

    /// Record the clock the driver switched to after identification.
    pub(super) fn set_clock(&mut self, clock: Hertz) {
        self.config.clock = clock;
        if let Some(info) = self.info.as_mut() {
            info.clock = clock;
        }
    }

    /// Start (or restart) the identification sequence.
    fn start_init(&mut self) -> InitStep {
        self.state = State::PowerUpDelay;
        self.info = None;
        self.ocr = 0;
        self.rca = 0;
        self.cid = [0; 4];
        self.csd = [0; 4];
        self.version = Version::V1;
        self.attempts = 0;
        self.negotiated_bus_width = self.config.bus_width;
        self.high_capacity = false;
        self.blocks = 0;
        self.read_block_len = BLOCK_SIZE;
        InitStep::DelayMs(POWER_UP_DELAY_MS)
    }

    /// Feed the response of the last [`InitStep::Command`] back into the
    /// state machine.
    fn on_response(&mut self, response: Response) -> InitStep {
        match self.state {
            State::Cmd0 => {
                // The card is in idle state; probe for SD v2 support.
                self.state = State::Cmd8;
                InitStep::Command(Command::new(8, CMD8_CHECK_PATTERN, ResponseKind::Short))
            }
            State::Cmd8 => {
                // SD v2 cards echo the check pattern and accept 2.7-3.6 V.
                let is_v2 = matches!(
                    response,
                    Response::Short(word) if word & CMD8_PATTERN_MASK == CMD8_CHECK_PATTERN
                );
                self.version = if is_v2 { Version::V2 } else { Version::V1 };
                self.begin_acmd41()
            }
            State::Acmd41Cmd55 => match Self::check_r1(response) {
                Ok(()) => {
                    self.attempts += 1;
                    self.state = State::Acmd41Cmd41;
                    InitStep::Command(self.acmd41_command())
                }
                Err(error) => self.fail(error),
            },
            State::Acmd41Cmd41 => match response {
                Response::Short(word) => {
                    self.ocr = word;
                    if word & OCR_READY != 0 {
                        // The CCS bit is only meaningful for SD v2 cards.
                        self.high_capacity = self.version == Version::V2 && (word & OCR_HCS != 0);
                        self.state = State::Cmd2;
                        InitStep::Command(Command::new(2, 0, ResponseKind::Long))
                    } else if self.attempts >= MAX_ACMD41_ATTEMPTS {
                        self.fail(SdmcError::Timeout)
                    } else {
                        self.state = State::Acmd41Delay;
                        InitStep::DelayMs(ACMD41_RETRY_DELAY_MS)
                    }
                }
                _ => self.fail(SdmcError::UnsupportedCard),
            },
            State::Cmd2 => match response {
                Response::Long(words) => {
                    self.cid = words;
                    self.state = State::Cmd3;
                    InitStep::Command(Command::new(3, 0, ResponseKind::Short))
                }
                _ => self.fail(SdmcError::UnsupportedCard),
            },
            State::Cmd3 => match Self::expect_short(response) {
                Ok(word) => {
                    // The R6 response carries the RCA in its upper half; a
                    // zero RCA means the card rejected the selection.
                    let rca = (word >> RCA_SHIFT) as u16;
                    if rca == 0 {
                        self.fail(SdmcError::UnsupportedCard)
                    } else {
                        self.rca = rca;
                        self.state = State::Cmd9;
                        InitStep::Command(Command::new(9, self.rca_argument(), ResponseKind::Long))
                    }
                }
                Err(error) => self.fail(error),
            },
            State::Cmd9 => match response {
                Response::Long(words) => {
                    self.csd = words;
                    match Self::decode_csd(&words) {
                        Ok((blocks, read_block_len)) => {
                            self.blocks = blocks;
                            self.read_block_len = read_block_len;
                            self.state = State::Cmd7;
                            InitStep::Command(Command::new(
                                7,
                                self.rca_argument(),
                                ResponseKind::Short,
                            ))
                        }
                        Err(error) => self.fail(error),
                    }
                }
                _ => self.fail(SdmcError::UnsupportedCard),
            },
            State::Cmd7 => match Self::check_r1(response) {
                Ok(()) => {
                    self.state = State::Cmd16;
                    InitStep::Command(Command::new(16, BLOCK_SIZE_U32, ResponseKind::Short))
                }
                Err(error) => self.fail(error),
            },
            State::Cmd16 => match Self::check_r1(response) {
                Ok(()) => {
                    if self.config.bus_width == BusWidth::FourWire {
                        self.state = State::Acmd6Cmd55;
                        InitStep::Command(Command::new(
                            55,
                            self.rca_argument(),
                            ResponseKind::Short,
                        ))
                    } else {
                        self.negotiated_bus_width = BusWidth::OneWire;
                        self.state = State::BusWidth;
                        InitStep::BusWidth(BusWidth::OneWire)
                    }
                }
                Err(error) => self.fail(error),
            },
            State::Acmd6Cmd55 => match Self::check_r1(response) {
                Ok(()) => {
                    self.state = State::Acmd6;
                    InitStep::Command(Command::new(6, ACMD6_FOUR_BIT, ResponseKind::Short))
                }
                // A card that refuses the APP_CMD prefix stays on one line.
                Err(_) => self.bus_width_fallback(),
            },
            State::Acmd6 => match Self::check_r1(response) {
                Ok(()) => {
                    self.negotiated_bus_width = BusWidth::FourWire;
                    self.state = State::BusWidth;
                    InitStep::BusWidth(BusWidth::FourWire)
                }
                Err(_) => self.bus_width_fallback(),
            },
            State::Cmd13 => match Self::check_r1(response) {
                Ok(()) => {
                    let info = CardInfo {
                        rca: self.rca,
                        high_capacity: self.high_capacity,
                        blocks: self.blocks,
                        read_block_len: self.read_block_len,
                        bus_width: self.negotiated_bus_width,
                        clock: self.config.clock,
                        cid: self.cid,
                        csd: self.csd,
                    };
                    self.info = Some(info);
                    self.state = State::Complete;
                    InitStep::Complete(info)
                }
                Err(error) => self.fail(error),
            },
            _ => self.fail(SdmcError::NotInitialized),
        }
    }

    /// Feed a command error back into the state machine. Only the `CMD8` probe
    /// and the `ACMD6` bus-width switch are recoverable.
    fn on_error(&mut self, error: SdmcError) -> InitStep {
        match self.state {
            // A card that does not answer CMD8 is treated as SD v1.
            State::Cmd8 => {
                self.version = Version::V1;
                self.begin_acmd41()
            }
            // A failed bus-width switch leaves the card on one data line.
            State::Acmd6Cmd55 | State::Acmd6 => self.bus_width_fallback(),
            _ => self.fail(error),
        }
    }

    /// Continue after an [`InitStep::DelayMs`].
    fn on_delay_elapsed(&mut self) -> InitStep {
        match self.state {
            State::PowerUpDelay => {
                // CMD0 resets every card on the bus into idle state; it also
                // asks the host to emit the 80-clock initialization sequence.
                self.state = State::Cmd0;
                InitStep::Command(Command::new(0, 0, ResponseKind::None).send_init())
            }
            State::Acmd41Delay => self.begin_acmd41(),
            _ => self.fail(SdmcError::NotInitialized),
        }
    }

    /// Continue after the host applied an [`InitStep::BusWidth`].
    fn on_bus_width_applied(&mut self) -> InitStep {
        match self.state {
            State::BusWidth => {
                self.state = State::Clock;
                InitStep::Clock(self.config.clock)
            }
            _ => self.fail(SdmcError::NotInitialized),
        }
    }

    /// Continue after the host applied an [`InitStep::Clock`].
    fn on_clock_applied(&mut self) -> InitStep {
        match self.state {
            State::Clock => {
                self.state = State::Cmd13;
                InitStep::Command(Command::new(13, self.rca_argument(), ResponseKind::Short))
            }
            _ => self.fail(SdmcError::NotInitialized),
        }
    }

    /// Run the identification sequence to completion on a blocking host.
    pub(super) fn init_blocking<H, D>(
        &mut self,
        host: &mut H,
        delay: &mut D,
    ) -> Result<CardInfo, SdmcError>
    where
        H: SdHost,
        D: DelayNs,
    {
        let mut step = self.start_init();
        loop {
            step = match step {
                InitStep::Command(command) => match host.execute(command, Data::None) {
                    Ok(response) => self.on_response(response),
                    Err(error) => self.on_error(error),
                },
                InitStep::DelayMs(ms) => {
                    delay.delay_ms(ms);
                    self.on_delay_elapsed()
                }
                InitStep::BusWidth(width) => {
                    host.configure_bus(width);
                    self.on_bus_width_applied()
                }
                InitStep::Clock(clock) => {
                    host.configure_clock(clock);
                    self.on_clock_applied()
                }
                InitStep::Complete(info) => return Ok(info),
                InitStep::Failed(error) => return Err(error),
            };
        }
    }

    /// Run the identification sequence to completion on an interrupt-driven
    /// host.
    ///
    /// The short specification delays between `ACMD41` attempts use the
    /// blocking `delay`; every command itself is awaited asynchronously.
    #[cfg(feature = "interrupts")]
    pub(super) async fn init_async<H, D>(
        &mut self,
        host: &mut H,
        delay: &mut D,
    ) -> Result<CardInfo, SdmcError>
    where
        H: SdHostAsync,
        D: DelayNs,
    {
        let mut step = self.start_init();
        loop {
            step = match step {
                InitStep::Command(command) => match host.execute(command, Data::None).await {
                    Ok(response) => self.on_response(response),
                    Err(error) => self.on_error(error),
                },
                InitStep::DelayMs(ms) => {
                    delay.delay_ms(ms);
                    self.on_delay_elapsed()
                }
                InitStep::BusWidth(width) => {
                    host.configure_bus(width);
                    self.on_bus_width_applied()
                }
                InitStep::Clock(clock) => {
                    host.configure_clock(clock);
                    self.on_clock_applied()
                }
                InitStep::Complete(info) => return Ok(info),
                InitStep::Failed(error) => return Err(error),
            };
        }
    }

    /// Read `buffer.len()` bytes starting at 512-byte block `start`.
    pub(super) fn read_blocks<H>(
        &mut self,
        host: &mut H,
        start: u32,
        buffer: &mut [u8],
    ) -> Result<(), SdmcError>
    where
        H: SdHost,
    {
        if self.transfer_bounds(start, buffer.len())? == 0 {
            return Ok(());
        }

        let chunk_bytes = MAX_BLOCKS_PER_TRANSFER as usize * BLOCK_SIZE;
        let mut offset = 0;
        while offset < buffer.len() {
            let length = core::cmp::min(chunk_bytes, buffer.len() - offset);
            let chunk = &mut buffer[offset..offset + length];
            let block = (start as u64 + (offset / BLOCK_SIZE) as u64) as u32;
            let command = self.read_command(block, (length / BLOCK_SIZE) as u16)?;
            let response = host.execute(command, Data::Read(chunk))?;
            Self::check_r1(response)?;
            offset += length;
        }
        Ok(())
    }

    /// Write `buffer.len()` bytes starting at 512-byte block `start`.
    ///
    /// A write is split into chunks of at most [`MAX_WRITE_BLOCKS_PER_TRANSFER`]
    /// blocks: larger multi-block writes were not reliable on the reference
    /// boards.
    pub(super) fn write_blocks<H>(
        &mut self,
        host: &mut H,
        start: u32,
        buffer: &[u8],
    ) -> Result<(), SdmcError>
    where
        H: SdHost,
    {
        if self.transfer_bounds(start, buffer.len())? == 0 {
            return Ok(());
        }

        let chunk_bytes = MAX_WRITE_BLOCKS_PER_TRANSFER as usize * BLOCK_SIZE;
        let mut offset = 0;
        while offset < buffer.len() {
            let length = core::cmp::min(chunk_bytes, buffer.len() - offset);
            let chunk = &buffer[offset..offset + length];
            let block = (start as u64 + (offset / BLOCK_SIZE) as u64) as u32;
            let command = self.write_command(block, (length / BLOCK_SIZE) as u16)?;
            let response = host.execute(command, Data::Write(chunk))?;
            Self::check_r1(response)?;
            offset += length;
        }
        Ok(())
    }

    /// Asynchronous [`Self::read_blocks`].
    #[cfg(feature = "interrupts")]
    pub(super) async fn read_blocks_async<H>(
        &mut self,
        host: &mut H,
        start: u32,
        buffer: &mut [u8],
    ) -> Result<(), SdmcError>
    where
        H: SdHostAsync,
    {
        if self.transfer_bounds(start, buffer.len())? == 0 {
            return Ok(());
        }

        let chunk_bytes = MAX_BLOCKS_PER_TRANSFER as usize * BLOCK_SIZE;
        let mut offset = 0;
        while offset < buffer.len() {
            let length = core::cmp::min(chunk_bytes, buffer.len() - offset);
            let chunk = &mut buffer[offset..offset + length];
            let block = (start as u64 + (offset / BLOCK_SIZE) as u64) as u32;
            let command = self.read_command(block, (length / BLOCK_SIZE) as u16)?;
            let response = host.execute(command, Data::Read(chunk)).await?;
            Self::check_r1(response)?;
            offset += length;
        }
        Ok(())
    }

    /// Asynchronous [`Self::write_blocks`].
    #[cfg(feature = "interrupts")]
    pub(super) async fn write_blocks_async<H>(
        &mut self,
        host: &mut H,
        start: u32,
        buffer: &[u8],
    ) -> Result<(), SdmcError>
    where
        H: SdHostAsync,
    {
        if self.transfer_bounds(start, buffer.len())? == 0 {
            return Ok(());
        }

        let chunk_bytes = MAX_WRITE_BLOCKS_PER_TRANSFER as usize * BLOCK_SIZE;
        let mut offset = 0;
        while offset < buffer.len() {
            let length = core::cmp::min(chunk_bytes, buffer.len() - offset);
            let chunk = &buffer[offset..offset + length];
            let block = (start as u64 + (offset / BLOCK_SIZE) as u64) as u32;
            let command = self.write_command(block, (length / BLOCK_SIZE) as u16)?;
            let response = host.execute(command, Data::Write(chunk)).await?;
            Self::check_r1(response)?;
            offset += length;
        }
        Ok(())
    }

    /// Build the read command for one chunk of 1..=[`MAX_BLOCKS_PER_TRANSFER`]
    /// blocks.
    pub(super) fn read_command(&self, start: u32, blocks: u16) -> Result<Command, SdmcError> {
        self.transfer_command(start, blocks, true)
    }

    /// Build the write command for one chunk of 1..=[`MAX_WRITE_BLOCKS_PER_TRANSFER`]
    /// blocks.
    pub(super) fn write_command(&self, start: u32, blocks: u16) -> Result<Command, SdmcError> {
        self.transfer_command(start, blocks, false)
    }

    /// Translate a block index into the SD command argument.
    ///
    /// Block-addressed cards (SDHC/SDXC) take the block index directly; byte
    /// addressed cards take `block * 512`.
    fn block_address(&self, block: u32) -> Result<u32, SdmcError> {
        let info = self.info.ok_or(SdmcError::NotInitialized)?;
        if info.high_capacity {
            Ok(block)
        } else {
            block.checked_mul(BLOCK_SIZE_U32).ok_or(SdmcError::Overflow)
        }
    }

    /// Validate an `R1` response: return [`SdmcError::ResponseStatus`] if any
    /// error status bit is set.
    ///
    /// A response that is not a short response is rejected with
    /// [`SdmcError::UnsupportedCard`], because the card did not return the
    /// status word the command asks for.
    pub(super) fn check_r1(response: Response) -> Result<(), SdmcError> {
        let status = Self::expect_short(response)?;
        if status & R1_ERROR_MASK != 0 {
            Err(SdmcError::ResponseStatus(status))
        } else {
            Ok(())
        }
    }

    /// Build a read or write command for one chunk.
    fn transfer_command(&self, start: u32, blocks: u16, read: bool) -> Result<Command, SdmcError> {
        let limit = if read {
            MAX_BLOCKS_PER_TRANSFER
        } else {
            MAX_WRITE_BLOCKS_PER_TRANSFER
        };
        if blocks == 0 || blocks > limit {
            return Err(SdmcError::InvalidBlock);
        }
        let info = self.info.ok_or(SdmcError::NotInitialized)?;
        if start as u64 + blocks as u64 > info.blocks as u64 {
            return Err(SdmcError::OutOfRange);
        }
        let argument = self.block_address(start)?;
        let index = match (read, blocks) {
            (true, 1) => 17,
            (true, _) => 18,
            (false, 1) => 24,
            (false, _) => 25,
        };
        Ok(Command::new(index, argument, ResponseKind::Short))
    }

    /// Validate a whole transfer and return its block count.
    fn transfer_bounds(&self, start: u32, length: usize) -> Result<u32, SdmcError> {
        if !length.is_multiple_of(BLOCK_SIZE) {
            return Err(SdmcError::InvalidBlock);
        }
        if length == 0 {
            return Ok(0);
        }
        let info = self.info.ok_or(SdmcError::NotInitialized)?;
        let blocks = length / BLOCK_SIZE;
        if start as u64 + blocks as u64 > info.blocks as u64 {
            return Err(SdmcError::OutOfRange);
        }
        u32::try_from(blocks).map_err(|_| SdmcError::Overflow)
    }

    /// Feed an unrecoverable command error into the state machine.
    fn fail(&mut self, error: SdmcError) -> InitStep {
        self.state = State::Failed(error);
        InitStep::Failed(error)
    }

    /// Continue on one data line after a failed bus-width switch.
    fn bus_width_fallback(&mut self) -> InitStep {
        self.negotiated_bus_width = BusWidth::OneWire;
        self.state = State::BusWidth;
        InitStep::BusWidth(BusWidth::OneWire)
    }

    /// Send the `CMD55` that precedes the next `ACMD41`.
    fn begin_acmd41(&mut self) -> InitStep {
        self.state = State::Acmd41Cmd55;
        InitStep::Command(Command::new(55, self.rca_argument(), ResponseKind::Short))
    }

    /// `ACMD41` asking the card to finish initialization.
    ///
    /// `HCS` tells an SD v2 card that the host supports block addressing; the
    /// response is an `R3` without CRC.
    fn acmd41_command(&self) -> Command {
        let hcs = if self.version == Version::V2 {
            OCR_HCS
        } else {
            0
        };
        Command::new(41, OCR_VOLTAGE_WINDOW | hcs, ResponseKind::Short).without_crc()
    }

    /// RCA field of a command argument.
    const fn rca_argument(&self) -> u32 {
        (self.rca as u32) << RCA_SHIFT
    }

    /// Extract the status word of a short response.
    fn expect_short(response: Response) -> Result<u32, SdmcError> {
        match response {
            Response::Short(word) => Ok(word),
            _ => Err(SdmcError::UnsupportedCard),
        }
    }

    /// Decode the capacity and read block length from a CSD response.
    ///
    /// Returns the capacity in 512-byte blocks and the read block length capped
    /// at [`BLOCK_SIZE`].
    fn decode_csd(csd: &[u32; 4]) -> Result<(u32, usize), SdmcError> {
        // CSD words are most significant first: word3 holds bits 127:96.
        let [word3, word2, word1, _] = *csd;
        let structure = (word3 >> 30) & 0x3;
        match structure {
            // CSD structure 0: byte addressed cards. C_SIZE is bits 73:62,
            // C_SIZE_MULT bits 49:47 and READ_BL_LEN bits 83:80.
            0 => {
                let c_size = (((word2 & 0x3FF) << 2) | (word1 >> 30)) as u64;
                let c_size_mult = (word1 >> 15) & 0x7;
                let read_bl_len = (word2 >> 16) & 0xF;
                let capacity = (c_size + 1) << (c_size_mult + 2 + read_bl_len);
                let blocks = capacity / BLOCK_SIZE as u64;
                if blocks == 0 {
                    return Err(SdmcError::UnsupportedCard);
                }
                if blocks > u32::MAX as u64 {
                    return Err(SdmcError::Overflow);
                }
                let read_block_len = (1usize << read_bl_len).min(BLOCK_SIZE);
                Ok((blocks as u32, read_block_len))
            }
            // CSD structure 1: block addressed cards with 512-byte blocks.
            // C_SIZE is bits 69:48 and the capacity is (c_size + 1) * 512 KiB.
            1 => {
                let c_size = (((word2 & 0x3F) << 16) | (word1 >> 16)) as u64;
                let blocks = (c_size + 1) * (2 * BLOCK_SIZE as u64);
                if blocks == 0 {
                    return Err(SdmcError::UnsupportedCard);
                }
                if blocks > u32::MAX as u64 {
                    return Err(SdmcError::Overflow);
                }
                Ok((blocks as u32, BLOCK_SIZE))
            }
            _ => Err(SdmcError::UnsupportedCard),
        }
    }
}

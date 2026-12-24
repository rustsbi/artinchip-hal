//! D21x board wiring for `app-bootloader`.
//!
//! Owns D21x-specific QSPI0 pin/DMA mapping, USB reset hook, and (when
//! `feature = "sd-sbi"` is enabled) the SDMC1 pin mapping, DRAM layout, and
//! Linux/S-mode CMU bus-clock preparation.

#[cfg(feature = "sd-sbi")]
use artinchip_hal::cmu::ClockSourceSelection;
use artinchip_hal::cmu::{ClockTree, Cmu};
#[cfg(feature = "dma")]
use artinchip_hal::dma::{Dma, DmaExt as _};
#[cfg(feature = "sd-sbi")]
use artinchip_hal::dram::{self, DramConfig};
#[cfg(feature = "sd-sbi")]
use artinchip_hal::gtc::TimerDelay;
#[cfg(not(feature = "dma"))]
use artinchip_hal::qspi::BlockingQspi;
#[cfg(feature = "dma")]
use artinchip_hal::qspi::DmaQspi;
use artinchip_hal::qspi::{Qspi, QspiConfig, QspiExt as _};
#[cfg(feature = "quad")]
use artinchip_hal::qspi::{QuadPads, quad_pads};
#[cfg(not(feature = "quad"))]
use artinchip_hal::qspi::{SinglePadsIdleIo, single_pads_idle_io};
#[cfg(feature = "sd-sbi")]
use artinchip_hal::sdmc::{BLOCK_SIZE, Hertz, MAX_CLOCK_HZ, Sdmc, SdmcConfig, SdmcExt as _};
#[cfg(feature = "sd-sbi")]
use artinchip_hal::sid::Sid;
#[cfg(feature = "sd-sbi")]
use artinchip_hal::system;
#[cfg(feature = "sd-sbi")]
use artinchip_hal::types::DmaBuffer;
use artinchip_hal::usbdrd::device::UsbDev;
use artinchip_rt::gpio::{Function, Output};
use artinchip_rt::prelude::*;
use artinchip_rt::soc::d21x::GpioBPads;
#[cfg(feature = "sd-sbi")]
use artinchip_rt::soc::d21x::GpioCPads;
#[cfg(feature = "sd-sbi")]
use artinchip_rt::sync::StaticSlot;
#[cfg(feature = "sd-sbi")]
use log::{error, info};

#[cfg(feature = "sd-sbi")]
use crate::layout::{BOOTLOADER_LOAD_ADDR, BOOTLOADER_RAM_SLOT};
#[cfg(feature = "sd-sbi")]
use crate::sbi_boot::{self, MemRange, SbiMemoryLayout, SbiPlatform};
use crate::{AppArguments, BootChip, HostPolicy};

#[cfg(feature = "quad")]
type D21xQspiPads = QuadPads<
    Function<'static, 'B', 5, 3>,
    Function<'static, 'B', 4, 3>,
    Function<'static, 'B', 3, 3>,
    Function<'static, 'B', 1, 3>,
    Function<'static, 'B', 0, 3>,
>;
#[cfg(not(feature = "quad"))]
type D21xQspiPads = SinglePadsIdleIo<
    Function<'static, 'B', 5, 3>,
    Function<'static, 'B', 4, 3>,
    Function<'static, 'B', 3, 3>,
    Output<'static, 'B', 1>,
    Output<'static, 'B', 0>,
>;

#[cfg(feature = "dma")]
type D21xQspiBus = DmaQspi<'static, 0, D21xQspiPads, 0>;
#[cfg(not(feature = "dma"))]
type D21xQspiBus = BlockingQspi<'static, 0, D21xQspiPads>;

#[cfg(feature = "sd-sbi")]
const SD_READ_AHEAD_BYTES: usize = 32 * BLOCK_SIZE;

#[cfg(feature = "sd-sbi")]
static SD_READ_AHEAD_BUF: StaticSlot<DmaBuffer<SD_READ_AHEAD_BYTES>> =
    StaticSlot::new(DmaBuffer::new());

/// Reserved window length above [`BOOTLOADER_LOAD_ADDR`] covering bootloader
/// text, data, BSS, DMA buffers, and stack.
#[cfg(feature = "sd-sbi")]
const BOOTLOADER_RUNTIME_SPAN: usize = 16 * 1024 * 1024;

pub struct Board;

impl BootChip for Board {
    type Bus = D21xQspiBus;
    type Cs = Output<'static, 'B', 2>;

    const HOST_POLICY: HostPolicy = HostPolicy::Unbounded;

    fn init_bus(
        qspi0: Qspi<0>,
        gpiob: GpioBPads,
        #[cfg(feature = "dma")] dma: Dma,
        clocks: &ClockTree,
        cmu: &mut Cmu,
        config: QspiConfig,
    ) -> (Self::Bus, Self::Cs) {
        // QSPI0 on D21x: SCK PB5, MOSI PB4, MISO PB3, CS PB2; /WP PB1 and /HOLD PB0.
        let sck = gpiob.pb5.into_qspi0_sck();
        let mosi = gpiob.pb4.into_qspi0_mosi();
        let miso = gpiob.pb3.into_qspi0_miso();
        let cs = gpiob.pb2.into_pull_up_output();

        #[cfg(feature = "quad")]
        let pads = quad_pads::<0, _, _, _, _, _>(
            sck,
            mosi,
            miso,
            gpiob.pb1.into_qspi0_wp(),
            gpiob.pb0.into_qspi0_hold(),
        );
        #[cfg(not(feature = "quad"))]
        let pads = single_pads_idle_io::<0, _, _, _, _, _>(
            sck,
            mosi,
            miso,
            gpiob.pb1.into_pull_up_output(),
            gpiob.pb0.into_pull_up_output(),
        );

        let bus = qspi0.new_blocking(pads, config, clocks, cmu);
        #[cfg(feature = "dma")]
        let bus = DmaQspi::new(bus, dma.split(cmu).ch0);
        (bus, cs)
    }

    fn before_usb(usb: &mut UsbDev, cmu: &mut Cmu) {
        // Reset any PHY/controller state inherited from the BootROM/PBP USB session.
        usb.release(cmu);
    }

    fn app_args<'a>(boot_param: BootParam, private: &'a [u8]) -> AppArguments<'a> {
        AppArguments {
            boot_param,
            private,
        }
    }
}

#[cfg(feature = "sd-sbi")]
impl SbiPlatform for Board {
    /// Default D21x 128 MiB DDR3 layout (boards with larger DRAM such as 256/512 MiB
    /// can override `dram_size` and load addresses in `/boot.cfg` without rebuilding).
    const LAYOUT: SbiMemoryLayout = SbiMemoryLayout {
        dram_base: 0x4000_0000,
        default_dram_size: 128 * 1024 * 1024,
        bootloader_reserved: MemRange::new(
            if BOOTLOADER_RAM_SLOT < BOOTLOADER_LOAD_ADDR {
                BOOTLOADER_RAM_SLOT
            } else {
                BOOTLOADER_LOAD_ADDR
            },
            BOOTLOADER_LOAD_ADDR + BOOTLOADER_RUNTIME_SPAN,
        ),
        dynamic_info_addr: 0x47CF_F000,
        default_kernel_addr: 0x4000_0000,
        default_dtb_addr: 0x47D0_0000,
        default_sbi_addr: 0x47E0_0000,
        sbi_runtime_reserve: 2 * 1024 * 1024,
        max_kernel_bytes: 88 * 1024 * 1024,
        max_dtb_bytes: 1024 * 1024,
        max_sbi_bytes: 1024 * 1024,
        default_sbi_file: "rustsbi.bin",
        default_dtb_file: "d21x.dtb",
        default_kernel_file: "Image",
    };

    /// Configure D21x system bus clocks and display PLL expected by Linux `aic-cmu`.
    ///
    /// ArtInChip's Linux 5.10 CMU driver (`aic_clocks_init`) switches `CLK_AXI0`,
    /// `CLK_AHB0`, and `CLK_APB0` straight onto `PLL_INT1` (1200 MHz) without
    /// programming their dividers first, assuming the bootloader set them
    /// (`axi0 = 240 MHz`, `ahb0 = 240 MHz`, `apb0 = 100 MHz`, `clk-out = 25 MHz`,
    /// `pll-frac2 = 840 MHz`). Without this, `CLK_AXI0`/`CLK_APB0` keep their reset
    /// divider `0` (`/1`), overclocking buses to 1.2 GHz and locking up the SoC.
    fn prepare_os_clocks(clocks: &ClockTree, cmu: &mut Cmu) {
        clocks.configure_bus_clocks(
            cmu,
            Hertz(240_000_000),
            Hertz(240_000_000),
            Hertz(100_000_000),
        );
        configure_clk_out_dividers(clocks, cmu, Hertz(25_000_000));
        clocks.configure_pll_fra2(cmu, Hertz(840_000_000));

        info!(
            "sbi-boot: configured D21x bus clocks (AXI0=240 MHz, AHB0=240 MHz, APB0=100 MHz, PLL_FRA2={} MHz)",
            clocks.pll_fra2_hz(cmu).0 / 1_000_000,
        );
    }

    fn release_sd_controller(cmu: &mut Cmu) {
        let clock = &cmu.register_block().clock_sdmc1;
        unsafe {
            clock.modify(|v| {
                v.enable_module_reset()
                    .disable_module_clk()
                    .disable_bus_clk()
            });
        }
    }
}

/// Program `CLK_OUT0..3` dividers from `PLL_INT1` without enabling the outputs.
///
/// Linux later turns on whichever outputs the DTB marks with `clk-outN-enable`.
#[cfg(feature = "sd-sbi")]
fn configure_clk_out_dividers(clocks: &ClockTree, cmu: &Cmu, rate: Hertz) {
    let pll_hz = clocks.pll_int1_rate_hz(cmu);
    if pll_hz == 0 || rate.0 == 0 {
        return;
    }
    let div = pll_hz.div_ceil(rate.0).saturating_sub(1).min(255) as u8;
    let reg = cmu.register_block();
    for clk_out in [
        &reg.clock_out0,
        &reg.clock_out1,
        &reg.clock_out2,
        &reg.clock_out3,
    ] {
        unsafe {
            clk_out.modify(|v| {
                v.set_clk_src_sel(ClockSourceSelection::PllInt1)
                    .set_clk_div_n(div)
            });
        }
    }
}

/// Dedicated D21x SDMC1 (`PC0..PC6`) SBI + S-mode OS boot path.
///
/// Never returns: hands off to SBI on success, or logs the error and halts.
#[cfg(feature = "sd-sbi")]
pub fn boot_sbi(
    sdmc1: Sdmc<1>,
    gpioc: GpioCPads,
    usb_dev: UsbDev,
    tick: TimerDelay<'static>,
    clocks: &ClockTree,
    cmu: &mut Cmu,
    sid: &mut Sid,
) -> ! {
    info!("sbi-boot: booting SBI + S-mode OS from SDMC1...");

    let detected = dram::detect(cmu, sid);
    let hardware_dram_bytes = if detected.bytes != 0 {
        detected.bytes as usize
    } else {
        DramConfig::for_detected(&detected).memsize as usize
    };
    info!(
        "sbi-boot: DRAM {} ({} MiB)",
        detected.label,
        hardware_dram_bytes / (1024 * 1024)
    );

    // SDMC1 pin mux (function 2) matching D21x reference boards (PC0..PC6).
    let pads = (
        gpioc.pc2.into_sdmc1_clk(),
        gpioc.pc3.into_sdmc1_cmd(),
        gpioc.pc1.into_sdmc1_dat0(),
        gpioc.pc0.into_sdmc1_dat1(),
        gpioc.pc5.into_sdmc1_dat2(),
        gpioc.pc4.into_sdmc1_dat3(),
    );
    let _det = gpioc.pc6.into_sdmc1_det();

    let mut card = match sdmc1.new_blocking(
        pads,
        SdmcConfig {
            clock: Hertz(MAX_CLOCK_HZ),
            ..SdmcConfig::default()
        },
        tick,
        clocks,
        cmu,
    ) {
        Ok(card) => card,
        Err(err) => {
            error!("sbi-boot: SD card initialization failed ({err:?}), halting");
            Board::release_sd_controller(cmu);
            system::halt()
        }
    };

    card.load_buffer(SD_READ_AHEAD_BUF.take());
    info!(
        "sbi-boot: SD card ready ({} MiB @ {} kHz)",
        u64::from(card.block_count()) / 2048,
        card.clock().0 / 1000
    );

    sbi_boot::boot_from_block_device::<Board, _>(
        card,
        usb_dev,
        clocks,
        cmu,
        Some(hardware_dram_bytes),
    )
}

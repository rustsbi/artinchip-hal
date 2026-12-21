//! GPIO pin multiplexer macros.

/// NOTE: GPIO struct must be implemented before using this macro.
macro_rules! gpio {
    ($Pads:ident, $G:expr, [$($N:tt),*]) => {
        paste! {
            #[doc = concat!("GPIO", $G, " pads.")]
            pub struct $Pads {
                $(
                    #[doc = concat!("GPIO pad P", $G, $N, ".")]
                    pub [<p $G:lower $N>]: crate::gpio::GpioPad<$G, $N>,
                )*
            }

            impl $Pads {
                #[inline]
                const fn __new() -> Self {
                    Self {
                        $(
                            [<p $G:lower $N>]: {
                                unsafe { crate::gpio::GpioPad::__new(&*GPIO::ptr()) }
                            },
                        )*
                    }
                }
            }
        }
    };
}

// UART pin multiplexer macros.

/// Implements the `Transmit` and `UartPad` traits for multiple UART pins.
#[allow(unused_macros)]
macro_rules! uart_tx {
    ($uart_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::uart::UartPad<$uart_num> for crate::gpio::Function<'_, $port, $pin, $func> {}
            impl artinchip_hal::uart::Transmit<$uart_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_uart $uart_num _tx>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `Receive` and `UartPad` traits for multiple UART pins.
#[allow(unused_macros)]
macro_rules! uart_rx {
    ($uart_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::uart::UartPad<$uart_num> for crate::gpio::Function<'_, $port, $pin, $func> {}
            impl artinchip_hal::uart::Receive<$uart_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_uart $uart_num _rx>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

// QSPI pin multiplexer macros.

/// Implements the `SerialClock` traits for multiple QSPI pins.
#[allow(unused_macros)]
macro_rules! qspi_sck {
    ($qspi_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::qspi::SerialClock<$qspi_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_qspi $qspi_num _sck>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `MasterOutSlaveIn` traits for multiple QSPI pins.
#[allow(unused_macros)]
macro_rules! qspi_mosi {
    ($qspi_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::qspi::MasterOutSlaveIn<$qspi_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_qspi $qspi_num _mosi>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `MasterInSlaveOut` traits for multiple QSPI pins.
#[allow(unused_macros)]
macro_rules! qspi_miso {
    ($qspi_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::qspi::MasterInSlaveOut<$qspi_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_qspi $qspi_num _miso>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `ChipSelect` traits for multiple QSPI pins.
#[allow(unused_macros)]
macro_rules! qspi_cs {
    ($qspi_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::qspi::ChipSelect<$qspi_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_qspi $qspi_num _cs>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `WriteProtect` traits for multiple QSPI pins.
#[allow(unused_macros)]
macro_rules! qspi_wp {
    ($qspi_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::qspi::WriteProtect<$qspi_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_qspi $qspi_num _wp>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `Hold` traits for multiple QSPI pins.
#[allow(unused_macros)]
macro_rules! qspi_hold {
    ($qspi_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::qspi::Hold<$qspi_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_qspi $qspi_num _hold>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

// I2C pin multiplexer macros.

/// Implements the `SerialClock` traits for multiple I2C pins.
#[allow(unused_macros)]
macro_rules! i2c_scl {
    ($i2c_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::i2c::SerialClock<$i2c_num> for crate::gpio::Function<'_, $port, $pin, $func> {}
            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_i2c $i2c_num _scl>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `SerialData` traits for multiple I2C pins.
#[allow(unused_macros)]
macro_rules! i2c_sda {
    ($i2c_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::i2c::SerialData<$i2c_num> for crate::gpio::Function<'_, $port, $pin, $func> {}
            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_i2c $i2c_num _sda>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `PortA` trait for multiple PWM pins.
#[allow(unused_macros)]
macro_rules! pwm_a {
    ($pwm_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::pwm::PortA<$pwm_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_pwm_ch $pwm_num _a>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `PortB` trait for multiple PWM pins.
#[allow(unused_macros)]
macro_rules! pwm_b {
    ($pwm_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::pwm::PortB<$pwm_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_pwm_ch $pwm_num _b>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

// SDMC pin multiplexer macros.

/// Implements the `SerialClock` trait for multiple SDMC pins.
#[allow(unused_macros)]
macro_rules! sdmc_clk {
    ($sdmc_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::sdmc::SerialClock<$sdmc_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_sdmc $sdmc_num _clk>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `CommandPin` trait for multiple SDMC pins.
#[allow(unused_macros)]
macro_rules! sdmc_cmd {
    ($sdmc_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::sdmc::CommandPin<$sdmc_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_sdmc $sdmc_num _cmd>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `Data0` trait for multiple SDMC pins.
#[allow(unused_macros)]
macro_rules! sdmc_dat0 {
    ($sdmc_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::sdmc::Data0<$sdmc_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_sdmc $sdmc_num _dat0>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `Data1` trait for multiple SDMC pins.
#[allow(unused_macros)]
macro_rules! sdmc_dat1 {
    ($sdmc_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::sdmc::Data1<$sdmc_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_sdmc $sdmc_num _dat1>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `Data2` trait for multiple SDMC pins.
#[allow(unused_macros)]
macro_rules! sdmc_dat2 {
    ($sdmc_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::sdmc::Data2<$sdmc_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_sdmc $sdmc_num _dat2>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `Data3` trait for multiple SDMC pins.
#[allow(unused_macros)]
macro_rules! sdmc_dat3 {
    ($sdmc_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::sdmc::Data3<$sdmc_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_sdmc $sdmc_num _dat3>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `Data4` trait for multiple SDMC pins.
#[allow(unused_macros)]
macro_rules! sdmc_dat4 {
    ($sdmc_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::sdmc::Data4<$sdmc_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_sdmc $sdmc_num _dat4>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `Data5` trait for multiple SDMC pins.
#[allow(unused_macros)]
macro_rules! sdmc_dat5 {
    ($sdmc_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::sdmc::Data5<$sdmc_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_sdmc $sdmc_num _dat5>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `Data6` trait for multiple SDMC pins.
#[allow(unused_macros)]
macro_rules! sdmc_dat6 {
    ($sdmc_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::sdmc::Data6<$sdmc_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_sdmc $sdmc_num _dat6>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `Data7` trait for multiple SDMC pins.
#[allow(unused_macros)]
macro_rules! sdmc_dat7 {
    ($sdmc_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::sdmc::Data7<$sdmc_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_sdmc $sdmc_num _dat7>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `DataStrobe` trait for multiple SDMC pins.
#[allow(unused_macros)]
macro_rules! sdmc_ds {
    ($sdmc_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::sdmc::DataStrobe<$sdmc_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_sdmc $sdmc_num _ds>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `Reset` trait for multiple SDMC pins.
#[allow(unused_macros)]
macro_rules! sdmc_rst {
    ($sdmc_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::sdmc::ResetPin<$sdmc_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_sdmc $sdmc_num _rst>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `CardDetectPin` trait for multiple SDMC pins.
#[allow(unused_macros)]
macro_rules! sdmc_det {
    ($sdmc_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::sdmc::CardDetectPin<$sdmc_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_sdmc $sdmc_num _det>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

// Audio Codec pin multiplexer macros.

/// Implements the `AudioSpk` trait for multiple Audio Codec speaker pins.
#[allow(unused_macros)]
macro_rules! audio_spk {
    ($spk_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::audio::AudioSpk for crate::gpio::Function<'_, $port, $pin, $func> {
                const CHANNEL: u8 = $spk_num;
            }

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_audio_spk $spk_num>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

// USB pin multiplexer macros.

/// Implements the `UsbDm` trait for multiple USB data-minus pins.
#[allow(unused_macros)]
macro_rules! usb_dm {
    ($usb_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::usbdrd::UsbDm<$usb_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_usb $usb_num _dm>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

/// Implements the `UsbDp` trait for multiple USB data-plus pins.
#[allow(unused_macros)]
macro_rules! usb_dp {
    ($usb_num:expr, $(($port:literal, $pin:expr, $func:expr)),+) => {
        $(
            impl artinchip_hal::usbdrd::UsbDp<$usb_num> for crate::gpio::Function<'_, $port, $pin, $func> {}

            paste! {
                impl<'a> crate::gpio::GpioPad<$port, $pin> {
                    #[inline]
                    pub fn [<into_usb $usb_num _dp>](self) -> crate::gpio::Function<'a, $port, $pin, $func> {
                        self.into_function::<$func>()
                    }
                }
            }
        )+
    };
}

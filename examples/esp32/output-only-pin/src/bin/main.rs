//! This example demonstrates how to use the `TM1637` driver with an output-only pin for DIO.
//!
//! The driver requires DIO to implement both [`OutputPin`](embedded_hal::digital::OutputPin) and [`InputPin`](embedded_hal::digital::InputPin), so that
//! it can read the display's ACK. `OutputOnlyPin` wraps a pin that only
//! implements [`OutputPin`](embedded_hal::digital::OutputPin) and adds a fake [`InputPin`](embedded_hal::digital::InputPin) implementation that always
//! reads low. The driver therefore treats every byte as acknowledged, and a
//! missing or unresponsive display goes undetected.

#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use embedded_hal::digital::{ErrorType, InputPin, OutputPin};
use esp_hal::{
    clock::CpuClock,
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    main,
};
use log::error;
use tm1637_embedded_hal::{Brightness, TM1637Builder};

#[panic_handler]
fn panic(panic_info: &core::panic::PanicInfo) -> ! {
    error!("{}", panic_info);
    loop {}
}

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]
fn main() -> ! {
    // generator version: 2.0.0
    // generator parameters: -o esp32 -o esp32-wroom-32 -o unstable-hal -o log -o vscode -o esp

    esp_println::logger::init_logger_from_env();

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    let delay = Delay::new();
    let clk = Output::new(peripherals.GPIO4, Level::Low, OutputConfig::default());
    let dio = Output::new(peripherals.GPIO19, Level::Low, OutputConfig::default());
    let dio = OutputOnlyPin::new(dio);

    // Create a TM1637 instance with 4 digits.
    let mut tm = TM1637Builder::new(clk, dio, delay)
        // Set the brightness to level 3.
        .brightness(Brightness::L3)
        // Set the delay between each bit to 100us. Experiment with this value to find the best value for your display.
        .delay_us(100)
        .build_blocking::<4>();

    // Initialize the display.
    // Clear the display and set the initial brightness.
    tm.init()
        .expect("Cannot fail: GPIO writes are infallible and ACK is faked");

    // Show "Hi" on the display.
    tm.options()
        .str("Hi")
        .display()
        .expect("Cannot fail: GPIO writes are infallible and ACK is faked");

    #[allow(clippy::empty_loop)]
    loop {}
}

struct OutputOnlyPin<T>(T);

impl<T> OutputOnlyPin<T> {
    fn new(pin: T) -> Self {
        Self(pin)
    }
}

impl<T: ErrorType> ErrorType for OutputOnlyPin<T> {
    type Error = T::Error;
}

impl<T: OutputPin> OutputPin for OutputOnlyPin<T> {
    fn set_low(&mut self) -> Result<(), Self::Error> {
        self.0.set_low()
    }

    fn set_high(&mut self) -> Result<(), Self::Error> {
        self.0.set_high()
    }
}

impl<T: ErrorType> InputPin for OutputOnlyPin<T> {
    fn is_high(&mut self) -> Result<bool, Self::Error> {
        Ok(false)
    }

    fn is_low(&mut self) -> Result<bool, Self::Error> {
        Ok(true)
    }
}

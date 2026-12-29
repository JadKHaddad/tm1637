//! For more usage examples, see examples/esp32/4-digits.

use embedded_hal::digital::{ErrorType, InputPin, OutputPin};
use ftdi_embedded_hal::ftdi;
use linux_embedded_hal::Delay;
use tm1637_embedded_hal::{Brightness, TM1637Builder};

fn main() -> Result<(), anyhow::Error> {
    use ftdi_embedded_hal as hal;

    // Note: Some adapters might have a different USB VID/PID
    let device = ftdi::find_by_vid_pid(0x0403, 0x6014)
        .interface(ftdi::Interface::A)
        .open()?;

    let hal = hal::FtHal::init_default(device)?;

    let delay = Delay;
    let clk = hal.ad6()?;
    // AD7 is an output-only pin. See examples/esp32/output-only-pin for mor info.
    let dio = hal.ad7()?;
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
    tm.init().ok();

    tm.options().str("ruSt").display().ok();

    Ok(())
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

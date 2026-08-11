#![no_std]
#![no_main]

use core::fmt::Write;
use embassy_executor::Spawner;
use embassy_rp::{
    adc::{Adc, Channel},
    gpio::{Level, Output, Pull},
    i2c::I2c,
};
use embassy_time::{Duration, Timer};
use embedded_graphics::{
    Drawable,
    geometry::Point,
    mono_font::{MonoTextStyleBuilder, ascii::FONT_6X10},
    pixelcolor::BinaryColor,
    text::{Baseline, Text},
};
use heapless::String;
use ssd1306::{I2CDisplayInterface, Ssd1306, mode::DisplayConfig, size::DisplaySize128x64};
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) -> ! {
    let p = embassy_rp::init(Default::default());
    let mut led = Output::new(p.PIN_25, Level::Low);

    let i2c = I2c::new_blocking(p.I2C1, p.PIN_27, p.PIN_26, Default::default());
    let interface = I2CDisplayInterface::new(i2c);
    let mut display = Ssd1306::new(
        interface,
        DisplaySize128x64,
        ssd1306::rotation::DisplayRotation::Rotate0,
    )
    .into_buffered_graphics_mode();
    display.init().unwrap();

    let text_style = MonoTextStyleBuilder::new()
        .font(&FONT_6X10)
        .text_color(BinaryColor::On)
        .build();
    Text::with_baseline("Hello world!", Point::zero(), text_style, Baseline::Top)
        .draw(&mut display)
        .unwrap();
    Text::with_baseline("Hello Rust!", Point::new(0, 16), text_style, Baseline::Top)
        .draw(&mut display)
        .unwrap();
    display.flush().unwrap();

    let mut adc = Adc::new_blocking(p.ADC, Default::default());
    let mut channel = Channel::new_pin(p.PIN_28, Pull::None);
    let mut sample_str: String<64> = String::new();
    let mut motor_pin = Output::new(p.PIN_9, Level::Low);

    Timer::after(Duration::from_millis(1000)).await;

    loop {
        let sample = adc.blocking_read(&mut channel);
        led.set_high();
        if let Ok(sample) = sample {
            defmt::info!("sample = {}", sample);
            write!(sample_str, "sample={}", sample).unwrap();
        }
        Timer::after(Duration::from_millis(100)).await;

        led.set_low();
        Timer::after(Duration::from_millis(100)).await;

        Text::with_baseline(
            sample_str.as_str(),
            Point::new(0, 32),
            text_style,
            Baseline::Top,
        )
        .draw(&mut display)
        .unwrap();
        display.flush().unwrap();

        Timer::after(Duration::from_millis(1000)).await;
        sample_str.clear();
        motor_pin.set_high();

        Timer::after(Duration::from_millis(2000)).await;
        defmt::info!("Low");
        motor_pin.set_low();
        display.clear_buffer();
    }
}

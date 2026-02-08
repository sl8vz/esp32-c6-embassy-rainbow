#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_hal::{
    interrupt::software::SoftwareInterruptControl, 
    spi::{master::{Config,Spi}}, 
    time::Rate,
    timer::timg::TimerGroup
};
use esp_println as _;
use smart_leds::{brightness, SmartLedsWrite, RGB8};
use ws2812_spi::Ws2812;

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[embassy_executor::task]
async fn run() {
    loop {
        defmt::info!("Hello world from embassy!");
        Timer::after(Duration::from_millis(1_000)).await;
    }
}

#[esp_rtos::main]
async fn main(spawner: Spawner) {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    defmt::info!("Init!");

    let sw_int = SoftwareInterruptControl::new(peripherals.SW_INTERRUPT);
    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, sw_int.software_interrupt0);

    let spi = Spi::new(
        peripherals.SPI2,
        Config::default()
            .with_frequency(Rate::from_khz(3200))
    ).unwrap()
    .with_mosi(peripherals.GPIO8);

    let mut ws_led = Ws2812::new(spi);

    spawner.spawn(run()).ok();

    const NUM_LEDS: usize = 1;
    let mut data = [RGB8::default(); NUM_LEDS];

    loop {
        defmt::info!("Bing!");
        Timer::after(Duration::from_millis(5_000)).await;

        for j in 0..(256 * 5) {
            for (i, item) in data.iter_mut().enumerate() {
                // Generate rainbow colors using wheel function
                let wheel_pos = (((i * 256) as u16 / NUM_LEDS as u16 + j as u16) & 255) as u8;
                *item = wheel(wheel_pos);
            }
            ws_led.write(brightness(data.iter().cloned(), 32)).unwrap();
            Timer::after(Duration::from_millis(10)).await;
        }
    }
}

/// Input a value 0 to 255 to get a color value
/// The colours are a transition r - g - b - back to r.
fn wheel(mut wheel_pos: u8) -> RGB8 {
    wheel_pos = 255 - wheel_pos;
    if wheel_pos < 85 {
        return (255 - wheel_pos * 3, 0, wheel_pos * 3).into();
    }
    if wheel_pos < 170 {
        wheel_pos -= 85;
        return (0, wheel_pos * 3, 255 - wheel_pos * 3).into();
    }
    wheel_pos -= 170;
    (wheel_pos * 3, 255 - wheel_pos * 3, 0).into()
}

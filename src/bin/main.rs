#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use esp_hal::{
    Config,
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    ledc::{
        Ledc, LowSpeed, channel,
        timer::{self, LSClockSource, config::Duty},
    },
    main,
};
use esp_hal_servo::{Dir, Servo, ServoConfig};
use log::{info, warn};
use esp_println::println;



#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

fn servo_hold(pin: &mut Output, delay: &Delay, angle: u32, ms: u32) {
    let angle = angle.min(180);
    let pulse_us = 500 + angle * 2000 / 180; // 0.5–2.5 ms
    for _ in 0..(ms / 20) {
        pin.set_high();
        delay.delay_micros(pulse_us);
        pin.set_low();
        delay.delay_micros(20_000 - pulse_us);
    }
}
 
#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(Config::default());
    let delay = Delay::new();
    let mut servo = Output::new(peripherals.GPIO6, Level::Low, OutputConfig::default());

    println!("start");

    loop {
        println!("0 deg");
        servo_hold(&mut servo, &delay, 0, 2000);
        println!("90 deg");
        servo_hold(&mut servo, &delay, 90, 2000);
    }
}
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

fn angle_to_us(angle: u32) -> u32 {
    450 + angle.min(180) * 2000 / 180
}

/// One 20 ms servo frame.
fn pulse(pin: &mut Output, delay: &Delay, us: u32) {
    pin.set_high();
    delay.delay_micros(us);
    pin.set_low();
    delay.delay_micros(20_000 - us);
}

/// Smoothly move from one angle to another over `ms` milliseconds,
/// easing in and out (slow start, fast middle, slow stop).
fn smooth_move(pin: &mut Output, delay: &Delay, from: u32, to: u32, ms: u32) {
    let a = angle_to_us(from) as i32;
    let b = angle_to_us(to) as i32;
    let frames = (ms / 20).max(1) as i32;

    for i in 0..=frames {
        // t goes 0..=1000 (fixed-point, so no floats)
        let t = i * 1000 / frames;
        // smoothstep: t*t*(3 - 2t), scaled to 0..=1000
        let e = t * t / 1000 * (3000 - 2 * t) / 1000;
        let us = a + (b - a) * e / 1000;
        pulse(pin, delay, us as u32);
    }
}

/// Hold still at an angle (keeps sending pulses so it doesn't go limp).
fn hold(pin: &mut Output, delay: &Delay, angle: u32, ms: u32) {
    let us = angle_to_us(angle);
    for _ in 0..(ms / 20) {
        pulse(pin, delay, us);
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

    hold(&mut servo, &delay, 0, 1000); // settle at start

    loop {
        println!("0 -> 45");
        smooth_move(&mut servo, &delay, 0, 45, 2000);
        hold(&mut servo, &delay, 45, 1000);

        println!("45 -> 0");
        smooth_move(&mut servo, &delay, 45, 0, 2000);
        hold(&mut servo, &delay, 0, 1000);
    }
}
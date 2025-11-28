#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

mod pwm;
mod usb;

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_rp::init(Default::default());

    usb::logger_init(p.USB, &spawner);

    loop {
        log::info!("Hello World!");
        Timer::after_secs(1).await;
    }
}

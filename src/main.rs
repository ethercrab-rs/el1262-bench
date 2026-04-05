#![no_std]
#![no_main]

use defmt::*;
use embassy_executor::Spawner;
use embassy_nrf::{
    gpio::{Level, Output, OutputDrive},
    pwm::{DutyCycle, Prescaler, SimplePwm},
};
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_nrf::init(Default::default());
    let mut led = Output::new(p.P0_14, Level::Low, OutputDrive::Standard);
    let mut pwm = SimplePwm::new_1ch(p.PWM0, p.P0_13, &Default::default());

    // sg90 microervo requires 50hz or 20ms period
    // set_period can only set down to 125khz so we cant use it directly
    // Div128 is 125khz or 0.000008s or 0.008ms, 20/0.008 is 2500 is top = 20ms total period
    pwm.set_prescaler(Prescaler::Div128);
    pwm.set_max_duty(2500);

    info!("PWM done");

    // 1ms 0deg (1/.008=125)
    pwm.set_duty(0, DutyCycle::normal(125));

    loop {
        led.set_high();
        Timer::after_millis(300).await;
        led.set_low();
        Timer::after_millis(300).await;
    }
}

#![no_main]
#![no_std]

use panic_rtt_target as _;
use rtt_target::{rprintln, rtt_init_print};

use cortex_m_rt::entry;
use embedded_hal::delay::DelayNs;
use microbit::{
    board::Board,
    hal::{Timer, twim},
    pac::twim0::frequency::FREQUENCY_A,
};
use vl53l0x::VL53L0x as Lidar;

#[entry]
fn main() -> ! {
    rtt_init_print!();
    let board = Board::take().unwrap();
    let i2c = twim::Twim::new(
        board.TWIM0,
        board.i2c_external.into(),
        FREQUENCY_A::K100,
    );
    let mut timer = Timer::new(board.TIMER0);
    let mut lidar = Lidar::new(i2c).unwrap();
    
    loop {
        let mm = lidar.read_range_single_millimeters_blocking().unwrap();
        rprintln!("{}", mm);
        timer.delay_ms(1000);
    }
}

#![no_std]

use phoxal::capabilities::rotation::{EncoderServer, MotorServer};

#[phoxal::ports]
pub struct Ports {
    pub motor: MotorServer,
    pub encoder: EncoderServer,
}

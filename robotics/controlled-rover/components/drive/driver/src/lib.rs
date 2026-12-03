#![no_std]
//! Shared command and Battery State for a Rover wheel drive.

use phoxal::{api::Velocity, capabilities::battery::BatteryServer, port::ContinuousCommandIn};

#[phoxal::payload]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WheelCommand {
    /// Control the signed tread speed in metres per second, in the range ±0.8.
    Speed(Velocity),
    /// Clear the feedback controller and remove the requested effort.
    Release,
}

#[phoxal::ports]
pub struct Ports {
    pub drive: ContinuousCommandIn<WheelCommand>,
    pub battery: BatteryServer,
}

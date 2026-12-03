#![no_std]

use phoxal::api::Error;
use phoxal_rover_wheel::Ports;

pub struct Hardware;

impl Hardware {
    /// The example has no physical Encoder, motor, or battery transport.
    pub fn new(_: Ports) -> Result<Self, Error> {
        Err(Error::Unavailable)
    }
}

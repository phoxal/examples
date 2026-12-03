#![no_std]

use core::time::Duration;
use phoxal::{
    api::{Error, Torque},
    behavior::Context,
    port::CommandOut,
};

#[phoxal::ports]
pub struct Ports {
    pub torque: CommandOut<Torque>,
}

pub struct TurnWheel(Ports);

#[phoxal::behavior(ports = Ports)]
impl TurnWheel {
    fn new(ports: Self::Ports) -> Self {
        Self(ports)
    }

    // Publish before the Driver's first 10 ms tick, allowing one 2 ms link boundary.
    #[phoxal::step(hz = 125)]
    fn turn(&mut self, _: &Context) -> Result<(), Error> {
        self.0
            .torque
            .set_for(Torque(0.095), Duration::from_millis(20))
    }
}

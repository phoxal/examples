#![no_std]

use core::time::Duration;
use phoxal::{
    api::{AngularVelocity, Error},
    behavior::Context,
    capabilities::rotation::{MotorClient, SetVelocity},
};

const COAST_AT: Duration = Duration::from_secs(1);

#[phoxal::ports]
pub struct Ports {
    pub motor: MotorClient,
}

pub struct SpinWheel(Ports);

#[phoxal::behavior(ports = Ports)]
impl SpinWheel {
    fn new(ports: Self::Ports) -> Self {
        Self(ports)
    }

    #[phoxal::step(hz = 125)]
    fn spin(&mut self, context: &Context) -> Result<(), Error> {
        if context.now() < COAST_AT {
            let lifetime = (COAST_AT - context.now()).min(Duration::from_millis(30));
            self.0.motor.velocity.set_for(
                SetVelocity {
                    velocity: AngularVelocity(19.5),
                },
                lifetime,
            )?;
        }
        Ok(())
    }
}

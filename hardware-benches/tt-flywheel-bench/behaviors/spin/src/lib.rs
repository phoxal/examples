#![no_std]

use core::time::Duration;
use phoxal::{
    api::{Error, Torque},
    port::CommandOut,
};

#[phoxal::ports]
pub struct Ports {
    pub effort: CommandOut<Torque>,
}

#[phoxal::settings]
pub struct Settings {
    torque_nm: f64,
}

pub struct HoldTorque {
    ports: Ports,
    torque: Torque,
}

#[phoxal::behavior(ports = Ports, settings = Settings)]
impl HoldTorque {
    fn new(ports: Self::Ports, settings: Self::Settings) -> Result<Self, &'static str> {
        if !settings.torque_nm.is_finite() {
            return Err("torque_nm must be finite");
        }
        Ok(Self {
            ports,
            torque: Torque(settings.torque_nm),
        })
    }

    #[phoxal::step(hz = 100)]
    fn spin(&mut self) -> Result<(), Error> {
        self.ports
            .effort
            .set_for(self.torque, Duration::from_millis(60))
    }
}

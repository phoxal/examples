#![no_std]

use phoxal::{
    api::Error,
    capabilities::light::{LightClient, SetLight},
};

#[phoxal::ports]
pub struct Ports {
    pub light: LightClient,
}

pub struct Blinker {
    ports: Ports,
    on: bool,
}

#[phoxal::behavior(ports = Ports)]
impl Blinker {
    fn new(ports: Self::Ports) -> Self {
        Self { ports, on: false }
    }

    #[phoxal::step(hz = 2)]
    fn blink(&mut self) -> Result<(), Error> {
        let on = !self.on;
        self.ports.light.set.send(SetLight { on, effect_ms: 500 })?;
        self.on = on;
        Ok(())
    }
}

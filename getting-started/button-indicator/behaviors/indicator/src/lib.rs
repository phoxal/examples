#![no_std]

use phoxal::{
    api::Error,
    capabilities::{
        button::ButtonClient,
        light::{LightClient, SetLight},
    },
};

#[phoxal::ports]
pub struct Ports {
    pub button: ButtonClient,
    pub light: LightClient,
}

pub struct Indicator {
    ports: Ports,
}

#[phoxal::behavior(ports = Ports)]
impl Indicator {
    fn new(ports: Self::Ports) -> Self {
        Self { ports }
    }

    #[phoxal::on(button.pressed)]
    fn refresh(&mut self) -> Result<(), Error> {
        let Some(sample) = self.ports.button.pressed.latest()? else {
            return Ok(());
        };
        let on = sample.value.pressed;
        self.ports.light.set.send(SetLight { on, effect_ms: 100 })
    }
}

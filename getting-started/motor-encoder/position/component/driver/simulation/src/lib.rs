#![no_std]

use phoxal::{api::Error, driver::Context, physical::BatteryMonitor, simulation::Provider};
use phoxal_motor_encoder_api::{HealthPorts, PowerMonitor};

#[phoxal::ports]
pub struct Ports {
    pub health: HealthPorts,
}

pub struct Simulation {
    ports: Ports,
    monitor: PowerMonitor,
}

impl Provider for Simulation {
    type Ports = Ports;
    type Settings = ();

    fn new(ports: Self::Ports, _: ()) -> Result<Self, Error> {
        Ok(Self {
            ports,
            monitor: PowerMonitor::default(),
        })
    }

    fn tick(&mut self, context: &mut Context<'_>) -> Result<(), Error> {
        let supply = BatteryMonitor::binding(BatteryMonitor::RESOURCE_ID).read(context);
        self.monitor.update(&mut self.ports.health, supply)
    }
}

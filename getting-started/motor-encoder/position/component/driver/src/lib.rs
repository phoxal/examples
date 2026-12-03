#![no_std]

use phoxal::{
    api::Error,
    capabilities::rotation::{EncoderServer, MotorServer},
    physical::{BatteryState, Measurement, Validity},
    port::{CommandIn, StateOut},
};

#[phoxal::payload]
pub struct SetPowerLimit {
    pub watts: f64,
}

#[phoxal::payload]
pub struct PowerStatus {
    pub consumption_w: f64,
    pub limit_w: f64,
    pub over_limit: bool,
}

#[phoxal::ports]
pub struct HealthPorts {
    pub set_limit: CommandIn<SetPowerLimit>,
    pub state: StateOut<PowerStatus>,
}

#[phoxal::ports]
pub struct Ports {
    pub motor: MotorServer,
    pub encoder: EncoderServer,
    pub health: HealthPorts,
}

pub struct PowerMonitor {
    limit_w: f64,
}

impl Default for PowerMonitor {
    fn default() -> Self {
        Self { limit_w: 4. }
    }
}

impl PowerMonitor {
    pub fn update(
        &mut self,
        ports: &mut HealthPorts,
        supply: Measurement<BatteryState>,
    ) -> Result<(), Error> {
        while let Some(command) = ports.set_limit.try_recv()? {
            if !command.watts.is_finite() || command.watts <= 0. {
                return Err(Error::OutOfRange);
            }
            self.limit_w = command.watts;
        }
        if supply.validity == Validity::Fresh {
            ports
                .state
                .publish_measurement(supply, |battery| PowerStatus {
                    consumption_w: battery.consumption_w,
                    limit_w: self.limit_w,
                    over_limit: battery.consumption_w > self.limit_w,
                })?;
        }
        Ok(())
    }
}

#![no_std]

use phoxal::{
    api::{Error, Torque},
    driver::Context,
    physical::{RotationalActuation, RotationalEncoder},
    port::ContinuousCommandIn,
    simulation::Provider,
};
use phoxal_diy_wheel_api::requested_torque;

#[phoxal::ports]
pub struct Ports {
    pub torque: ContinuousCommandIn<Torque>,
}

pub struct Simulation(Ports);

impl Provider for Simulation {
    type Ports = Ports;
    type Settings = ();

    fn new(ports: Self::Ports, _: ()) -> Result<Self, Error> {
        Ok(Self(ports))
    }

    fn tick(&mut self, context: &mut Context<'_>) -> Result<(), Error> {
        let encoder = RotationalEncoder::binding("axle").sample(context);
        if let Some((torque, deadline)) = requested_torque(&mut self.0.torque, &encoder)? {
            RotationalActuation::binding("axle").request_torque_until(context, torque, deadline)?;
        }
        Ok(())
    }
}

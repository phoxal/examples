#![no_std]

use core::time::Duration;
use phoxal::{
    api::{AngularVelocity, Error},
    capabilities::rotation::EncoderState,
    physical::Measurement,
};
use phoxal_differential_wheel_api::Ports;

/// Feed the latest capture and drive the motor only for the admitted command lease.
pub fn update(
    ports: &mut Ports,
    measurement: Measurement<EncoderState>,
    apply: impl FnOnce(Option<(AngularVelocity, Duration)>) -> Result<(), Error>,
) -> Result<(), Error> {
    let command = ports.motor.velocity.latest()?;
    apply(command.map(|command| (command.value.velocity, command.valid_until())))?;
    if measurement.validity == phoxal::physical::Validity::Fresh {
        ports
            .encoder
            .state
            .publish_measurement(measurement, |state| state)?;
    }
    Ok(())
}

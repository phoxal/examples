#![no_std]

use core::time::Duration;
use phoxal::{
    api::{Error, Torque},
    capabilities::rotation::EncoderState,
    physical::{Measurement, Validity},
};
use phoxal_diy_wheel_api::{Ports, requested_torque};

pub fn update(
    ports: &mut Ports,
    encoder: Measurement<EncoderState>,
    apply: impl FnOnce(Option<(Torque, Duration)>) -> Result<(), Error>,
) -> Result<(), Error> {
    apply(requested_torque(&mut ports.torque, &encoder)?)?;
    if encoder.validity == Validity::Fresh {
        ports
            .encoder
            .state
            .publish_measurement(encoder, |state| state)?;
    }
    Ok(())
}

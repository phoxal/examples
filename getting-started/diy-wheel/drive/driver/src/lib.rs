#![no_std]

use core::time::Duration;
use phoxal::{
    api::{Error, Torque},
    capabilities::rotation::{EncoderServer, EncoderState},
    physical::{Measurement, Validity},
    port::ContinuousCommandIn,
};

#[phoxal::ports]
pub struct Ports {
    pub torque: ContinuousCommandIn<Torque>,
    pub encoder: EncoderServer,
}

/// Admit torque only while both the command and local Encoder sample are valid.
pub fn requested_torque(
    input: &mut ContinuousCommandIn<Torque>,
    encoder: &Measurement<EncoderState>,
) -> Result<Option<(Torque, Duration)>, Error> {
    if encoder.validity != Validity::Fresh || encoder.value.is_none() {
        return Ok(None);
    }
    Ok(input.latest()?.map(|command| {
        let deadline = command
            .valid_until()
            .min(Duration::from_nanos(encoder.valid_until_ns));
        (command.value, deadline)
    }))
}

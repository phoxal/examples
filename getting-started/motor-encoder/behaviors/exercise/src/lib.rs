#![no_std]

use core::time::Duration;
use phoxal::{
    api::{AngularVelocity, Error},
    behavior::Context,
    capabilities::rotation::{EncoderClient, MotorClient, SetVelocity},
};

#[phoxal::ports]
pub struct Ports {
    pub motor: MotorClient,
    pub encoder: EncoderClient,
}

pub struct MotorExercise {
    ports: Ports,
    last_capture: Option<Duration>,
    saw_forward: bool,
    saw_reverse: bool,
}

#[phoxal::behavior(ports = Ports)]
impl MotorExercise {
    fn new(ports: Self::Ports) -> Self {
        Self {
            ports,
            last_capture: None,
            saw_forward: false,
            saw_reverse: false,
        }
    }

    #[phoxal::step(hz = 500)]
    fn update(&mut self, context: &Context) -> Result<(), Error> {
        let (velocity, lifetime_ms) = match context.now().as_millis() {
            20 => (6., 117),
            154 => (0., 125),
            300 => (-4., 110),
            420 if !self.saw_forward || !self.saw_reverse => return Err(Error::Unavailable),
            _ => return Ok(()),
        };
        self.ports.motor.velocity.set_for(
            SetVelocity {
                velocity: AngularVelocity(velocity),
            },
            Duration::from_millis(lifetime_ms),
        )
    }

    #[phoxal::on(encoder.state)]
    fn measured(&mut self, context: &Context) -> Result<(), Error> {
        let Some(sample) = self.ports.encoder.state.latest()? else {
            return Ok(());
        };
        let captured = sample.published_at;
        if !captured.as_millis().is_multiple_of(8)
            || context.now() - captured < Duration::from_millis(2)
            || context.now() - captured >= Duration::from_millis(18)
            || self.last_capture.is_some_and(|last| captured <= last)
        {
            return Err(Error::InvalidFrame);
        }
        self.last_capture = Some(captured);
        self.saw_forward |= sample.value.position.0 > 0.1 && sample.value.velocity.0 > 4.;
        self.saw_reverse |= sample.value.velocity.0 < -2.;
        Ok(())
    }
}

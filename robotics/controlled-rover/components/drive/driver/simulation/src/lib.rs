#![no_std]
//! Wheel tread-speed control using this Component's sampled Encoder and bounded Actuation.

use core::time::Duration;
use phoxal::{
    api::{Error, Torque, Velocity},
    driver::Context,
    physical::{RotationalActuation, RotationalEncoder, Validity},
    port::ContinuousCommandIn,
    simulation::Provider,
};
use phoxal_rover_wheel::WheelCommand;

const RADIUS_M: f64 = 0.07;
const MAX_SPEED_M_S: f64 = 0.8;

#[phoxal::ports]
pub struct Ports {
    pub drive: ContinuousCommandIn<WheelCommand>,
}

#[derive(Default)]
struct Control {
    target: f64,
    previous: Option<(u64, f64)>,
    integral: f64,
    torque: f64,
}

pub struct Simulation {
    ports: Ports,
    control: Control,
}

impl Simulation {
    fn clear(&mut self, context: &mut Context<'_>) -> Result<(), Error> {
        let was_controlling = self.control.previous.is_some();
        self.control = Control::default();
        if was_controlling {
            // Replace any still-held torque as soon as the controller loses its inputs.
            RotationalActuation::binding("axle").request(context, Torque(0.))?;
        }
        Ok(())
    }
}

impl Provider for Simulation {
    type Ports = Ports;
    type Settings = ();

    fn new(ports: Ports, _: ()) -> Result<Self, Error> {
        Ok(Self {
            ports,
            control: Control::default(),
        })
    }

    fn tick(&mut self, context: &mut Context<'_>) -> Result<(), Error> {
        let Some(command) = self.ports.drive.latest()? else {
            return self.clear(context);
        };
        let WheelCommand::Speed(Velocity(target)) = command.value else {
            return self.clear(context);
        };
        if !(-MAX_SPEED_M_S..=MAX_SPEED_M_S).contains(&target) {
            self.control = Control::default();
            return Err(Error::OutOfRange);
        }
        let sample = RotationalEncoder::binding("axle").read(context);
        let (Validity::Fresh, Some(angle)) = (sample.validity, sample.value) else {
            return self.clear(context);
        };
        let deadline = command
            .valid_until()
            .min(Duration::from_nanos(sample.valid_until_ns));
        if deadline <= Duration::from_nanos(context.now_ns()) {
            return self.clear(context);
        }

        let control = &mut self.control;
        if target == 0. || target * control.target < 0. {
            control.integral = 0.;
        }
        control.target = target;
        if let Some((time, previous)) = control.previous
            && sample.sampled_at_ns > time
        {
            let dt = (sample.sampled_at_ns - time) as f64 / 1e9;
            let mut delta = angle.0 - previous;
            // The qualified operating range moves less than half a turn per 10 ms sample.
            if delta > core::f64::consts::PI {
                delta -= core::f64::consts::TAU;
            }
            if delta < -core::f64::consts::PI {
                delta += core::f64::consts::TAU;
            }
            let error = target / RADIUS_M - delta / dt;
            control.integral = (control.integral + error * dt).clamp(-1.5, 1.5);
            control.torque = (0.12 * error + 0.6 * control.integral).clamp(-2., 2.);
        }
        control.previous = Some((sample.sampled_at_ns, angle.0));
        RotationalActuation::binding("axle").request_torque_until(
            context,
            Torque(control.torque),
            deadline,
        )
    }
}

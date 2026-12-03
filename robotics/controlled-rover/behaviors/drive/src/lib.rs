#![no_std]

use core::time::Duration;
use phoxal::{
    api::{AngularVelocity, Error, Velocity},
    port::{ContinuousCommandIn, CommandOut, StateIn, StateOut},
};
use reserve::ReserveState;
use wheel::WheelCommand;

// Actual authored wheel-center separation. Body twist is relative to the axle midpoint.
const HALF_TRACK_M: f64 = 0.23;
const TARGET_FRESHNESS: Duration = Duration::from_millis(60);

#[phoxal::payload]
#[derive(Clone, Copy)]
pub enum RoverCommand {
    Drive {
        linear: Velocity,
        angular: AngularVelocity,
    },
    Release,
}

#[phoxal::payload]
#[derive(Clone, Copy)]
pub struct RoverTarget {
    pub linear: Velocity,
    pub angular: AngularVelocity,
}

const IDLE: RoverTarget = RoverTarget {
    linear: Velocity(0.),
    angular: AngularVelocity(0.),
};

#[phoxal::ports]
pub struct Ports {
    pub drive: ContinuousCommandIn<RoverCommand>,
    pub target: StateOut<RoverTarget>,
    pub left: CommandOut<WheelCommand>,
    pub right: CommandOut<WheelCommand>,
    pub reserve: StateIn<ReserveState>,
}

pub struct RoverMotion {
    ports: Ports,
    in_reserve: bool,
}

#[phoxal::behavior(ports = Ports)]
impl RoverMotion {
    fn new(ports: Self::Ports) -> Self {
        Self {
            ports,
            in_reserve: false,
        }
    }

    #[phoxal::step(hz = 50)]
    fn update(&mut self) -> Result<(), Error> {
        match self.ports.reserve.latest()?.map(|sample| sample.value) {
            Some(ReserveState::Normal) => self.in_reserve = false,
            Some(ReserveState::Reserve) => self.in_reserve = true,
            Some(ReserveState::Unavailable) | None => {}
        }
        let Some(command) = self.ports.drive.latest()? else {
            return self.ports.target.publish_for(IDLE, TARGET_FRESHNESS);
        };
        let (target, [left, right]) = match command.value {
            RoverCommand::Drive { linear, angular }
                if (-0.6..=0.6).contains(&linear.0) && (-1.5..=1.5).contains(&angular.0) =>
            {
                let turn = HALF_TRACK_M * angular.0;
                let left = linear.0 - turn;
                let right = linear.0 + turn;
                let limit: f64 = if self.in_reserve { 0.2 } else { 0.8 };
                // Limit both wheels together to preserve curvature.
                let scale = limit / limit.max(left.abs()).max(right.abs());
                (
                    RoverTarget { linear, angular },
                    [
                        WheelCommand::Speed(Velocity(left * scale)),
                        WheelCommand::Speed(Velocity(right * scale)),
                    ],
                )
            }
            _ => (IDLE, [WheelCommand::Release; 2]),
        };
        self.ports.left.forward(command.clone().map(|_| left))?;
        self.ports.right.forward(command.map(|_| right))?;
        self.ports.target.publish_for(target, TARGET_FRESHNESS)
    }
}

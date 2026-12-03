#![no_std]

extern crate alloc;

use core::time::Duration;
use phoxal::{
    api::{AngularVelocity, Error},
    capabilities::rotation::SetVelocity,
    port::CommandOut,
    scenario::ScenarioContext,
};

#[phoxal::ports]
pub struct Ports {
    pub velocity: CommandOut<SetVelocity>,
}

const SECOND: u64 = 1_000_000_000;
const PHASES: [(u64, f64, &str); 7] = [
    (SECOND, 20., "10% speed"),
    (4 * SECOND, 60., "30% speed"),
    (5 * SECOND, 0., "First brake"),
    (8 * SECOND, 100., "50% speed"),
    (9 * SECOND, 0., "Second brake"),
    (14 * SECOND, 200., "100% speed"),
    (15 * SECOND, 0., "Final brake"),
];

#[phoxal::scenario(ports = Ports)]
async fn speed_and_brake(ctx: ScenarioContext) -> Result<(), Error> {
    let wheel = world::body(&["bench", "hub"], "wheel")?;
    for (end, target_rpm, name) in PHASES {
        let (now, truth) = ctx
            .wait_for(|boundary| {
                let now = boundary.now_ns();
                let truth = boundary.body(wheel)?;
                if now >= end {
                    return Ok(Some((now, truth.ok_or(Error::Unavailable)?)));
                }
                if now.is_multiple_of(10_000_000) {
                    world::ports(boundary).velocity.set_for(
                        SetVelocity {
                            velocity: AngularVelocity(target_rpm * (core::f64::consts::TAU / 60.)),
                        },
                        Duration::from_millis(30),
                    )?;
                }
                Ok(None)
            })
            .await?;
        // The bench mount points the axle along the Scenario's negative Y axis.
        let rpm = -truth.angular_velocity_rad_s[1] * 60. / core::f64::consts::TAU;
        ctx.check(
            name,
            (rpm - target_rpm).abs() < 3.,
            &alloc::format!(
                "Target {target_rpm:.0} RPM; measured {rpm:.2} RPM at {:.3} s.",
                now as f64 / SECOND as f64
            ),
        )?;
    }
    Ok(())
}

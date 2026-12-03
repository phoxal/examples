#![no_std]

use arm::{ArmCommand, ArmTarget};
use core::time::Duration;
use phoxal::{
    api::{AngularVelocity, Error},
    port::{CommandOut, StateIn},
    scenario::{ControllerAction, ControllerValue, ScenarioContext},
};

const REFRESH_NS: u64 = 20_000_000;
const FRESHNESS_NS: u64 = 100_000_000;

#[phoxal::ports]
pub struct Ports {
    pub motion: CommandOut<ArmCommand>,
    pub target: StateIn<ArmTarget>,
}

#[phoxal::scenario(ports = Ports)]
async fn jog_and_release(ctx: ScenarioContext) -> Result<(), Error> {
    let body = world::body(&["cell", "arm"], "shoulder")?;
    let initial = ctx.body(body).await?.rotation_xyzw;
    let started_at = ctx.at_boundary(|boundary| Ok(boundary.now_ns()))?;
    let freshness = Duration::from_nanos(FRESHNESS_NS);

    let mut next_jog_at = started_at;
    let mut jog_expires_at = started_at;
    let mut target_seen = false;
    let release_at = ctx
        .wait_for(|boundary| {
            for reply in boundary.responses() {
                reply.result.as_ref().map_err(|error| *error)?;
            }
            let now = boundary.now_ns();
            let mut ports = world::ports(boundary);
            if now >= started_at + 2_000_000_000 {
                ports.motion.set_for(ArmCommand::Release, freshness)?;
                return Ok(Some(now));
            }
            if now >= next_jog_at {
                ports.motion.set_for(
                    ArmCommand::Jog {
                        base: AngularVelocity(0.2),
                        shoulder: AngularVelocity(0.),
                        elbow: AngularVelocity(0.),
                        wrist_pitch: AngularVelocity(0.),
                        wrist_roll: AngularVelocity(0.),
                        tool_roll: AngularVelocity(0.),
                    },
                    freshness,
                )?;
                next_jog_at = now + REFRESH_NS;
                jog_expires_at = now + FRESHNESS_NS;
            }
            if now >= started_at + 1_000_000_000 && !target_seen {
                target_seen = ports
                    .target
                    .latest()?
                    .is_some_and(|state| (state.value.base.0 - 0.2).abs() < 1e-9);
            }
            Ok(None)
        })
        .await?;

    let mut release_staged = false;
    let mut stopped_seen = false;
    let truth = ctx
        .wait_for(|boundary| {
            for reply in boundary.responses() {
                reply.result.as_ref().map_err(|error| *error)?;
                if reply.requested_at_ns == release_at
                    && matches!(&reply.request.action, ControllerAction::PortCommand { source, .. } if source == "motion")
                    && reply.result == Ok(ControllerValue::PortStaged)
                {
                    release_staged = true;
                }
            }
            let now = boundary.now_ns();
            if !stopped_seen && now < jog_expires_at {
                stopped_seen = world::ports(boundary).target.latest()?.is_some_and(|state| {
                    state.published_at >= Duration::from_nanos(release_at)
                        && state.value.base.0.abs() < 1e-9
                });
            }
            let truth = boundary.body(body)?;
            Ok(if now >= started_at + 2_400_000_000 {
                truth
            } else {
                None
            })
        })
        .await?;
    ctx.check(
        "public State observes commanded target",
        target_seen,
        "The Controller published the requested base angular velocity.",
    )?;
    ctx.check(
        "Release clears target",
        release_staged && stopped_seen,
        "The target became zero before the previous Jog command's deadline.",
    )?;
    ctx.check(
        "powered arm actually rotated",
        truth
            .rotation_xyzw
            .iter()
            .zip(initial)
            .map(|(a, b)| a * b)
            .sum::<f64>()
            .abs()
            < libm::cos(0.15 / 2.),
        "Actual shoulder orientation changes by more than 0.15 rad",
    )
}

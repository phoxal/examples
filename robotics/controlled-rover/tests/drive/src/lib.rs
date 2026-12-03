#![no_std]

use core::time::Duration;
use phoxal::{
    api::{AngularVelocity, Error, Velocity},
    port::{CommandOut, StateIn},
    scenario::{ControllerAction, ControllerValue, ScenarioContext},
};
use rover::{RoverCommand, RoverTarget};

const REFRESH_NS: u64 = 20_000_000;
const FRESHNESS_NS: u64 = 100_000_000;

#[phoxal::ports]
pub struct Ports {
    pub drive: CommandOut<RoverCommand>,
    pub target: StateIn<RoverTarget>,
}

#[phoxal::scenario(ports = Ports)]
async fn drive(ctx: ScenarioContext) -> Result<(), Error> {
    let body = world::body(&["rover", "chassis"], "body")?;
    let initial = ctx.body(body).await?.position_m[0];
    let started_at = ctx.at_boundary(|boundary| Ok(boundary.now_ns()))?;
    let freshness = Duration::from_nanos(FRESHNESS_NS);

    let mut next_drive_at = started_at;
    let mut drive_expires_at = started_at;
    let mut drive_staged = false;
    let mut target_seen = false;
    let release_at = ctx
        .wait_for(|boundary| {
            for reply in boundary.responses() {
                reply.result.as_ref().map_err(|error| *error)?;
                if matches!(&reply.request.action, ControllerAction::PortCommand { source, .. } if source == "drive")
                    && reply.result == Ok(ControllerValue::PortStaged)
                {
                    drive_staged = true;
                }
            }
            let now = boundary.now_ns();
            let mut ports = world::ports(boundary);
            if now >= started_at + 1_500_000_000 {
                ports.drive.set_for(RoverCommand::Release, freshness)?;
                return Ok(Some(now));
            }
            if now >= next_drive_at {
                ports.drive.set_for(
                    RoverCommand::Drive {
                        linear: Velocity(0.3),
                        angular: AngularVelocity(0.),
                    },
                    freshness,
                )?;
                next_drive_at = now + REFRESH_NS;
                drive_expires_at = now + FRESHNESS_NS;
            }
            if now >= started_at + 1_000_000_000 && !target_seen {
                target_seen = ports.target.latest()?.is_some_and(|state| {
                    (state.value.linear.0 - 0.3).abs() < 1e-9 && state.value.angular.0.abs() < 1e-9
                });
            }
            Ok(None)
        })
        .await?;

    let mut release_staged = false;
    let mut stopped_seen = false;
    let finish_at = release_at + 200_000_000;
    let truth = ctx
        .wait_for(|boundary| {
            for reply in boundary.responses() {
                reply.result.as_ref().map_err(|error| *error)?;
                if reply.requested_at_ns == release_at
                    && matches!(&reply.request.action, ControllerAction::PortCommand { source, .. } if source == "drive")
                    && reply.result == Ok(ControllerValue::PortStaged)
                {
                    release_staged = true;
                }
            }
            let now = boundary.now_ns();
            if !stopped_seen && now < drive_expires_at {
                stopped_seen = world::ports(boundary).target.latest()?.is_some_and(|state| {
                    state.published_at >= Duration::from_nanos(release_at)
                        && state.value.linear.0.abs() < 1e-9
                        && state.value.angular.0.abs() < 1e-9
                });
            }
            let truth = boundary.body(body)?;
            Ok(if now >= finish_at { truth } else { None })
        })
        .await?;
    ctx.check(
        "public State observes the commanded target",
        drive_staged && target_seen,
        "The staged Rover command produced a fresh linear and angular target.",
    )?;
    ctx.check(
        "Release clears the target",
        release_staged && stopped_seen,
        "The target became zero before the previous Drive command's deadline.",
    )?;
    ctx.check(
        "powered robot moved forward",
        truth.position_m[0] - initial > 0.15,
        "Measured chassis displacement exceeds 0.15 m.",
    )
}

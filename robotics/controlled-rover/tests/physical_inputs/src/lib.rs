#![no_std]

use core::time::Duration;
use phoxal::{
    api::Error,
    port::StateIn,
    scenario::{ControllerAction, ScenarioContext},
};
use rover::RoverTarget;

#[phoxal::ports]
pub struct Ports {
    pub target: StateIn<RoverTarget>,
}

#[phoxal::scenario(ports = Ports)]
async fn physical_inputs(ctx: ScenarioContext) -> Result<(), Error> {
    let plunger = world::body(&["button"], "plunger")?;
    let housing = world::body(&["button"], "housing")?;
    let pad = world::body(&["button"], "contact_pad")?;
    let obstacle = world::body(&["obstacle", "geometry"], "body")?;
    let host = world::host(&["rover", "electronics", "computing"], "computer")?;
    ctx.at_boundary(|boundary| {
        boundary.initial_placement(
            world::object("obstacle")?,
            [0.001 * (boundary.seed() % 5) as f64, 0., 0.3],
            [0., 0., 0., 1.],
        )?;
        boundary.apply_force(plunger, [0., 0., 0.01], [0., 0., -5.], 200_000_000)
    })?;

    ctx.wait_until(Duration::from_millis(80)).await?;
    let (pressed, base, touching) = ctx
        .wait_for(|boundary| {
            Ok(boundary
                .body(plunger)?
                .zip(boundary.body(housing)?)
                .zip(boundary.touching(plunger, pad)?)
                .map(|((plunger, housing), touching)| (plunger, housing, touching)))
        })
        .await?;
    ctx.check(
        "physical plunger moved",
        pressed.position_m[2] - base.position_m[2] < 0.075 && touching,
        "The applied force brought the plunger into contact with the pad.",
    )?;
    ctx.wait_until(Duration::from_millis(100)).await?;
    ctx.at_boundary(|boundary| boundary.release_force(plunger))?;

    ctx.wait_until(Duration::from_millis(200)).await?;
    let healthy = ctx
        .wait_for(|boundary| {
            if boundary.now_ns() >= 400_000_000 {
                return Ok(Some(false));
            }
            let target = world::ports(boundary).target.latest()?;
            Ok(target.map(|_| true))
        })
        .await?;
    ctx.check(
        "Host available before fault",
        healthy,
        "The typed Controller State delivered a fresh Rover target.",
    )?;

    ctx.wait_until(Duration::from_millis(400)).await?;
    let retired_at = ctx.at_boundary(|boundary| {
        boundary.retire_host(host)?;
        Ok(boundary.now_ns())
    })?;
    ctx.next_step().await?;
    let fault_seen = ctx
        .wait_for(|boundary| {
            if boundary.responses().iter().any(|reply| {
                reply.requested_at_ns > retired_at
                    && matches!(&reply.request.action, ControllerAction::PortRead { source, .. } if source == "target")
                    && reply.result == Err(Error::Faulted)
            }) {
                return Ok(Some(matches!(
                    world::ports(boundary).target.latest(),
                    Err(Error::Faulted)
                )));
            }
            if boundary.now_ns() >= 550_000_000 {
                return Ok(Some(false));
            }
            let _ = world::ports(boundary).target.latest()?;
            Ok(None)
        })
        .await?;

    ctx.wait_until(Duration::from_millis(600)).await?;
    let (returned, base, drop, touching) = ctx
        .wait_for(|boundary| {
            Ok(boundary
                .body(plunger)?
                .zip(boundary.body(housing)?)
                .zip(boundary.body(obstacle)?)
                .zip(boundary.touching(plunger, pad)?)
                .map(|(((plunger, housing), obstacle), touching)| {
                    (plunger, housing, obstacle, touching)
                }))
        })
        .await?;
    ctx.check(
        "spring-return release",
        returned.position_m[2] - base.position_m[2] > 0.076 && !touching,
        "The passive spring returned the plunger and opened the contact.",
    )?;
    ctx.check(
        "initial obstacle makes actual contact",
        drop.contacts > 0 && drop.position_m[2] > 0.1,
        "The obstacle rests above the ground after actual collider contact.",
    )?;
    ctx.check(
        "virtual Host retirement is observable",
        fault_seen,
        "The captured target read and the typed State client both report Faulted.",
    )
}

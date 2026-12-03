#![no_std]

extern crate alloc;

use core::time::Duration;
use phoxal::{
    api::{Angle, Error},
    capabilities::rotation::EncoderState,
    port::{CommandOut, StateIn},
    scenario::ScenarioContext,
};

#[phoxal::ports]
pub struct Ports {
    pub target: CommandOut<Angle>,
    pub encoder: StateIn<EncoderState>,
}

#[phoxal::scenario(ports = Ports)]
async fn joint_position(ctx: ScenarioContext) -> Result<(), Error> {
    let wheel = world::body(&["bench", "motor"], "wheel")?;
    for (target, expected, settled_ms, label) in [
        (0.7, 0.7, 900, "The wheel settles at the positive target"),
        (
            -0.55,
            -0.55,
            2000,
            "The wheel settles at the negative target",
        ),
        (
            1.5,
            -0.55,
            2250,
            "An out-of-range target does not move the wheel",
        ),
    ] {
        ctx.at_boundary(|boundary| {
            world::ports(boundary)
                .target
                .set_for(Angle(target), Duration::from_millis(1200))
        })?;
        ctx.wait_until(Duration::from_millis(settled_ms)).await?;
        let measurement = ctx
            .wait_for(|boundary| {
                Ok(world::ports(boundary)
                    .encoder
                    .latest()?
                    .map(|sample| sample.value))
            })
            .await?;
        let angle = measurement.position.0;
        let speed = ctx.body(wheel).await?.angular_velocity_rad_s[1];
        ctx.check(
            label,
            (angle - expected).abs() <= 0.05 && speed.abs() <= 0.15,
            &alloc::format!("Encoder {angle:.3} rad, wheel speed {speed:.3} rad/s."),
        )?;
    }

    ctx.wait_until(Duration::from_millis(2300)).await?;
    ctx.at_boundary(|boundary| {
        world::ports(boundary)
            .target
            .set_for(Angle(0.15), Duration::from_millis(90))
    })?;
    ctx.wait_until(Duration::from_millis(2380)).await?;
    let moving = ctx.body(wheel).await?.angular_velocity_rad_s[1];
    ctx.wait_until(Duration::from_millis(2900)).await?;
    let position = ctx
        .wait_for(|boundary| {
            Ok(world::ports(boundary)
                .encoder
                .latest()?
                .map(|sample| sample.value.position.0))
        })
        .await?;
    let coasting = ctx.body(wheel).await?.angular_velocity_rad_s[1];
    ctx.check(
        "After expiry the wheel coasts past the requested angle",
        moving > 1.0 && coasting > 1.0 && position > 0.3,
        &alloc::format!(
            "Wheel speed before expiry {moving:.3} rad/s, afterward {coasting:.3} rad/s at {position:.3} rad."
        ),
    )?;
    Ok(())
}

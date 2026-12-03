#![no_std]

extern crate alloc;

use core::time::Duration;
use phoxal::{
    api::{AngularVelocity, Error, Velocity},
    capabilities::rotation::EncoderState,
    port::{CommandOut, StateIn},
    scenario::{Body, BodyTruth, ScenarioContext},
};
use phoxal_differential_api::{Drive, Odometry};

#[phoxal::ports]
pub struct Ports {
    pub drive: CommandOut<Drive>,
    pub odometry: StateIn<Odometry>,
    pub left_encoder: StateIn<EncoderState>,
}

#[phoxal::scenario(ports = Ports)]
async fn drive(ctx: ScenarioContext) -> Result<(), Error> {
    let chassis = world::body(&["rover", "frame"], "chassis")?;
    let left_wheel = world::body(&["rover", "left"], "wheel")?;
    let right_wheel = world::body(&["rover", "right"], "wheel")?;
    let barrier = world::body(&["barrier", "geometry"], "wall")?;
    ctx.wait_until(Duration::from_millis(160)).await?;
    let start = ctx.body(chassis).await?;
    let wall = ctx.body(barrier).await?.position_m[0] - 0.04;
    command(&ctx, 0.36, 0., 900)?;
    let straight_until = ctx.now()? + Duration::from_millis(740);
    let mut touched_barrier = false;
    ctx.wait_for(|boundary| {
        for body in [chassis, left_wheel, right_wheel] {
            touched_barrier |= boundary.touching(body, barrier)? == Some(true);
        }
        Ok((Duration::from_nanos(boundary.now_ns()) >= straight_until).then_some(()))
    })
    .await?;
    let (straight, odometry) = position(&ctx, chassis).await?;
    let x = straight.position_m[0] - start.position_m[0];
    let y = straight.position_m[1] - start.position_m[1];
    let approach = straight.position_m[0] + 0.30;
    ctx.check(
        "Public drive command moves the rover straight",
        (0.20..0.31).contains(&x) && y.abs() < 0.04 && yaw(straight).abs() < 0.12,
        &alloc::format!(
            "Chassis moved {x:.3} m forward and {:.3} m sideways.",
            y.abs()
        ),
    )?;
    ctx.check(
        "The rover approaches the barrier with clearance",
        wall - approach > 0.20 && !touched_barrier,
        &alloc::format!("Front clearance {:.3} m.", wall - approach),
    )?;
    ctx.check(
        "Wheel odometry agrees with forward motion",
        (odometry.x.0 - x).abs() < 0.045
            && (odometry.y.0 - y).abs() < 0.04
            && (odometry.forward.0 - 0.36).abs() < 0.06,
        &alloc::format!(
            "Estimated distance {:.3} m and speed {:.3} m/s.",
            odometry.x.0,
            odometry.forward.0
        ),
    )?;
    let encoder = ctx
        .wait_for(|boundary| {
            let encoder = world::ports(boundary).left_encoder.latest()?;
            Ok(encoder.filter(|sample| {
                Duration::from_nanos(boundary.now_ns())
                    .checked_sub(sample.published_at)
                    .is_some_and(|age| age < Duration::from_millis(28))
            }))
        })
        .await?;
    ctx.check(
        "The same Encoder also reaches the public diagnostic port",
        encoder.value.velocity.0 > 4.,
        &alloc::format!(
            "Left wheel {:.3} rad/s with its original capture timestamp.",
            encoder.value.velocity.0
        ),
    )?;

    command(&ctx, 0., 1.1, 1200)?;
    let turn_until = ctx.now()? + Duration::from_secs(1);
    ctx.wait_for(|boundary| {
        let reached_heading = boundary
            .body(chassis)?
            .is_some_and(|truth| yaw(truth) >= 0.60);
        let timed_out = Duration::from_nanos(boundary.now_ns()) >= turn_until;
        Ok((reached_heading || timed_out).then_some(()))
    })
    .await?;
    let (turned, odometry) = position(&ctx, chassis).await?;
    let turned_yaw = yaw(turned);
    ctx.check(
        "Opposing wheel commands turn the rover in place",
        (0.55..0.93).contains(&turned_yaw)
            && (turned.position_m[0] - straight.position_m[0]).abs() < 0.065,
        &alloc::format!("Chassis yaw {turned_yaw:.3} rad."),
    )?;
    ctx.check(
        "Wheel odometry agrees with the turn",
        (odometry.heading.0 - turned_yaw).abs() < 0.14,
        &alloc::format!("Estimated yaw {:.3} rad.", odometry.heading.0),
    )?;
    command(&ctx, 0., 0., 320)?;
    ctx.wait(Duration::from_millis(220)).await?;
    let (stopped, odometry) = position(&ctx, chassis).await?;
    ctx.check(
        "A public zero command brings the rover to rest",
        stopped.linear_velocity_m_s[0].abs() < 0.03
            && stopped.linear_velocity_m_s[1].abs() < 0.03
            && stopped.angular_velocity_rad_s[2].abs() < 0.1
            && odometry.forward.0.abs() < 0.04
            && odometry.yaw.0.abs() < 0.1,
        &alloc::format!(
            "Chassis yaw rate {:.3} rad/s and estimated yaw rate {:.3} rad/s.",
            stopped.angular_velocity_rad_s[2].abs(),
            odometry.yaw.0.abs()
        ),
    )
}

fn command(ctx: &ScenarioContext, forward: f64, yaw: f64, valid_ms: u64) -> Result<(), Error> {
    ctx.at_boundary(|boundary| {
        world::ports(boundary).drive.set_for(
            Drive {
                forward: Velocity(forward),
                yaw: AngularVelocity(yaw),
            },
            Duration::from_millis(valid_ms),
        )
    })
}

async fn position(ctx: &ScenarioContext, chassis: Body) -> Result<(BodyTruth, Odometry), Error> {
    ctx.wait_for(|boundary| {
        let truth = boundary.body(chassis)?;
        let estimate = world::ports(boundary).odometry.latest()?.filter(|sample| {
            boundary
                .now_ns()
                .checked_sub(sample.value.sampled_at_ns)
                .is_some_and(|age| age < 35_000_000)
        });
        Ok(truth
            .zip(estimate)
            .map(|(truth, estimate)| (truth, estimate.value)))
    })
    .await
}

fn yaw(body: BodyTruth) -> f64 {
    let [x, y, z, w] = body.rotation_xyzw;
    libm::atan2(2. * (w * z + x * y), 1. - 2. * (y * y + z * z))
}

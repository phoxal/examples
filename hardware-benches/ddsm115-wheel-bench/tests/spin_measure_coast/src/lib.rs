#![no_std]

extern crate alloc;

use core::time::Duration;
use phoxal::{api::Error, capabilities::rotation::EncoderClient, scenario::ScenarioContext};

#[phoxal::ports]
pub struct Ports {
    pub encoder: EncoderClient,
}

#[phoxal::scenario(ports = Ports)]
async fn spin_measure_coast(ctx: ScenarioContext) -> Result<(), Error> {
    let stator = world::body(&["bench", "hub"], "stator")?;
    let wheel = world::body(&["bench", "hub"], "wheel")?;
    let mut mounted = None;
    let mut previous_sample = None;
    let mut measured = false;
    let mut wraps = 0;
    let (mounted, coast_start_speed) = ctx
        .wait_for(|boundary| {
            let (Some(stator), Some(wheel)) = (boundary.body(stator)?, boundary.body(wheel)?)
            else {
                return Ok(None);
            };
            let initial_pose = *mounted.get_or_insert(stator);
            let speed = wheel.angular_velocity_rad_s[1].abs();
            let now = boundary.now_ns();
            if now >= 1_150_000_000 {
                return Ok(Some((initial_pose, speed)));
            }
            if now < 350_000_000 || wraps >= 2 {
                return Ok(None);
            }
            let Some(sample) = world::ports(boundary).encoder.state.latest()? else {
                return Ok(None);
            };
            if previous_sample.is_some_and(|(_, sampled_at)| {
                sample.published_at < sampled_at + Duration::from_millis(20)
            }) {
                return Ok(None);
            }
            let angle = sample.value.position.0;
            let Some((previous, _)) = previous_sample.replace((angle, sample.published_at)) else {
                return Ok(None);
            };
            let turn = core::f64::consts::TAU;
            let delta = (angle - previous).abs() % turn;
            let travel = delta.min(turn - delta);
            if delta > core::f64::consts::PI {
                wraps += 1;
            }
            let quantized = [previous, angle].iter().all(|angle| {
                let fraction = ((angle / (turn / 4096.)) % 1.).abs();
                fraction < 1e-6 || fraction > 1. - 1e-6
            });
            if !measured {
                boundary.check(
                    "Actuation spins the wheel",
                    (18. ..=21.).contains(&speed),
                    &alloc::format!("Measured wheel speed: {speed:.2} rad/s"),
                )?;
                boundary.check(
                    "Encoder reports a single turn in 4096 counts",
                    [previous, angle]
                        .iter()
                        .all(|angle| (0. ..turn).contains(angle))
                        && quantized
                        && (0.25..=0.75).contains(&travel),
                    &alloc::format!(
                        "Encoder moved {travel:.4} rad from {previous:.4} to {angle:.4} rad"
                    ),
                )?;
                measured = true;
            }
            Ok(None)
        })
        .await?;
    let (stator, speed) = ctx
        .wait_for(|boundary| {
            let (Some(stator), Some(wheel)) = (boundary.body(stator)?, boundary.body(wheel)?)
            else {
                return Ok(None);
            };
            Ok((boundary.now_ns() >= 1_600_000_000)
                .then_some((stator, wheel.angular_velocity_rad_s[1].abs())))
        })
        .await?;
    ctx.check(
        "Encoder wraps across successive wheel revolutions",
        wraps >= 2,
        &alloc::format!("Observed {} single-turn boundaries", wraps),
    )?;
    ctx.check(
        "The simulated wheel coasts after the speed command expires",
        coast_start_speed > 15. && (speed - coast_start_speed).abs() < 0.3,
        &alloc::format!("Wheel speed during coast: {coast_start_speed:.2} → {speed:.2} rad/s"),
    )?;
    let displacement = stator
        .position_m
        .iter()
        .zip(mounted.position_m)
        .map(|(a, b)| (a - b) * (a - b))
        .sum::<f64>();
    let alignment = stator
        .rotation_xyzw
        .iter()
        .zip(mounted.rotation_xyzw)
        .map(|(a, b)| a * b)
        .sum::<f64>()
        .abs();
    ctx.check(
        "Fixed mounting joint holds the stator",
        displacement < 1e-8 && alignment > 0.99999,
        "Position and orientation stay fixed under drive and coast",
    )?;
    Ok(())
}

#![no_std]

extern crate alloc;

use core::time::Duration;
use phoxal::{api::Error, capabilities::rotation::EncoderClient, scenario::ScenarioContext};

#[phoxal::ports]
pub struct Ports {
    pub encoder: EncoderClient,
}

#[phoxal::scenario(ports = Ports)]
async fn wheel_rotation(ctx: ScenarioContext) -> Result<(), Error> {
    let wheel = world::body(&["bench", "drive"], "wheel")?;
    let mut original = None;
    let (start, truth, reading) = ctx
        .wait_for(|boundary| {
            let Some(truth) = boundary.body(wheel)? else {
                return Ok(None);
            };
            let start = *original.get_or_insert(truth.rotation_xyzw);
            if boundary.now_ns() < 250_000_000 {
                return Ok(None);
            }
            Ok(world::ports(boundary)
                .encoder
                .state
                .latest()?
                .map(|reading| (start, truth, reading)))
        })
        .await?;

    let cosine = start
        .iter()
        .zip(truth.rotation_xyzw)
        .map(|(a, b)| a * b)
        .sum::<f64>()
        .abs();
    ctx.check(
        "Wheel rotated against the fixed chassis",
        cosine < 0.995,
        "Independent rigid body orientation",
    )?;
    ctx.check(
        "Encoder reports a fresh axle angle",
        reading.value.position.0.abs() > 0.15 && reading.published_at >= Duration::from_millis(240),
        &alloc::format!(
            "The Encoder measured {:.3} rad at {} ms.",
            reading.value.position.0,
            reading.published_at.as_millis()
        ),
    )
}

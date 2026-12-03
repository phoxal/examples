#![no_std]

extern crate alloc;

use phoxal::{api::Error, scenario::ScenarioContext};

#[phoxal::scenario]
async fn settle(ctx: ScenarioContext) -> Result<(), Error> {
    let cube = world::body(&["cube", "geometry"], "body")?;
    let truth = ctx
        .wait_for(|boundary| {
            let observation = boundary.body(cube)?;
            Ok(observation.filter(|_| boundary.now_ns() >= 600_000_000))
        })
        .await?;
    let height_error = truth.position_m[2] - 0.05;
    ctx.check_with_bodies(
        "cube rests on Ground",
        height_error.abs() < 0.002,
        &alloc::format!(
            "Height {:.1} mm. Error {:.1} mm. Tolerance 2 mm.",
            truth.position_m[2] * 1000.,
            height_error * 1000.,
        ),
        &[cube],
    )?;
    ctx.check_with_bodies(
        "cube contacts Ground",
        truth.contacts > 0,
        "Actual collider contact, not a synthetic sensor reading",
        &[cube],
    )?;
    ctx.check_with_bodies(
        "cube vertical speed settled",
        truth.linear_velocity_m_s[2].abs() < 0.02,
        "Actual physical speed, tolerance 0.02 m/s",
        &[cube],
    )
}

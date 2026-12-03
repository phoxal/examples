#![no_std]

extern crate alloc;

use phoxal::{api::Error, scenario::ScenarioContext};

#[phoxal::scenario]
async fn drive_flywheel(ctx: ScenarioContext) -> Result<(), Error> {
    let motor = &["mechanism", "motor"];
    let housing = world::body(motor, "housing")?;
    let shaft = world::body(motor, "shaft")?;
    let flywheel = world::body(&["mechanism", "flywheel"], "flywheel")?;
    let mut mounted = None;
    let (mounted, housing, shaft, flywheel) = ctx
        .wait_for(|boundary| {
            let (Some(housing), Some(shaft), Some(flywheel)) = (
                boundary.body(housing)?,
                boundary.body(shaft)?,
                boundary.body(flywheel)?,
            ) else {
                return Ok(None);
            };
            let first_pose = *mounted.get_or_insert(housing);
            Ok(
                (boundary.now_ns() >= 350_000_000)
                    .then_some((first_pose, housing, shaft, flywheel)),
            )
        })
        .await?;

    let shaft_speed = shaft.angular_velocity_rad_s[1];
    let flywheel_speed = flywheel.angular_velocity_rad_s[1];
    ctx.check(
        "Powered shaft turns within the nominal 200 RPM limit",
        (10. ..=21.).contains(&shaft_speed.abs()),
        &alloc::format!("Measured shaft speed: {:.2} rad/s", shaft_speed.abs()),
    )?;
    ctx.check(
        "The flywheel follows the driven shaft",
        (shaft_speed - flywheel_speed).abs() < 0.1,
        &alloc::format!("Measured flywheel speed: {:.2} rad/s", flywheel_speed.abs()),
    )?;
    let displacement = housing
        .position_m
        .iter()
        .zip(mounted.position_m)
        .map(|(a, b)| (a - b) * (a - b))
        .sum::<f64>();
    let alignment = housing
        .rotation_xyzw
        .iter()
        .zip(mounted.rotation_xyzw)
        .map(|(a, b)| a * b)
        .sum::<f64>()
        .abs();
    ctx.check(
        "Fixed mounting joint holds the gearbox",
        displacement < 1e-8 && alignment > 0.99999,
        "Gearbox position and orientation stay fixed under load",
    )?;
    Ok(())
}

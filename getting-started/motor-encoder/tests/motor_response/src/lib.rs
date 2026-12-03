#![no_std]

extern crate alloc;

use core::time::Duration;
use phoxal::{
    api::Error,
    port::{CommandOut, StateIn},
    scenario::ScenarioContext,
};
use phoxal_motor_encoder_api::{PowerStatus, SetPowerLimit};

#[phoxal::ports]
pub struct Ports {
    pub set_limit: CommandOut<SetPowerLimit>,
    pub status: StateIn<PowerStatus>,
}

#[phoxal::scenario(ports = Ports)]
async fn motor_response(ctx: ScenarioContext) -> Result<(), Error> {
    let wheel = world::body(&["bench", "motor"], "wheel")?;
    for (time_ms, label, limits) in [
        (100, "Motor reaches forward velocity", 5.5..=6.1),
        (148, "Wheel coasts after its command expires", 4.5..=6.1),
        (244, "A zero velocity command brakes the wheel", -0.1..=0.1),
        (394, "Motor reaches reverse velocity", -4.1..=-3.5),
    ] {
        ctx.wait_until(Duration::from_millis(time_ms)).await?;
        let speed = ctx.body(wheel).await?.angular_velocity_rad_s[1];
        ctx.check(
            label,
            limits.contains(&speed),
            &alloc::format!("Wheel speed {speed:.3} rad/s."),
        )?;
    }
    let initial = ctx
        .wait_for(|boundary| {
            Ok(world::ports(boundary)
                .status
                .latest()?
                .map(|sample| sample.value))
        })
        .await?;
    ctx.at_boundary(|boundary| {
        world::ports(boundary)
            .set_limit
            .send(SetPowerLimit { watts: 0.05 })
    })?;
    let changed = ctx
        .wait_for(|boundary| {
            Ok(world::ports(boundary)
                .status
                .latest()?
                .filter(|sample| {
                    sample.value.limit_w == 0.05
                        && Duration::from_nanos(boundary.now_ns())
                            .checked_sub(sample.published_at)
                            .is_some_and(|age| age < Duration::from_millis(12))
                })
                .map(|sample| sample.value))
        })
        .await?;
    ctx.check(
        "Custom power diagnostics use the commanded limit",
        initial.limit_w == 4.
            && !initial.over_limit
            && changed.over_limit
            && changed.consumption_w > changed.limit_w,
        &alloc::format!(
            "The measured load is {:.3} W against the new {:.2} W limit.",
            changed.consumption_w,
            changed.limit_w
        ),
    )?;
    ctx.wait_until(Duration::from_millis(440)).await?;
    Ok(())
}

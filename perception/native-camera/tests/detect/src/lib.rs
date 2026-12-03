#![no_std]

extern crate alloc;

use core::time::Duration;
use obstacle::ObstacleState;
use phoxal::{
    api::Error, capabilities::battery::BatteryClient, physical::BatteryState, port::StateIn,
    scenario::ScenarioContext,
};
use reserve::ReserveState;

const DETECTION_TIME: Duration = Duration::from_millis(64);

#[phoxal::ports]
pub struct Ports {
    pub battery: BatteryClient,
    pub reserve: StateIn<ReserveState>,
    pub obstacle: StateIn<ObstacleState>,
}

#[phoxal::scenario(ports = Ports)]
async fn detect(ctx: ScenarioContext) -> Result<(), Error> {
    let housing = world::body(&["bench", "camera"], "housing")?;
    let indicator = world::light(&["bench", "camera"], "detected")?;
    let first = battery(&ctx).await?;
    ctx.wait_until(DETECTION_TIME).await?;
    let light = ctx
        .wait_for(|boundary| {
            boundary.light_at(indicator, housing, [0.04, 0., 0.055], [0., 0., -1.])
        })
        .await?;
    ctx.check(
        "The detector recognizes the red target at the measured depth",
        light.on && light.direct_lux > 0.,
        &alloc::format!("Detection indicator measured {:.2} lx.", light.direct_lux),
    )?;
    let last = battery(&ctx).await?;
    ctx.check(
        "The Battery State reports the energy used by the camera bench",
        first.capacity_j == last.capacity_j
            && last.remaining_j < first.remaining_j
            && last.consumption_w > 0.
            && !last.charging,
        &alloc::format!(
            "Remaining energy fell from {:.4} J to {:.4} J.",
            first.remaining_j,
            last.remaining_j
        ),
    )?;

    let reserve = ctx
        .wait_for(|boundary| {
            let sample = world::ports(boundary).reserve.latest()?;
            Ok(sample
                .filter(|sample| sample.published_at >= DETECTION_TIME)
                .map(|sample| sample.value))
        })
        .await?;
    ctx.check(
        "The Battery Reserve Behavior reports Normal while the supply is above reserve",
        matches!(reserve, ReserveState::Normal) && last.charge_fraction > 0.3,
        &alloc::format!(
            "Reserve state was {reserve:?}. Battery charge was {:.1}%.",
            last.charge_fraction * 100.
        ),
    )?;
    let obstacle = ctx
        .wait_for(|boundary| {
            let sample = world::ports(boundary).obstacle.latest()?;
            Ok(sample
                .filter(|sample| sample.published_at >= DETECTION_TIME)
                .map(|sample| sample.value))
        })
        .await?;
    ctx.check(
        "The Depth Obstacle Behavior sees the panel within two metres",
        matches!(obstacle, ObstacleState::Near { nearest } if (1.9..2.).contains(&nearest.0)),
        &alloc::format!("Obstacle state was {obstacle:?}."),
    )
}

async fn battery(ctx: &ScenarioContext) -> Result<BatteryState, Error> {
    ctx.wait_for(|boundary| {
        let sample = world::ports(boundary).battery.state.latest()?;
        Ok(sample
            .filter(|sample| {
                Duration::from_nanos(boundary.now_ns())
                    .checked_sub(sample.published_at)
                    .is_some_and(|age| age < Duration::from_millis(12))
            })
            .map(|sample| sample.value))
    })
    .await
}

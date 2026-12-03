#![no_std]

extern crate alloc;

use alloc::format;
use core::time::Duration;

use phoxal::{
    api::Error,
    scenario::{Frame, ScenarioContext, SpawnTemplate},
};

#[derive(phoxal::Resources)]
struct Resources {
    parcel: SpawnTemplate,
    parcel_drop: Frame,
    parcel_copy: Frame,
    parcel_inspection: Frame,
}

#[phoxal::scenario]
async fn runtime_occurrences(ctx: ScenarioContext, resources: Resources) -> Result<(), Error> {
    ctx.check(
        "parcel is absent from initial placements",
        world::object("parcel").is_err() && world::object("cube").is_ok(),
        "The Scene starts with its cube. The Scenario admits a separate Parcel template.",
    )?;
    let drop_pose = resources.parcel_drop.pose();
    let copy_pose = resources.parcel_copy.pose();
    let inspection_pose = resources.parcel_inspection.pose();
    let parcel = ctx.spawn(&resources.parcel, drop_pose).await?;
    ctx.expect_within(
        "spawned body follows gravity",
        Duration::from_secs(2),
        |world| {
            world.position(&parcel).is_some_and(|[x, y, z]| {
                (x - drop_pose.position_m[0]).abs() < 0.01
                    && (y - drop_pose.position_m[1]).abs() < 0.01
                    && (z - 0.05).abs() < 0.002
            })
        },
    )
    .await?;

    ctx.wait_until(Duration::from_secs(2)).await?;
    let copy = ctx.clone_occurrence(&parcel, copy_pose).await?;
    ctx.check(
        "clone has fresh identity",
        parcel != copy,
        "Each runtime occurrence has its own handle.",
    )?;

    ctx.wait_until(Duration::from_secs(4)).await?;
    ctx.set_pose(&parcel, inspection_pose).await?;
    ctx.wait_until(Duration::from_secs(6)).await?;
    let (a, b) = ctx
        .world(|world| world.position(&parcel).zip(world.position(&copy)))?
        .ok_or(Error::Unavailable)?;
    ctx.check(
        "clone retains independent state",
        a[..2]
            .iter()
            .zip(inspection_pose.position_m)
            .all(|(observed, expected)| (observed - expected).abs() < 0.01)
            && b[..2]
                .iter()
                .zip(copy_pose.position_m)
                .all(|(observed, expected)| (observed - expected).abs() < 0.01),
        &format!(
            "The parcels settled at ({:.3}, {:.3}) m and ({:.3}, {:.3}) m.",
            a[0], a[1], b[0], b[1],
        ),
    )?;

    ctx.remove(&parcel).await?;
    let stale = ctx.set_pose(&parcel, inspection_pose).await;
    ctx.check(
        "removed handle expires",
        stale == Err(Error::Unavailable) && ctx.world(|world| world.pose(&parcel).is_none())?,
        "Removal deletes only the addressed runtime occurrence.",
    )?;
    ctx.check(
        "clone survives removal",
        ctx.world(|world| world.pose(&copy).is_some())?,
        "The other occurrence remains live.",
    )?;

    ctx.wait_until(Duration::from_secs(8)).await?;
    ctx.remove(&copy).await?;
    ctx.wait_until(Duration::from_secs(10)).await?;
    ctx.check(
        "clone can be removed",
        ctx.world(|world| world.pose(&copy).is_none())?,
        "Both copies were retired from this Run.",
    )
}

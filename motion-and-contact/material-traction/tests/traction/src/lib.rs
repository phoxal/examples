#![no_std]

use phoxal::{api::Error, scenario::ScenarioContext};

#[phoxal::scenario]
async fn traction(ctx: ScenarioContext) -> Result<(), Error> {
    let lane = |name| {
        Ok((
            if name == "dry" {
                world::body(&[name, "sled", "geometry"], "body")?
            } else {
                world::body(&[name, "geometry"], "body")?
            },
            world::body(&["track", "geometry"], name)?,
        ))
    };
    let lanes = [lane("dry")?, lane("wet")?, lane("icy")?];
    let mut initial = [None; 3];
    let ([dry, wet, icy], on_lane) = ctx
        .wait_for(|boundary| {
            let mut displacement = [0.; 3];
            let mut on_lane = [false; 3];
            for (i, (sled, track)) in lanes.into_iter().enumerate() {
                let Some(truth) = boundary.body(sled)? else {
                    return Ok(None);
                };
                let start = *initial[i].get_or_insert(truth.position_m[0]);
                displacement[i] = truth.position_m[0] - start;
                on_lane[i] = boundary.touching(sled, track)?.unwrap_or(false);
            }
            Ok((boundary.now_ns() >= 800_000_000).then_some((displacement, on_lane)))
        })
        .await?;
    ctx.check(
        "All three sleds contact their own lane",
        on_lane.into_iter().all(|touching| touching),
        "Each check observes the colliders of that sled and its matching asphalt Solid.",
    )?;
    ctx.check(
        "Dry asphalt holds the sled",
        dry.abs() < 0.02,
        "Dry lane downhill displacement stays within 0.02 m.",
    )?;
    ctx.check(
        "Wet asphalt lets the sled slide",
        wet > dry + 0.04,
        "Wet lane travels at least 0.04 m farther downhill than dry.",
    )?;
    ctx.check(
        "Icy asphalt produces the longest slide",
        icy > wet + 0.25,
        "Icy lane travels at least 0.25 m farther downhill than wet.",
    )
}

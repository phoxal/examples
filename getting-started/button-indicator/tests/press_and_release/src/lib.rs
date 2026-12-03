#![no_std]

extern crate alloc;

use phoxal::{api::Error, scenario::ScenarioContext};

#[phoxal::scenario]
async fn press_and_release(ctx: ScenarioContext) -> Result<(), Error> {
    let scope = &["panel", "controls"];
    let indicator = world::light(scope, "indicator")?;
    let housing = world::body(scope, "housing")?;
    let plunger = world::body(scope, "plunger")?;

    let observe = |boundary: &mut phoxal::scenario::Context| {
        let position = boundary
            .body(plunger)?
            .zip(boundary.body(housing)?)
            .map(|(plunger, housing)| plunger.position_m[2] - housing.position_m[2]);
        let light = boundary.light_at(indicator, housing, [0.035, 0., 0.095], [0., 0., -1.])?;
        Ok(position
            .zip(light)
            .map(|(height, light)| (height, light.direct_lux)))
    };

    let initially_dark = ctx
        .wait_for(|boundary| Ok(observe(boundary)?.map(|(_, lux)| lux == 0.)))
        .await?;
    ctx.check(
        "Indicator starts off",
        initially_dark,
        "The released button emits no light.",
    )?;

    let pressed_at = ctx.at_boundary(|boundary| {
        boundary.apply_force(plunger, [0., 0., 0.01], [0., 0., -5.], 200_000_000)?;
        Ok(boundary.now_ns())
    })?;
    let mut highest_plunger = f64::NEG_INFINITY;
    let mut lowest_light = f64::INFINITY;
    ctx.wait_for(|boundary| {
        let observed = observe(boundary)?;
        let elapsed = boundary.now_ns() - pressed_at;
        if elapsed < 80_000_000 {
            return Ok(None);
        }
        let (height, lux) = observed.ok_or(Error::Unavailable)?;
        highest_plunger = highest_plunger.max(height);
        lowest_light = lowest_light.min(lux);
        // Cover the complete callback cycle with a direct probe at every physics step.
        Ok((elapsed >= 100_000_000).then_some(()))
    })
    .await?;
    ctx.check(
        "Physical press lights the indicator",
        highest_plunger < 0.075 && lowest_light > 0.,
        &alloc::format!(
            "Highest plunger position {:.1} mm above the housing. Lowest direct light {lowest_light:.2} lx.",
            highest_plunger * 1000.
        ),
    )?;

    let released_at = ctx.at_boundary(|boundary| {
        boundary.release_force(plunger)?;
        Ok(boundary.now_ns())
    })?;
    let (height, lux) = ctx
        .wait_for(|boundary| {
            let observed = observe(boundary)?;
            let now = boundary.now_ns();
            if now - released_at < 120_000_000 {
                return Ok(None);
            }
            Ok(observed)
        })
        .await?;
    ctx.check(
        "Physical release turns the indicator off",
        height > 0.076 && lux == 0.,
        &alloc::format!(
            "Plunger height {:.1} mm above the housing. Direct light {lux:.2} lx.",
            height * 1000.
        ),
    )
}

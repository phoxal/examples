#![no_std]

extern crate alloc;

use core::time::Duration;
use phoxal::{api::Error, scenario::ScenarioContext};

#[phoxal::scenario]
async fn blink(ctx: ScenarioContext) -> Result<(), Error> {
    let indicator = world::light(&["board", "indicator"], "indicator")?;
    let breadboard = world::body(&["board", "breadboard"], "board")?;

    for (sample_ms, on, name) in [
        (200, true, "LED lights the breadboard"),
        (1050, false, "LED goes dark"),
        (2050, true, "LED lights the breadboard again"),
    ] {
        ctx.wait_until(Duration::from_millis(sample_ms)).await?;
        let light = ctx
            .wait_for(|boundary| {
                boundary.light_at(indicator, breadboard, [0.022, -0.0127, 0.], [0., 0., 1.])
            })
            .await?;
        let expected_lux = if on {
            light.direct_lux > 0. && !light.occluded
        } else {
            light.direct_lux == 0.
        };
        ctx.check(
            name,
            light.on == on && expected_lux,
            &alloc::format!("Measured direct light {:.1} lx", light.direct_lux),
        )?;
    }
    Ok(())
}

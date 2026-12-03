#![no_std]

extern crate alloc;

use core::time::Duration;
use phoxal::{api::Error, scenario::ScenarioContext};

#[phoxal::scenario]
async fn blink(ctx: ScenarioContext) -> Result<(), Error> {
    let led = world::light(&["board", "indicator"], "indicator")?;
    let board = world::body(&["board", "breadboard"], "board")?;
    for (sample_ms, expected_on, name) in [
        (
            200,
            true,
            "Blue LED lights the breadboard in the first second",
        ),
        (
            1050,
            false,
            "Breadboard receives no LED light in the second second",
        ),
        (
            2050,
            true,
            "Blue LED relights the breadboard in the third second",
        ),
    ] {
        ctx.wait_until(Duration::from_millis(sample_ms)).await?;
        let (near, side) = ctx
            .wait_for(|boundary| {
                let near = boundary.light_at(led, board, [0.022, -0.0127, 0.], [0., 0., 1.])?;
                let side = boundary.light_at(led, board, [0.022, -0.008, 0.], [0., 0., 1.])?;
                Ok(near.zip(side))
            })
            .await?;
        let correct_illuminance = if expected_on {
            (430. ..540.).contains(&near.direct_lux)
                && (85. ..130.).contains(&side.direct_lux)
                && !near.occluded
                && !side.occluded
        } else {
            near.direct_lux == 0.0 && side.direct_lux == 0.0
        };
        ctx.check(
            name,
            near.on == expected_on && side.on == expected_on && correct_illuminance,
            &alloc::format!(
                "Direct LED illuminance on the breadboard: {:.1} lx near the die, {:.1} lx farther to the side",
                near.direct_lux, side.direct_lux
            ),
        )?;
    }
    Ok(())
}

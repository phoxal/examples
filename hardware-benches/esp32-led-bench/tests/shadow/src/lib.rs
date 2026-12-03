#![no_std]

extern crate alloc;

use core::time::Duration;
use phoxal::{api::Error, scenario::ScenarioContext};

#[phoxal::scenario]
async fn cast_shadow(ctx: ScenarioContext) -> Result<(), Error> {
    let led = world::light(&["board", "indicator"], "indicator")?;
    let board = world::body(&["board", "breadboard"], "board")?;
    ctx.wait_until(Duration::from_millis(2100)).await?;
    let (blocked, clear) = ctx
        .wait_for(|boundary| {
            let blocked = boundary.light_at(led, board, [-0.035, -0.0095, 0.], [0., 0., 1.])?;
            let clear = boundary.light_at(led, board, [-0.035, -0.0159, 0.], [0., 0., 1.])?;
            Ok(blocked.zip(clear))
        })
        .await?;
    ctx.check(
        "ESP32 casts a shadow on the breadboard",
        blocked.on && blocked.occluded && blocked.direct_lux == 0.0,
        "Expected zero direct lux behind the ESP32 PCB",
    )?;
    ctx.check(
        "Breadboard beside the ESP32 remains lit",
        clear.on && !clear.occluded && (8. ..12.).contains(&clear.direct_lux),
        &alloc::format!(
            "Direct LED illuminance along the edge: {:.1} lx",
            clear.direct_lux
        ),
    )
}

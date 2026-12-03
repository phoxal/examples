#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use phoxal::{
    api::Error,
    capabilities::light::{LightClient, SetLight},
    port::{EventIn, Stamped, StateIn},
    scenario::{ControllerValue, ScenarioContext},
};

#[phoxal::ports]
pub struct Ports {
    pub panel: LightClient,
    pub requested: StateIn<SetLight>,
    pub received: EventIn<SetLight>,
    pub late: EventIn<SetLight>,
}

#[phoxal::scenario(ports = Ports)]
async fn light_panel(ctx: ScenarioContext) -> Result<(), Error> {
    let scope = &["strip", "emitters"];
    let case = world::body(scope, "case")?;
    let emitters = [
        (world::light(scope, "left")?, -0.04),
        (world::light(scope, "center")?, 0.),
        (world::light(scope, "right")?, 0.04),
    ];
    let mut received = Vec::<Stamped<SetLight>>::new();
    let mut late = Vec::<Stamped<SetLight>>::new();

    for (on, name) in [
        (true, "All three emitters light up"),
        (false, "All three emitters turn off"),
    ] {
        let sent_at = ctx.at_boundary(|boundary| {
            let request = SetLight { on, effect_ms: 100 };
            world::ports(boundary).panel.set.send(request)?;
            Ok(boundary.now_ns())
        })?;
        ctx.next_step().await?;

        let mut staged = false;
        let (correct, requested, repeated) = ctx
            .wait_for(|boundary| {
                staged |= boundary
                    .responses()
                    .iter()
                    .any(|reply| reply.result == Ok(ControllerValue::PortStaged));
                let mut ports = world::ports(boundary);
                let requested = ports.requested.latest()?;
                let repeated = ports.requested.latest()?;
                if let Some(event) = ports.received.try_recv()? {
                    received.push(event);
                }
                // Delay the second reader until after the first command has completed.
                if !on && let Some(event) = ports.late.try_recv()? {
                    late.push(event);
                }

                let mut ready = true;
                let mut correct = true;
                for (emitter, x) in emitters {
                    let Some(reading) =
                        boundary.light_at(emitter, case, [x, 0., 0.05], [0., 0., -1.])?
                    else {
                        ready = false;
                        continue;
                    };
                    correct &=
                        reading.on == on && (reading.direct_lux > 0.) == on && !reading.occluded;
                }
                // Sample after two 10 ms component callbacks and away from their expiry boundary.
                let now = boundary.now_ns();
                let ready = ready && now - sent_at >= 24_000_000 && now % 10_000_000 == 4_000_000;
                Ok(ready.then_some((correct, requested, repeated)))
            })
            .await?;
        ctx.check(
            name,
            staged && correct,
            "Measured direct light above each emitter after the public command.",
        )?;
        if !on {
            let ordered = received.len() == 2
                && received[0].value.on
                && !received[1].value.on
                && received[0].published_at < received[1].published_at;
            let same_publication =
                requested
                    .as_ref()
                    .zip(received.last())
                    .is_some_and(|(state, event)| {
                        state.value == event.value
                            && state.published_at == event.published_at
                            && state.valid_until.is_some()
                            && event.valid_until.is_none()
                    });
            ctx.check(
                "State and both Event readers retain publisher timestamps",
                ordered && late == received && same_publication && requested == repeated,
                "The late reader received both Events in order. Repeated State reads returned the latest publication.",
            )?;
        }
    }
    Ok(())
}

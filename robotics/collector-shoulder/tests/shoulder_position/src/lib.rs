#![no_std]

extern crate alloc;

use core::time::Duration;
use phoxal::{
    api::{Angle, Error},
    capabilities::rotation::EncoderState,
    port::{CommandOut, StateIn},
    scenario::{Body, ScenarioContext},
};

#[phoxal::ports]
pub struct Ports {
    pub target: CommandOut<Angle>,
    pub encoder: StateIn<EncoderState>,
}

struct Shoulder {
    housing: Body,
    link: Body,
    tool: Body,
}

struct Sample {
    link_angle: f64,
    tool_angle: f64,
    encoder_angle: f64,
    link_speed: f64,
}

impl Shoulder {
    async fn observe(&self, ctx: &ScenarioContext) -> Result<Sample, Error> {
        ctx.wait_for(|boundary| {
            let encoder = world::ports(boundary).encoder.latest()?;
            let (Some(housing), Some(link), Some(tool), Some(encoder)) = (
                boundary.body(self.housing)?,
                boundary.body(self.link)?,
                boundary.body(self.tool)?,
                encoder,
            ) else {
                return Ok(None);
            };
            let radial_angle = |point: [f64; 3]| {
                libm::atan2(
                    point[1] - housing.position_m[1],
                    point[0] - housing.position_m[0],
                )
            };
            Ok(Some(Sample {
                link_angle: radial_angle(link.position_m),
                tool_angle: radial_angle(tool.position_m),
                encoder_angle: encoder.value.position.0,
                link_speed: link.angular_velocity_rad_s[2],
            }))
        })
        .await
    }
}

impl Sample {
    fn at_rest_near(&self, expected: f64) -> bool {
        (self.link_angle - expected).abs() <= 0.05
            && (self.encoder_angle - self.link_angle).abs() <= 0.025
            && (self.tool_angle - self.link_angle).abs() <= 0.015
            && self.link_speed.abs() <= 0.12
    }

    fn caption(&self) -> alloc::string::String {
        let speed = if self.link_speed.abs() < 0.0005 {
            0.
        } else {
            self.link_speed
        };
        alloc::format!(
            "Link {:.3} rad. Cup {:.3} rad. Encoder {:.3} rad. Speed {:.3} rad/s.",
            self.link_angle,
            self.tool_angle,
            self.encoder_angle,
            speed,
        )
    }
}

#[phoxal::scenario(ports = Ports)]
async fn shoulder_position(ctx: ScenarioContext) -> Result<(), Error> {
    let shoulder = Shoulder {
        housing: world::body(&["bench", "arm", "shoulder"], "housing")?,
        link: world::body(&["bench", "arm", "link"], "bar")?,
        tool: world::body(&["bench", "arm", "tool"], "tool")?,
    };
    ctx.wait(Duration::from_millis(150)).await?;

    for (angle, settle_ms, label) in [
        (0.75, 920, "The loaded link reaches the positive target"),
        (-0.65, 1300, "The loaded link reaches the negative target"),
    ] {
        target(&ctx, angle, settle_ms + 180)?;
        ctx.wait(Duration::from_millis(settle_ms)).await?;
        let sample = shoulder.observe(&ctx).await?;
        ctx.check(label, sample.at_rest_near(angle), &sample.caption())?;
    }

    target(&ctx, 1.5, 270)?;
    ctx.wait(Duration::from_millis(240)).await?;
    let invalid = shoulder.observe(&ctx).await?;
    ctx.check(
        "A target outside the travel range is ignored",
        invalid.at_rest_near(-0.65),
        &invalid.caption(),
    )?;

    let instant = ctx.now()?;
    let next = 0.65;
    target(&ctx, next, 140)?;
    ctx.wait_until(instant + Duration::from_millis(118)).await?;
    let moving = shoulder.observe(&ctx).await?;
    ctx.wait_until(instant + Duration::from_millis(540)).await?;
    let expired = shoulder.observe(&ctx).await?;
    ctx.check(
        "An expired target stops driving the link",
        moving.link_speed > 0.8
            && expired.link_speed.abs() < 0.75 * moving.link_speed
            && expired.link_angle > moving.link_angle
            && expired.link_angle < next - 0.15,
        &alloc::format!(
            "Link speed was {:.2} rad/s, then {:.2} rad/s. Link ended {:.2} rad from the target.",
            moving.link_speed,
            expired.link_speed,
            (next - expired.link_angle).abs(),
        ),
    )
}

fn target(ctx: &ScenarioContext, angle: f64, lifetime_ms: u64) -> Result<(), Error> {
    ctx.at_boundary(|boundary| {
        world::ports(boundary)
            .target
            .set_for(Angle(angle), Duration::from_millis(lifetime_ms))
    })
}

#![no_std]

extern crate alloc;

use core::time::Duration;
use phoxal::{
    api::Error,
    scenario::{Body, BodyTruth, Context, ScenarioContext},
};

struct Arm {
    housing: Body,
    shaft: Body,
    link: Body,
}

struct ArmTruth {
    housing: BodyTruth,
    shaft: BodyTruth,
    link: BodyTruth,
}

impl Arm {
    fn bind(occurrence: &str) -> Result<Self, Error> {
        let shoulder = ["rig", occurrence, "shoulder"];
        Ok(Self {
            housing: world::body(&shoulder, "housing")?,
            shaft: world::body(&shoulder, "shaft")?,
            link: world::body(&["rig", occurrence, "link"], "bar")?,
        })
    }

    fn observe(&self, boundary: &mut Context) -> Result<Option<ArmTruth>, Error> {
        let (Some(housing), Some(shaft), Some(link)) = (
            boundary.body(self.housing)?,
            boundary.body(self.shaft)?,
            boundary.body(self.link)?,
        ) else {
            return Ok(None);
        };
        Ok(Some(ArmTruth {
            housing,
            shaft,
            link,
        }))
    }
}

#[phoxal::scenario]
async fn independent_shoulders(ctx: ScenarioContext) -> Result<(), Error> {
    let stand = world::body(&["rig", "stand"], "plate")?;
    let left = Arm::bind("left_arm")?;
    let right = Arm::bind("right_arm")?;

    let observe = |boundary: &mut Context| {
        let (Some(stand), Some(left), Some(right)) = (
            boundary.body(stand)?,
            left.observe(boundary)?,
            right.observe(boundary)?,
        ) else {
            return Ok(None);
        };
        Ok(Some((stand, left, right)))
    };

    let (initial_stand, initial_left, initial_right) = ctx.wait_for(&observe).await?;
    ctx.wait(Duration::from_millis(150)).await?;
    let (stand, left, right) = ctx.wait_for(observe).await?;

    for (side, direction, initial, arm) in [
        ("Left", 1., initial_left, left),
        ("Right", -1., initial_right, right),
    ] {
        let shaft_speed = arm.shaft.angular_velocity_rad_s[2];
        let link_speed = arm.link.angular_velocity_rad_s[2];
        ctx.check(
            &alloc::format!("{side} shaft turns in its commanded direction"),
            (1. ..=21.).contains(&(direction * shaft_speed))
                && alignment(initial.shaft.rotation_xyzw, arm.shaft.rotation_xyzw) < 0.9999,
            &alloc::format!("Measured signed shaft speed {shaft_speed:.3} rad/s"),
        )?;
        ctx.check(
            &alloc::format!("{side} link follows its own shaft"),
            distance_squared(
                arm.shaft.angular_velocity_rad_s,
                arm.link.angular_velocity_rad_s,
            ) < 0.01
                && alignment(arm.shaft.rotation_xyzw, arm.link.rotation_xyzw) > 0.99999
                && distance_squared(initial.link.position_m, arm.link.position_m) > 1e-6,
            &alloc::format!("Measured signed link speed {link_speed:.3} rad/s"),
        )?;
        ctx.check(
            &alloc::format!("{side} housing stays fixed"),
            fixed(initial.housing, arm.housing),
            "The housing retains its initial position and orientation while the shaft turns.",
        )?;
    }
    ctx.check(
        "Stand stays fixed",
        fixed(initial_stand, stand),
        "The anchored stand retains its initial position and orientation under both loads.",
    )?;
    Ok(())
}

fn fixed(initial: BodyTruth, actual: BodyTruth) -> bool {
    distance_squared(initial.position_m, actual.position_m) < 1e-8
        && alignment(initial.rotation_xyzw, actual.rotation_xyzw) > 0.99999
}

fn distance_squared(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.into_iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum()
}

fn alignment(a: [f64; 4], b: [f64; 4]) -> f64 {
    a.into_iter().zip(b).map(|(a, b)| a * b).sum::<f64>().abs()
}

#![no_std]

use phoxal::{
    api::Error,
    physical::{BatteryState, CameraFrame, Measurement, Validity},
};
use phoxal_native_camera_api::Ports;

/// Feed captures from a physical reader using the assigned Host's logical clock.
pub fn update(
    ports: &mut Ports,
    rgb: Measurement<CameraFrame>,
    depth: Measurement<CameraFrame>,
    battery: Measurement<BatteryState>,
    mut indicate: impl FnMut(bool) -> Result<(), Error>,
) -> Result<(), Error> {
    if rgb.validity == Validity::Fresh {
        ports.rgb.frame.publish_measurement(rgb)?;
    }
    if depth.validity == Validity::Fresh {
        ports.depth.frame.publish_measurement(depth)?;
    }
    if battery.validity == Validity::Fresh {
        ports
            .battery
            .state
            .publish_measurement(battery, |state| state)?;
    }
    while let Some(request) = ports.indicator.set.try_recv()? {
        indicate(request.on)?;
    }
    Ok(())
}

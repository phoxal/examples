#![no_std]

use phoxal::capabilities::{
    battery::BatteryServer,
    camera::{DepthCameraServer, RgbCameraServer},
    light::LightServer,
};

#[phoxal::ports]
pub struct Ports {
    pub rgb: RgbCameraServer,
    pub depth: DepthCameraServer,
    pub battery: BatteryServer,
    pub indicator: LightServer,
}

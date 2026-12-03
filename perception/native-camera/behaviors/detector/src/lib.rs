#![no_std]

extern crate alloc;

use alloc::sync::Arc;
use core::time::Duration;
use phoxal::{
    api::Error,
    behavior::Context,
    capabilities::{
        battery::BatteryClient,
        camera::{DepthCameraClient, RgbCameraClient},
        light::{LightClient, SetLight},
    },
};

#[phoxal::ports]
pub struct Ports {
    pub rgb: RgbCameraClient,
    pub mirror: RgbCameraClient,
    pub depth: DepthCameraClient,
    pub battery: BatteryClient,
    pub indicator: LightClient,
}

#[phoxal::settings]
pub struct Settings {
    rgb_size: [u16; 2],
    depth_size: [u16; 2],
}

pub struct Detector {
    ports: Ports,
    settings: Settings,
    previous_capture: Option<Duration>,
    on: bool,
}

#[phoxal::behavior(ports = Ports, settings = Settings)]
impl Detector {
    fn new(ports: Self::Ports, settings: Self::Settings) -> Self {
        Self {
            ports,
            settings,
            previous_capture: None,
            on: false,
        }
    }

    #[phoxal::step(hz = 500)]
    fn detect(&mut self, context: &Context) -> Result<(), Error> {
        let (Some(rgb), Some(mirror), Some(depth), Some(battery)) = (
            self.ports.rgb.frame.latest()?,
            self.ports.mirror.frame.latest()?,
            self.ports.depth.frame.latest()?,
            self.ports.battery.state.latest()?,
        ) else {
            return self.indicate(false, false);
        };
        if rgb.published_at != depth.published_at || rgb.published_at != mirror.published_at {
            return self.indicate(false, false);
        }
        if context.now() - rgb.published_at >= Duration::from_millis(40)
            || !Arc::ptr_eq(&rgb.value.pixels, &mirror.value.pixels)
            || [rgb.value.width, rgb.value.height] != self.settings.rgb_size
            || [depth.value.width, depth.value.height] != self.settings.depth_size
            || battery.value.capacity_j != 100.
            || battery.value.consumption_w <= 0.
        {
            return Err(Error::InvalidFrame);
        }
        let center = |width: u16, height: u16| {
            usize::from(height / 2) * usize::from(width) + usize::from(width / 2)
        };
        let [red, green, blue] = rgb.value.pixels[center(rgb.value.width, rgb.value.height)];
        let millimeters = depth.value.pixels[center(depth.value.width, depth.value.height)];
        let repeated = self.previous_capture == Some(rgb.published_at);
        self.previous_capture = Some(rgb.published_at);
        let detected = red > green && red > blue && (1930..=1950).contains(&millimeters);
        self.indicate(detected && (repeated || self.on), !repeated)
    }
}

impl Detector {
    fn indicate(&mut self, on: bool, new_frame: bool) -> Result<(), Error> {
        if on != self.on || on && new_frame {
            self.ports
                .indicator
                .set
                .send(SetLight { on, effect_ms: 100 })?;
            self.on = on;
        }
        Ok(())
    }
}

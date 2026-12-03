#![no_std]

use phoxal::capabilities::{button::ButtonServer, light::LightServer};

#[phoxal::ports]
pub struct Ports {
    pub button: ButtonServer,
    pub light: LightServer,
}

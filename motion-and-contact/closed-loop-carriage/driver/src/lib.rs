#![no_std]

use phoxal::{
    api::{Displacement, Error, Velocity},
    driver::{Context, Driver},
};

#[derive(Default)]
pub struct Carriage;

#[phoxal::api]
impl Carriage {}

#[phoxal::driver]
impl Driver for Carriage {
    fn tick(&mut self, context: &mut Context<'_>) -> Result<(), Error> {
        let drive = physical::Bindings::default().joint_slide_actuation;
        match context.now_ns() {
            0..500_000_000 => drive.request_velocity(context, Velocity(0.18)),
            500_000_000..4_000_000_000 => drive.request_position(context, Displacement(0.11)),
            _ => Ok(()),
        }
    }
}

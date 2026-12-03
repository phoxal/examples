#![no_std]

extern crate alloc;

use alloc::string::String;
use core::time::Duration;
use phoxal::{
    api::Error,
    capabilities::button::ButtonState,
    hardware::{GpioInput, GpioOutput, Grants, Provider},
};
use phoxal_button_indicator_api::Ports;

pub struct Resources {
    pub switch: GpioInput,
    pub lamp: GpioOutput,
}

pub struct Hardware {
    ports: Ports,
    resources: Resources,
}

impl Provider for Hardware {
    type Ports = Ports;
    type Settings = ();
    type Resources = Resources;

    fn bind_resources(grants: &mut impl Grants) -> Result<Self::Resources, String> {
        Ok(Resources {
            switch: grants.gpio_input("switch_gpio")?,
            lamp: grants.gpio_output("lamp_gpio")?,
        })
    }

    fn new(ports: Ports, resources: Resources, _: ()) -> Result<Self, Error> {
        Ok(Self { ports, resources })
    }

    fn tick(&mut self, _: Duration) -> Result<(), Error> {
        let Resources { switch, lamp } = &mut self.resources;
        self.ports.button.pressed.publish_for(
            ButtonState {
                pressed: switch.read()?,
            },
            Duration::from_millis(20),
        )?;
        while let Some(command) = self.ports.light.set.try_recv_command()? {
            match lamp.write_until(command.value.on, command.light_effect_until()) {
                Ok(()) | Err(Error::Expired) => (),
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }
}

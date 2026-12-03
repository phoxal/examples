# Button-controlled indicator

A Linear Joint with a passive spring returns the plunger to its resting position.
When the plunger touches the contact pad, a paired Contact sensor publishes the typed Button state.
The Rust Behavior reads that state and commands the Light.

Open [scene.xml](scene.xml) to inspect the Component and its Light during playback.
Choose **Grab**, then drag the orange plunger down to close the contact and light the indicator.
Release the plunger to let the spring open the contact.
Open [scenario.xml](scenario.xml) and choose **Run Test** to press and release the simulated plunger and measure the modeled light output.

From the Examples checkout, the same Scenario can run without opening Studio.

```sh
report_dir=$(mktemp -d)
phoxal-studio test getting-started/button-indicator/scenario.xml --seed 7 --report "$report_dir/button-indicator.json"
```

[The Component](component/component.xml) maps the paired binary sensor to its public `button.pressed` State and the `light.set` Command to its Indicator Light.
[The Behavior](behaviors/indicator/src/lib.rs) uses `#[phoxal::on(button.pressed)]` to react to the published sample.
The [Project](project.xml) lists the reusable [Behavior definition](behaviors/indicator/behavior.xml) alongside the System, Component, Scene, and Scenario.
The Scenario applies a timed force to the Solid and checks plunger travel and direct light from the environment.
The [hardware member](component/driver/hardware/src/lib.rs) shows how the same public API can be bound to a switch reader and a Light writer.
It passes each light Command's deadline to the GPIO output so the Host can return the line to its configured safe value.

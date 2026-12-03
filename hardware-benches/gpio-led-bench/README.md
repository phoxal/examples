# GPIO LED bench

This Project joins the Library's [blue LED](https://github.com/phoxal/library/blob/741c491df9feb9c0f8b9f60ce78bc9318c3ec76e/components/lighting-and-indicators/blue-led/README.md) to [Blink](https://github.com/phoxal/library/blob/741c491df9feb9c0f8b9f60ce78bc9318c3ec76e/behaviors/blink/README.md) through the typed `light.set` Command.
It uses the Raspberry Pi 2B Trixie target by default.
The same Behavior blinks the modeled light in simulation and drives the hardware Provider through an admitted GPIO output.
The hardware program needs one LED output and no switch.

Open [project.xml](project.xml) in Studio.
Use free playback to see the LED blink.
Open [the Scenario](scenario.xml) and choose **Run Test** to measure the direct light on the breadboard in the on, off, and on phases.

From the Examples checkout, use the CLI to reproduce the test and inspect the physical requirements.

```sh
project=hardware-benches/gpio-led-bench
report_dir=$(mktemp -d)
phoxal-studio project validate "$project"
phoxal-studio build "$project" --output "$report_dir/portable-build"
phoxal-studio test "$project/scenario.xml" --seed 7 --report "$report_dir/gpio-led-bench.json"
phoxal-studio system interfaces "$project"
phoxal-studio host bindings "$project"
phoxal-studio host requirements "$project"
phoxal-studio host gpio-requirements "$project" > "$report_dir/gpio-requirements.json"
phoxal-studio check "$project" --physical
```

[The System](system.xml) wires `computer.gpio` to `indicator.signal`.
`system interfaces` reports the cable ID, its endpoint paths and the saved System revision.
Use those paths as `from` and `to` in a grouped `set_cable` Project edit, or use `remove_cable` with the cable ID to disconnect it.
The visible hardware requirement is `indicator/output`, an output that the Host must bind to a reviewed GPIO line on the actual computer.
On its next tick, the Provider writes Off when no valid continuous command remains.
For a Jetson source variant, set the [Host Component](components/host/component.xml)'s Computing target to `linux`, `aarch64`, `jetson-linux`, and `aarch64-unknown-linux-gnu`.
The wiring, typed connection, and Scenario are the same.

The headless Scenario observes only virtual light.
The physical check verifies the selected target's software and resource declarations.

## Review the LED line on the development Host

In Studio, open the saved System and choose **Develop → Hardware → Export GPIO requirements…**.
The wiring view shows `indicator/output` and its reachable `computer/gpio` interface.
The export contains the same request as the CLI command above.
Copy `gpio-requirements.json` to the Linux computer and run `phoxal-host gpio inventory` there.
Find the controller for the wired header using the board's pinout, then read the chip label, line offset, name where present, and current usage from the inventory.
A GPIO line offset is relative to its controller.
Keep the reviewed selection in a JSON file on that computer, outside the Project.

This example shows the file format for the bench's Raspberry Pi target.
Replace the example label and offset with the values you verified for your circuit.
If the line has a name, add `"line_name"` to require an exact match on subsequent reviews.
Choose the safe output value for the connected circuit.

```json
{
  "schema": 1,
  "target": "armv7-unknown-linux-gnueabihf",
  "host": "computer/cpu",
  "bindings": [
    {
      "occurrence": ["indicator"],
      "requirement": "output",
      "interface": "computer/gpio",
      "chip": "REPLACE_WITH_CHIP_LABEL",
      "offset": 0,
      "mode": { "direction": "output", "safe": false }
    }
  ]
}
```

Run `phoxal-host gpio review gpio-requirements.json bindings.json` on the development Host.
The result identifies the selected line and its availability at the time of inspection.
The command leaves the line unclaimed and the LED untouched.
Cold application preparation and an explicitly activated hardware run are separate milestones.

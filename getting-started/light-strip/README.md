# Light strip Driver workspace

The [System](system.xml) includes the [emitter Component](emitter/component.xml).
The Component owns the case, three emitters, and its Driver workspace.
The Scene places the System.

The Driver declares `light: LightServer` in its shared API package.
The hardware member handles the SDK's typed `SetLight` command through an output supplied by its Host.
In simulation, the Component maps that same `light.set` command to its three emitters.
The System's declarative Controller exposes `set` as a public Command port connected directly to `emitters.light.set`.

Use Studio's CLI from this directory to check a selected package against the original authored workspace.

```sh
phoxal-studio check emitter/driver/Cargo.toml
phoxal-studio check emitter/driver/Cargo.toml --driver-mode simulation
phoxal-studio check emitter/driver/Cargo.toml --driver-mode hardware
phoxal-studio check emitter/component.xml
```

The workspace also supports ordinary Cargo and IDE authoring with the versioned Phoxal SDK available through Cargo's configured source.
During repository development, Studio supplies the local SDK to its external check package.

## Run the three-emitter strip

Open the [Scene](scene.xml) in Studio and select **Play**.
The strip starts with all three emitters off.
Select the strip and choose **Capture → View run data** to inspect its current light outputs.
Use the Light Panel Scenario below to switch all three emitters on and off and observe the Controller's feedback.

From this directory, use the same Scene to exercise the managed simulation Host.

```sh
phoxal-studio run scene.xml --steps 254
```

The headless Run starts with all emitters off and captures the mapped Driver in the managed environment.
The mapped Host links the original shared API package and compiles the mapping against its authored Rust type.
A separate Studio regression fixture covers a custom simulation member and a stalled Host.
Physical output binding has separate qualification work.

## Run the authored Blinker

[Blinker composition](blinker/system.xml) declares the Behavior in `behaviors/blinker` and connects its named output to the Component.
The Behavior uses the SDK's `LightClient` and sends `SetLight` at 2 Hz.
The System selects the emitter Component's Computing capability as the Host for the Behavior and Driver.
Open [Blinking light strip](blinker/scene.xml) in Studio and select **Play** to see the three emitters blink together.

```sh
phoxal-studio validate blinker/system.xml
phoxal-studio check blinker/system.xml
phoxal-studio run blinker/scene.xml --steps 257
```

Validate checks the authored endpoints and their owners.
Check uses the original Blinker and Driver API Cargo packages to check the Rust fields, payload type, direction, and port kind.
The headless Run reports all three emitters on at 514 ms and returns them to off by 1014 ms.

## Test public Controller ports

Open [Light panel commands](panel/scenario.xml) in Studio, choose **Run Test…**, and select `light_panel`.
Choose **Run in Viewport** to see the emitters respond, or run in the background to inspect the assertions and port replies when the test finishes.
The Scenario sends an on command followed by an off command to the light panel's public Controller input.
It measures the direct light from each emitter to verify both outcomes.
It reads the requested setting from State and compares the publisher timestamps from two Event readers.
The second reader starts late and still receives both Events in order.
The results show command staging receipts alongside the logical and physical assertions.

```sh
phoxal-studio test panel/scenario.xml --report panel-results.json
```

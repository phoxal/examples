# Runnable examples

Clone this repository and open a Project, Scene or Scenario in [Phoxal Studio](https://github.com/phoxal/studio).
Studio prepares the managed simulation environment when an authored Host needs it.
Each Project contains its own setup and source, and records the exact Library release for reusable dependencies.
Reusable catalog definitions belong in the [Library](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/README.md) and are referenced explicitly when a demonstration needs them.

## Getting started

| Example | Open in Studio | What to try |
| --- | --- | --- |
| [Scenario basics](getting-started/scenario-basics/README.md) | [Scenario](getting-started/scenario-basics/scenario.xml) or [Scene](getting-started/scenario-basics/scene.xml) | Watch a cube settle and run independent Rust assertions or a parameter sweep. |
| [Button-controlled indicator](getting-started/button-indicator/README.md) | [Project](getting-started/button-indicator/project.xml) | Press the simulated Button and observe the indicator state. |
| [Light strip](getting-started/light-strip/README.md) | [Project](getting-started/light-strip/project.xml) or [Panel Scenario](getting-started/light-strip/panel/scenario.xml) | Inspect individual emitters and send a timed effect to the panel. |
| [DIY wheel](getting-started/diy-wheel/README.md) | [System](getting-started/diy-wheel/system.xml) or [Scenario](getting-started/diy-wheel/scenario.xml) | Inspect a powered Joint and compare its Encoder reading with physical rotation. |
| [Motor and Encoder](getting-started/motor-encoder/README.md) | [Scene](getting-started/motor-encoder/scene.xml) or [Scenario](getting-started/motor-encoder/scenario.xml) | Drive a shaft through typed ports and check command expiry, braking, and Encoder feedback. |

## Motion and contact

| Example | Open in Studio | What to try |
| --- | --- | --- |
| [Differential Drive](robotics/differential-drive/README.md) | [Scenario](robotics/differential-drive/scenario.xml) | Drive a two-wheel rover through its public command and compare wheel odometry with chassis motion. |
| [Passive mechanics](motion-and-contact/passive-mechanics/README.md) | [Scene](motion-and-contact/passive-mechanics/scene.xml) | Inspect spring return, compliant stops, and a delayed Encoder. |
| [Closed-loop carriage](motion-and-contact/closed-loop-carriage/README.md) | [Scene](motion-and-contact/closed-loop-carriage/scene.xml) | Watch one motor switch from a velocity target to a position hold, then release. |
| [Material traction](motion-and-contact/material-traction/README.md) | [Scenario](motion-and-contact/material-traction/scenario.xml) | Compare rubber sled displacement on dry, wet, and icy asphalt. |
| [Terrain traverse](motion-and-contact/terrain-traverse/README.md) | [Ramp Scene](motion-and-contact/terrain-traverse/scene.xml) or [asphalt Scene](motion-and-contact/terrain-traverse/asphalt.scene.xml) | Follow a bearing across a continuous ramp and a dry/wet material seam. |

## Hardware benches

| Example | Open in Studio | What to try |
| --- | --- | --- |
| [GPIO LED bench](hardware-benches/gpio-led-bench/README.md) | [Scenario](hardware-benches/gpio-led-bench/scenario.xml) | Reuse the blue LED, model blink timing, and check the Linux GPIO Driver and Host binding. |
| [ESP32 LED bench](hardware-benches/esp32-led-bench/README.md) | [Dark Bench](hardware-benches/esp32-led-bench/scenario.xml) or [Cast Shadow](hardware-benches/esp32-led-bench/shadow.scenario.xml) | Measure blink timing, beam intensity, and the shadow from the ESP32. |
| [TT flywheel bench](hardware-benches/tt-flywheel-bench/README.md) | [Scenario](hardware-benches/tt-flywheel-bench/scenario.xml) | Inspect the mounted gearmotor and measure the loaded shaft and flywheel speeds. |
| [DDSM115 wheel bench](hardware-benches/ddsm115-wheel-bench/README.md) | [Scenario](hardware-benches/ddsm115-wheel-bench/scenario.xml) | Check the fixed stator, spinning axle, Encoder feedback, and coasting. |

## Perception

| Example | Open in Studio | What to try |
| --- | --- | --- |
| [Range sensing](perception/range-sensing/README.md) | [Scene](perception/range-sensing/scene.xml) | Compare distance, LiDAR, depth, and RGB samples at a reference panel. |
| [Camera inspection](perception/camera-inspection/README.md) | [Scene](perception/camera-inspection/scene.xml) | Compare RGB visibility with the D435 stereo blind zone. |
| [Native camera target detection](perception/native-camera/README.md) | [Scenario](perception/native-camera/scenario.xml) | Run full-resolution RGB and depth detection and inspect the Battery telemetry. |

## Robotics

| Example | Open in Studio | What to try |
| --- | --- | --- |
| [Controlled Rover](robotics/controlled-rover/README.md) | [Scene](robotics/controlled-rover/scene.xml) or [Scenario](robotics/controlled-rover/scenario.xml) | Run a powered robot with composite electronics and test motion through its typed Controller ports. |
| [Twin articulated arms](robotics/twin-arm/README.md) | [Project](robotics/twin-arm/project.xml) | Drive two occurrences of one composite arm from independently configured Behaviors on one virtual Host. |
| [Collector shoulder](robotics/collector-shoulder/README.md) | [Scenario](robotics/collector-shoulder/scenario.xml) | Position a loaded link through typed motor and encoder ports and verify command expiry. |
| [Mobile collector](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/systems/robots/mobile-collector/README.md) | [Project](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/systems/robots/mobile-collector/project.xml) | Stop at the station, collect a puck, and verify that it settles in the onboard tray. |
| [Scenario interventions](robotics/scenario-interventions/README.md) | [Scenario](robotics/controlled-rover/interventions.scenario.xml) | Exercise a physical Button, obstacle placement, and virtual Host retirement on the Controlled Rover. |
| [Robot V1](robotics/robot-v1/README.md) | [Project](robotics/robot-v1/project.xml) | Inspect the Library’s reference rover with two driven wheels and one passive rear caster. |
| [UR5e workcell](robotics/ur5e-workcell/README.md) | [Scene](robotics/ur5e-workcell/scene.xml) or [Scenario](robotics/ur5e-workcell/scenario.xml) | Watch the automatic sweep or verify typed jog, release and measured arm motion. |
| [Egg grip](robotics/egg-grip/README.md) | [Scenario](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/systems/robots/ur5e-electric/egg-grip.scenario.xml) | Reuse the Library’s packaging Scene and verify contact and lift with the electric gripper. |
| [Vacuum pick and transfer](robotics/vacuum-transfer/README.md) | [Scenario](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/systems/robots/ur5e-vacuum/vacuum-transfer.scenario.xml) | Confirm contact before pickup, carry a flat puck, and verify release and settling inside a tray. |

## Run from the checkout

Run these commands from the Examples checkout with the Studio CLI installed.
If Studio reports that a Library snapshot is missing, fetch the exact Project pin before opening or running it.
Studio uses the matching snapshot bundled with the app or installed in its shared Library cache.

```sh
phoxal-studio project fetch robotics/robot-v1/project.xml
phoxal-studio project validate robotics/robot-v1/project.xml
phoxal-studio test getting-started/scenario-basics/scenario.xml --seed 7,11 --report /tmp/phoxal-settle.json
```

## Validate the catalog

With the Library snapshot installed or bundled in Studio, run the same source checks used by CI.

```sh
PHOXAL_STUDIO=phoxal-studio sh .github/check-projects.sh
```

The hosted job uses the Studio release selected by the repository's `PHOXAL_STUDIO_RELEASE` variable or the manual workflow input.
It checks the ZIP checksum, app signature and Studio version before validating any Projects.
CI validates saved Project sources on an Apple silicon runner.
Run managed Scenario tests on a Mac with Studio's virtualization support.

## Where new files go

Put a new runnable journey under the topic that best matches the skill or behavior it demonstrates.
Give it a Project manifest and a README with the starting file and expected result.
Keep custom fixtures and their assets inside the journey, with a Component’s optional Driver in `driver/` beside its `component.xml`.
Use `scenario.xml` for a Scenario entry point and `tests/<program-id>/Cargo.toml` for its Rust test program.
Declare each Scenario in the Project that owns its subject System.
Give variants with different owned Systems their own Project.
Link shared Systems and Scene templates from the [Library](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/README.md).

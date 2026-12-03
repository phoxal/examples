# Controlled Rover

Open the [Scene](scene.xml) in Studio and choose **Play** to run the virtual Rover.
Open the [Scenario](scenario.xml) to supply motion commands and verify the physical outcome.
Both use the same Scene, virtual Host and wheel model.

## Ownership and model

The System owns its attachments and selects the Computing board inside the Electronics Component as the Host.
The installed 20 Wh pack powers both wheel Drivers and the Computing board.
The left and right Drive occurrences share a Component definition while each has its own Driver instance, Encoder and Actuation.

The System Controller exposes the Behavior's `drive` Command input and `target` State output.
The System connects the shared pack's typed Battery State to the reusable [Battery Reserve Behavior](https://github.com/phoxal/library/tree/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/behaviors/battery-reserve).
It enters reserve below 20% charge and returns to normal at 20%.
The drive Behavior limits tread-speed targets to 0.2 m/s in reserve.
It starts in normal mode and keeps the last available classification when telemetry is unavailable.
It forwards the latest command to both wheel Drivers with its original deadline.
The Drivers release actuation when the command is released or expires.
A moving Rover can coast after release.

The body frame is +X forward and +Z yaw, referenced to the wheel axle midpoint.
The authored wheel-center separation is 0.46 m and wheel radius is 0.07 m.
The Behavior computes left and right targets as `linear - 0.23 * angular` and `linear + 0.23 * angular`.
Common scaling normally limits both tread-speed targets to 0.8 m/s while preserving their ratio.
Each simulated wheel uses its sampled Encoder and a bounded PI controller to request at most 2 N m.
The physical model also limits available effort, speed and power.
Each drive uses an illustrative 4 W full-effort stall loss.
The chassis rests on two fixed, low-friction spherical skids.

## Independent drive Scenario

In Studio, choose **Run Test…**, select `drive`, and run it in the background or viewport.
The Rust test connects to the Rover Controller's `drive` and `target` ports.
It refreshes a 0.3 m/s drive command every 20 ms with a 100 ms deadline.
It verifies the published target, sends `Release`, and checks that a fresh zero target arrives before the previous Drive command would expire.
The test separately measures chassis displacement and requires more than 0.15 m of forward movement.
The report retains the typed port requests and responses alongside the physical observations.

```sh
phoxal-studio test robotics/controlled-rover/scenario.xml --seed 7,11 --report /tmp/rover-drive.json
```

Each seed starts a fresh world, Driver and Host state.
The test uses the authored flat-ground simulation and leaves the free Run independent.

# Motor and Encoder

A Component owns one motor shaft, its velocity servo, and its Encoder.
Its Rust API exposes a continuous velocity command and simultaneous position and velocity measurements.
The same API exposes a power limit command and diagnostics from a custom simulation provider.

Open [scene.xml](scene.xml) in Studio to play the motor demonstration and inspect the shaft.
Open [scenario.xml](scenario.xml) and choose **Run Test** to check forward motion, coasting after expiry, controlled braking, reverse motion, and the custom power diagnostics.

```sh
phoxal-studio test getting-started/motor-encoder/scenario.xml
```

The [Component](component/component.xml) maps its motor and Encoder ports to its local shaft.
The [simulation member](component/driver/simulation/src/lib.rs) owns only the health ports and reads the admitted Battery measurement.
The [Behavior](behaviors/exercise/src/lib.rs) checks the captured Encoder values and freshness.
The [Scenario](tests/motor_response/src/lib.rs) checks physical wheel motion independently.
The [hardware member](component/driver/hardware/src/lib.rs) shows how external bindings can supply a measurement and apply a command with its deadline.

## Joint position

[Motor Joint Position](position/system.xml) uses the same Component with the Library's [Joint position Behavior](https://github.com/phoxal/library/blob/741c491df9feb9c0f8b9f60ce78bc9318c3ec76e/behaviors/joint-position/README.md).
The System sets a signed travel interval of −1 to 1 radian, a maximum speed of 4 rad/s, and a feedback age limit of 18 ms to match the modeled Encoder.
Run [the position Scenario](position/scenario.xml) to exercise positive and negative targets, an out-of-range target, and command expiry.

```sh
phoxal-studio test getting-started/motor-encoder/position/scenario.xml --report /tmp/phoxal-joint-position.json
```

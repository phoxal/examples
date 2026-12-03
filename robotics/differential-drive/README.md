# Differential Drive

Open the [wheel assembly Scenario](scenario.xml) or the [DDSM115 hub Scenario](hub/scenario.xml) in Studio and choose **Run Test → Run in Viewport**.
The Scenario sends a forward command, checks clearance to the [barrier](barrier/component.xml), turns the rover in place, and commands a stop.
It compares public wheel odometry with the chassis pose from the simulated world.

```sh
phoxal-studio test --report /tmp/phoxal-wheel-drive.json robotics/differential-drive/scenario.xml
phoxal-studio test --report /tmp/phoxal-hub-drive.json robotics/differential-drive/hub/scenario.xml
```

Run both Scenarios together with `phoxal-studio test robotics/differential-drive --all --seed 7,11 --report /tmp/phoxal-wheel-models.json`.

[The System](system.xml) attaches two occurrences of the same [wheel Component](wheel/component.xml) to the chassis.
Its Controller exposes the drive command, odometry estimate, and left Encoder.
The named connections carry signals directly to the program or Component that owns each endpoint.
Motion and Odometry take the radius from the left wheel's primitive cylinder and the track width from the distance between the two wheel Solid origins after attachment fitting.
Studio resolves these design settings to `0.07 m` and `0.46 m` for this assembly.

[The hub System](hub/system.xml) installs two Library [DDSM115 hub motors](https://github.com/phoxal/library/blob/741c491df9feb9c0f8b9f60ce78bc9318c3ec76e/components/motion-and-mechanics/ddsm115/README.md) in the same chassis.
It reuses the exact Motion and Odometry Behavior packages and connects the same standard `motor.velocity` and `encoder.state` ports.
Both Scenarios run the same Rust program.
Both Behaviors use the named **Rubber tread** collision cylinders to derive a 50.35 mm wheel radius and a 433 mm track width.
The same settings keep a 12 rad/s wheel limit.
To use a measured calibration, switch a field to **Manual value** in Develop or set a literal such as `<setting name="track_width" value="0.433"/>`.
The two stationary hubs mount with opposite axle orientations.
A modeled 18 V Makita pack supplies the hubs and Jetson Computing.

See the [Library Motion and Odometry contract](https://github.com/phoxal/library/blob/741c491df9feb9c0f8b9f60ce78bc9318c3ec76e/behaviors/differential-drive/README.md) for wheel orientations, sample alignment and the preserved command and measurement deadlines.

The [wheel Driver workspace](wheel/driver/Cargo.toml) shares one Rust API between the simulation mappings and the hardware member.

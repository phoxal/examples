# Robot V1 reference Scene

Open [scene.xml](scene.xml) in Studio to view the [three-wheel Robot V1 assembly](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/systems/robots/robot-v1/README.md) on neutral Ground.
The chassis and passive rear caster use concept geometry.

Use Play to inspect the running assembly.
Run [Measured drive](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/systems/robots/robot-v1/drive_distance.scenario.xml) to travel 150 mm by wheel odometry in the [clear-route Scene](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/systems/robots/robot-v1/fixtures/clear-route.scene.xml).
The test checks both encoders and compares the wheel estimate with simulated chassis motion.
Run [Depth-guided stop](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/systems/robots/robot-v1/depth_stop.scenario.xml) to drive toward the [obstacle-stop Scene](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/systems/robots/robot-v1/fixtures/obstacle-stop.scene.xml) barrier and verify that the robot settles while its drive request is still valid.
Run [Forward camera coverage](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/systems/robots/robot-v1/drive_envelope.scenario.xml) to compare straight-forward, reverse and turning requests against the same clear forward view.
Run [Narrow obstacle](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/systems/robots/robot-v1/narrow_obstacle.scenario.xml) and [Obstacle at the view boundary](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/systems/robots/robot-v1/partial_obstacle.scenario.xml) to verify that the depth guard holds forward motion for a thin post inside its threshold.
Use the [DDSM115 wheel bench](../../hardware-benches/ddsm115-wheel-bench/README.md) to exercise direct wheel commands and encoder response independently of the robot.
The wheels can roll when no torque is commanded, and the contact solver produces a small idle drift on this setup.
The Scene uses a 0.5 ms physics step to reduce drift with the articulated caster.
Change the System and Restart to recapture current references.
The second-phase sensors and lights are separate reusable packages pending final placements.

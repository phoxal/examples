# UR5e arm on a Scene pedestal

Open [scene.xml](scene.xml) and press **Play** for the automatic six-axis sweep.
The workcell System uses the integrated UR5e Component.
The Scene anchors the arm above its fixed pedestal.
The Component owns seven upstream link meshes, six rotational Joints, their typed Actuation and Encoders, and the arm Driver.
See the [System source](system.xml) and [UR5e Component guide](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/components/robots/ur5e/README.md).

The System's declarative Controller exposes the arm's `motion` Command and `target` State ports.
The motion contract supports six-axis jog and pose commands and explicit release.
After a jog is released, the Driver holds the measured pose.

Open the [Scenario](scenario.xml) and choose `jog_and_release` from **Run Test…**.
It refreshes a base-axis jog at 0.2 rad/s every 20 ms with a 100 ms deadline.
It observes the published target, sends Release, and verifies that the target becomes zero before the previous jog command expires.
It also verifies that the shoulder's measured orientation changes by more than 0.15 rad.

```sh
phoxal-studio test robotics/ur5e-workcell/scenario.xml --seed 7,11 --report /tmp/phoxal-ur5e.json
```

# Grip and lift a rigid egg

Open the Library’s [Egg grip Scenario](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/systems/robots/ur5e-electric/egg-grip.scenario.xml) from the UR5e electric-gripper System in Studio’s Library and choose **Run Test…**.
The [egg-grip Scene](world.scene.xml) uses the same robot and fixtures as the [packaging bench](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/scenes/packaging-line/README.md) and places a rigid egg beside the electric-gripper UR5e.
The Scenario places the UR5e as its System under test alongside the independent table, conveyor and egg.
The arm's selected Computing Host runs both Drivers, and its Battery supplies the arm and gripper in simulation.

~~~sh
phoxal-studio test library/systems/robots/ur5e-electric/egg-grip.scenario.xml --seed 7 --report /tmp/phoxal-grip.json
~~~

The Rust guest refreshes pose and jaw commands through the Controller's typed `motion` and `grip` ports every 20 ms.
Pose commands expire after 100 ms and jaw commands after 150 ms.
It checks flange motion, active contact of the egg with both jaws, and sustained retention above the original height.
The table and conveyor are passive.
The capsule egg and jaw contact use approximated rigid geometry and friction.
Fracture and vacuum effects are outside this model.

# DIY Wheel

Open the [System](system.xml) to inspect the Wheel drive, its torque Behavior, and its exported Encoder State.
The [Component](drive/component.xml) owns the chassis, wheel, axle, power supply, and Computing Host.
Its Driver maps the axle Encoder to a standard State port and uses a custom simulation provider to apply torque while the command and local sample are fresh.

Open the [Scene](world.scene.xml) to try the mechanism with its chassis fixed in place.
Open the [Scenario](scenario.xml) and choose **Run Test** to check physical wheel rotation and the published axle angle.
Nominal geometry, torque and load are bench-fixture estimates and carry no manufacturer or hardware qualification.

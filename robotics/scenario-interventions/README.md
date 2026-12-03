# Physical Scenario inputs

Open the [Scenario](../controlled-rover/interventions.scenario.xml) to run the Controlled Rover with a spring switch and an obstacle.
The Scenario identifies the Rover as its primary System.
The Scene places both fixtures, and a local Battery supplies the switch’s Contact sensor.
The Scenario and its fixtures are part of the [Controlled Rover Project](../controlled-rover/project.xml).

Select `physical_inputs` with **Run Test…** and choose **Run in Background** or **Run in Viewport**.
The Rust test lives in the Rover's [tests/physical_inputs](../controlled-rover/tests/physical_inputs) package and uses generated handles scoped to this world.
It places the Free obstacle at the initial logical boundary, applies a timed force to the plunger and verifies that the contact closes and opens.
It then observes a fresh `RoverTarget` from the Controller's `target` State port and retires the virtual Computing Host.
The post-retirement read checks the actual `Faulted` result both in the captured port reply and through the typed State client.

```sh
phoxal-studio test robotics/controlled-rover/interventions.scenario.xml --seed 7,11 --report /tmp/physical-inputs.json
```

The test completes after at least 600 logical milliseconds.
The report records plunger travel, spring return, obstacle contact, healthy State delivery and retirement.
Initial placement preserves internal Joint frames and requires a Free occurrence.
The timed force can expire or be released.
Host retirement affects the programs on that Host until a fresh Run.
Open the [Scene](../controlled-rover/interventions/scene.xml) for free simulation with the authored positions and a healthy Host.

# Twin articulated arms

Open the [Project](project.xml) in Studio and choose **Play** in Test.
The [System](system.xml) places one [composite arm definition](components/arm/component.xml) twice on a fixed bench.
Each arm combines a locally authored mount and link with the Library's [TT gearmotor](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/components/motion-and-mechanics/tt-gearmotor/README.md).
Its link attaches to the motor's shaft so it can rotate independently of the motor housing.

The System routes the same [Hold torque Behavior](../../hardware-benches/tt-flywheel-bench/behaviors/spin/behavior.xml) to the two shoulder Drivers through `left_arm/shoulder.effort` and `right_arm/shoulder.effort`.
The two Behavior occurrences request opposite torques on the stand's single virtual Host.
Open the System source to change either `torque_nm` setting independently.
The example uses a simulated bench with zero gravity and fixed support.

Open the [Twin arms move independently Scenario](scenario.xml) in Test to check both instances of the same arm.
The Scenario uses the existing Hold torque routes and observes each shaft, link, housing and the fixed stand by its exact world address.
It checks that the shafts turn in opposite directions, each link follows its own shaft, and both housings and the stand stay fixed.
Run the same test from the project directory with `phoxal-studio test scenario.xml --seed 7 --report twin-arm-report.json`.

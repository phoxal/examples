# Vacuum pick and transfer

Open the [Vacuum pick and transfer Scenario](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/systems/robots/ur5e-vacuum/vacuum-transfer.scenario.xml) from the UR5e vacuum System in Studio’s Library and choose **Run Test → Run in Viewport**.
The saved [UR5e System](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/systems/robots/ur5e-vacuum/README.md) uses its typed arm and vacuum ports to pick up a flat puck and release it into a tray.
The test checks grip state, physical contact, lift, transfer, and settling inside the tray.
The [local bench Scene](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/systems/robots/ur5e-vacuum/fixtures/environment.scene.xml) contains the workbench, risers, payload and tray.


The test uses fixed joint targets and a known pickup location to qualify the arm and tool.
The model uses rigid contact and bounded suction.
The trial leaves variable pickup geometry, excess load, and physical vacuum calibration open.

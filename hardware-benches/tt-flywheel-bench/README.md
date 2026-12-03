# Yellow TT flywheel bench

Open [Drive a flywheel](scenario.xml) in Studio and choose **Run Test… → Run in Viewport**.
Play also runs the [bench Behavior](behaviors/spin/behavior.xml), which requests 0.025 N·m through the motor's typed effort port.
The [yellow TT 1:48 motor](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/components/motion-and-mechanics/tt-gearmotor/README.md) attaches at its housing to the stand's upright.
The flywheel attaches directly to the motor's rotating shaft and follows its Joint.
The Scenario measures shaft and flywheel speed independently and checks that the gearbox stays mounted under load.
Inspect the flywheel motion and shaft speed during the test, then choose **View results** to review the current assertions.

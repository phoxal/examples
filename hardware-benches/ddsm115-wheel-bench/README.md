# DDSM115 wheel bench

Open [Spin, measure and coast](scenario.xml) in Studio and choose **Run Test… → Run in Viewport**.
Play runs the same demonstration.
The stand holds the [DDSM115](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/components/motion-and-mechanics/ddsm115/README.md) through its stationary mounting face.
The sole rotating Joint carries the typed Actuation and Encoder.
The bench Behavior refreshes a 19.5 rad/s command on `motor.velocity` until its final deadline at one second.
The simulated wheel coasts after that deadline.
The Scenario verifies independent wheel motion, single-turn quantized encoder feedback, coasting after the speed command expires and the fixed stator mount.
The physical Host schedules a brake at command expiry, and physical stopping requires its own measurements.
The 40 W bench supply can run the demo.
Studio warns about the combined peak request and caps active demand during a Run.
The engine qualification uses the same CAD assembly to test tread and cover contact, and a locked-rotor copy of the bench to test the power cap and energy debit at 1 ms and 2 ms.
In the test capture, select **Wheel rotation** for the axle readings or **Mounting joint → Frame from mounting side** to inspect the bracket from behind.
Inspect motion and live charts during the test, then open **View results** to review the current assertions and final state.

## Speed and brake profile

Open [Speed and brake profile](speed-profile/scenario.xml) and run the test in Studio.
The profile uses the same DDSM115 and bench geometry with standard `motor.velocity` commands published by the Scenario through the bench Controller.
Percentages are relative to 200 RPM, and each brake phase actively commands zero speed.
Select **Wheel rotation** in Run data to compare the requested RPM, measured RPM, and applied torque.

| Simulation time | Phase |
| --- | --- |
| 0 to 1 s | 10%, 20 RPM |
| 1 to 4 s | 30%, 60 RPM |
| 4 to 5 s | Brake |
| 5 to 8 s | 50%, 100 RPM |
| 8 to 9 s | Brake |
| 9 to 14 s | 100%, 200 RPM |
| 14 to 15 s | Brake |

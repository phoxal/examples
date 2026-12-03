# Native camera target detection

This schema 1 Scene puts an RGB camera and depth camera in front of a [red optical target](panel/component.xml).
The RGB image is 1,920 × 1,080 and the depth image is 64 × 40.
The [camera Component](camera/component.xml) maps its RGB, depth, Battery, and indicator ports to simulated hardware.
The [detector Behavior](behaviors/detector/src/lib.rs) checks the target's color, range, frame dimensions, and capture time through typed ports.
Two RGB readers share the same immutable pixel buffer.
The indicator lights after the detector sees the same fresh capture twice.
The shared [Battery Reserve Behavior](https://github.com/phoxal/library/blob/741c491df9feb9c0f8b9f60ce78bc9318c3ec76e/behaviors/battery-reserve/behavior.xml) reads the same Battery telemetry, enters reserve below 20%, and recovers at 30% or higher.
The System Controller exposes the resulting reserve State alongside Battery telemetry.
The shared [Depth Obstacle Behavior](https://github.com/phoxal/library/blob/741c491df9feb9c0f8b9f60ce78bc9318c3ec76e/behaviors/depth-obstacle/README.md) reads the same depth frames and reports whether the panel is within two metres.

Prepare the [managed simulation environment](https://github.com/phoxal/studio/blob/main/qualification/linux-host/README.md#run-the-integrated-studio-backend), then run the Scene from the Examples checkout.

```sh
phoxal-studio run perception/native-camera/scene.xml --steps 17
```

The report shows two fresh readings captured at 20 ms and an active **Target detected** indicator at 34 ms.
It summarizes camera dimensions, pixel format, intrinsics and timing.
The detector receives the full pixel data.

The callback carries frame references and the separate camera stream carries the pixels.

Open the saved Scenario in Studio and choose **Run Test…**. [Scenario source](scenario.xml)
Run in the viewport to check simulated illumination, Battery energy use, reserve State, and obstacle distance from the System Controller.

In Studio, open the Scene and choose **Play** to start the captured Drivers.
Pause the Run to inspect the camera previews and full reading dimensions.
This Scene uses simulated optical geometry.

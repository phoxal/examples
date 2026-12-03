# Perception calibration bench

Open [scene.xml](scene.xml), select **Play**, then pause after the first LiDAR revolution.
Open **Inspect** and expand the instruments to compare samples, timestamps and captured settings.
The Scene fixes the [Library instrument rail](https://github.com/phoxal/library/blob/741c491df9feb9c0f8b9f60ce78bc9318c3ec76e/systems/fixtures-and-terrain/perception-bench/README.md) and its [matte reference panel](https://github.com/phoxal/library/blob/741c491df9feb9c0f8b9f60ce78bc9318c3ec76e/components/fixtures-and-terrain/optical-test-target/README.md) on a common axis.

| Instrument | Expected at the 2 m panel |
| --- | --- |
| Forward Benewake TFmini-S | 1 cm steps within 6.1 cm of 2 m, with delivery 2 ms after acquisition |
| Rear Benewake TFmini-S | Fresh sample with no return |
| Slamtec RPLIDAR A1 | 32 unique azimuths per revolution, a 2 m forward return within the 1% error envelope and a miss beyond the panel edge |
| RealSense D435 depth | A center pixel of 2002 mm after native disparity quantization, with zero outside the target |
| RealSense D435 RGB | An orange center from the CAD material and slate background outside the panel |

The headless `phoxal run` command also reports acquisition, delivery and expiry timestamps in nanoseconds.
The headless test measures bounds and mass from the captured CAD Systems and checks repeatable sensor samples with seed 7 and different samples with seed 11.
The [near-limit Scene](../camera-inspection/README.md) uses the same Library instruments and panel to compare RGB with the depth blind zone.


## Comparing physical hardware

Use the same target size, nominal mount offsets and measured optical distances as the Scene.
For the TFmini-S, compare repeated returns from a diffuse reference target at 2 m, then move the target inside 0.1 m and record invalid returns.
Record component output values and read timestamps separately so variation and transport delay can be compared independently.
For the A1, record a fixed sweep with a marked forward direction and a moving-target sweep.
Compare the fixed directions after resampling at 11.25° and use the moving trace to characterize sweep distortion.
For the D435, record a depth and RGB frame at 2 m and repeat the near panel at 0.22 m.
Compare the depth units and clipping, registration between the two streams, and the fraction of missing pixels with the camera's resolution and exposure recorded.
The simulation tests cover the modeled cases above.
Physical measurements are the reference for fitting noise, delay, reflectivity and image response.

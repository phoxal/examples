# Camera inspection at the near limit

This [Scene](scene.xml) uses the [perception rail](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/systems/fixtures-and-terrain/perception-bench/README.md) with two occurrences of the [matte reference panel](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/components/fixtures-and-terrain/optical-test-target/README.md).
The near panel sits 0.22 m ahead of the D435 depth origin and to the left of the far reference panel.
The close card is visible to the D435 RGB camera.
In depth, the corresponding region has no return because the card is inside the 0.28 m minimum Z.
The farther card remains visible beside it.

Open the Scene in Studio, play and pause, expand **Perception bench instruments → RealSense D435** in the Run Inspector, and select each stream.
The captured model details show clipping distances, focal lengths and the depth stream's stereo parameters.
The headless test checks the near miss, far depth and RGB color on the same mounted [D435 Component](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/components/sensing/realsense-d435/README.md).

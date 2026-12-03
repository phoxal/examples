# Spring carriage

The carriage [System](system.xml) anchors the base of its local [Component](carriage/component.xml), which owns both Solids, their linear Joint, and the Encoder and Battery.
The carriage has a fixed base, a freely moving linear Joint and a spring that pulls the slider from 0.15 m toward its 0.04 m rest position.
The Joint has viscous damping and compliant stops inside its hard travel limits.
The spring uses passive physics.
The Battery supplies only the Encoder.

Open [scene.xml](scene.xml) and play the Scene.
Pause and use single-step to watch the carriage settle.
Select `carriage/mechanism/slide` in Run data to compare the true Joint position with the Encoder measurement.
The Encoder adds a 1 mm bias and up to 0.2 mm of seeded noise before quantization and reports the sample 4 ms later.
Reset reproduces the seed and the complete initial state.

Studio’s engine qualification runs this exact Scene twice and checks the position, measured range, sampled time and scheduled delivery.

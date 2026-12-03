# ESP32 blue LED bench

Open either Scenario in Studio and choose **Run Test… → Run in Viewport**.
The bench contains a breadboard, a diffused blue LED and an ESP32-DevKitC V4.
The ESP32 runs the [blink Behavior](https://github.com/phoxal/library/blob/741c491df9feb9c0f8b9f60ce78bc9318c3ec76e/behaviors/blink/behavior.xml) on its virtual Host.
The LED Component exposes the SDK Light ports and maps them to its simulated emitter.
A simulated power supply funds the LED and Host.

| Scenario | What the test checks |
| --- | --- |
| [Dark Bench](scenario.xml) | The LED toggles every second. Probes on the breadboard check both the light near the die and the weaker light to the side. |
| [Cast Shadow](shadow.scenario.xml) | The ESP32 PCB blocks the LED at one point on the breadboard. A second probe along the edge still receives light. |

Use **View → World lighting…** in setup to preview the sun direction, illuminance, shadows, ambient light, sky brightness and camera exposure.
Azimuth is measured from world +X toward +Y and elevation is measured up from the horizontal plane.
Turn off Grid and World axes in **View** for an unobstructed look at the breadboard.

The tests measure the modeled direct illumination and collider occlusion using fixed-time snapshots.
The viewport renders the light and geometric shadows on the visual meshes.

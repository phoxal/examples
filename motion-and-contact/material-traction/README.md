# Physical material traction

Three identical rubber sleds start on a 34° slope with dry, wet and icy asphalt.
Each lane assigns a physical material from the track's catalog.
All three sleds share one Component definition, shape, Rubber material and starting conditions.
Gravity produces the slide and the fixed track keeps each lane stationary.

| Lane | Authored friction | Effective friction against Rubber at 1.10 |
| --- | --- | --- |
| Asphalt - Dry | 0.90 | 0.995 |
| Asphalt - Wet | 0.35 | 0.620 |
| Asphalt - Icy | 0.03 | 0.182 |

The example uses illustrative coefficients chosen to demonstrate different traction on the same incline.
The assertions use actual Solid-pair contact and downslope displacement measured at 0.8 s of logical time.

Open [scenario.xml](scenario.xml), then choose **Run Test… → Run in Viewport** to watch the three sleds.
Select the track or sled in the Run Inspector to see the captured material.
Open [the track Component](track/geometry/component.xml) and select a material under **Structure → Materials** to see which lanes use it.
Change a lane's assignment in the Solid editor under **Physics**.
To try shared editing, select **Rubber** in the [sled Component](sled/geometry/component.xml), change its friction, and rerun the Scenario.
Every sled occurrence uses the saved Rubber definition on the next Run.

```sh
phoxal-studio test motion-and-contact/material-traction/scenario.xml --seed 7,11 --report /tmp/phoxal-traction.json
```

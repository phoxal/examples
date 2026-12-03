# Rolling across a continuous pitch ramp

The [Scene](scene.xml) places a [shielded SKF 608 bearing](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/components/motion-and-mechanics/skf-608-2z/README.md) on a [15° continuous pitch ramp](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/components/fixtures-and-terrain/continuous-ramp/README.md).
Both parts are linked CAD-backed Library Components.
The bearing rolls down the first slope, crosses the low section and climbs the second slope.
The fixed triangle mesh preserves the low section and joins the adjacent triangles so the bearing can cross the mesh edges.
A convex hull would span the valley.

Open the Scene in Studio and play it.
Pause near the bottom and select the bearing to inspect its tangential speed and contact.
The test checks that the bearing crosses the low section at the correct height, climbs the far side, and follows the same timing after Reset.


## Dry and wet asphalt

Open [Rolling between dry and wet asphalt](asphalt.scene.xml) and enable Play.
The same bearing rolls down the gently tilted [asphalt test track](https://github.com/phoxal/library/blob/dc0f17f4ce0c8931cc29aa67d5244161389ddfd1/components/fixtures-and-terrain/asphalt-test-track/README.md).
Pause before or after the line between the finishes and select the bearing.
**Contacts → Contact groups** shows the region, material and solver friction for the latest interval.
The automated test checks that a bearing crosses the seam and that a locked bearing retains more sliding speed under lower wet friction.

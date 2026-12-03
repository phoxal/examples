# Independent Scenario basics

This schema 1 [Scenario](scenario.xml) drops a cube onto Ground and checks where it settles after 0.6 logical seconds.
The linked [Scene](scene.xml) owns the environment and the cube placement.
The [Project System](system.xml) resolves its primary body through a [local Component](components/cube/component.xml) that owns one Solid.
The async Rust test under `tests/settle` uses a `world` handle to request the cube's observed pose, contact, and velocity until the 0.6 s boundary.
The test can use privileged physics truth independently of the modeled sensors available to Drivers.

From the Examples checkout, run:

~~~sh
phoxal-studio test getting-started/scenario-basics/scenario.xml --seed 7,11 --report /tmp/settle.json
phoxal-studio test getting-started/scenario-basics --all --report /tmp/settle-all.json
~~~

In Studio, open `scenario.xml` and select `settle` with **Run Test…**.
**Open Code** opens the authored Rust in the configured editor with bindings prepared in the build cache.
**Run in Background** prepares and executes the test in the background.
**Run in Viewport** opens the independent captured world with Pause, Step and Return to setup.
**Results** shows the current assertions, capture metadata and scoped Driver logs, with JSON export.
Open [the Project](project.xml) to open the default Scene and play the cube setup freely.

The cube's Solid origin settles near 0.05 m above Ground, within the authored 2 mm tolerance.
Each seed uses fresh physics, logical time, guest state and authority.
Omitting `--seed` uses the configured world seed.
Reports distinguish a passing test, assertion failure, logical timeout, preparation failure, cancellation, bounded program/runtime faults and unfinished code.
A test needs a meaningful passing assertion to report success.
Changing a participating source updates the world on the next successful Restart.
Reset uses the retained world and binary.

The [Rover Scenario](../../robotics/controlled-rover/README.md#independent-drive-scenario) demonstrates typed public commands and queries across a powered boundary.
The [physical-input Scenario](../../robotics/scenario-interventions/README.md) exercises a modeled Button, initial placement and virtual Host retirement.

## Passive runtime occurrences

Open [Passive runtime occurrences](runtime-occurrences.scenario.xml) and select **Run Test… → Run in Viewport**.
The Scenario references a passive Parcel Component through `<spawn_template>`.
The async Rust test uses typed resources for the Parcel template and the Scene's **Parcel drop**, **Parcel copy**, and **Parcel inspection** Frames.
To change an intervention's location, open the linked Scene, select the corresponding Frame in **Structure**, choose **Edit Frame…**, and save before running the Scenario again.
The Scene starts with its cube.
The test awaits a spawn, observes the parcel landing, clones it, moves the first parcel and then removes both copies.
Pause during the test to select either copy under **Spawned bodies** in **Structure** and open its **Run data**.
Use **Frame all** in the viewport to see the cube and both parcels.
The Scene cube remains available for Free Play.
The same Scenario runs headlessly and records each intervention in its JSON report.

~~~sh
phoxal-studio test getting-started/scenario-basics/runtime-occurrences.scenario.xml --seed 7,11 --report /tmp/runtime-occurrences.json
~~~

Run a parameter sweep to repeat each seed across captured environment settings.
The report records the parameters, per-case configuration identities, and the minimum and maximum final positions observed across seeds for each parameter combination.

~~~sh
phoxal-studio test getting-started/scenario-basics/scenario.xml --seed 7,11 --gravity-scale 0.75,1.25 --ground-friction 0.35,0.9 --report /tmp/settle-sweep.json
~~~

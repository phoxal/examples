# Closed-loop carriage

A captured Driver requests 0.18 m/s for the first half-second, then holds a 0.11 m position against a passive spring.
At four seconds the Driver stops refreshing the target.
The target expires, the motor effort returns to zero and the spring brings the carriage toward its rest position.
The authored response represents an illustrative motor and 80% efficiency.

Open [scene.xml](scene.xml), choose **Play**, and select **Carriage travel** under **mechanism** in **Structure**.
Use **Run data → Actuation** to compare the target, actual motion, work and electrical activity.
Pause and step to inspect the switch from velocity to position or the release at four seconds.
Open [component.xml](component.xml) and edit **Carriage travel → Actuation → Closed-loop control** to change the gains.

```sh
phoxal-studio run motion-and-contact/closed-loop-carriage/scene.xml --steps 1000
```

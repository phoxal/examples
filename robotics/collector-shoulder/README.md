# Collector shoulder bench

Open [Collector shoulder](scenario.xml) in Studio and choose **Run Test → Run in Viewport**.
The [System](system.xml) runs the existing Joint Position Behavior against a vertical Bench 12 V DC Gearmotor.
The motor drives a link with the Library vacuum tool mounted on it.
The bench supplies the Host and power so the [arm Component](https://github.com/phoxal/library/blob/741c491df9feb9c0f8b9f60ce78bc9318c3ec76e/components/end-effectors/collector-arm/component.xml) can reuse those resources from a robot instead.

The Scenario checks two signed angle targets against the encoder and the physical positions of the link and cup.
It also verifies that an out-of-range target is ignored and that a short request expires while the link is still in motion.
The test holds a modeled tool mass on a fixed bench in standard gravity.
The same arm is mounted in the [Mobile collector](https://github.com/phoxal/library/blob/741c491df9feb9c0f8b9f60ce78bc9318c3ec76e/systems/robots/mobile-collector/README.md).
Payload capture and physical actuator calibration remain open.

```sh
phoxal-studio test robotics/collector-shoulder/scenario.xml --seed 1 --seed 7 --report /tmp/phoxal-collector-shoulder.json
```

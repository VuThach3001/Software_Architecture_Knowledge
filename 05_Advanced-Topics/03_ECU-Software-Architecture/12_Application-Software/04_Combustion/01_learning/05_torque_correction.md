---
id: ecu-asw-combustion-n-05-torque-correction
title: "Torque correction: the toothed-wheel correction behind it"
kind: concept
packages: [NeoTWCor, NeoCmbCtl, NeoMisfDet, NeoEpm]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.1" }
  code:
    - { package: NeoTWCor, path: "NeoTWCor/NeoTAA_Ctl/neotaa_ctl.c" }
    - { package: NeoTWCor, path: "NeoTWCor/NeoTAA_Adap/neotaa_adap.c" }
    - { package: NeoCmbCtl, path: "NeoCmbCtl/NeoTrqInrCtl_Gov/neotrqinrctl_gov.c" }
status: draft
---

# Cornell Notes

## Topic: Torque correction: the toothed-wheel correction behind it

### Cue Column
- What does the package `NeoTWCor` really correct?
- How large is the speed error from one tooth that is slightly out of place?
- How can software separate a wheel error from the ripple of the combustion?
- Who uses the corrected tooth times?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    W["Toothed wheel<br/>with small errors"] --> T["Tooth times"]
    T --> C["Toothed-wheel<br/>correction"]
    C --> S["Clean speed<br/>signal"]
    S --> Q["Estimated<br/>torque"]
    Q --> K["Torque<br/>correction"]
    classDef phy fill:#e0e0e0,color:#222222
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    class W,T phy
    class C,S,Q,K app
```
*A torque can only be corrected as well as it is known. The chain starts at the teeth of the crankshaft wheel.*

The name `NeoTWCor` looks like "torque correction". The folder contents say something else: the components
learn and correct the **toothed wheel**. The torque correction itself is in `NeoCmbCtl` ([note 01](01_combustion_control.md)). This
note explains the wheel correction and shows why the torque depends on it.

The crankshaft carries a wheel with teeth at equal distances. A **gap** of missing teeth marks one position
of the shaft. A sensor gives a pulse per tooth, and the ECU measures the time between two pulses:

`speed = tooth angle / tooth time`

The formula expects that every tooth angle is exact. A real tooth can sit a few hundredths of a degree
too early or too late. The time to this tooth is then wrong although the shaft turns evenly, and the
software calculates a jump in the speed that never happened.

The error belongs to the *part* and returns at the same tooth in every revolution. So it can be learned.
AUTOSAR counts the acquisition of the crankshaft signal to engine speed and position
(`EXP_AIPowertrain` 5.3.1).

#### 2. In the Reference Package

`NeoTWCor` has three C files. The prefix of its components means **tooth angle adaptation**.

| Component | Job | Task |
|---|---|---|
| `NeoTAA_Ctl` | Records tooth times, hands over the correction | `NeoTask_SyncS0`, `NeoTask_SyncS1` |
| `NeoTAA_Adap` | Calculates the angle error of each tooth | 100 ms |

The first two divide the work by time: the recording must follow the crankshaft, the calculation may be
slow.

##### Record fast, calculate slowly

```mermaid
sequenceDiagram
    participant E as NeoEpm
    participant C as NeoTAA_Ctl
    participant A as NeoTAA_Adap
    participant N as Non-volatile memory
    C->>E: read tooth times
    Note over C: two crankshaft revolutions
    C->>A: recording is complete
    Note over A: small steps, one part per call
    A->>N: store the angle errors
    A->>C: calculation is finished
    C->>E: write the correction table
    Note over E: tooth times can be read corrected
```
*The two components pass a state variable to and fro. The driver holds the correction, not each user.*

Two revolutions are one full working cycle of a four-stroke engine, so every cylinder fires exactly once
in a recording.

##### How the wheel error is isolated

A recording contains three effects: the wheel error, a slow speed change and the ripple of the
combustions. `NeoTAA_Adap` removes the last two:

1. Remove the speed change over the recording.
2. Smooth the surroundings of the gap, so that it does not disturb the next step.
3. Calculate the part of the signal that has the rhythm of the combustions, and subtract it. This is a
   discrete Fourier transform, as in [note 02](02_combustion_estimation.md). There the ripple is the
   wanted signal. Here it is the disturbance.
4. Undo the smoothing and compare each tooth time with the average.
5. Turn the time error into an angle error.
6. Filter the result over several recordings and store it.

The work is cut into small portions. Each call in the 100 ms task handles a limited number of teeth. So
the calculation never blocks the processor for long.

This note explains the principle and the place of each step. When a project records, and which
recordings it uses, is not part of it.

##### Who uses it

`NeoTAA_Ctl` writes the table to the engine position driver. A user then asks the driver for a tooth time
and states whether it wants the corrected value. The raw time stays available too. A function that looks
at the ripple can ask for the clean signal.

From there the way to a torque correction is short: tooth times → estimated torque
([note 02](02_combustion_estimation.md)) → `NeoCmbSig_CoorrTq` → `NeoTrqInrCtl_Gov` → main injection quantity.

The misfire chain in [note 04](04_misfire_detection.md) learns its own factor per *segment*. Do not mix them up:

| | `NeoTAA_Adap` | `NeoMisfDet_SegTiAdpn` |
|---|---|---|
| Unit of learning | Each tooth | Each segment |
| Learned value | Angle error | Correction factor |
| Place of use | Engine position driver | Only inside `NeoMisfDet` |

#### 3. Worked Example

All numbers are invented. The wheel has one tooth every 6°. The engine turns at 2,000 rpm, which is 12°
per millisecond. One tooth sits 0.06° too late.

**Error of one tooth time.** The correct time is 6 / 12 = 0.5 ms = 500 µs. The late tooth adds
0.06 / 12 = 0.005 ms = 5 µs.

- Measured time: 505 µs. Calculated speed: 2,000 × 500 / 505 = **1,980 rpm**.
- The next interval is too short: 495 µs. Calculated speed: 2,000 × 500 / 495 = **2,020 rpm**.

In note 02 the ripple of a whole combustion had an amplitude of 10 rpm. The single tooth error of 20 rpm
is larger than the signal that carries the torque.

**With correction.** The learned angle error is +0.06°. At this speed it is worth 5 µs. 505 − 5 = 500 µs,
and the speed is 2,000 rpm again.

**Why learn an angle and not a time?** At 1,000 rpm the shaft turns 6° per millisecond. The same tooth error is
now 0.06 / 6 = 0.01 ms = 10 µs. The time error has doubled, but the angle error is still 0.06°. The angle
is a property of the wheel, so it is the right value to store.

#### 4. Elsewhere

A more precise wheel makes the correction smaller, but it costs money for every engine. Some
manufacturers measure the finished engine once at the end of the production line and store the result.
This is precise at the beginning, but a repair with a new wheel needs a new measurement.

For control tasks that need only the mean speed, a simpler answer is enough: average over a whole
revolution. All tooth errors of a wheel then add up to zero. The price is a slow signal without any
ripple, so torque and misfire cannot be seen in it.

**Related**
- [01 · Combustion control](01_combustion_control.md)
- [02 · Combustion estimation](02_combustion_estimation.md)
- [04 · Misfire detection](04_misfire_detection.md)
- [Combustion system packages](../../../18_Package-Atlas/03_Combustion-System/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->

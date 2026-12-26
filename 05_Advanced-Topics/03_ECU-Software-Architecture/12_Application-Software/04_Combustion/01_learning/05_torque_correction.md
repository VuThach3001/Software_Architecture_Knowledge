---
id: ecu-asw-combustion-n-05-torque-correction
title: "Torque correction: the toothed-wheel correction behind it"
kind: concept
packages: [NeoTWCor, NeoCmbEst, NeoCmbCtl, NeoInjSys, NeoEpm]
sources:
  spec:
    - { release: R19-11, document: EXP_AIPowertrain, section: "5.3.1" }
  code:
    - { package: NeoTWCor, path: "NeoTWCor/NeoTAA_Ctl/neotaa_ctl.c" }
    - { package: NeoTWCor, path: "NeoTWCor/NeoTAA_Adap/neotaa_adap.c" }
    - { package: NeoCmbCtl, path: "NeoCmbCtl" }
status: reviewed
---

# Cornell Notes

## Topic: Torque correction: the toothed-wheel correction behind it

### Cue Column
- What does the package `NeoTWCor` really correct?
- How large is the speed error from one tooth that is slightly out of place?
- Why does averaging many revolutions show the error of the wheel?
- Where should a correction be applied: at the source or at each user?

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

`NeoTWCor` has two main components. The prefix of its components means **tooth angle adaptation**.

| Component | Job |
|---|---|
| `NeoTAA_Ctl` | Controls the adaptation and connects it with the tooth times |
| `NeoTAA_Adap` | Calculates the angle errors |

```mermaid
flowchart LR
    E["NeoEpm<br/>tooth times"] <--> C["NeoTWCor<br/>tooth angle<br/>adaptation"]
    E --> T["NeoCmbEst<br/>combustion<br/>estimation"]
    T --> K["NeoCmbCtl<br/>torque control"]
    K --> I["NeoInjSys<br/>fuel quantity"]
    classDef app fill:#cfe8ff,stroke:#4a7fa5,color:#152f43
    classDef cd fill:#fff3b0,color:#152f43
    class C,T,K,I app
    class E cd
```
*The path from a tooth to a torque correction. `NeoTWCor` works at the first step only.*

The rest of this part explains the general method. How and when the product learns is not part of this note.

##### Three effects in one signal

The time of a tooth contains more than the error of the wheel. The effects can be separated, because each one has its own rhythm:

| Effect | Rhythm |
|---|---|
| Error of the wheel | The same at the same tooth in **every** revolution |
| Ripple of the combustions | Repeats with the combustions. In a four-stroke engine, a cylinder fires in every second revolution |
| Speed change by the driver | No rhythm, a slow trend |
| Noise | Random |

A textbook method uses this in four steps:

1. **Choose a quiet moment.** The trend is small when the speed is nearly constant. The ripple is small when no fuel is injected, for example
   when the car rolls with the accelerator released.
2. **Compare** each tooth time with the time that an exact tooth would have at this speed.
3. **Average** over many revolutions. The random parts cancel each other. The error of the wheel stays.
4. **Convert** the time error into an angle error and store it.

If a quiet moment is rare, the ripple can also be removed by calculation. A Fourier transform finds the part with the
rhythm of the combustions, as in [note 02](02_combustion_estimation.md). There the ripple is the wanted signal. Here it is the disturbance.

##### Record fast, calculate slowly

The recording must follow the teeth, and at high speed they come quickly. The calculation has no hurry: a wheel does not change from one
minute to the next. So it is good practice to separate the two. A short part collects the times. A slow part calculates in small portions
and never blocks the processor for long. Between them, a clear sign must say when a recording is complete, so that nobody reads half of it.

##### At the source or at each user?

A learned correction can be applied at two places:

| Place | Good | Weak |
|---|---|---|
| Once, at the source of the tooth times | All users see the same clean signal | A wrong correction reaches all users |
| In each user | Each user takes the correction that fits its own signal | The same work is done several times |

Some functions do not need single teeth. [Misfire detection](04_misfire_detection.md) works with the time of a whole segment. There the error of
the segment matters, which comes only from the teeth at its two ends.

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

**Learn it.** The times of this tooth in five revolutions at 2,000 rpm are 507, 503, 506, 504 and 505 µs. A single value can be wrong by
2 µs. The average is 2,525 / 5 = 505 µs. The difference to 500 µs is 5 µs, and 0.005 ms × 12° per ms = **0.06°**.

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

---
id: ecu-asw-fuel-and-injection-n-02-injection-setpoints
title: Injection setpoints
kind: concept
packages: [NeoInjSet, NeoInjSys]
sources:
  code:
    - { package: NeoInjSet, path: "NeoInjSet/NeoInjCrv_Co/neoinjcrv_co.c" }
    - { package: NeoInjSet, path: "NeoInjSet/NeoInjCrv_MI1Set/neoinjcrv_mi1set.c" }
    - { package: NeoInjSet, path: "NeoInjSet/NeoInjCrv_MI1Cor/neoinjcrv_mi1cor.c" }
    - { package: NeoInjSet, path: "NeoInjSet/NeoInjCrv_MI1AddCor/neoinjcrv_mi1addcor.c" }
    - { package: NeoInjSet, path: "NeoInjSet/NeoInjCrv_PiISet/neoinjcrv_piiset.c" }
    - { package: NeoInjSet, path: "NeoInjSet/NeoInjSys_CorLib/neoinjsys_corlib.c" }
    - { package: NeoInjSet, path: "NeoInjSet/NeoInjSys_Co/neoinjsys_co.c" }
    - { package: NeoInjSys, path: "NeoInjSys/NeoInjCrv_MI1/neoinjcrv_mi1.c" }
status: draft
---

# Cornell Notes

## Topic: Injection setpoints

### Cue Column
- What is the injection pattern?
- Why does a correction need both a value and a factor?
- Why is the pattern decided every 20 ms and not for each combustion?
- What happens to the set points when the operating mode changes?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  N["Speed and load"] --> B["Base map"]
  N --> V["Correction map<br/>how much?"]
  T["Temperature,<br/>air pressure"] --> F["Factor 0 to 1<br/>how strongly?"]
  V --> X(("×"))
  F --> X
  B --> P(("+"))
  X --> P
  P --> S["Set point"]
  classDef app fill:#cfe8ff,color:#152f43
  class N,B,V,T,F,X,P,S app
```
*The base map describes the warm engine. The environment only adds a weighted correction.*

A **set point** is a desired value. For injection the main set points are the pilot quantity, the distance between pilot and main,
and the start angle of the main injection. The best values are found on a test bench and stored in maps over
engine speed and load.

The bench engine is warm, and the air there is normal. A cold engine needs other values. One full map for every temperature
would need too much memory and bench time. The usual solution has two parts:

- The **correction value** comes from a map over speed and load. It is the change at full effect.
- The **factor** comes from the environment, for example the engine temperature. It says how much of the change is applied.

$$\text{set point} = \text{base} + \text{factor} \cdot \text{correction value}$$

The **injection pattern** is the answer to an earlier question: which pulses exist at all in this cycle? Only then does
it make sense to calculate their values.

#### 2. In the Reference Package

`NeoInjSet` has 21 C files. The folder names show the structure directly. For each kind of pulse there are three
components:

| Ending | Example | Content |
|---|---|---|
| `Set` | `NeoInjCrv_MI1Set` | Base values from maps; for the main injection also the earliest allowed start |
| `Cor` | `NeoInjCrv_MI1Cor` | Correction for the environment |
| `AddCor` | `NeoInjCrv_MI1AddCor` | Further additions, a place where projects differ |

If you know the main injection (`MI1`), you can find your way in the pilot injection (`PiI`) too.

Shared parts exist only once:

- `NeoInjSys_CorLib` contains the correction method of part 1. It has one function for factors and others for values. The
  inputs are air pressure, air temperature and engine temperature.
- `NeoInjSys_Co` selects which temperature sensors the injection uses. The choice is a calibration
  parameter. So the correction code does not depend on where a sensor is fitted.
- `NeoInjCrv_Co` is the **injection coordinator**. It decides the pattern.

The "load" axis of the maps is called the *leading parameter*. It can be a torque or a quantity. A torque-based
system uses the torque.

##### Set points are not the end

```mermaid
flowchart TB
  C["NeoInjCrv_Co<br/>pattern"] --> R
  subgraph I["NeoInjSet"]
    C
    M["Set, Cor, AddCor<br/>present mode"]
    N["Set, Cor, AddCor<br/>next mode"]
  end
  M --> R["NeoInjSys<br/>ramp between the modes"]
  N --> R
  R --> O["Quantity and start<br/>of each pulse"]
  classDef app fill:#cfe8ff,color:#152f43
  class C,M,N,R,O app
```
*`NeoInjSet` mainly offers values. `NeoInjSys` selects, blends and limits them.*

An engine has several **operating modes**, and each mode has its own maps. A sudden change of maps would give a
jerk or a noise. During a change, `NeoInjSys` gets the values for the present and for the next mode and moves from one to the other with
a ramp. [Engine coordination](../../06_Engine-Coordination/README.md) explains who starts the change.

##### Decide slowly, apply quickly

The coordinator runs in the 20 ms task `NeoTask_C0_Q1_20ms`. The pulses are calculated in `NeoTask_SyncS1` and `NeoTask_SyncS0`, once per
combustion. The reason is computing time. The decision has many inputs, and most of them change slowly. At high speed there
would be little time to repeat it for every combustion.

A second process of the coordinator runs in `NeoTask_SyncS1`. It copies the latest decision into engine-synchronous variables and
adapts it to the present cylinder. This gives two benefits:

1. The main part of the decision does not load the engine-synchronous tasks.
2. All pulses of one combustion can use the same pattern, even if the 20 ms task decides again in between.

The coordinator also respects technical limits. The high-pressure pump must be able to replace the fuel, and
the power stage must be able to recharge between the pulses.

##### Where to calibrate

Each component folder has a description file with its parameters (`..._neoparvar.xml`). Most have a second file with first values
(`..._confdata.xml`). The real maps belong to the project and are set with a calibration tool.

#### 3. Worked Example

The example of note 01 used 4 mg for the pilot and 6° before TDC for the main start. Here is where they come from. All numbers are
**invented**. The operating point is 2,000 rpm and 160 Nm. The engine is at 80 °C, not fully warm.

**Base values.** The maps have points at 1,500 and 2,500 rpm. 2,000 rpm lies in the middle.

| Set point | At 1,500 rpm | At 2,500 rpm | Interpolated |
|---|---|---|---|
| Pilot quantity | 2 mg | 4 mg | 3 mg |
| Main start before TDC | 4° | 6° | 5° |

**Factor.** The curve falls from 1 at 20 °C to 0 at 100 °C:

$$f = \frac{100 - 80}{100 - 20} = 0.25$$

**Correction.** At full effect the pilot grows by 4 mg, and the main injection starts 4° earlier.

| Set point | Base | Factor · value | Result |
|---|---|---|---|
| Pilot quantity | 3 mg | 0.25 · 4 = 1 mg | **4 mg** |
| Main start before TDC | 5° | 0.25 · 4 = 1° | **6°** |

6° before a TDC at 360° is 354°. These are the values of note 01.

**Change of mode.** Suppose the next mode wants 8 mg for the pilot. The ramp stands at 25 %. Then the
pilot gets 0.75 · 4 + 0.25 · 8 = 5 mg.

**Slow and fast.** Three cylinders fire three times in two turns. At 2,000 rpm this is one combustion every 20 ms, so there is about one
decision for each combustion. At 4,000 rpm a combustion comes every 10 ms. Each decision then serves
two combustions, and about half of the computing time for it is saved.

#### 4. Elsewhere

| Method | Strength | Weakness |
|---|---|---|
| Base map plus weighted corrections | Easy to understand and to calibrate | Corrections can overlap in unexpected ways |
| Physical or statistical model | Fewer maps, covers unusual combinations | Harder to check and needs more computing time |
| Control with cylinder pressure | Reacts to the real combustion | Needs a sensor in the cylinder |

A small engine controller without operating modes needs only one set of maps and no ramp. The three-part structure (base, environment,
additions) is still useful there.

**Related**
- [01 · Injection system pulses](01_injection_system_pulses.md)
- [03 · Injection corrections](03_injection_corrections.md)
- [Engine coordination](../../06_Engine-Coordination/README.md)
- [OS and scheduling](../../../09_OS-and-Scheduling/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->

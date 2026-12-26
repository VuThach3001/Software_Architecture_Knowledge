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
status: reviewed
---

# Cornell Notes

## Topic: Injection setpoints

### Cue Column
- What is the injection pattern?
- Why does a correction need both a value and a factor?
- Why can the pattern be decided more slowly than the values of each pulse?
- Why is a sudden change between two sets of maps a problem?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  N["Speed and load"] --> B["Base map"]
  N --> V["Correction map<br/>how much?"]
  T["Environment,<br/>e.g. temperature"] --> F["Factor 0 to 1<br/>how strongly?"]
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
would need too much memory and bench time. A textbook solution has two parts:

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
| `Set` | `NeoInjCrv_MI1Set` | Base values |
| `Cor` | `NeoInjCrv_MI1Cor` | Corrections |
| `AddCor` | `NeoInjCrv_MI1AddCor` | Further additions, a place where projects differ |

If you know the main injection (`MI1`), you can find your way in the pilot injection (`PiI`) too.

Shared parts exist only once:

- `NeoInjSys_CorLib` is a small library for the correction components.
- `NeoInjSys_Co` prepares inputs that several components need.
- `NeoInjCrv_Co` is the **injection coordinator**. The pattern is its job.

A shared preparation of inputs is a good habit. If a project fits a sensor at another place, only one component changes, and all
corrections still work with the same value.

##### Set points are not the end

```mermaid
flowchart LR
  subgraph I["NeoInjSet"]
    C["NeoInjCrv_Co<br/>pattern"]
    M["Set, Cor, AddCor<br/>values for each pulse"]
  end
  C --> R["NeoInjSys<br/>quantity and start<br/>of each pulse"]
  M --> R
  R --> H["NeoInjHyd<br/>duration"]
  classDef app fill:#cfe8ff,color:#152f43
  class C,M,R,H app
```
*`NeoInjSet` offers a pattern and values. `NeoInjSys` makes the pulses of one combustion from them.*

An engine can have several **operating modes**, for example normal running and a mode that heats the exhaust system. Each mode can have its
own maps. A sudden change of maps would give a jerk or a noise. The general remedy is a **ramp**: for a short time the software mixes the
old and the new value and moves the share from 0 to 1. [Engine coordination](../../06_Engine-Coordination/README.md) is the place
where modes are coordinated.

##### Decide slowly, apply quickly

Two questions have different speeds:

| Question | How fast do its inputs change? | Suitable raster |
|---|---|---|
| Which pulses exist? | Temperatures and modes change in seconds | A slow time task is enough |
| Which values has this pulse? | Speed and load change from one combustion to the next | Once per combustion |

The advantage of the split is computing time. At high speed a combustion follows the next one quickly, and there is little time for a long
decision. The split also has a trap: a slow task can change the pattern in the middle of a combustion. The pilot would then follow the old
pattern and the main injection the new one. The general answer is a **copy**: take over the latest pattern once per combustion and use this
copy for all its pulses. Which rasters a project uses is its own choice.

A pattern must also be technically possible. The pump must be able to replace the injected fuel, and the pulses must not come
too close to each other.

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

**Slow and fast.** Three cylinders fire three times in two turns. At 2,000 rpm this is one combustion every 20 ms. Assume that the pattern is
decided every 40 ms. Each decision then serves two combustions. At 4,000 rpm a combustion comes every 10 ms, and one decision serves
four of them. Three quarters of the computing time for it are saved.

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

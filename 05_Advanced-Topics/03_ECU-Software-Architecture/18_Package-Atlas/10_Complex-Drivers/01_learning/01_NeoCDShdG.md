---
id: atlas-complex-drivers-n-01-neocdshdg
title: "NeoCDShdG — the shared timer library of the complex drivers"
kind: package
packages: [NeoCDShdG, NeoInjVlv, NeoESVlv, NeoDosCpt, NeoEpm, Mcal, NeoConf]
sources:
  spec:
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "7.3.1" }
  code:
    - { package: NeoCDShdG, path: "NeoCDShdG" }
    - { package: NeoCDShdG, path: "NeoCDShdG/NeoCDShdG_GTMLib" }
    - { package: NeoConf, path: "NeoConf/NeoCDShdG" }
status: reviewed
---

# Cornell Notes

## Topic: NeoCDShdG — the shared timer library of the complex drivers

### Cue Column
- Why is the standard PWM driver not enough for an injector pulse?
- Which part of the work is done outside the main CPU?
- Which complex driver does not use this library?
- What does the project configure for a library?

### Notes Section

#### 1. Essence
A PWM driver repeats the same pulse again and again. An injector or a fast valve needs something else: a **list of events**, each at an exact
time or crank angle. Modern timer modules have small programmable cores that can work through such a list without the
CPU. General topic: [IO Hardware Abstraction and CDD](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoCDShdG` is a helper library, not a driver for one actuator. It lets several complex drivers write event lists for the
channels of the timer module and read back measured edges. It also contains the programs that execute the lists.

| Question | Answer |
|---|---|
| Why no standard MCAL driver? | The standard PWM and capture interfaces have no list of single events with time *and* angle |
| Which hardware part does it own? | None. It brings two programs for the small cores of the timer module. The channels belong to its callers |
| Who gives it its set points? | Nobody. The calling driver passes ready times and angles |

##### Position
Cluster *Complex Drivers*. The library lies below the actuator drivers and above `neo_Gtm`, the timer driver of `Mcal`.

```mermaid
flowchart TB
  INJ["NeoInjVlv<br/>injectors"]
  ESV["NeoESVlv<br/>fuel supply valve"]
  DOS["NeoDosCpt<br/>dosing"]
  LIB["NeoCDShdG<br/>event lists"]
  EPM["NeoEpm<br/>converts time to angle"]
  GTM["Mcal<br/>neo_Gtm"]
  HW["Timer module<br/>with small cores"]
  INJ --> LIB
  ESV --> LIB
  DOS --> LIB
  LIB --> EPM
  LIB --> GTM
  GTM --> HW
  classDef cdd fill:#fff3b0,color:#3a3000
  classDef mcal fill:#ffd6d6,color:#512321
  class INJ,ESV,DOS,LIB,EPM cdd
  class GTM,HW mcal
```
*Three drivers share one library. `NeoEpm` is on the other side: the library calls it, not the other way round.*

##### Folder tree
| Module folder | Role | Open it when you ask |
|---|---|---|
| `NeoCDShdG_GTMLib` | The library with its output and input functions | How does a driver add an event? How does it read an edge? |
| `__NeoCDShdG` | Component description of the package | Which component does the build see? |

##### Files by role
- **C files**: one for outputs, one for inputs.
- **Headers**: types, flags of an event, and inline functions. Many callers use only these inline functions.
- **Programs for the timer core**: two assembly files, one for outputs and one for inputs. They do not run on the main CPU.
- **Shared constants**: C code and assembly code include the same definitions, so both sides agree about every flag.

##### Configuration and generated output
| What | Where |
|---|---|
| Registration of the two programs at the timer driver | `NeoConf/NeoCDShdG`, as values for `neo_Gtm` |
| Channels, buffers and interrupts | Configuration of each calling driver, also as values for `neo_Gtm` |
| Generated output | None of its own. It appears in the timer tables of `Mcal` |

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| Called by | `NeoInjVlv` | Adds events to a ring buffer that runs all the time |
| Called by | `NeoESVlv`, `NeoDosCpt` | Writes a complete sequence, then starts the channel |
| Calls | `NeoEpm` | Conversion of a time into an angle |
| Calls | `neo_Gtm` in `Mcal` | Channel addresses, start and stop of a small core |

`NeoEpm` has its own program for the timer core and does not use this library.

##### Scheduling
The package has no process and no task. Its functions run in the interrupt or task of the caller. The two programs run in the timer
module, at the same time as the CPU.

##### AUTOSAR mapping
No AUTOSAR module describes such a library. The guideline for complex drivers asks a driver to use the MCAL where it can, and it accepts direct
hardware access for special needs such as real time (7.3.1). `neo_Gtm` itself is also not a standard MCAL module.

##### Related topics
- [Complex Drivers](../../../11_Basic-Software/12_Complex-Drivers/README.md): how an event is built and how the ring buffer works
- [MCAL](../../../11_Basic-Software/10_MCAL/README.md): the timer driver below
- [NeoInjVlv](05_NeoInjVlv.md), [NeoESVlv](04_NeoESVlv.md), [NeoDosCpt](02_NeoDosCpt.md): the callers

#### 4. Elsewhere
Other microcontrollers also have small programmable input and output blocks that take their data from a queue, so the CPU writes a list and the hardware keeps the time.

### Summary Section
<!-- Written by me, from memory, after practising. -->

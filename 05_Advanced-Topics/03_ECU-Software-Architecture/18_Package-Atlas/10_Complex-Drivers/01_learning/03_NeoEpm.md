---
id: atlas-complex-drivers-n-03-neoepm
title: "NeoEpm — where is the crankshaft, and how fast does it turn"
kind: package
packages: [NeoEpm, NeoCDShdG, NeoInjVlv, NeoESVlv, NeoESC, NeoIoSrv, Mcal, NeoConf]
sources:
  spec:
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "5" }
    - { release: R19-11, document: EXP_CDDDesignAndIntegrationGuideline, section: "7.3.1" }
  code:
    - { package: NeoEpm, path: "NeoEpm" }
    - { package: NeoEpm, path: "NeoEpm/NeoEpmHCrS_IntHndlr" }
    - { package: NeoEpm, path: "NeoEpm/NeoEpmSyn_CrSPos" }
    - { package: NeoEpm, path: "NeoEpm/NeoEpmSeq_EveHndlr" }
    - { package: NeoConf, path: "NeoConf/NeoEpm" }
status: reviewed
---

# Cornell Notes

## Topic: NeoEpm — where is the crankshaft, and how fast does it turn

### Cue Column
- Why does a driver without an output count as a complex driver?
- Which folder group do you open for a wrong speed, and which one for a lost position?
- Who starts the tasks that follow the crank angle?

### Notes Section

#### 1. Essence
Injection and combustion follow the crankshaft, not the clock. The software must know the crank angle at every moment. It gets it from a
toothed wheel with a gap and from a camshaft sensor. General topic:
[IO Hardware Abstraction and CDD](../../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoEpm` turns the edges of the crank and camshaft sensors into a position, several speeds and an **angle clock** in the
timer module. It also starts the engine-synchronous tasks at the right angles.

| Question | Answer |
|---|---|
| Why no standard MCAL driver? | The standard capture driver reports edges. It cannot find a gap or run an angle clock, and each edge must be handled in a very short time |
| Which hardware part does it own? | The timer inputs of the crank and camshaft sensors and the angle clock |
| Who gives it its set points? | Nobody: it is a sensor driver. The project configures the wheel, the sensors and the angles at which tasks start |

##### Position
Cluster *Complex Drivers*. Almost every package reads its speed. The other complex drivers need its angle.

```mermaid
flowchart TB
  APP["Application<br/>reads speed and position"]
  TASK["NeoESC and OS<br/>angle-based tasks"]
  CDD["NeoInjVlv, NeoESVlv,<br/>NeoCDShdG"]
  EPM["NeoEpm<br/>position, speed, events"]
  GTM["Mcal<br/>neo_Gtm"]
  SEN["Crank and camshaft<br/>sensors"]
  SEN --> GTM -->|"edges with time stamps"| EPM
  EPM -->|"angle clock"| GTM
  EPM -->|"messages"| APP
  EPM -->|"events"| TASK
  CDD -->|"convert time and angle"| EPM
  classDef app fill:#cfe8ff,color:#152f43
  classDef os fill:#e0e0e0,color:#222222
  classDef cdd fill:#fff3b0,color:#3a3000
  classDef mcal fill:#ffd6d6,color:#512321
  class APP app
  class TASK os
  class CDD,EPM cdd
  class GTM,SEN mcal
```
*Here the main flow goes from the hardware upwards. In the other complex drivers it goes downwards.*

##### Folder tree
The package has many small folders. The prefix shows the group. The table lists the main groups.

| Group | Role | Open it when you ask |
|---|---|---|
| `NeoEpmHCrS_*` | Crank hardware: sampling, interrupt, gap detection, counter, buffer | Is an edge lost? Why is the gap not found? |
| `NeoEpmHCaS_*` | Camshaft hardware: edges and buffers | Which edges does the camshaft give? |
| `NeoEpmHAgClk_*` | Angle clock | How does the timer know the angle between two teeth? |
| `NeoEpmSyn_*` | Synchronisation | Why is the position not valid? |
| `NeoEpmCrS_*`, `NeoEpmCaS_*` | Segments, speeds, adaptation and diagnosis of both sensors | Where does this speed come from? |
| `NeoEpmSeq_*` | Sequence of angle events | At which angle does a task start? |
| `NeoEpmRRS_*` | Position when the engine stops | Is the position known at the next start? |
| `NeoEpm_*` | Initialisation, operating mode, selected speed, build scripts | Which speed do others read? |

##### Files by role
- **C files**: mostly one per folder, with a protected header (`_prot.h`) for the package and a public one (`_pub.h`) for others.
- **Programs for the timer core**: assembly files in the crank hardware group. They collect the edges without the CPU.
- **Build scripts**: one folder holds the manifest, Perl scripts, templates and parameter definitions for the whole package.

##### Configuration and generated output
| Values | Where |
|---|---|
| Sensor type, pins, timer channels | `NeoConf/NeoEpm` |
| Defaults that a project should not change | In the package, next to the build scripts |
| Requests to `neo_Gtm` | Forwarded by the build scripts |
| A digital input for the camshaft | Forwarded into `neo_IoSigDio` of `NeoIoSrv` |

Output in `_neoout`: files for the crank, the camshaft and the hardware variables with `_auto_` in the name, and a readable report.

##### Interfaces in and out
| Direction | Partner | What |
|---|---|---|
| Out | Nearly all application packages | Speed, position, state of the synchronisation, as global messages |
| Out | OS, `NeoESC` | Events that start angle-based tasks and steps |
| Called by | `NeoInjVlv`, `NeoESVlv`, `NeoCDShdG` | Conversion between time and angle |
| Calls | `neo_Gtm` in `Mcal` | Timer channels and angle clock |

`NeoESC` is reached through an adapter in `NeoConf/NeoConfAr`.

##### Scheduling
| Work | Context |
|---|---|
| Edges | Program in the timer module |
| Gap, counter, angle clock | Crank interrupt |
| Position, next event, segment speeds | Engine-synchronous pre-task `NeoTask_SyncPre` |
| Filtered speeds and other slow work | Periodic tasks |

##### AUTOSAR mapping
AUTOSAR has no module for engine position in its basic software. The package is a complex driver because of its interrupts and its timing (guideline 5).
The guideline prefers the MCAL and allows direct access for special needs such as real time (7.3.1). The standard capture driver is not used for the crank signal.

##### Related topics
- [Complex Drivers](../../../11_Basic-Software/12_Complex-Drivers/README.md): gap detection, synchronisation, angle clock
- [OS and Scheduling](../../../09_OS-and-Scheduling/README.md): how an engine-synchronous task is started
- [NeoInjVlv](05_NeoInjVlv.md) and [NeoESVlv](04_NeoESVlv.md): the main users of the angle

#### 4. Elsewhere
A simpler engine controller can count the teeth in a normal capture interrupt and calculate the time of the next angle from the last edge and the speed.

### Summary Section
<!-- Written by me, from memory, after practising. -->

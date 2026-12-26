---
id: atlas-simulation-support-n-03-neovbsw
title: "NeoVBsw — the virtual basic software for the PC"
kind: package
packages: [NeoVBsw, NeoVecuSup, Mcal, NeoOs, NeoConf, NeoTOOLCONF]
sources:
  code:
    - { package: NeoVBsw, path: "NeoVBsw/vOS/vOs.c" }
    - { package: NeoVBsw, path: "NeoVBsw/vEcu/vEcu_execVecuScripts.bat" }
    - { package: NeoVBsw, path: "NeoVBsw/vEcu/vEcu_execVecuPostBuildScript.bat" }
    - { package: NeoVBsw, path: "NeoVBsw/vCan" }
    - { package: NeoVBsw, path: "NeoVBsw/vRam" }
    - { package: NeoConf, path: "NeoConf/NeoVBsw/NeoVBswConf" }
status: reviewed
---

# Cornell Notes

## Topic: NeoVBsw — the virtual basic software for the PC

### Cue Column
- Which groups of module folders does the package have?
- Which package do I open: this one, `NeoVecuSup` or `Mcal`?
- What does the package replace, and what stays original?
- Which scripts connect it with the PC build?

### Notes Section

#### 1. Essence
Most ECU software is plain C and could run on a PC. The rest expects a chip: registers, interrupts, an OS kernel, other chips on
the board. A simulation has to supply exactly this rest. AUTOSAR helps, because the hardware access is collected in the lowest layer.
General topics: [Layered architecture](../../../../../02_Software/19_AUTOSAR/01_Layered-Architecture/README.md) and
[SIL and HIL testing](../../../../../02_Software/09_Testing/03_SIL-HIL-Testing/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoVBsw` is the virtual basic software. Together with the original application, RTE and most of the original basic software it becomes a
library for a PC simulator.

| Question | Answer |
|---|---|
| Where does it run? | On the PC. An exclude list keeps the package out of the ECU build. |
| What does it replace? | The OS kernel, several drivers, the bus hardware, chip units and the chips around the microcontroller |
| When do you need it? | When the virtual ECU starts, reads a value or answers on a bus differently from the real one |

##### Position
Cluster *Simulation Support*, layer: simulation. It is around the original software: the scheduler above, the simulated hardware below.

```mermaid
flowchart TB
    S["Simulator"] -->|"one time step"| O["vOS and vTasks:<br/>scheduler"]
    O -->|"calls tasks"| ORG["Original application,<br/>RTE, basic software"]
    ORG --> D["Original drivers<br/>in Mcal"]
    ORG --> VD["Virtual drivers<br/>and buses"]
    D <--> R["NeoVecuSup:<br/>router"]
    R <--> W["Wrappers"]
    W <--> X["Models of chips,<br/>sensors, actuators"]
    VD <--> S
    X <--> S
    classDef app fill:#cfe8ff,color:#152f43
    classDef lib fill:#fff3b0,color:#3d3510
    classDef os fill:#e0e0e0,color:#222222
    classDef svc fill:#e6d9ff,color:#302448
    classDef drv fill:#ffd6d6,color:#512321
    class ORG app
    class D drv
    class O,VD,W,X,R lib
    class S os
```
*Yellow parts are made for the simulation, all but the router in this package. The original software in the middle does not know that it runs on a PC.*

##### Folder tree
The package has many small module folders. All names start with `v`. They form these groups:

| Group | Examples | Role |
|---|---|---|
| Operating system | `vOS`, `vTasks`, `vCPU`, `vReset` | Time step, order of the tasks, system timer, reset |
| Memory | `vRam`, `vEnvram`, `vFls`, `vMemlay` | Start values of the RAM, saved data in files, simulated flash, memory table |
| Wrappers for I/O drivers | `vAdc`, `vDio`, `vPwm`, `vIcu`, `vSpi` | Connect the driver side with the signals of the simulator |
| Buses | `vCan`, `vLin`, `vFlexRay`, `vEth`, `vComLib`, `vSilKit` | Virtual bus drivers and transceivers, and the connection to other tools |
| Chip units | `vDma`, `vGtm`, `vCdd` | Copy unit, timer unit, and a list of events with a time stamp |
| Models | One folder for each chip or function | Answers of external chips, sensors and actuators |
| Tool access | `vXCP`, `vSimHooks`, `vLog` | Measurement and calibration, changes at run time, messages |
| Build support | `vEcu`, `vDgk`, `vReg` | Scripts and generators that adapt the software for the PC |

A project chooses which models it needs.

##### Files by role
- **Static C**: the simulation code itself. A bus module has one file for each back end.
- **Generators**: Java classes in a folder below the module, or a Perl module `*_Generate.pm`. Many of them read the configuration of the *real* ECU, so channel
  names and task lists fit without manual work.
- **Batch and Perl files** in `vEcu`: the steps before and after the PC build.
- **Description files** in a few modules: `*_confdata.xml` holds rules for settings or the list of generators, `*_neoparvar.xml` holds
  system constants.

##### Configuration and generated output
- `NeoConf/NeoVBsw/NeoVBswConf` holds the project part: settings for single modules (for example `vOS_Cfg_confdata.xml`), the GNU linker script
  `lnkcmd.inv`, and C files where a project can add small stand-ins.
- `vEcu_execVecuScripts.bat` runs before the compiler. It adapts sources and starts all generators.
- `vEcu_execVecuPostBuildScript.bat` runs after the linker. It writes lists of the RAM and of the saved data, extends the A2L file and packs the FMU.

##### Interfaces in and out
- **Up**: `vOs_Scheduler` is the function that the simulator calls for each time step. It calls the original start-up code and the original tasks.
- **Down**: receiver functions for the router of [NeoVecuSup](02_NeoVecuSup.md), and drivers with the same function names as the original ones.
- **Outside**: signals of the simulator, bus frames, XCP.

If a module here offers a function with the name of an original driver, the original file must stay out of the PC build. Otherwise the linker
finds the function twice.

##### Scheduling
There is no kernel and no preemption. One step runs the due tasks one after the other in a fixed order. So the package is no help for questions about run
time or races between cores.

##### AUTOSAR mapping

| AUTOSAR | In `NeoVBsw` |
|---|---|
| Os | `vOS` with generated code. Tasks become function calls. |
| Drivers of the MCAL | Wrappers and virtual drivers. Many original drivers stay in use. |
| Xcp | `vXCP`, a version for the PC |
| — | Models, hooks and build scripts have no AUTOSAR counterpart |

##### Related topics
- [Simulation and CI](../../../17_Simulation-and-CI/README.md): one simulated millisecond, stubs, tool chain
- [OS and scheduling](../../../09_OS-and-Scheduling/README.md): what the real kernel does
- [NeoOs and other system services](../../15_System-Services/README.md), [MCAL packages](../../09_MCAL/README.md)
- [NeoSIL_Tools](01_NeoSIL_Tools.md): the Python scripts around the build

#### 4. Elsewhere
Other systems solve the same problem with a port of the kernel for the PC and a second set of drivers. No open project is named here, because none was
checked for this page.

### Summary Section
<!-- Written by me, from memory, after practising. -->

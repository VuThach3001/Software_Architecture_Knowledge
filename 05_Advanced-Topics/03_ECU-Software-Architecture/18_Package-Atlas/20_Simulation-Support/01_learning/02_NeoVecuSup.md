---
id: atlas-simulation-support-n-02-neovecusup
title: "NeoVecuSup — support code that connects drivers and simulation"
kind: package
packages: [NeoVecuSup, Mcal, NeoVBsw, NeoConf, configuration_output]
sources:
  code:
    - { package: NeoVecuSup, path: "NeoVecuSup/neo_VecuRouter/neo_VecuRouter.c" }
    - { package: NeoVecuSup, path: "NeoVecuSup/neo_VecuRouter/neo_VecuRouter.h" }
    - { package: NeoVecuSup, path: "NeoVecuSup/neo_VecuOsAb" }
    - { package: NeoVecuSup, path: "NeoVecuSup/neo_VecuDataCnv" }
    - { package: NeoConf, path: "NeoConf/NeoVecuSup/neo_VecuRouter" }
    - { package: configuration_output, path: "_neoout/neo_VecuRouter_Cfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: NeoVecuSup — support code that connects drivers and simulation

### Cue Column
- Which problem does the router solve?
- What makes the code disappear in the ECU build?
- Which modules are only an interface, and who must supply the function?
- Where does the routing table come from?

### Notes Section

#### 1. Essence
Driver code that runs on a PC has no pin and no register. It needs a partner that plays the outside world, and a neutral
place where both meet. If this place is a small library of its own, the driver does not depend on one special simulator.
General topics: [MCAL](../../../../../02_Software/19_AUTOSAR/11_MCAL/README.md) and
[SIL and HIL testing](../../../../../02_Software/09_Testing/03_SIL-HIL-Testing/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoVecuSup` is the support library for virtual ECUs. Its main part is a **router**: a driver sends a request such as
"output 12 is on", and the router gives it to every model that has registered for it.

| Question | Answer |
|---|---|
| Where does it run? | On the PC, inside the virtual ECU. In the ECU build a compile switch removes the code. |
| What does it replace? | No module of the ECU software. It stands where the wires would be. |
| When do you need it? | When a simulated input does not arrive in a driver, or when you connect a new model |

##### Position
Cluster *Simulation Support*, layer: simulation. It lies between the drivers in `Mcal` and the models in `NeoVBsw`.

```mermaid
flowchart LR
    M["Mcal driver<br/>simulation branch"] -->|"request"| R["neo_VecuRouter"]
    R -->|"answer"| M
    CFG["NeoConf/NeoVecuSup:<br/>routes"] --> G["Generator"]
    G --> T["Routing table<br/>in _neoout"]
    T --> R
    R <-->|"calls receivers"| V["Wrappers and models<br/>in NeoVBsw"]
    H["neo_VecuCel,<br/>neo_VecuDataCnv"] -.->|"types"| R
    classDef app fill:#cfe8ff,color:#152f43
    classDef lib fill:#fff3b0,color:#3d3510
    classDef os fill:#e0e0e0,color:#222222
    classDef svc fill:#e6d9ff,color:#302448
    classDef drv fill:#ffd6d6,color:#512321
    class M drv
    class R,H lib
    class V app
    class CFG,G,T os
```
*A driver knows only the router. The generated table decides which model answers.*

##### Folder tree

| Module folder | Role | Content |
|---|---|---|
| `neo_VecuRouter` | Give a request to the right receivers | C code, generator, parameter definition |
| `neo_VecuCel` | Base types, choice between Windows and Linux, buffer type | Headers |
| `neo_VecuOsAb` | Real time and mutex of the PC operating system | One common C file and one for each system |
| `neo_VecuDataCnv` | Change width, bit order and byte order of data | C code |
| `neo_VecuLog` | Messages with a level | Header |
| `neo_VecuTime` | Simulated time and events in the future | Header |
| `neo_VecuEvent` | Listeners for events | Header |
| `neo_VecuMem` | Read and write functions for an address range | Header |
| `neo_VecuThread` | Simulated core number, interrupts and DMA | Headers |

A folder with headers only is an **interface**. The environment that uses it brings the function. This keeps the drivers independent of
one simulator.

##### Files by role
- **Static C**: router, conversion and the adaptation to the PC operating system. Each file is inside an `#if` that asks for
  the common switch of the package or for the switch of the single module.
- **Types**: `neo_VecuRouter_Types.h` defines the request, the answer and the list of modes (digital, analogue, PWM, SPI and others).
- **Generator**: a Java build action with two FreeMarker templates, one for the C file and one for the header of the table.
- **Parameter definition**: `neo_VecuRouter_EcucParamDef_confrules.arxml`.

##### Configuration and generated output

| File | Written by | Content |
|---|---|---|
| `NeoConf/NeoVecuSup/neo_VecuRouter/neo_VecuRouter_EcucValues.arxml` | The project | Options, and routes that no driver supplies |
| `neo_VecuRouter_Cfg_<Module>.h` in the same folder | The project | Names of the receiver functions, one header for each kind of driver |
| A C file with the error callout, same folder | The project | What happens when no receiver fits |
| `_neoout/neo_VecuRouter_Cfg.c` and `.h` | The generator | The table with all routes, ended by an empty row |

Most routes are not written by hand. The configuration code of a driver in `Mcal` forwards one or more routes for each of its channels, and the
generator of the router collects all of them. It runs in every [configuration process](../../../03_Configuration-Process/README.md), also for the ECU. There the content of the table is switched off.

##### Interfaces in and out
- **In**: `neo_VecuRouter_Init` gets the table. `neo_VecuRouter_Step` gets a request and a place for the answer. Drivers in `Mcal` call it in their
  simulation branches, and wrappers in `NeoVBsw` use its types.
- **Out**: the receiver functions of the table. Several receivers can fit one request, and all of them are called.
- **Error path**: a request without a receiver goes to the callout of the project, or to `neo_VecuLog`. An option selects one of them.

##### Scheduling
The package has no task. The router runs inside the call of a driver and returns the answer at once. Time moves only when the scheduler of
`NeoVBsw` makes a step.

##### AUTOSAR mapping
No AUTOSAR module has this role. The configuration still uses the AUTOSAR form: a parameter definition and a values file, so the normal
[ECU configuration](../../../../../02_Software/19_AUTOSAR/06_ECU-Configuration/README.md) tools can edit it.

##### Related topics
- [Simulation and CI](../../../17_Simulation-and-CI/README.md): one request followed through the router
- [MCAL packages](../../09_MCAL/README.md): the drivers with the simulation branches
- [NeoVBsw](03_NeoVBsw.md): the models on the other side

#### 4. Elsewhere
The same idea appears wherever a driver interface is cut at the hardware: a neutral request type and a table of receivers. No open project is
named here, because none was checked for this page.

### Summary Section
<!-- Written by me, from memory, after practising. -->

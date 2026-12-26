---
id: atlas-application-supervisor-n-03-neomo
title: "NeoMo — function monitoring, level 2 of the safety concept"
kind: package
packages: [NeoMo, NeoSftyHw, NeoConf]
sources:
  spec:
    - { release: R19-11, document: EXP_FunctionalSafetyMeasures, section: "3.7.2" }
    - { release: R19-11, document: SWS_WatchdogManager, section: "7.2.3" }
  code:
    - { package: NeoMo, path: "NeoMo" }
    - { package: NeoMo, path: "NeoMo/NeoMoExe_Co/neomoexe_co.neobam" }
    - { package: NeoMo, path: "NeoMo/NeoMo_Inst" }
    - { package: NeoMo, path: "NeoMo/NeoMoFSrv_Lib" }
    - { package: NeoConf, path: "NeoConf/NeoSftySrv/NeoMoExe_Co" }
status: reviewed
---

# Cornell Notes

## Topic: NeoMo — function monitoring, level 2 of the safety concept

### Cue Column
- Which of the three levels is in this package, and which is not?
- What do the parts of a folder name tell you?
- Where is the call order of the monitors decided?
- Which C files must you not edit?
- Why does the package have its own arithmetic library?

### Notes Section

#### 1. Essence
Engine controllers use a safety concept with three levels. Level 1 is the function itself, level 2 checks with its own
calculation whether the result is plausible, and level 3 checks the controller. The concept comes from an industry working
group and is not part of AUTOSAR; AUTOSAR only shows one way to place it, with the monitoring software in a complex driver
(EXP_FunctionalSafetyMeasures 3.7.2). General topic: [Automotive concepts](../../../../02_Automotive_Concepts/README.md).

#### 2. In the Reference Package

> [!NOTE]
> This page is a map of folders and files. Limits, times, reactions and the tasks of the monitors are left out on purpose.

##### Purpose
`NeoMo` contains **function monitoring**, which is level 2. The monitoring of the controller, level 3, is in another
package: `NeoSftyHw` in the cluster *Infrastructure*. Level 1 is spread over the application packages.

##### Position
Cluster *Application Supervisor*, layer: application. The monitors stand beside the functions that they check. They do not
belong to one domain, and that is why they have a package of their own.

```mermaid
flowchart LR
    CFG["NeoConf/NeoSftySrv:<br/>process, task, order"] --> GEN["NeoMoExe_Co:<br/>generator"]
    GEN --> DSP["Generated<br/>dispatcher"]
    RTE["RTE events"] --> DSP
    DSP --> MON["Monitoring modules<br/>NeoMoF…"]
    APP["Level 1:<br/>application packages"] --> MON
    BUS["Monitoring frames"] --> MON
    LIB["Own library<br/>NeoMoFSrv_Lib"] --> MON
    MON --> L3["Level 3:<br/>NeoSftyHw"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef mon fill:#fff3b0,color:#3d3510
    classDef svc fill:#e6d9ff,color:#302448
    classDef rte fill:#ffe4b3,color:#4a3410
    class APP app
    class GEN,DSP,MON,LIB mon
    class CFG,BUS,L3 svc
    class RTE rte
```
*The monitors are written code, but the dispatcher that calls them is generated from one configuration.*

##### Folder tree
The package has many module folders. The names follow a pattern: `NeoMo`, then a letter for the family, a subject and a
part. `NeoMoFTrqCmp_Eng` is function monitoring (`F`), subject torque comparison, part engine.

| Group | Folders | Role |
|---|---|---|
| Execution | `NeoMoExe_Co`, `NeoMo_Inst` | Generators for the dispatcher and for access to data that exists once per core and task |
| Common state | `NeoMo_Glbl`, `__NeoMo`, `__NeoMoConf` | Shared definitions, memory section header, description of the whole package |
| Library | `NeoMoFSrv_Lib`, `NeoMoFSrv_LibF` | The first has arithmetic, interpolation, filters and debouncing. The second has basic functions for floating point, such as comparison, conversion and limits |
| Frames | `NeoMoFFrm_…`, `NeoMoXFrm_…` | Receive and send the bus frames that the monitors need |
| Inputs | `NeoMoFIn_Co`, `NeoMoFESpd_…` | Prepare the inputs, for example the engine speed |
| Subjects | `NeoMoFInj…`, `NeoMoFTrq…` and others | The monitoring itself, grouped by injection, torque, starting and modes |

##### Files by role
- **Model-generated C** (`neomof….c`): most monitoring modules come from ASCET models. Change the model, not the C file.
- **Hand-written C**: both libraries and most of the frame handling. The libraries belong to this package on purpose: a fault in
  a library of level 1 should not be in level 2 too.
- **Descriptions**: `*_neoparvar.xml` for functions, variables and calibration data.
- **Diagnosis data**: some modules carry XML files that describe their diagnostic events and measured values.
- **Values for other modules**: small `*_ecucvalues.arxml` files. For example, the frame modules bring the entries that the PDU
  router and the complex driver configuration need.
- **Generators**: Java classes with FreeMarker templates and a build-action manifest (`*.neobam`).

##### Configuration and generated output

| Place | Content |
|---|---|
| `NeoConf/NeoSftySrv/NeoMoExe_Co` | Which monitoring process runs in which task and in which order, plus the memory mapping header |
| `NeoConf/NeoMo_Conf` | Project-specific code and constants |
| `_neoout/neomoexe_co.c` and `.h` | The generated dispatcher |
| `_neoout/neomo_inst.c` and `.h` | Generated lookup tables for data per core and task |

The same run also writes a module description and a component description for the RTE generator. The configuration is
checked by an own validator class before the generation.

##### Interfaces in and out
- **In**: inputs on a path of their own, values of level 1 that have to be judged, received monitoring frames.
- **Out**: program-flow marks and error requests to `NeoSftyHw`, and entries for the
  [fault management](../../../11_Basic-Software/09_Fault-Management/README.md).

##### Scheduling
Most monitors do not appear by name in the schedule file. The schedule contains the events of the generated dispatcher, and
the dispatcher calls the monitors. A few modules have entries of their own. To find out who calls a monitor, open the
configuration in `NeoConf/NeoSftySrv` first and the schedule in `NeoConf/NeoOsShell` second.

##### AUTOSAR mapping

| Part | AUTOSAR view |
|---|---|
| Monitors | No standard module. AUTOSAR describes a possible place, not the content |
| Dispatcher | Runnables started by RTE events |
| Frames | An own user of the PDU router, beside COM |

##### Related topics
- [Safety](../../../11_Basic-Software/13_Safety/README.md): the three levels, the inside of a monitor, program flow
- [Infrastructure packages](../../12_Infrastructure/README.md): `NeoSftyHw`
- [Code generation](../../../05_Code-Generation/README.md): model-generated code

#### 4. Elsewhere
The E-Gas monitoring concept of the industry describes the same three levels, and semiconductor makers refer to it in the safety
notes of their chips. In a design with only AUTOSAR parts, the logical supervision of the watchdog manager covers the program
flow (SWS_WatchdogManager 7.2.3). The plausibility checks stay a project task.

### Summary Section
<!-- Written by me, from memory, after practising. -->

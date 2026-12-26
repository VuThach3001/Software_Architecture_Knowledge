---
id: atlas-customer-shared-software-n-08-neoswscust-sil
title: "NeoSwSCust_SIL — the shared software for the virtual ECU"
kind: package
packages: [NeoSwSCust_SIL, NeoSwSCust, NeoSIL_Tools, NeoTOOLCONF, NeoConf]
sources:
  code:
    - { package: NeoSwSCust_SIL, path: "NeoSwSCust_SIL/NeoSwSCust_common_SIL" }
    - { package: NeoSIL_Tools, path: "NeoSIL_Tools/Common_SIL/vECU_Creator.py" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoMake/sil_ecu_exclude.mwa" }
    - { package: NeoConf, path: "NeoConf/NeoVBsw/NeoVBswConf/lnkcmd.inv" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSwSCust_SIL — the shared software for the virtual ECU

### Cue Column
- Why can the PC build not use the archive of the ECU?
- Who writes the linker header for the PC, and from what?
- What keeps this package out of the ECU?

### Notes Section

#### 1. Essence
Object code belongs to one processor. An archive for the ECU cannot run in a program for the PC. If a partner delivers no source code, it has to deliver a **second archive**
that is made for the PC, best from the same source. General topic: [SIL and HIL testing](../../../../../02_Software/09_Testing/03_SIL-HIL-Testing/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSwSCust_SIL` is the place for the shared software of the virtual ECU: the archive for the PC and the linker headers that connect it. It runs only on the PC. It replaces the archive of [NeoSwSCust](07_NeoSwSCust.md) in the simulation
build. All descriptions still come from `NeoSwSCust`.

##### Position
Cluster *Customer Shared Software*, layer: customer. An exclude list of the tool chain keeps the package out of the ECU build. The PC build gets it with the copy into the second workspace.

```mermaid
flowchart LR
    S["Source at<br/>the customer"] --> C1["Compiler for<br/>the ECU"] --> A1["Archive in<br/>NeoSwSCust"] --> E["ECU"]
    S --> C2["Compiler for<br/>the PC"] --> A2["Archive in<br/>NeoSwSCust_SIL"] --> V["Virtual ECU"]
    H1["Linker header<br/>of the ECU"] -->|"creator script"| H2["Linker header<br/>for the PC"]
    H1 --> E
    H2 --> V
    classDef app fill:#cfe8ff,color:#152f43
    classDef lib fill:#fff3b0,color:#3d3510
    classDef os fill:#e0e0e0,color:#222222
    classDef svc fill:#e6d9ff,color:#302448
    classDef drv fill:#ffd6d6,color:#512321
    class S,A1,A2 lib
    class C1,C2,H1,H2 os
    class E,V app
```
*The idea: one source gives two archives. The header for the PC is made from the header of the ECU, so both builds connect the same names.*

##### Folder tree
There is one module folder, `NeoSwSCust_common_SIL`, for the archive and the headers.

##### Files by role

| File | Role | Written by |
|---|---|---|
| `*.a` | Shared software as object code for the PC | Delivered, not built in the project |
| Linker header for names of fault events | Sets the names of the library to the values of the ECU | The creator script in `NeoSIL_Tools` |
| Linker header for the adapters | Counterpart of the linker header in `NeoSwSACust` | Not by the script. It holds aliases if the PC build needs them. |

##### Configuration and generated output
The creator script reads the header of the ECU build and changes its form:

1. It removes the lines that start with `#`, because the GNU linker script has no preprocessor.
2. It puts an underscore before the names. The 32-bit Windows compiler of the simulation adds one to each C name.

The linker script of the simulation, `lnkcmd.inv` in `NeoConf/NeoVBsw/NeoVBswConf`, includes both headers. The script also reads the name of the archive from the workspace database and enters it in the tool chain.

##### Interfaces in and out
- **In**: the same adapters as in the ECU. They are compiled a second time for the PC.
- **Out**: the functions and variables of the library. If the two archives have different versions, the simulation tests other software than the ECU has.

> [!TIP]
> Compare the versions of both archives before you trust a result of the simulation. The build cannot see this difference by itself if the names are the same.

##### Scheduling
The library brings no task of its own here either. The scheduler of [NeoVBsw](../../20_Simulation-Support/README.md) calls the tasks.

##### AUTOSAR mapping
None. AUTOSAR describes the exchange of object code for an ECU, not a second archive for a PC.

##### Related topics
- The common mechanism: [README of this cluster](../README.md)
- [Simulation and CI](../../../17_Simulation-and-CI/README.md): the build of the virtual ECU
- [Simulation support packages](../../20_Simulation-Support/README.md)

#### 4. Elsewhere
No product is named here, because no public source was checked for this page.

### Summary Section
<!-- Written by me, from memory, after practising. -->

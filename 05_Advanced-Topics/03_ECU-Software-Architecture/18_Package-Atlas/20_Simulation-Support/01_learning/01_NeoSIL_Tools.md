---
id: atlas-simulation-support-n-01-neosil-tools
title: "NeoSIL_Tools — scripts that prepare the virtual ECU build"
kind: package
packages: [NeoSIL_Tools, NeoTOOLCONF, NeoVBsw, NeoConf, NeoSwSCust_SIL]
sources:
  code:
    - { package: NeoSIL_Tools, path: "NeoSIL_Tools/Common_SIL" }
    - { package: NeoSIL_Tools, path: "NeoSIL_Tools/Common_SIL/vECU_Creator.py" }
    - { package: NeoSIL_Tools, path: "NeoSIL_Tools/Common_SIL/interfacegenerator.py" }
    - { package: NeoTOOLCONF, path: "NeoTOOLCONF/NeoMake/sil_vecu_toolchain.neobam" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSIL_Tools — scripts that prepare the virtual ECU build

### Cue Column
- Does anything of this package run in the ECU or in the virtual ECU?
- Who starts the scripts, and in which order?
- Which script fills the placeholders of the tool chain?
- Where do you search when a patch is not applied?

### Notes Section

#### 1. Essence
A virtual ECU is the ECU software compiled for a PC. It comes from the same sources as the product, but the build needs
extra steps: collect settings, copy files, adapt descriptions. Such glue is usually written as scripts around the real
build tools. General topic:
[SIL and HIL testing](../../../../../02_Software/09_Testing/03_SIL-HIL-Testing/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSIL_Tools` holds the Python scripts around the build of the virtual ECU.

| Question | Answer |
|---|---|
| Where does it run? | On the build PC, while the software is built. No line of it is in the ECU or in the virtual ECU. |
| What does it replace? | Manual work: editing manifests, copying files, writing lists |
| When do you need it? | When you change how the virtual ECU is built, or when one of these build steps fails |

The compiler call, the patches themselves and the simulated drivers are not here.

##### Position
Cluster *Simulation Support*, layer: simulation. The tool chain in `NeoTOOLCONF` starts the scripts as single build
actions.

```mermaid
flowchart LR
    TC["NeoTOOLCONF:<br/>tool chain"] -->|"starts"| P["Prepare<br/>settings, creator,<br/>patch list"]
    TC -->|"starts"| T["Copy into the<br/>second workspace"]
    TC -->|"starts"| D["Deliver<br/>A2L, lists"]
    CFG["NeoConf/NeoVBsw:<br/>settings, patches"] --> P
    P --> E["ECU build"]
    E --> T
    T --> V["PC build with<br/>NeoVBsw"]
    V --> D
    classDef app fill:#cfe8ff,color:#152f43
    classDef lib fill:#fff3b0,color:#3d3510
    classDef os fill:#e0e0e0,color:#222222
    classDef svc fill:#e6d9ff,color:#302448
    classDef drv fill:#ffd6d6,color:#512321
    class P,T,D lib
    class TC,CFG,E os
    class V app
```
*The yellow boxes are the scripts of this package. They stand before, between and after the two builds and do not compile
anything.*

##### Folder tree
There is one module folder, `Common_SIL`. The scripts in it fall into groups:

| Group | Job |
|---|---|
| Settings | Fetch the simulation settings of the project and store them in `NeoConf` |
| Creator (`vECU_Creator.py`) | Fill the placeholders in the tool chain, the simulator project and other files with the data of this software version |
| Patch handling | Register the patch files, list which source files may be patched, write a report about patches and limits |
| Copy | Put more files into the workspace of the PC build |
| A2L | Correct the finished A2L file for the PC tools |
| Interface list (`interfacegenerator.py`) | Write the inputs and outputs of the virtual ECU into an Excel file |
| Hook | Start a script of the project after the configuration run, if there is one |

##### Files by role
All files are Python scripts. They need no build of their own. Most of them read the workspace database: it knows the name and
version of the software and all registered files. So a script asks the database and does not search the disk.

##### Configuration and generated output
- **Input**: the workspace database, the tool settings of the workspace, JSON files with the simulation settings, and
  XML lists that exclude single files from patching.
- **Output of the creator**: changed files, not new code. It replaces placeholders in the
  [build action manifest](../../../03_Configuration-Process/README.md) and in the simulator settings. It also writes the linker header of `NeoSwSCust_SIL`
  from the linker header of the ECU build, see [customer shared software](../../19_Customer-Shared-Software/README.md).
- **Output of the last steps**: a corrected A2L file in UTF-8, the patch report and the interface list.

> [!TIP]
> The creator changes files that also lie under version control. Compare the workspace after a run before you
> store anything.

##### Interfaces in and out
- **In**: `sil_vecu_toolchain.neobam` in `NeoTOOLCONF/NeoMake` names a script for a step and the targets for which it runs. The patch
  batch file in `NeoTOOLCONF` calls one more script.
- **Out**: files for `NeoTOOLCONF`, `NeoConf/NeoVBsw` and `NeoSwSCust_SIL`. The scripts call no function of the ECU software.

##### Scheduling
Not in the ECU. The order is the order of the build actions:

1. Fetch the settings, run the creator, register the patches. The creator also runs when only the ECU is built.
2. After the configuration run: start the hook of the project.
3. After the ECU build: apply the patches and copy the files into the second workspace.
4. After the PC build: correct the A2L file, write the patch report and the interface list.

Some steps have a target name of their own, so you can repeat only the interface list, for example.

##### AUTOSAR mapping
None. AUTOSAR describes neither virtual ECUs of this kind nor their build scripts. The nearest term is the build action manifest
that starts them.

##### Related topics
- [Simulation and CI](../../../17_Simulation-and-CI/README.md): the whole tool chain step by step
- [Workspace and build pipeline](../../../02_Workspace-and-Build-Pipeline/README.md): the ECU build that comes first
- [Post-build](../../../07_Post-Build/README.md): where the original A2L file comes from
- [NeoTOOLCONF](../../18_Software-and-Tool-Configuration/README.md) and [NeoVBsw](03_NeoVBsw.md) in this atlas

#### 4. Elsewhere
A smaller project often does this job with a few CMake or shell scripts. No open project is named here, because none was
checked for this page.

### Summary Section
<!-- Written by me, from memory, after practising. -->

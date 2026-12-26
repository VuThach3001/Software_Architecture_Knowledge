---
id: ecu-post-build-n-07-hooks-preparation
title: Hooks preparation
kind: flow
packages: [NeoCalSup, Rte, NeoOs, binaries, logs]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.9, 4.9.2, 4.9.4, 4.9.4.2, 4.9.4.3, 4.9.5" }
    - { release: R19-11, document: TR_Methodology, section: "3.6.1.31" }
  code:
    - { package: NeoCalSup, path: "NeoCalSup" }
    - { package: binaries, path: "_bin/neobuild" }
    - { package: logs, path: "_neolog/neobuild/performanceLog.txt" }
status: reviewed
---

# Cornell Notes

## Topic: Hooks preparation

### Cue Column
- What is a bypass, and how do full pass, external bypass and internal bypass differ?
- Why can hooks be added to a *finished* binary, and what must the build prepare for that?
- What does AUTOSAR's preparation level 1 change in the RTE code?
- Which kinds of build results does the preparation read, and what does it hand over?
- Why does this step take a long time?
- How do you decide whether a prototype fits into the prepared space?

### Notes Section

#### 1. Essence

```mermaid
sequenceDiagram
    participant In as input (sensor, bus)
    participant F as original function
    participant H as hook
    participant P as prototype
    participant Out as consumer
    In->>F: inputs
    F->>H: writes its result
    H->>P: hand inputs to the prototype
    P-->>H: new result
    H->>Out: replaced value (if the hook is enabled)
    Note over H: hook off: original value passes unchanged
```
*A bypass replaces chosen outputs of the original software with values from a prototype algorithm, at run time, without removing the original function.*

**Rapid prototyping** tests a new control algorithm on a real vehicle before it is
written into the series code. SWS_RTE 4.9 names three forms:

| Form | What runs where |
|---|---|
| Full pass | the prototype hardware replaces the whole ECU |
| External bypass | the ECU stays in the loop; only the algorithm under test runs on prototype hardware |
| Internal bypass | the algorithm under test runs inside the same ECU, beside the original |

The mechanism of both bypass forms is the same: at a defined point, a value of the
original software is replaced by the value of the prototype. Such a point is a **hook**.
It can get into the software in two ways:
- **Before the build:** a developer or a generator places the hook in the source.
- **After the build:** a hook tool finds the write access to a variable in the machine
  code and redirects it.

The second way needs no source code and no new build. But a tool cannot invent free
memory, and it cannot guess which variables are safe to change. The build must
**prepare** the software.

##### What a hook tool needs

| Need | Why | Source in a build |
|---|---|---|
| Variables with address and type | to find the write accesses | A2L, ELF with debug information |
| Processes and their rasters | to run the prototype at the right moment | OS configuration, schedule |
| Free flash and RAM | for the code and the data of the hooks | memory layout, linker result |
| Places in the schedule | for calls that did not exist before | almost empty processes, planned in advance |
| The finished image | it is the file that gets changed | hex file after the merge |

AUTOSAR supports this in the RTE. With the **extended buffer access** method (SWS_RTE
4.9.4) each value that passes an RTE call can go through a global buffer. On preparation
level 1 the RTE writes the value to the buffer and reads it back (4.9.4.2). This looks
useless in the source, but it creates one clear write access that a tool can patch in the
finished image (4.9.4.3). In a methodology task the rapid prototyping engineer completes the
scenario with missing hooks (TR_Methodology 3.6.1.31).

#### 2. In the Reference Package

```mermaid
flowchart LR
    subgraph IN["results of earlier steps"]
        A["A2L without hook data"]
        H["final hex, ELF"]
        O["OS schedule,<br/>RTE results"]
        X["address table"]
    end
    IN --> P["hooks preparation<br/>last action of exectarget"]
    RULES["project rules<br/>for hooks"] --> P
    P --> T["project for the hook tool"]
    P --> F[("final A2L<br/>same objects + data for hook tools")]
```
*The step reads almost every kind of result the build has produced. It writes a project for the hook tool and the final A2L.*

##### Place in the build
The preparation is the last action of the `exectarget` stage. It must come late: it reads
the A2L after the extension ([note 04](04_a2l_extension.md)) and the hex after the merge
([note 06](06_hex_merge_and_checksums.md)). Only the write-back of the results follows.

##### What it does, in order
1. **Check the inputs.** A2L, hex, ELF, address table and the exports of earlier steps must exist.
2. **Read the program.** It takes the functions and variables from the ELF and their types
   from the debug information.
3. **Read the timing.** The OS configuration tells which process runs in which raster.
4. **Combine.** It joins the names of the A2L with the program and the schedule. The
   result is a list of the variables and processes that a user can select.
5. **Hand over.** It writes the project for the hook tool, and the final A2L with an
   additional block that only such tools read.

The build itself inserts no prototype. A user does that later, with the hook tool, on a
copy of the image.

##### Two A2L files
The measurements and calibration parameters in both files are the same. The final A2L
has the additional block for hook tools. The A2L without hook data stays in
`_bin/neobuild` for tools that cannot handle this block.

##### Related code in the ECU
`NeoCalSup` holds the calibration support, and with it the code for bypass methods that
are planned before the build. The notes on
[Calibration and Measurement](../../11_Basic-Software/15_Calibration-and-Measurement/README.md)
explain them. This note covers only the post-build side. Which objects, memory areas and
methods the project prepares is project data and is not listed here.

> [!TIP]
> A hook tool changes bytes of the image. Everything that depends on these bytes comes
> after it: first the hook, then the block checksums, then a signature
> ([note 08](08_signature.md)).

#### 3. Worked Example
**Why does the step take so long?** In the invented [demo build](../../02_Workspace-and-Build-Pipeline/01_learning/04_build_stages_in_order.md), the actions after the link
take 360 seconds. The hooks preparation takes 120 s of them, **33 %**, more than any other. It has to read the complete
debug information and combine it with the A2L, the schedule and the RTE. If a build needs
no bypass, a project can save this time by leaving the step out.

**Does a prototype fit?** All numbers here are invented. The build has left 8 KiB of
flash and 512 bytes of RAM free for hooks. An engineer wants to replace the torque limit
`Demo_trqLim`. The original code writes it at three places, so the tool needs three hooks.

| Part | Flash | RAM |
|---|---:|---:|
| 3 hooks, 48 bytes each | 144 B | 0 B |
| 3 enable flags, 1 byte each | 0 B | 3 B |
| Prototype code and its constants | 5,000 B | 0 B |
| State of the prototype (filters, last values) | 0 B | 120 B |
| **Sum** | **5,144 B** | **123 B** |

- Flash: 5,144 / 8,192 = 62.8 %. It fits.
- RAM: 123 / 512 = 24.0 %. It fits.
- Time: the original function runs in a 10 ms raster and the prototype needs 150 µs. This is
  1.5 % more load on this core. The free memory says nothing about this, so check it separately.

If the engineer forgets one of the three write accesses, the original value comes through
at this place. The limit then jumps between two values. This is why the tool needs the
machine code and not only the name from the A2L.

#### 4. Elsewhere

| Approach | How the hook gets in | Build preparation |
|---|---|---|
| Component wrapper (SWS_RTE 4.9.2) | a complex driver wraps the component | RTE configuration, new build |
| Service points (SWS_RTE 4.9.5) | service calls before and after a runnable | RTE configuration, new build |
| Hook tool on the finished image | the tool patches the write access | the step of this note |
| XCP stimulation | the tool writes values at an event | XCP configuration, no change of the code |

Several tool vendors offer commercial hook tools for ECUs. On a PC, dynamic
instrumentation frameworks such as Frida do the same job: they redirect functions of a
running program without its source code.

**Related**
- [A2L extension](04_a2l_extension.md) (input A2L) · [Hex merge and checksums](06_hex_merge_and_checksums.md) (input hex) · [Final deliverables](09_final_deliverables.md)
- [Calibration and Measurement](../../11_Basic-Software/15_Calibration-and-Measurement/README.md) (bypass methods) · [OS and Scheduling](../../09_OS-and-Scheduling/README.md)
- General: [XCP](../../../../03_Interfaces-and-Protocols/05_Automotive/06_XCP/README.md) · [AUTOSAR measurement and calibration](../../../../02_Software/19_AUTOSAR/17_Measurement-and-Calibration/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->

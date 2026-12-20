---
id: ar-methodology-and-templates-n-01-methodology-steps
title: Methodology steps - from system design to ECU executable
kind: flow
packages: [NeoConf, NeoComVeh]
sources:
  spec:
    - { release: R19-11, document: TR_Methodology, section: "1.5, 1.5.1.1, 1.5.1.2, 2.1.2.1, 2.1.2.2, 2.5.3, 2.5.6, 2.7.1, 2.7.2.2, 2.7.3, 2.7.4, 2.7.7, 2.7.8" }
    - { release: R19-11, document: TPS_SystemTemplate, section: "2 (Table 2.2)" }
  code:
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_sys_extr.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_extr.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_flatview_swcd.arxml" }
    - { package: NeoComVeh, path: "NeoComVeh/NeoComScl_NetMtrx" }
status: reviewed
---

# Cornell Notes

## Topic: Methodology steps - from system design to ECU executable

### Cue Column
- What does the AUTOSAR methodology describe, and what does it deliberately leave open?
- What are tasks, work products, roles and activities, and where do they come from?
- Which three views of a system exist, and which step is optional?
- Why are there both a System Extract and an ECU Extract?
- Which two inputs does ECU configuration need before it can start?
- What are the four main activities of "Integrate Software for ECU"?
- Why can software components be developed in parallel with the system design?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    ABS["Abstract system description (optional)"] --> VFB["VFB system description"]
    VFB --> SYS["System design: topology, mapping, comm matrix"]
    SYS --> SEX["System Extract (per subsystem)"]
    SEX --> EEX["ECU Extract (one ECU, atomic SWCs only)"]
    SWC["Develop software components"] --> INT
    BSW["Develop BSW modules"] --> INT
    EEX --> INT["Integrate software for the ECU"]
    INT --> EXE["ECU executable"]
    classDef app fill:#cfe8ff,stroke:#4a7db5
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    classDef os fill:#e0e0e0,stroke:#666
    class ABS,VFB,SYS,SEX,EEX app
    class SWC app
    class BSW srv
    class INT,EXE os
```
*The system side narrows from the whole vehicle down to one ECU; component and BSW development run in parallel and only meet at integration.*

**What the methodology is.** The AUTOSAR methodology does not prescribe a process. It
defines reusable *method content* — **tasks** performed by **roles** that consume and
produce **work products** with the help of **tools** — and then shows typical use cases
that combine them (TR_Methodology 1.5). The vocabulary comes from OMG's Software Process
Engineering Meta-Model (SPEM). A task is an assignable unit of work of a few hours to a
few days with mandatory and optional inputs and outputs (1.5.1.1); a work product is
either an *artifact* (typically an ARXML file, source code, object code, an executable
or text) or a *deliverable* that bundles artifacts (1.5.1.2). *Activities* only group
tasks; the document deliberately says nothing about when each task happens in a
project. You build your own process from these bricks.

**Three views of a system.** The methodology distinguishes an *abstract system* (a
functional view, independent of the software architecture), the *overall technical
system* (software components plus a topology of ECUs and networks) and a *subsystem*
(the part one organisation is responsible for) (2.1.2.1). All of them are built on the
**Virtual Functional Bus**: components talk through ports, without knowing on which ECU
the partner runs.

**The overall workflow** (2.1.2.2), step by step:

1. *Optional:* an **Abstract System Description** captures functions and, if known,
   a first topology. Its ports need not survive into the real design.
2. The **VFB System Description** lists all components and their connections,
   independent of ECUs and buses.
3. **System design** adds the ECU topology and networks, deploys components to ECUs and
   derives the communication matrices (frames, PDUs, signals).
4. In a **two-phase** set-up — usually an OEM and several suppliers — the OEM hands
   each supplier a **System Extract**: the part of the system that concerns its
   subsystem, still with compositions. The supplier may restructure it into one or more
   **ECU System Descriptions**; the extract is then the requirement and the ECU
   description the solution.
5. For each ECU the **ECU Extract** is generated (2.5.6). It is fully decomposed: only
   atomic software components remain. It is the input of ECU configuration.

In parallel, **software components** are developed against the interfaces of the VFB
(internal behaviour, then code), and **BSW modules** are developed at any time, because
they do not depend on the VFB at all. The standard calls the independence of a
component's implementation from the ECU configuration "a key feature" of the methodology.

**Integrate software for the ECU** (2.7). An ECU in the AUTOSAR sense is one
microcontroller with its software, so every microcontroller has its own configuration
(2.7.1). Integration starts when the ECU Extract, the delivered BSW bundles and all
component implementations are available, and has four main activities (2.7.2.2):

| Activity | Consumes | Produces |
|---|---|---|
| Prepare ECU configuration (2.7.3) | ECU Extract, BSW module delivered bundles (vendor parameter definitions, preconfigured/recommended values) | Base ECU Configuration Values |
| Configure BSW and RTE (2.7.4) | Base configuration, component implementations | Complete ECU Configuration Values (iterative, any order) |
| Generate BSW and RTE (2.7.7) | ECU Configuration Values | Configuration source files, RTE, OS configuration |
| Build executable (2.7.8) | All sources, libraries, object code | ECU executable |

An optional *Model ECU Timing* loop can feed timing results back into the
configuration. Two inputs matter most: the **ECU Extract** carries everything that must
be agreed *between* ECUs (signals, frames, component mapping), and the **BSW module
descriptions** carry what each implementation needs and allows (2.7.2.2.1). Everything
else — the far larger part — is added during configuration, in one common format, the
ECU Configuration Values (2.7.2.2.2). Generators then read only the subset they need.
When each value is fixed (pre-compile, link time or post-build) is a separate question,
covered in [configuration classes](../../05_BSW-General/01_learning/08_config_classes_precompile_link_postbuild.md).

![Eight methodology steps light up in turn, from system description to ECU executable](assets/01_methodology_steps-system-to-executable.svg)
*The animation walks the main path once: four system-level steps narrow the scope to one ECU, four integration steps turn its ECU Extract into an executable.*

#### 2. In the Reference Package
The reference package is a supplier-side ECU project, so it starts at step 4. The
system-level work products sit in `NeoConf/__CONFIG`:

- `config_sys_extr.arxml` is a `System` with category `SYSTEM_EXTRACT`: it references the
  single ECU instance (declared in `config_sys_hwtopo.arxml`), has the top-level
  composition of `config_toplvlcomposition_swcd.arxml` as its root and 78
  component-to-implementation mappings.
- `config_ecu_extr.arxml` is the matching `ECU_EXTRACT`: its root is the flat view of
  `config_ecu_flatview_swcd.arxml` (atomic prototypes only, as step 5 demands), with 68
  component-to-implementation mappings and only three sender-receiver-to-signal mappings.
- The bus communication does not come through the extract: it arrives as ready-made
  configuration values per bus in `NeoComVeh/NeoComScl_NetMtrx` (Com, PduR, interface and
  network-management values in one `*_EcucValues.arxml` per bus).

The integration half — base values, editing, generation and build — is automated by the
build framework, see [From sources to a flashable image](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/01_from_sources_to_a_flashable_image.md)
and [Two phase build](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/03_two_phase_build.md).

#### 4. Elsewhere

| Approach | System description | ECU configuration | Code produced by |
|---|---|---|---|
| AUTOSAR Classic | System / ECU Extract (ARXML) | ECU Configuration Values (ARXML) | Module generators + RTE generator |
| AUTOSAR Adaptive | System design, service interfaces | Execution, service-instance and machine manifests, read at run time (to verify) | Mostly hand-written apps; manifests deployed |
| Zephyr RTOS | None (board files) | Kconfig + devicetree | `autoconf.h`, devicetree macros |
| Hand-written ECU | Spreadsheets, DBC communication matrix | Header files | Developers |

Automotive process standards such as Automotive SPICE ask *that* requirements, design and
integration steps exist and are traced; the AUTOSAR methodology supplies the work
products those steps exchange (to verify).

**Related**
- Next: [02 ARXML and the meta-model](02_arxml_and_meta_model.md) ·
  [04 System template and ECU extract](04_system_template_and_ecu_extract.md) ·
  [06 ECU configuration template](06_ecu_configuration_template.md)
- Specific: [Configuration process](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/README.md) ·
  [Description formats](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats/README.md)
- Background: [Why AUTOSAR](../../01_Layered-Architecture/01_learning/01_why_autosar.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->

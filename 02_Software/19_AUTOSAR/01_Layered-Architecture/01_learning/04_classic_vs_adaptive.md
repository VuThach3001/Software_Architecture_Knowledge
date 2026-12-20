---
id: ar-layered-architecture-n-04-classic-vs-adaptive
title: Classic versus Adaptive Platform
kind: concept
packages: [NeoOs, Rte, NeoCanStack, NeoComServices, NeoVBsw]
sources:
  spec:
    - { release: R19-11, document: TR_ClassicPlatformReleaseOverview, section: "1.2.3, 1.2.4, 1.2.5, 1.3.2, 1.3.6, 2.1, 2.1.1.1.2" }
    - { release: R19-11, document: EXP_LayeredSoftwareArchitecture, section: "Introduction (94jt1); 1.1 (94ju9); Integration and Runtime Aspects (y331b)" }
  code:
    - { package: NeoOs, path: "NeoOs/Os" }
    - { package: configuration_output, path: "_neoout", symbols: [Xcp_Cfg.h, XcpOnEth_Cfg.h] }
    - { package: NeoVBsw, path: "NeoVBsw" }
status: reviewed
---

# Cornell Notes

## Topic: Classic versus Adaptive Platform

### Cue Column
- What are the three AUTOSAR standards, and which one do the two platforms share?
- For which kind of ECU is each platform made?
- Signal-based versus service-oriented communication: which platform uses which, and what translates between them?
- How do the operating system, the language and the binding time of configuration differ?
- Why will an engine ECU stay on Classic even in a vehicle with Adaptive machines?
- What in the reference package marks it as a Classic-only software?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    subgraph STD["AUTOSAR standards (one release each)"]
        FO["Foundation: common requirements and protocols"]
        CP["Classic Platform"]
        AP["Adaptive Platform"]
        FO --> CP
        FO --> AP
    end
    subgraph VEH["In one vehicle"]
        ECU1["Classic ECU: engine control, hard real time"]
        ECU2["Classic ECU: body or chassis"]
        GW["Signal-service translation, on either side"]
        HPC["Adaptive machine: automated driving, high-performance computing"]
        ECU1 -- "signals on CAN / FlexRay" --> GW
        ECU2 -- "signals" --> GW
        GW -- "services on Ethernet" --> HPC
    end
    CP -.-> ECU1
    AP -.-> HPC
    classDef app fill:#cfe8ff,stroke:#4a78a8
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    classDef rte fill:#ffe4b3,stroke:#b8862b
    classDef os fill:#e0e0e0,stroke:#666
    class CP,ECU1,ECU2 srv
    class AP,HPC app
    class GW rte
    class FO os
```
*Top: both platforms build on Foundation. Bottom: Classic ECUs speak signals, Adaptive machines speak services, and a translation sits where they meet.*

**Three standards.** AUTOSAR delivers its work as standards released together: the Classic
Platform, the Adaptive Platform and Foundation (TR_ClassicPlatformReleaseOverview 1.2.3). The
Classic Platform is the solution for embedded systems with hard real-time and safety
constraints; the Adaptive Platform is the solution for high-performance computing ECUs that
build safety-related systems for highly automated and autonomous driving; Foundation holds the
common requirements and protocols that keep the two interoperable (1.2.3.1–1.2.3.3). Each
release of Classic and Adaptive depends on a dedicated release of Foundation (1.2.4, 1.2.5).

**Why two platforms.** Everything in the Classic design follows from the ECU profile the
layered-architecture document starts with: a 16- or 32-bit microcontroller with little memory,
real time, code executing from flash (page 94jt1). That favours decisions made before
compilation: a static OS configuration, an RTE generated for exactly one ECU (page 94ju9), a
BSW schedule fixed by the integrator and generated with the RTE (page y331b). An automated-driving
computer is the opposite: multi-core application processors, gigabytes of RAM, software that is
updated and extended over the vehicle's life, and data exchanged as services over Ethernet.

| Aspect | Classic Platform | Adaptive Platform |
|---|---|---|
| Target | Microcontroller ECUs, hard real time, high safety levels | High-performance computers, automated driving |
| Communication | Signal-based: PDUs and signals on CAN, LIN, FlexRay (Ethernet possible) | Service-oriented: methods, events, fields (SOME/IP) |
| Operating system | AUTOSAR OS, an OSEK-derived static RTOS | POSIX operating system (to verify: PSE51 profile) |
| Language and API | C; BSW C APIs and a generated RTE | C++ functional-cluster APIs, e.g. communication and execution management (to verify) |
| Configuration | Mostly fixed before build: pre-compile, link time, post-build | Manifests deployed with applications; more binding at start-up or run time (to verify) |
| Unit of deployment | One linked image per ECU, flashed as a whole | Applications as separate processes, updated individually (to verify) |
| Scheduling | Tasks and runnables mapped statically | Processes and threads started by execution management (to verify) |

Rows marked "(to verify)" come from public Adaptive Platform documentation, which is not in
the local R19-11 Classic library.

**What stays the same.** The two platforms are not strangers. Foundation defines the protocols
the Classic Platform implements and the common specification parts that apply to both, and the
features of the Classic Platform are derived from its project objectives
(TR_ClassicPlatformReleaseOverview 1.2.5). The internal release number (R4.5.0 for R19-11) is
used for all platforms (1.3.2), and the overview lists one schema version per release for both
platforms (1.3.6). What differs is *when* decisions are bound:
Classic binds almost everything before the image is built, Adaptive leaves more for deployment
and start-up.

**Where they meet.** Since a vehicle keeps many Classic ECUs, R19-11 introduced *signal-service
translation*: signal-to-service and service-to-signal translation, implementable on the Classic
or on the Adaptive side, with end-to-end protection carried across
(TR_ClassicPlatformReleaseOverview 2.1.1.1.2). The same release lists other concepts aimed at
both platforms, such as IPsec and an extension of diagnostics over IP (2.1).

> [!NOTE]
> Adaptive does not replace Classic. The release overview positions the two side by side; the
> sensors, actuators and hard real-time loops of an engine stay on a microcontroller.

#### 2. In the Reference Package
- The reference package is a Classic Platform software for one microcontroller ECU: a static
  AUTOSAR OS (`NeoOs/Os`), an RTE generated for this ECU (`Rte`), and generated task bodies
  that call runnables and BSW main functions in fixed rasters (planned note
  [Generated task bodies](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/01_learning/10_generated_task_bodies.md)).
- Its networks are signal-based: CAN, FlexRay, LIN and SENT stacks (`NeoCanStack`, `NeoFrStack`,
  `NeoLinStack`, `NeoSentStack`, `NeoComServices`).
- Ethernet appears only in simulation: `NeoVBsw` has Ethernet stubs (`vEth`, `vEthTrcv`) for the
  virtual ECU. XCP on Ethernet is switched off in `_neoout/Xcp_Cfg.h` (only XCP on FlexRay is on),
  and the generated `XcpOnEth_Cfg.h` is an empty header. The package has no socket adaptor,
  TCP/IP, Ethernet interface or service discovery module, and `_neoout` has no configuration for
  them, so service-oriented communication, and with it signal-service translation, is not part
  of this software.
- The package as a whole: planned note [What the reference package is](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/01_what_the_reference_package_is.md).

#### 4. Elsewhere

| Need | AUTOSAR answer | Open alternatives |
|---|---|---|
| Hard real-time microcontroller ECU | Classic Platform | Zephyr, FreeRTOS, NuttX |
| Service-oriented high-performance ECU | Adaptive Platform | Linux with ROS 2 or a SOME/IP library such as vsomeip, Eclipse S-CORE (to verify) |
| Shared vocabulary between both | Foundation (protocols, common requirements) | SOME/IP and DDS specifications |

A practical comparison: Zephyr resembles Classic (static, devicetree and Kconfig at build time,
one image), Linux with ROS 2 resembles Adaptive (processes, discovery, services at run time).
The open-toolchain concept of this repository explores the Classic side:
[Open toolchain ECU platform](../../../../06_Product_Concepts/01_Open-Toolchain-ECU-Platform/README.md).

**Related**
- [01 Why AUTOSAR exists](01_why_autosar.md) · [02 Layers and module groups](02_layers_and_module_groups.md)
- Linux side of the roadmap: [Embedded Linux](../../../04_Operating-Systems/02_Embedded-Linux/README.md) · [RTOS](../../../04_Operating-Systems/03_RTOS/README.md)
- Communication on Classic: [Communication stack](../../08_Communication-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->

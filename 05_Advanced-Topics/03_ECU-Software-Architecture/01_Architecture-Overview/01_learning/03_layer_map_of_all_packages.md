---
id: ecu-architecture-overview-n-03-layer-map-of-all-packages
title: Layer map of all packages
kind: concept
packages: [Mcal, NeoIoSrv, NeoAirSnsr, NeoDELib, NeoEpm, NeoInjVlv, NeoCanStack, Mem, NeoOs, Rte, NeoCel, NeoSrvLibs, NeoConf]
sources:
  spec:
    - { release: R19-11, document: EXP_LayeredSoftwareArchitecture, section: "Architecture - Overview of Software Layers; Content of Software Layers - Sensor/Actuator Software Components; Interfaces - General Rules" }
  code:
    - { package: Mcal, path: "Mcal" }
    - { package: NeoIoSrv, path: "NeoIoSrv" }
    - { package: NeoAirSnsr, path: "NeoAirSnsr" }
status: reviewed
---

# Cornell Notes

## Topic: Layer map of all packages

### Cue Column
- Which AUTOSAR layer holds most packages of the reference package, and which holds exactly one?
- Where does device encapsulation sit, and what is its AUTOSAR counterpart?
- Why is the whole MCAL a single package?
- Which clusters fall outside the AUTOSAR layer stack, and why do they exist?
- Which layer interactions does AUTOSAR forbid, and which does it allow only as callbacks?
- How would you place a package you have never seen?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  A["Application layer"]:::app
  R["RTE"]:::rte
  S["Services layer"]:::svc
  E["ECU abstraction layer"]:::ecua
  M["Microcontroller abstraction layer (MCAL)"]:::mcal
  C["Complex drivers"]:::cdd
  A --> R --> S --> E --> M
  R --> C --> M
  classDef app fill:#cfe8ff,stroke:#333
  classDef rte fill:#ffe4b3,stroke:#333
  classDef svc fill:#e6d9ff,stroke:#333
  classDef ecua fill:#d9f2d9,stroke:#333
  classDef mcal fill:#ffd6d6,stroke:#333
  classDef cdd fill:#fff3b0,stroke:#333
```
*The coarse AUTOSAR view: four basic-software layers under the RTE; complex drivers span from the RTE down to the hardware.*

AUTOSAR splits the basic software into the services layer, the ECU abstraction layer,
the microcontroller abstraction layer (MCAL) and complex drivers, which reach from the
hardware up to the RTE (EXP_LayeredSoftwareArchitecture, "Overview of Software
Layers"). Each layer has a task: the MCAL makes higher layers independent of the
microcontroller, the ECU abstraction makes them independent of the ECU's board layout,
services offer infrastructure such as memory, communication and the OS. Sensor and
actuator software components sit *above* the RTE, in the application layer, but are
tied to local signals ("Content of Software Layers", Sensor/Actuator Software
Components). Layer use is regulated: a layer may use the layers below, the MCAL may not
be bypassed, all layers may use system services, and some uses are allowed only as
callbacks ("Interfaces: General Rules", layer interaction matrix). General topic:
[Layered Architecture](../../../../02_Software/19_AUTOSAR/01_Layered-Architecture/).

#### 2. In the Reference Package
This knowledge base gives each of its 21 clusters one layer in `architecture.toml`. The
assignment is ours, made from package purposes; it is a map for study, not a statement
of the supplier.

```mermaid
flowchart TB
  subgraph APP["Application layer"]
    A1["01–07 Application domains: 47 packages"]:::app
    A2["08 Device Encapsulation: 16"]:::app
  end
  R1["16 RTE: Rte"]:::rte
  subgraph SVC["Services layer"]
    S1["11 Communication Stack: 10"]:::svc
    S2["12 Infrastructure: 8"]:::svc
    S3["14 Memory Stack: Mem"]:::svc
    S4["15 System Services: 13, incl. NeoOs"]:::os
  end
  E1["13 IO Services: 3"]:::ecua
  M1["09 MCAL: Mcal"]:::mcal
  C1["10 Complex Drivers: 5"]:::cdd
  L1["17 AUTOSAR Libraries: 4"]:::svc
  APP --> R1 --> SVC --> E1 --> M1
  R1 --> C1 --> M1
  APP -.-> L1
  classDef app fill:#cfe8ff,stroke:#333
  classDef rte fill:#ffe4b3,stroke:#333
  classDef svc fill:#e6d9ff,stroke:#333
  classDef ecua fill:#d9f2d9,stroke:#333
  classDef mcal fill:#ffd6d6,stroke:#333
  classDef cdd fill:#fff3b0,stroke:#333
  classDef os fill:#e0e0e0,stroke:#333
```
*The 17 clusters that sit in the AUTOSAR layer stack, with package counts; libraries are used from every layer, so they hang at the side.*

##### Per layer
| Layer | Clusters | Packages | Character in the reference package |
|---|---|---|---|
| Application | 01–07 | 47 | Engine functions: air, fuel, combustion, exhaust, torque, vehicle, supervision |
| Device encapsulation | 08 | 16 | Sensors and actuators as physical values, with plausibility and fault reporting |
| RTE | 16 | 1 | `Rte`: configuration and generator inputs; the RTE itself is generated |
| Services | 11, 12, 14, 15 | 32 | Communication, platform infrastructure, NV memory, system services and OS |
| ECU abstraction | 13 | 3 | IO services between MCAL and device encapsulation, external IO chips |
| MCAL | 09 | 1 | `Mcal`: nine AUTOSAR drivers plus vendor drivers |
| Complex drivers | 10 | 5 | Engine position, injector and solenoid-valve power stages, dosing |
| Library | 17 | 4 | E2E, security, math and powertrain service libraries |

What stands out:
- **The application dominates.** 47 packages, plus 16 of device encapsulation: nearly
  half the packages are function software. The basic software is concentrated in fewer,
  bigger packages (`Mem` alone has 766 files).
- **Device encapsulation is an extra layer.** It corresponds to AUTOSAR's
  sensor/actuator components, but most of it is legacy process code. It reads IO
  services (cluster 13) and offers physical values to the application.
- **One MCAL package.** `Mcal` holds `Adc`, `Dio`, `Gpt`, `Icu`, `Mcu`, `Port`, `Pwm`,
  `Spi`, `Wdg` and about 20 vendor modules (timer module, DMA, MPU, register access). All
  microcontroller-dependent code is in one place, which makes a target change a
  one-package question (to verify in [11 Basic Software / MCAL](../../11_Basic-Software/10_MCAL/)).
- **Complex drivers for engine timing.** Crank and cam processing (`NeoEpm`) and injector
  power stages (`NeoInjVlv`) have timing needs no standard driver covers — exactly the case
  AUTOSAR gives for complex drivers.
- **Infrastructure is a mixed bag.** Cluster 12 holds base types and compiler abstraction
  (`NeoCel`), boot control, calibration support, security and hardware safety. We file it
  under services; several of its packages cut across layers.

##### Outside the layer stack

```mermaid
flowchart LR
  CFG["18 Software and Tool Configuration: 9"]
  CUS["19 Customer Shared Software: 10, names masked Cust"]
  SIM["20 Simulation Support: 3"]
  WS["21 Workspace Folders: 10 entries"]
  CFG -->|"values and constants"| STACK["Layered software"]
  CUS -->|"replaces or adds functions"| STACK
  SIM -->|"stubs and virtual ECU"| STACK
  STACK -->|"build output"| WS
```
*Four clusters are not layers at all: they configure, extend, simulate or result from the layered software.*

Configuration (`NeoConf`, `NeoGConf`, `NeoTOOLCONF`, the element libraries, `NeoCdGen`) is data and
tooling for the build. Customer-shared software is delivered by the vehicle maker and
plugged into the stack (its names are masked here). Simulation support turns the software
into a virtual ECU. The workspace folders (`_neoout`, `_neogen`, `_bin`, …) are listed as pseudo
packages so that every folder at the root has an atlas page.

<details><summary>All 21 clusters with layer and atlas page</summary>

| # | Cluster | Layer | Packages |
|---|---|---|---|
| 01 | [Application Supervisor](../../18_Package-Atlas/01_Application-Supervisor/) | application | 5 |
| 02 | [Air System](../../18_Package-Atlas/02_Air-System/) | application | 3 |
| 03 | [Combustion System](../../18_Package-Atlas/03_Combustion-System/) | application | 6 |
| 04 | [Exhaust System](../../18_Package-Atlas/04_Exhaust-System/) | application | 12 |
| 05 | [Engine and Torque](../../18_Package-Atlas/05_Engine-and-Torque/) | application | 8 |
| 06 | [Fuel System](../../18_Package-Atlas/06_Fuel-System/) | application | 5 |
| 07 | [Powertrain and Vehicle](../../18_Package-Atlas/07_Powertrain-and-Vehicle/) | application | 8 |
| 08 | [Device Encapsulation](../../18_Package-Atlas/08_Device-Encapsulation/) | device encapsulation | 16 |
| 09 | [MCAL](../../18_Package-Atlas/09_MCAL/) | mcal | 1 |
| 10 | [Complex Drivers](../../18_Package-Atlas/10_Complex-Drivers/) | complex driver | 5 |
| 11 | [Communication Stack](../../18_Package-Atlas/11_Communication-Stack/) | services | 10 |
| 12 | [Infrastructure](../../18_Package-Atlas/12_Infrastructure/) | services | 8 |
| 13 | [IO Services](../../18_Package-Atlas/13_IO-Services/) | ECU abstraction | 3 |
| 14 | [Memory Stack](../../18_Package-Atlas/14_Memory-Stack/) | services | 1 |
| 15 | [System Services](../../18_Package-Atlas/15_System-Services/) | services | 13 |
| 16 | [RTE](../../18_Package-Atlas/16_RTE/) | rte | 1 |
| 17 | [AUTOSAR Libraries](../../18_Package-Atlas/17_AUTOSAR-Libraries/) | library | 4 |
| 18 | [Software and Tool Configuration](../../18_Package-Atlas/18_Software-and-Tool-Configuration/) | configuration | 9 |
| 19 | [Customer Shared Software](../../18_Package-Atlas/19_Customer-Shared-Software/) | customer | 10 |
| 20 | [Simulation Support](../../18_Package-Atlas/20_Simulation-Support/) | simulation | 3 |
| 21 | [Workspace Folders](../../18_Package-Atlas/21_Workspace-Folders/) | workspace | 10 |

</details>

#### 3. Worked Example
Place three packages by asking three questions: *does it touch hardware registers?*,
*does it model or control a physical quantity of the engine?*, *does another module
call it as a service?*

1. `NeoIoSrv` — no registers (it calls `Mcal`), no engine physics, offers IO signals and
   IO diagnosis to device encapsulation: **ECU abstraction** (its AUTOSAR module is
   `IoHwAb`).
2. `NeoAirSnsr` — no registers, turns voltages from `NeoIoSrv` into pressures and
   temperatures, used by `NeoAirMod`: **device encapsulation**, the sensor/actuator
   component of AUTOSAR.
3. `NeoEpm` — reads crank and cam edges through timer hardware with tight timing and
   offers engine position to the application: **complex driver**.

The same three questions place almost every package; the exceptions are the
infrastructure packages of cluster 12, which you place module by module.

#### 4. Elsewhere
| Concept | AUTOSAR Classic | Reference package | A typical bare-metal project |
|---|---|---|---|
| Hardware access | MCAL only | `Mcal` package | HAL from the chip vendor |
| Board independence | ECU abstraction | `NeoIoSrv`, `NeoIoExtDev` | Board support package |
| Sensor physics | Sensor/actuator SWCs | Device-encapsulation cluster | Mixed into the application |
| Special timing | Complex drivers | `NeoEpm`, `NeoInjVlv`, `NeoDosCpt` | Interrupt handlers in the application |

**Related**
- General: [Layered Architecture](../../../../02_Software/19_AUTOSAR/01_Layered-Architecture/), [IO Hardware Abstraction and CDD](../../../../02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/), [MCAL](../../../../02_Software/19_AUTOSAR/11_MCAL/)
- This unit: [02 Hierarchy](02_cluster_package_module_group_function_hierarchy.md), [10 Naming and prefixes](10_naming_and_prefixes.md)
- Track: [11 Basic Software](../../11_Basic-Software/), [12 Application Software](../../12_Application-Software/), [18 Package Atlas](../../18_Package-Atlas/)

### Summary Section
<!-- Written by me, from memory, after practising. -->

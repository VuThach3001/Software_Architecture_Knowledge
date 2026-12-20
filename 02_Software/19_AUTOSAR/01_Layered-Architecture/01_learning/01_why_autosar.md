---
id: ar-layered-architecture-n-01-why-autosar
title: Why AUTOSAR exists
kind: concept
packages: [Mcal, NeoIoSrv, NeoCel]
sources:
  spec:
    - { release: R19-11, document: EXP_LayeredSoftwareArchitecture, section: "Introduction (pages 94jt2, 94jt1); 1.1 (94qu9, 94ju3); 1.5 (9dfc8, 92jc9, 94t21, 94p21)" }
    - { release: R19-11, document: RS_Features, section: "1, 4.1.1-4.1.4, 4.1.9" }
    - { release: R19-11, document: TR_Methodology, section: "1.1, 1.3, 2.1" }
    - { release: R19-11, document: TR_ClassicPlatformReleaseOverview, section: "1.3.1, 1.3.2, 1.3.5" }
  code:
    - { package: Mcal, path: "Mcal" }
    - { package: NeoIoSrv, path: "NeoIoSrv" }
    - { package: NeoCel, path: "NeoCel/Standard" }
status: reviewed
---

# Cornell Notes

## Topic: Why AUTOSAR exists

### Cue Column
- What does AUTOSAR mean by "an ECU", and which five properties make such an ECU special?
- Which problem does a layered, standardised basic software solve for a carmaker with many suppliers?
- Name the three top-level layers and the four layers inside the basic software.
- What are the four pillars of the standard: architecture, interfaces, methodology and …?
- What do the conformance classes ICC1, ICC2 and ICC3 say, and what must all three have in common?
- How can a supplier add functionality and still be compliant?
- How does "R19-11" relate to the version `4.5.0` found in module headers?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
    subgraph before["Without a common platform"]
        direction TB
        F1["Function code"] --- D1["Supplier A drivers"] --- H1["Microcontroller A"]
        F2["Same function, rewritten"] --- D2["Supplier B drivers"] --- H2["Microcontroller B"]
    end
    subgraph with["With AUTOSAR Classic"]
        direction TB
        S["Software components (reused)"] --> R["RTE (generated per ECU)"]
        R --> B["Standard basic software (configured)"]
        B --> M["MCAL (only part that changes)"]
        M --> H3["Microcontroller A or B"]
    end
    before -. "standardise layers, APIs and descriptions" .-> with
    classDef app fill:#cfe8ff,stroke:#4a78a8
    classDef rte fill:#ffe4b3,stroke:#b8862b
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    classDef mcal fill:#ffd6d6,stroke:#b35050
    class S,F1,F2 app
    class R rte
    class B srv
    class M,D1,D2 mcal
```
*Left: every hardware change drags the function code along. Right: the function sits on a generated RTE and configured basic software, so a new microcontroller only changes the bottom layer.*

**The problem.** AUTOSAR is written for automotive ECUs, and the layered-architecture
document defines an ECU narrowly: *one* microcontroller with its peripherals, software and
configuration (EXP_LayeredSoftwareArchitecture, page 94jt1). Such an ECU interacts strongly
with sensors and actuators, sits on vehicle networks (CAN, LIN, FlexRay, Ethernet), runs on a
16- or 32-bit microcontroller with little memory, has real-time constraints and executes from
flash. A vehicle has dozens of them, built by different suppliers on different chips. Before a
common platform, the same function was often rewritten for each supplier's drivers, and the
carmaker could not move a function from one ECU to another without re-engineering it.

**The answer, in four pillars.**

| Pillar | What AUTOSAR standardises | Where |
|---|---|---|
| Architecture | Layers and modules with fixed responsibilities | EXP_LayeredSoftwareArchitecture 1.1, 1.2 |
| Interfaces | C APIs of every BSW module and port-based interfaces for components | RS_Features 4.1.9 (RS_BRF_01056); note 03 |
| Methodology | Exchange formats and work products, from the virtual functional bus to the ECU executable | TR_Methodology 1.1, 2.1 |
| Conformance | What "compliant" means for a delivered basic software | EXP_LayeredSoftwareArchitecture 1.5 |

The architecture splits the software into three top-level layers — application, runtime
environment (RTE) and basic software (BSW) — on top of the microcontroller (page 94qu9). The
BSW is split again into services, ECU abstraction, microcontroller abstraction (MCAL) and
complex drivers (page 94ju3). The feature list states the intent behind the split: a hardware
independent layer on a hardware dependent one (RS_BRF_01000), and inside the hardware dependent
part a microcontroller independent layer on a microcontroller dependent one (RS_BRF_01008).
Inside each layer the functionality is cut into separately specified modules with loose
coupling (RS_BRF_01016) and public symbols follow naming rules (RS_BRF_01024). The details of
the layers are in note 02.

**The methodology** is the second half of the promise. The methodology report describes how
the parts of AUTOSAR come together, from the definition of the virtual functional bus to the
generation of an ECU executable (TR_Methodology 1.1). It is deliberately a *work-product flow*,
not a process: it says which activity needs which inputs, not when to do it, and it gives tool
vendors a common language and a common expectation of what their tools must support (1.3). The
system is first designed on the virtual functional bus, independent of ECUs and networks, then
refined into a technical system with a topology of ECUs (2.1).

**Conformance classes** say how much of the inner structure must be standard. An ICC3 basic
software has the individual modules of the standard; ICC2 groups modules into clusters (the
document's example is one CAN cluster from the CAN driver up to the CAN state manager, and it
says AUTOSAR does not fix which clusters are allowed); ICC1 is a proprietary block with no
required modules or clusters, under a standard RTE (pages 9dfc8, 92jc9, 94t21). All three must behave to the outside — towards buses, boot
loaders and applications — as the ICC3 module specifications say (page 94p21).

**Extending without leaving the standard.** Standard modules may be extended and stay
compliant, as long as their configuration is still handled by the automatic BSW configuration
process; functionality the standard does not cover is integrated as a complex driver; new
layers cannot be added (page 94jt1).

> [!NOTE]
> Release names: R19-11 is the November 2019 release; its *internal* release number, the one
> written into module headers as `AR_RELEASE_MAJOR/MINOR/REVISION`, is 4.5.0
> (TR_ClassicPlatformReleaseOverview 1.3.1, 1.3.2 and 1.3.5). R4.2.2 is an older release with the old
> naming. RS_Features itself is marked obsolete in R19-11 (its section 1), but still the
> clearest list of the architecture goals.

#### 2. In the Reference Package
- The reference package is a production engine-ECU software on AUTOSAR Classic. Its packages
  are grouped into clusters that follow the layers: application clusters, device encapsulation,
  RTE, services, IO services (ECU abstraction), MCAL, complex drivers and libraries. The full
  map is in `05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview` (planned
  note [03 Layer map of all packages](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/03_layer_map_of_all_packages.md)).
- The base headers of every module come from `NeoCel` (`NeoCel/Standard` holds the template
  `Std_Types_h.xpt`); the generated `Std_Types.h` in `_neoout` declares AUTOSAR release 4.5.0
  (`STD_AR_RELEASE_MAJOR/MINOR/REVISION_VERSION` = 4, 5, 0), the internal number of R19-11.
- Extension in practice: the `Mcal` package holds the standard drivers (`Adc`, `Dio`, `Gpt`,
  `Icu`, `Mcu`, `Port`, `Pwm`, `Spi`, `Wdg`) next to vendor modules with a `neo_` prefix, and
  `NeoIoSrv` adds IO signal and IO diagnosis services between the MCAL and the device
  encapsulation. That is the "extend, stay
  compliant, configure through the same process" rule from page 94jt1.
- Overview of the package itself: planned note [01 What the reference package is](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/01_what_the_reference_package_is.md).

#### 4. Elsewhere

| Platform | How reuse across hardware is achieved | Configuration |
|---|---|---|
| AUTOSAR Classic | Standard layers and C APIs, generated RTE, MCAL per chip | ARXML, generators, mostly static |
| AUTOSAR Adaptive | POSIX operating system and service-oriented C++ APIs (note 04) | Manifests, partly at run time |
| Zephyr RTOS | Device-driver model with generic driver APIs and a devicetree per board | Kconfig and devicetree, build time |
| Embedded Linux | Kernel driver model and stable user-space ABI | Device tree, kernel config, user space at run time |

Zephyr is the closest open counterpart: one driver API per device class (GPIO, ADC, CAN)
implemented once per chip, so application code moves between boards — the role the MCAL and
ECU abstraction play in AUTOSAR. What Zephyr does not standardise is the exchange of
*descriptions* between companies, which is what the AUTOSAR methodology adds.

**Related**
- Next: [02 Layers and module groups](02_layers_and_module_groups.md) ·
  [03 Standardized vs abstract interfaces](03_standardized_vs_abstract_interfaces.md) ·
  [04 Classic vs Adaptive](04_classic_vs_adaptive.md)
- Methodology in depth: [Methodology and Templates](../../02_Methodology-and-Templates/README.md)
- Rules every module follows: [BSW General](../../05_BSW-General/README.md)
- Specific side: [Architecture overview of the reference package](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->

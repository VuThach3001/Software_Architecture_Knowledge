---
id: ar-layered-architecture-n-02-layers-and-module-groups
title: Layers and module groups
kind: concept
packages: [Mcal, NeoIoSrv, NeoIoExtDev, Rte, NeoCanStack, Mem, NeoEpm, NeoInjVlv]
sources:
  spec:
    - { release: R19-11, document: EXP_LayeredSoftwareArchitecture, section: "1.1 (94qu9, 94ju3, 94ju4, 94ju6, 94ju7, 94jwe, 94ju8, 94ju9, 94j33); module types (94jui, 94juq, 94jwx, 94jww, 94j22, 99j22); 1.2 (oiu42, ddeaq, zzttz, wwwaa, xxdxx); 1.6.1 (a6ztr, 1xdfr)" }
    - { release: R19-11, document: RS_Features, section: "4.1.1, 4.1.2" }
  code:
    - { package: Mcal, path: "Mcal" }
    - { package: NeoIoSrv, path: "NeoIoSrv" }
    - { package: NeoCanStack, path: "NeoCanStack" }
    - { package: Mem, path: "Mem" }
status: reviewed
---

# Cornell Notes

## Topic: Layers and module groups

### Cue Column
- Draw the layers from memory: which ones are inside the BSW, and which one spans from the RTE to the hardware?
- For each layer: what is its task, what is its implementation dependent on, and how independent is its upper interface?
- Why does the I/O hardware abstraction reach up to the RTE, while memory and communication go through services?
- Driver, interface, handler, manager, library: which of them may change the content of the data?
- An internal driver and an external driver: in which layers do they live?
- Which layer may not have horizontal interfaces, and what is the one exception?
- How many layers may a call skip?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
    subgraph APP["Application layer"]
        SWC["Software components"]
        SA["Sensor/actuator components"]
    end
    subgraph RTEL["Runtime environment"]
        RTE["RTE + BSW scheduler"]
    end
    subgraph SRV["Services layer"]
        SYS["System services: Os, EcuM, BswM, Det, Dem, WdgM"]
        MEMS["Memory services: NvM"]
        COMS["Communication services: Com, PduR, ComM, Dcm"]
    end
    subgraph ECUA["ECU abstraction layer"]
        IOH["I/O hardware abstraction"]
        MEMH["Memory HW abstraction: MemIf, Fee, Ea"]
        COMH["Communication HW abstraction: CanIf, CanTrcv"]
        OBD["Onboard device abstraction: WdgIf"]
    end
    subgraph MCALL["Microcontroller abstraction layer"]
        MCUD["Microcontroller drivers: Mcu, Gpt, Wdg"]
        MEMD["Memory drivers: Fls, Eep"]
        COMD["Communication drivers: Can, Spi"]
        IOD["I/O drivers: Dio, Adc, Pwm, Icu"]
    end
    subgraph CDDL["Complex drivers"]
        CDD["Complex driver, e.g. injection"]
    end
    UC[("Microcontroller")]
    SWC --> RTE
    SA --> RTE
    RTE --> SYS & MEMS & COMS & IOH & CDD
    MEMS --> MEMH --> MEMD
    COMS --> COMH --> COMD
    IOH --> IOD
    OBD --> MCUD
    MCUD & MEMD & COMD & IOD --> UC
    CDD --> UC
    classDef app fill:#cfe8ff,stroke:#4a78a8
    classDef rte fill:#ffe4b3,stroke:#b8862b
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    classDef ecua fill:#d9f2d9,stroke:#4c8a4c
    classDef mcal fill:#ffd6d6,stroke:#b35050
    classDef cdd fill:#fff3b0,stroke:#a89120
    classDef os fill:#e0e0e0,stroke:#666
    class SWC,SA app
    class RTE rte
    class SYS,MEMS,COMS srv
    class IOH,MEMH,COMH,OBD ecua
    class MCUD,MEMD,COMD,IOD mcal
    class CDD cdd
    class UC os
```
*Read it top-down: every request from a component enters the RTE, then goes either to a service, straight to the I/O hardware abstraction, or to a complex driver; only the MCAL and complex drivers touch the microcontroller.*

**Three, then six layers.** At the top level AUTOSAR Classic has application, RTE and basic
software on a microcontroller (page 94qu9). The basic software is split into services, ECU
abstraction, microcontroller abstraction (MCAL) and complex drivers (page 94ju3), and each
layer again into functional groups such as memory, communication, I/O, crypto and system
(pages 94ju4, 94j33). The rule behind the split comes from the feature list: hardware
independent above hardware dependent, and inside the hardware dependent part microcontroller
independent above microcontroller dependent (RS_Features 4.1.1, 4.1.2).

| Layer | Task | Implementation depends on | Upper interface |
|---|---|---|---|
| MCAL (94ju6) | Make higher layers independent of the microcontroller | Microcontroller | Standardised, microcontroller independent |
| ECU abstraction (94ju7) | Make higher layers independent of the ECU board layout | ECU hardware, not the microcontroller | Microcontroller and ECU hardware independent |
| Services (94ju8) | OS, network communication, NVRAM, diagnostics, ECU and mode management, watchdog supervision | Mostly nothing hardware-specific | Microcontroller and ECU hardware independent |
| RTE (94ju9) | Make components independent of their mapping to an ECU | Generated per ECU and application | Completely ECU independent |
| Complex drivers (94jwe) | Special devices, very tight timing, migration | May depend on application, microcontroller and board | May depend on all three |

Above the RTE the style changes from *layered* to *component*: components talk through ports
and do not know which layer, or even which ECU, serves them (page 94ju9).

**Seen by stack.** The same layers cut vertically give the stacks — the "module groups" of
the title. One request travels down one column:

```mermaid
flowchart LR
    RTE["RTE"]
    subgraph MEM["Memory stack"]
        NvM["NvM"] --> MemIf["MemIf"] --> Fee["Fee / Ea"] --> Fls["Fls / Eep driver"]
    end
    subgraph COM["Communication stack (CAN)"]
        Com["Com"] --> PduR["PduR"] --> CanIf["CanIf"] --> Can["Can driver"]
    end
    subgraph IO["I/O stack"]
        IoHwAb["I/O hardware abstraction"] --> IoDrv["Dio / Adc / Pwm drivers"]
    end
    UC[("Microcontroller")]
    RTE --> NvM & Com & IoHwAb
    Fls & Can & IoDrv --> UC
    classDef rte fill:#ffe4b3,stroke:#b8862b
    classDef srv fill:#e6d9ff,stroke:#7d5fb2
    classDef ecua fill:#d9f2d9,stroke:#4c8a4c
    classDef mcal fill:#ffd6d6,stroke:#b35050
    classDef os fill:#e0e0e0,stroke:#666
    class RTE rte
    class NvM,Com,PduR srv
    class MemIf,Fee,CanIf,IoHwAb ecua
    class Fls,Can,IoDrv mcal
    class UC os
```
*Turned on its side: layers become columns from the RTE (left) to the microcontroller (right). The I/O row has no services-layer box: the I/O hardware abstraction offers its signals to the RTE directly, while memory and communication need a manager or router in the services layer first.*

The I/O hardware abstraction represents signals as they are wired to the ECU (a voltage, a
frequency) and hides pin connections and inversions (page ddeaq). The communication hardware
abstraction gives one access to a bus channel whether the controller is on-chip or an
external ASIC on SPI (page zzttz); the memory hardware abstraction does the same for on-chip
and external memory, with an EEPROM emulated on flash where needed (page wwwaa).

**Module types.** The layered-architecture document names five kinds of module:

| Type | What it does | Changes data? | Usual layer |
|---|---|---|---|
| Driver | Controls a device; *internal* driver for on-chip, *external* driver for on-board devices | Not stated | MCAL (internal), ECU abstraction (external) |
| Interface | Generic API for one kind of device, independent of number and location | No | ECU abstraction |
| Handler | Interface that arbitrates concurrent clients: buffers, queues, multiplexes | No | Often merged into a driver or interface (SPI handler/driver, ADC driver) |
| Manager | Services for several clients beyond a handler | Yes, may evaluate and adapt | Services |
| Library | Re-entrant functions without state, run in the caller's context | n/a | Callable from all layers |

(Pages 94jui, 94juq, 94jwx, 94jww, 94j22, 99j22.) External drivers reach their device through
MCAL drivers (an external EEPROM through the SPI handler/driver); drivers for memory-mapped
external devices are the exception and sit in the MCAL (page 94juq).

**Rules between layers** (page a6ztr, with the normative matrix on page 1xdfr):

- A layer may use all interfaces of the layer below; skipping one layer should be avoided,
  skipping two or more is not allowed, and the MCAL may never be skipped.
- Horizontal calls are allowed in the services layer (the error manager stores fault data
  through NvM) and in the ECU abstraction; in the MCAL they are not, except configurable
  notifications. A complex driver may use selected other BSW modules.
- A module may use a lower module of another group (SPI for an external device), and every
  layer may use system services.

> [!WARNING]
> "Skipping one layer should be avoided" is a recommendation, "skipping two is not allowed" is
> a rule. A component that includes an MCAL header directly breaks the second one.

![A duty-cycle request travels from a software component down the layers to a pin](assets/02_layers_and_module_groups-signal-down-the-layers.svg)

*Six steps: component, RTE, I/O hardware abstraction, PWM driver, timer, pin. Only steps 5 and 6 — the PWM driver's register access and the timer hardware — change when the microcontroller changes; the call in step 4 uses the standardised driver API.*

#### 2. In the Reference Package
The reference package groups its packages into clusters, and each cluster carries a layer
(`architecture.toml`). The clusters cut *by stack*, not by layer:

| Layer | Clusters and example packages |
|---|---|
| Application | Seven function clusters (air, fuel, combustion, exhaust …) and device encapsulation (`NeoAirSnsr`, `NeoTDev`, `NeoVehDev`) |
| RTE | `Rte` |
| Services | Communication stack (`NeoCanStack`, `NeoComServices`), memory stack (`Mem`), system services (`NeoOs`, `NeoESM`, `NeoBSMM`, `NeoDSMBas`) |
| ECU abstraction | IO services: `NeoIoSrv`, `NeoIoExtDev` (drivers for external power-stage and IO chips) |
| MCAL | `Mcal` |
| Complex drivers | `NeoEpm` (crank and cam), `NeoInjVlv` (injectors), `NeoDosCpt`, `NeoESVlv` |

So `NeoCanStack` holds the CAN driver `neo_Can` (MCAL), `CanIf` and `CanTrcv` (ECU abstraction)
and `CanSM`/`CanNm` (services) in one package: a package is one column of the stack picture, not one band of the
layer picture. Device encapsulation is application software in the role the standard gives to
sensor/actuator components, but not of that type: the generated component descriptions in
`_neoout` (`neo_OsArSchedExtn_Component_SWCD.arxml`) declare its modules as ordinary application
component types, and no sensor/actuator component type occurs anywhere in the package. The complete mapping is
in the planned note [03 Layer map of all packages](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/03_layer_map_of_all_packages.md);
the drivers in [MCAL package tour](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/10_MCAL/01_learning/01_mcal_package_tour.md)
and the complex drivers in [Engine position management](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/12_Complex-Drivers/01_learning/01_engine_position_management.md).

#### 3. Worked Example
One write of a duty cycle, as in the animation, but as a call sequence. The names are
illustrative; a real I/O hardware abstraction is generated per ECU.

```mermaid
sequenceDiagram
    autonumber
    participant OS as Os task
    participant SWC as Valve SWC runnable
    participant RTE as RTE
    participant IOH as I/O HW abstraction
    participant PWM as Pwm driver (MCAL)
    participant HW as Timer + pin
    OS->>SWC: run 10 ms runnable
    SWC->>RTE: Rte_Call_Valve_SetDuty(40 %)
    RTE->>IOH: IoHwAb_Valve_SetDuty(40 %)
    IOH->>IOH: scale % to timer ticks, pick channel 7
    IOH->>PWM: Pwm_SetDutyCycle(7, 0x3333)
    PWM->>HW: write compare register
    HW-->>PWM: output pin changes
    PWM-->>IOH: return
    IOH-->>RTE: E_OK
    RTE-->>SWC: RTE_E_OK
```
*Only the RTE call is visible to the component; the scaling and the channel number belong to the ECU, the register write to the microcontroller.*

In the reference package the same path runs from a device-encapsulation package through the
IO signal services of `NeoIoSrv` to the `Mcal` drivers; the end-to-end trace is the planned note
[Sensor to actuator](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/13_End-to-End-Flows/01_learning/01_sensor_to_actuator.md).

#### 4. Elsewhere

| AUTOSAR layer | Zephyr RTOS | Embedded Linux |
|---|---|---|
| Application + RTE | Application threads, zbus or message queues | User-space processes, IPC |
| Services | Subsystems: logging, settings, networking, storage | Kernel subsystems, daemons |
| ECU abstraction | Devicetree bindings: which pin, which bus | Device tree, board files |
| MCAL | Device drivers behind generic APIs (`gpio`, `adc`, `pwm`) | Platform drivers |
| Complex drivers | Out-of-tree drivers with their own API | Custom kernel modules |

Zephyr has no generated RTE: threads call driver APIs directly, and the devicetree, compiled
into the image, plays the role of the ECU abstraction's board knowledge. Linux draws a hard
line at the user/kernel boundary instead of a generated layer.

**Related**
- [01 Why AUTOSAR exists](01_why_autosar.md) · [03 Standardized vs abstract interfaces](03_standardized_vs_abstract_interfaces.md)
- Stacks in depth: [Communication stack](../../08_Communication-Stack/README.md) ·
  [Memory stack](../../09_Memory-Stack/README.md) · [MCAL](../../11_MCAL/README.md) ·
  [I/O hardware abstraction and CDD](../../12_IO-Hardware-Abstraction-and-CDD/README.md)
- Specific side: [Layer map of all packages](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/01_learning/03_layer_map_of_all_packages.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->

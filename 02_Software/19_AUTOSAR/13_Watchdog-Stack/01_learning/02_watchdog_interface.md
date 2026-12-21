---
id: ar-watchdog-stack-n-02-watchdog-interface
title: Watchdog interface
kind: concept
packages: [NeoWdgS, Mcal, NeoIoExtDev, NeoSftyHw, NeoIoSrv, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_WatchdogInterface, section: "1, 7.1, 7.2.1, 8.2.1, 8.3, 8.3.1, 8.3.2, 8.5" }
    - { release: R19-11, document: SWS_WatchdogDriver, section: "7.5, 7.7" }
    - { release: R19-11, document: SWS_WatchdogManager, section: "1.4, 7.4.2" }
  code:
    - { package: configuration_output, path: "_neoout/WdgIf_Cfg.h" }
    - { package: configuration_output, path: "_neoout/WdgIf_Cfg.c" }
    - { package: configuration_output, path: "_neoout/WdgM_Cfg.c" }
    - { package: configuration_output, path: "_neoout/neo_OsArSchedExtn_OsOverallConf.xml" }
    - { package: NeoWdgS, path: "NeoWdgS/WdgIf" }
    - { package: NeoWdgS, path: "NeoWdgS/WdgM/WdgM_Prv.c" }
    - { package: Mcal, path: "Mcal/Wdg" }
    - { package: NeoIoExtDev, path: "NeoIoExtDev" }
    - { package: NeoSftyHw, path: "NeoSftyHw" }
    - { package: NeoIoSrv, path: "NeoIoSrv" }
    - { package: NeoConf, path: "NeoConf" }
    - { package: configuration_output, path: "_neoout/EcuM_Cfg_Shutdown.c" }
status: draft
---

# Cornell Notes

## Topic: Watchdog interface

### Cue Column
- What does the watchdog interface decide, and what does it leave to others?
- What does a trigger condition of 19 ms mean for a driver that runs every 10 ms?
- Which watchdog of the reference package does WdgM not control?
- What happens to the hardware watchdogs if WdgM itself stops running?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  M["WdgM<br/>May the watchdogs be serviced?"] -->|"device index, time in ms"| I["WdgIf<br/>Which driver is it?"]
  I --> D0["Wdg driver, internal watchdog"]
  I --> D1["Wdg driver, external watchdog"]
  D0 --> H0["Watchdog on the microcontroller"]
  D1 -->|"SPI or DIO"| H1["Watchdog in another chip"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class M svc
  class I,D1 ecu
  class D0 mcal
```
*The layering in the standard. WdgIf only selects the driver. The decision is made above it and the timing below it.*

The Watchdog Interface (WdgIf) is a thin layer between the Watchdog Manager (WdgM) and the watchdog
drivers. An ECU can have several watchdogs, for example one in the microcontroller and one in
another chip. WdgIf gives all of them the same two functions (1, 8.3):

| Function | Meaning |
|---|---|
| `WdgIf_SetMode` | Switch a watchdog to off, slow or fast mode. Slow means a long timeout, fast a short one. |
| `WdgIf_SetTriggerCondition` | Allow the driver to service its watchdog for a given time in milliseconds. |

The first parameter of both is the **device index**. It starts at 0 and selects the driver. A table of function
pointers is one suggested solution. With a single driver the index is ignored, and a macro can
replace the whole layer (8.3).

WdgIf must not add functions of its own, and it does not hide the properties of a driver (7.1). It
has no cyclic function (8.5).

##### The trigger condition is a permission

WdgM does not service the hardware. It gives the driver a permission that runs out:

1. WdgM sets the trigger condition again in each cycle, as long as the global status allows it.
2. The driver keeps the condition as a counter. At each service it checks the counter. If the
   counter is above 0, the driver services the hardware and counts down by one.
3. At 0 the driver does nothing. The hardware watchdog then runs out.

This separates two concerns (Wdg 7.7). The driver can service the hardware with exact timing, and
WdgM can run in a normal task. The scheme also covers a failure of WdgM itself. If WdgM stops
running, nobody renews the permission (WdgM 1.4).

#### 2. In the Reference Package

```mermaid
flowchart LR
  M["WdgM"] -->|"index 0 to 5"| I["WdgIf device table"]
  I --> D["6 internal watchdogs<br/>one per core"]
  X["Controller monitoring<br/>in NeoSftyHw"] --> E["WdgIf extra functions"]
  E --> S["Watchdog in the<br/>supervisor chip"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class M svc
  class I,E,S,X ecu
  class D mcal
```
*Two separate paths use WdgIf. WdgM controls only the upper one.*

##### Path 1: six internal watchdogs

`_neoout/WdgIf_Cfg.c` holds a table with six entries, indexes 0 to 5. Each entry has two function
pointers, one per function of the table in part 1. They lead to six instances of the driver in
`Mcal/Wdg`, one for each core.

| Setting | Value |
|---|---|
| Devices triggered by WdgM in mode "Run" | 6 |
| Watchdog mode | Fast, for all six |
| Trigger condition | 19 ms |
| Hardware timeout in fast mode | 30 ms |
| Driver service period | 10 ms, from a 10 ms infrastructure task on each core |
| Time allowed after driver initialization | 500 ms |

In the mode "Initial" WdgM triggers no watchdog. The 500 ms bridge the time until the mode "Run".

Two phases bypass the counter and service the hardware directly: the tasks of a calibration wake-up mode, and
some steps and waiting loops during shutdown.

An index above 5 is rejected: WdgIf reports a development error and calls no driver, as the
standard asks (7.2.1).

##### Path 2: the external watchdog

The external watchdog sits in a supervisor chip `<Device>`, whose driver is in `NeoIoExtDev`. It is a
query and answer watchdog. The chip asks a question, and the software must send the right answer in
time. This tests more than a simple service, because the answer has to be computed.

The device table has no entry for it. WdgIf has a second structure with 34 function pointers for this
kind of chip, and 26 of them are filled here. The main user is the controller monitoring in `NeoSftyHw`. It runs in
a monitoring task on core 0 and sends the answers. Some shutdown loops, for example in `NeoIoSrv`, also serve the chip.
**WdgM neither triggers nor stops the external watchdog.**

##### Differences from the standard

| Topic | R19-11 | Reference package |
|---|---|---|
| Scope of WdgIf | No added functions (7.1) | Many extra functions, for example to service a watchdog during shutdown |
| Choice of the driver | By device index (8.3) | Standard functions by index. Some extra functions use the number of the running core |
| External watchdog | A driver with the same functions as an internal one (Wdg 7.5) | Its own set of functions, outside the device table |

#### 3. Worked Example

How long does the hardware survive after the last useful call of WdgM? The driver first converts
the trigger condition into a counter. It divides by its own period and drops the remainder:

$$\text{counter} = \lfloor 19 / 10 \rfloor = 1$$

One WdgM call therefore pays for **one** service, although 19 ms sounds like almost two. Both run
every 10 ms, so the counter goes 1, 0, 1, 0 in normal operation.

```mermaid
sequenceDiagram
  participant M as WdgM
  participant D as Wdg driver, core 0
  participant H as Hardware, 30 ms
  M->>D: 19 ms, counter becomes 1
  D->>H: service, counter becomes 0
  Note over M: WdgM hangs from here on
  D-->>D: counter is 0, no service
  D-->>D: counter is 0, no service
  Note over H: 30 ms after the last service the time runs out
```
*A hanging WdgM. The driver uses up the last permission and then stays silent.*

Now compare two faults. T is the time of the last call that WdgM makes.

| Fault | Call at T | Last service | Hardware runs out |
|---|---|---|---|
| WdgM hangs after T | 19 ms, counter 1 | Up to 10 ms **after** T | 30 to 40 ms after T |
| WdgM reports STOPPED at T | 0 ms, counter 0 | Up to 10 ms **before** T | 20 to 30 ms after T |

The numbers assume that both functions keep their 10 ms period. The same division gives the start value:
500 / 10 = 50 services after driver initialization. WdgM must take over before they are used up.

It also shows a trap. A trigger condition of 9 ms would give 9 / 10 = 0. The driver would never
service the hardware, although WdgM reports that all is well.

#### 4. Elsewhere

A small ECU with one internal watchdog needs no table. There, `WdgIf_SetTriggerCondition` can be a
macro for the driver function. In other projects the external watchdog has a normal watchdog driver, which
uses SPI. WdgM then controls it with one more device index and one more trigger entry.

**Related**
- [01 · Watchdog manager supervision types](01_watchdog_manager_supervision_types.md)
- [Memory abstraction interface](../../09_Memory-Stack/01_learning/03_memory_abstraction_interface.md), the same idea of a device index for memory
- [Shutdown and after-run](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/11_shutdown_and_after_run.md), where the watchdog gets a long timeout
- [Reference package · Safety](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/13_Safety/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->

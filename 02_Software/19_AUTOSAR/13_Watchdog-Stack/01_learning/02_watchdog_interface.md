---
id: ar-watchdog-stack-n-02-watchdog-interface
title: Watchdog interface
kind: concept
packages: [NeoWdgS, Mcal, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_WatchdogInterface, section: "1, 7.1, 7.2.1, 8.2.1, 8.3, 8.3.1, 8.3.2, 8.5" }
    - { release: R19-11, document: SWS_WatchdogDriver, section: "7.5, 7.7, 8.3.3" }
    - { release: R19-11, document: SWS_WatchdogManager, section: "1.4, 7.4.2" }
  code:
    - { package: NeoWdgS, path: "NeoWdgS/WdgIf" }
    - { package: Mcal, path: "Mcal/Wdg" }
    - { package: configuration_output, path: "_neoout/WdgIf_Cfg.h" }
    - { package: configuration_output, path: "_neoout/WdgIf_Cfg.c" }
    - { package: configuration_output, path: "_neoout/WdgM_Cfg.c" }
status: reviewed
---

# Cornell Notes

## Topic: Watchdog interface

### Cue Column
- What does the watchdog interface decide, and what does it leave to others?
- How does a call with a device index find the right driver instance?
- How many services does a trigger condition of 120 ms allow if the driver runs every 25 ms?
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
replace the whole layer (8.3). With several drivers and error detection switched on, a call with an unknown index is
reported as a development error and reaches no driver (7.2.1).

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

The unit changes on the way. WdgM speaks in milliseconds, the driver counts services. The driver does
the conversion itself (Wdg 8.3.3). Part 3 shows why this step deserves attention.

#### 2. In the Reference Package

This part shows the structure and the files of the interface.

```mermaid
flowchart LR
  M["WdgM"] -->|"device index"| T["WdgIf device table<br/>two pointers per entry"]
  T --> D["Wdg driver instances<br/>one per core"]
  E["WdgIf second structure<br/>pointers to extra functions"] --> X["Driver of the<br/>external watchdog"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef ecu fill:#d9f2d9,color:#193c2c
  classDef mcal fill:#ffd6d6,color:#512321
  class M svc
  class T,E,X ecu
  class D mcal
```
*Both parts of WdgIf use the same pattern: a constant structure of function pointers that leads to a driver.*

##### Generated instead of fixed

The folder `NeoWdgS/WdgIf` holds templates and a small header, but no finished C file. The generator writes the whole
module, because its content depends on the configured drivers:

| File in `_neoout` | Kind of data |
|---|---|
| `WdgIf_Cfg.h` | Includes of the configured drivers, feature switches, and a symbolic name for each device index |
| `WdgIf_Cfg.c` | The device table, the structure for the external watchdog, and the functions that use them |
| `WdgM_Cfg.c` | The other side: one trigger entry per watchdog, which names its device index |

##### The device table

The table is an array of entries. Its index is the device index. Each entry has two function pointers, one per
function of the table in part 1. They lead to one instance of the driver in `Mcal/Wdg`, and there is one instance per
core. A call then takes three steps:

1. WdgM reads the symbolic device name from its trigger entry and passes it as the index.
2. WdgIf takes the entry at this index and calls the pointer.
3. The function of the driver instance runs. It passes the data of its own instance to code that all
   instances share.

WdgM contains no driver name. A new driver instance needs new configuration and a new generation run, but no
change in the code of WdgM.

##### The structure for the external watchdog

The ECU also has an external watchdog. Its driver has functions of its own. WdgIf holds them in a second structure of
function pointers. The pattern is the same: the caller includes only WdgIf, and the generated pointers lead to the driver.

This note makes no statement about the supervision settings of a particular build.

#### 3. Worked Example

> [!NOTE]
> All values in this example are invented. They are the same as in note 01 and do not come from the reference package.

| Setting | Invented value |
|---|---|
| Trigger condition | 120 ms |
| Service period of the driver | 25 ms |
| Period of the WdgM main function | 50 ms |
| Hardware timeout | 80 ms |

How long does the hardware survive after the last useful call of WdgM? Assume a driver that converts the
trigger condition into a counter. It divides by its own period and drops the remainder:

$$\text{counter} = \lfloor 120 / 25 \rfloor = 4$$

One WdgM call therefore pays for **four** services. They cover 100 ms, not 120 ms. In normal operation the driver runs twice
between two WdgM calls. The counter goes 4, 3, 2 and is then set to 4 again, so it never reaches 0.

```mermaid
sequenceDiagram
  participant M as WdgM
  participant D as Wdg driver
  participant H as Hardware, 80 ms
  M->>D: 120 ms, counter becomes 4
  Note over M: WdgM hangs from here on
  D->>H: service, counter becomes 3
  D->>H: service, counter becomes 2
  D->>H: service, counter becomes 1
  D->>H: service, counter becomes 0
  D-->>D: counter is 0, no service
  Note over H: 80 ms after the last service the time runs out
```
*A hanging WdgM. The driver uses up the last permission and then stays silent.*

Now compare two faults. T is the time of the last call that WdgM makes.

| Fault | Call at T | Last service | Hardware runs out |
|---|---|---|---|
| WdgM hangs after T | 120 ms, counter 4 | 75 to 100 ms **after** T | 155 to 180 ms after T |
| WdgM reports STOPPED at T | 0 ms, counter 0 | Up to 25 ms **before** T | 55 to 80 ms after T |

The first service after T comes within 25 ms, and three more follow. This gives the 75 to 100 ms. The
numbers assume that both functions keep their periods.

**The general lesson about integer division:** only whole periods count.

| Trigger condition | Division | Counter | Effect |
|---|---|---|---|
| 125 ms | 125 / 25 = 5 | 5 | 5 ms more than 120 ms buy a whole service |
| 120 ms | 120 / 25 = 4.8 | 4 | 20 ms of the condition are lost |
| 20 ms | 20 / 25 = 0.8 | 0 | The driver never services the hardware, although WdgM reports that all is well |

So choose the condition as a multiple of the service period, and check the counter, not the milliseconds.

#### 4. Elsewhere

A small ECU with one internal watchdog needs no table. There, `WdgIf_SetTriggerCondition` can be a
macro for the driver function. For an external watchdog, the standard describes a driver with the same functions as
an internal one, which reaches its chip over SPI or DIO (Wdg 7.5). Such a driver is simply one more entry in the
device table.

**Related**
- [01 · Watchdog manager supervision types](01_watchdog_manager_supervision_types.md)
- [Memory abstraction interface](../../09_Memory-Stack/01_learning/03_memory_abstraction_interface.md), the same idea of a device index for memory
- [Shutdown and after-run](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/01_learning/11_shutdown_and_after_run.md)
- [Reference package · Safety](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/13_Safety/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->

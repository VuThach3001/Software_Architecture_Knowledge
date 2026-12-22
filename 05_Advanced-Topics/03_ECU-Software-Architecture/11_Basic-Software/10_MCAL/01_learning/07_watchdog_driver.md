---
id: ecu-bsw-mcal-n-07-watchdog-driver
title: Watchdog driver
kind: concept
packages: [Mcal, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_WatchdogDriver, section: "7.6, 8.3.1, 8.3.2, 8.3.3" }
    - { release: R19-11, document: SWS_BSWGeneral, section: "5.1.1" }
  code:
    - { package: Mcal, path: "Mcal/Wdg" }
    - { package: NeoConf, path: "NeoConf/Mcal/Wdg" }
    - { package: configuration_output, path: "_neoout/Wdg_<vi>_<instance>_Cfg.c" }
    - { package: configuration_output, path: "_neoout/WdgIf_Cfg.c" }
status: draft
---

# Cornell Notes

## Topic: Watchdog driver

### Cue Column
- How can several driver instances share one set of functions?
- Which file roles belong to one instance, and which to all of them?
- In general, which kind of lock fits which danger?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  IF["WdgIf<br/>table of instances"] --> A["Instance A<br/>generated"]
  IF --> B["Instance B<br/>generated"]
  A --> S["Shared functions<br/>hand-written"]
  B --> S
  S --> H["Family file<br/>registers"]
  classDef mcal fill:#ffd6d6,color:#512321
  classDef ecu fill:#d9f2d9,color:#193c2c
  class A,B,S,H mcal
  class IF ecu
```
*Thin generated layers around one driver. Each layer brings its own state.*

A watchdog is a timer that resets the ECU when software does not service it in time. The roles of
manager, interface and driver are in the general topics
[MCAL](../../../../../02_Software/19_AUTOSAR/11_MCAL/README.md) and
[Watchdog stack](../../../../../02_Software/19_AUTOSAR/13_Watchdog-Stack/README.md).

This note is only about the construction of the driver. A chip can have several watchdogs of the
same kind. Nobody wants several copies of the driver code. The note does not show the settings of the
package. **All numbers below are invented.**

#### 2. In the Reference Package

**One name per instance.** AUTOSAR allows the same kind of driver to exist more than once. Vendor
number and a short text are then part of every name (SWS_BSWGeneral 5.1.1). So the package has
no function that is called just `Wdg_Init`. It has one function per instance, of the form
`Wdg_<vi>_<instance>_Init`. The same rule holds for file names and error codes. Two instances can
therefore be linked into one image without a name clash.

**Three groups of files:**

| Group | Written by | Content |
|---|---|---|
| Shared common files | Driver supplier | Parameter checks, state changes, calculation of the service count |
| Shared family files | Driver supplier | Register access for one microcontroller family |
| Instance files | Generator | State, settings and names of one instance |

The first two follow the pattern of [note 02](02_driver_file_pattern_and_device_variants.md). A
new chip family needs new family files only. The logic above stays the same and does not have to be
tested again in every detail.

**What the generator writes for one instance:**

| File role | Content |
|---|---|
| Configuration source | One state structure and small functions of one line each |
| Post-build source | The settings of the driver modes and the default mode |
| Header | Names, error codes and prototypes, included by `WdgIf` |
| Report | The settings as text, for a review |

One more header is common to all instances. It holds the switches for the shared code.

**The small functions add the address of the state.** Each one calls a shared function and passes
a pointer. This is how C programmers write objects. The idea, in own words with invented names:

```c
static WdgState StateA = { .regs = WATCHDOG_A, .settings = &SettingsA };

void Wdg_A_SetTriggerCondition(uint16 timeout)
{
    Wdg_Shared_SetTriggerCondition(&StateA, timeout);
}
```

The state holds the address of the register block, a pointer to the settings, the current mode and
the counter. The shared functions do not contain any instance number. The interface sees
normal AUTOSAR functions and does not notice the trick.

**The interface selects by table.** `WdgIf` has a generated table with one entry per device. An entry
holds the function pointers for "set mode" and "set trigger condition". The manager passes a device
number, and `WdgIf` calls through the table. The generator fills the table from the same
configuration as the instance files, so both always fit together.

**Locks are a project choice.** As for the other drivers, the lock functions are in `NeoConf`. Which ones this
driver uses is not shown here. The general rule for any shared driver code is:

| Danger | Kind of lock that helps | Reason |
|---|---|---|
| Code on another core uses the same data | Lock across cores | Switching off local interrupts does not stop another core |
| An interrupt of the own core comes in between | Interrupts of the own core off | A lock across cores alone does not help if it lets interrupts through |

If both dangers exist, both protections are needed together.

**Relation to the standard:**

| Topic | Standard | Package |
|---|---|---|
| Set mode, set trigger condition | One function each per driver (8.3.2, 8.3.3) | One generated wrapper each per instance |
| Hardware service | The instance accesses the hardware directly. A timer or a Gpt callback may start it (7.6). | The same, in a function of the shared code |
| Several devices | Selected by `WdgIf` with a device number | The same |

#### 3. Worked Example

What does the sharing save? Take invented sizes: four instances, 800 bytes of shared code,
200 bytes of generated functions and 60 bytes of data for each instance.

1. Shared design, code: $800 + 4 \times 200 = 1{,}600$ bytes.
2. Four full copies without wrappers: $4 \times 800 = 3{,}200$ bytes.
3. The sharing saves $3{,}200 - 1{,}600 = 1{,}600$ bytes, or 50 %.
4. The data is the same in both designs: $4 \times 60 = 240$ bytes.
5. With one instance only, the shared design needs $800 + 200 = 1{,}000$ bytes. That is more than the 800
   bytes of a plain driver. The break-even follows from $800 + 200n = 800n$, so $n = 1.33$. From
   two instances on, sharing wins.

The bytes are not the main point. A correction in the shared code is made once and is valid for all
instances. A safety review has one function to read instead of four.

The price is one extra call and an indirect register access. A watchdog is serviced rarely compared
with other driver work, so nobody notices it.

#### 4. Elsewhere

A single-core ECU often has one watchdog and one plain `Wdg` module. The register addresses are
fixed in the code, and no state structure is needed.

Some projects let the generator write complete, separate driver code per instance. The compiler
can then optimise each copy, and no pointer is passed. This fits very small and very fast functions.
For a watchdog, shared code is the better choice, because correctness counts more than speed.

A CAN driver solves the same problem inside one module: one set of functions, and the controller
number is a parameter of each call. AUTOSAR defines it that way, so no name per instance is
needed.

**Related**
- [02 · Driver file pattern and device variants](02_driver_file_pattern_and_device_variants.md)
- [Watchdog stack (general)](../../../../../02_Software/19_AUTOSAR/13_Watchdog-Stack/README.md)
- [Safety](../../13_Safety/README.md)
- [Watchdog hardware](../../../../../02_Software/03_Microcontrollers/05_Watchdog/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->

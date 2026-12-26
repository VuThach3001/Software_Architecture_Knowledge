---
id: ecu-bsw-fault-management-n-08-default-error-tracer
title: Default error tracer
kind: concept
packages: [NeoDSMBas, NeoConf, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DefaultErrorTracer, section: "7.2, 7.3, 8.1.3.2, 8.2.1.3" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/Det/Det.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/Det/Det_Validate.chk" }
    - { package: NeoDSMBas, path: "NeoDSMBas/Det/Det_Externals_h.xpt" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFES/neodfes_monitoring.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFES/neodfes_mon.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFES/neodfes_aux_background.c" }
    - { package: NeoConf, path: "NeoConf/NeoDSMBas/Det/Det_ErrorSaver.c" }
    - { package: configuration_output, path: "_neoout/Det_Cfg.h" }
    - { package: configuration_output, path: "_neoout/Det_Cfg_SWCD.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Default error tracer

### Cue Column
- Which kind of problem belongs to Det, and which one to the fault memory?
- What is generated for Det, and what is written by hand?
- What does the second recorder in the fault manager store?
- How do you find the newest record in a ring buffer?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  P{"What went wrong?"}
  P -->|"A module was called in a wrong way"| D["Det buffer"]
  P -->|"The car or the ECU has a fault"| E["Event memory"]
  P -->|"The fault manager found and repaired wrong internal data"| J["Internal journal"]
```
*Three recorders for three kinds of problems. This note compares the first and the last one.*

The **Default Error Tracer** (Det) receives errors that a developer should correct, for example a call with a
wrong parameter. A report has four numbers: module, instance, function and error. The topic
[Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md) shows how Det is
built into the package, what its buffer keeps, and how to read an entry. This note adds two things: how Det is built,
and how the fault manager records its own problems.

#### 2. In the Reference Package

##### What is generated

`NeoDSMBas/Det` contains one small C file and a set of templates. A generator fills them from the
configuration:

| Output | Content |
|---|---|
| `Det_Cfg.h` | Buffer size, switches, list of the hooks |
| `Det_Externals.h` | Declarations of the project functions that Det calls |
| Software component description | Ports for the application |
| Module description | The module as the RTE generator sees it |

The function `Det_ErrorSaver` is written by hand in `NeoConf`. The configuration contains only its name. This is
the usual pattern for a **hook**: the generic module calls a function that the project supplies (SWS Det 7.2).

Before generation, a validation rule checks the configuration. Forwarding to the log and trace module is only
allowed if this module exists. So a wrong combination stops the build and does not surprise anyone in the car.

##### Reports from the application

Basic software calls `Det_ReportError` directly. An application component cannot do that, because it only knows
its ports. For this case the standard defines a service interface with one port per module and instance (SWS Det
8.2.1.3). The caller passes two numbers, and the port adds the other two.

Such a port can offer three operations, one for each kind of error: development error, runtime error and transient fault.

##### Who reports

The development checks of a module are a build option. A module calls Det only if its checks are part of the
build. So an empty Det buffer says something only about modules that were built with their checks. This is true
for every AUTOSAR project.

##### The second recorder

The fault manager has its own recorder, separate from Det. We call it the **journal**. A background function
checks the internal data step by step, for example:

- Does each memory entry belong to a check that knows about its entry?
- Does a check have two entries?
- Do the check state and the entry agree about the last verdict?
- Are all counters within the limits of the fault class?

One entry is checked per turn. If something does not fit, the function repairs the data and writes a record.
Other parts of the fault manager can write to the journal too.

| | Det buffer | Journal |
|---|---|---|
| Reported by | modules that were called wrongly | the fault manager itself |
| Content | module, instance, function, error | kind, object, parameter |
| When full | keeps the first kinds | overwrites the **oldest** record |
| Repetition | a known report is not stored again | a direct repetition of the same kind is skipped, unless an option allows it |
| After a reset | cleared at the start | kept in the environment RAM |

The two answers to "what if it is full?" fit the purposes. For a wrong call, the first error is usually the
interesting one, because later ones can be effects. For slow damage of data, the latest history is more useful.

##### Reading the journal

The journal is a **ring buffer** whose size is a power of two. A write pointer counts up all the time. The place
of a record is the pointer modulo the size. The pointer itself shows the next place, so the newest record is one
place before it.

#### 3. Worked Example

A developer reads the journal in the debugger. All values are invented. The size is 8 and the write pointer is
11.

1. Next place to write: 11 mod 8 = **3**.
2. Newest record: (11 − 1) mod 8 = **2**.
3. The pointer is above 8, so the ring was full once. The oldest record is at the next place to write, so at 3.
4. In total 11 records were written. 11 − 8 = 3 of them are overwritten.

The records from new to old are at the places 2, 1, 0, 7, 6, 5, 4, 3.

The newest record says: kind "check state and entry disagree", object = check 70, parameter = entry 4. The
fault manager has already repaired the data. The question for the developer is what could have changed them:

- Was the software stopped in the debugger between two steps of an update?
- Did a new program start with an old environment RAM?
- Did another module write into this memory?

Then look at the Det buffer. If it is empty, no module built with checks has reported a wrong call since the
last start. Both recorders together give more than each one alone.

> [!NOTE]
> The pointer has a limited range. After its largest value it starts again at 0. If its value is below the size, you cannot tell from
> the pointer alone if the ring was already full. Look for empty records.

#### 4. Elsewhere

Many embedded projects use an assert macro in place of Det. It stops at the wrong place and shows the file and
line, which is comfortable in a debugger. In a running car a stop is not acceptable. The log and trace module of
AUTOSAR sends messages to a PC over a bus, so nobody needs a debugger. For internal damage of data,
operating systems on a PC use a similar idea as the journal: a file system check that repairs and writes a log.

**Related**
- [02 · Fault checks](02_fault_checks.md)
- [07 · Autosar adapter for DEM and FIM](07_autosar_adapter_for_dem_and_fim.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->

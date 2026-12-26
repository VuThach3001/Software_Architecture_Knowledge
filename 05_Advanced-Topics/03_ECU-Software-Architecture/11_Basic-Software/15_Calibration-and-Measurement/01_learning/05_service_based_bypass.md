---
id: ecu-bsw-calibration-and-measurement-n-05-service-based-bypass
title: Service-based bypass
kind: flow
packages: [NeoCalSup, configuration_output, generated_intermediates, NeoConf]
sources:
  spec:
    - { release: R19-11, document: SWS_RTE, section: "4.9, 4.9.5, 4.9.5.1, 4.9.5.2, 4.9.5.3" }
  code:
    - { package: NeoCalSup, path: "NeoCalSup/neo_Svbb/neo_Svbb_ServicePoint.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_Svbb/neo_Svbb_ExecuteOrgFunction.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_SvbbProbe/neo_SvbbProbe_SpPre.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_SvbbProbe/neo_SvbbProbe_SpPost.c" }
    - { package: NeoCalSup, path: "NeoCalSup/neo_SvbbProbe/neo_SvbbProbe_processStimdata.c" }
    - { package: configuration_output, path: "_neoout/neo_Svbb_Rte_Cfg_ServicePoints.h" }
    - { package: configuration_output, path: "_neoout/neo_Svbb_Cfg.c" }
    - { package: NeoConf, path: "NeoConf/Rte/Rte/Rte_UserCfg.h" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen" }
status: reviewed
---

# Cornell Notes

## Topic: Service-based bypass

### Cue Column
- What is the difference between calibration and bypass?
- How does a wrapper get around a process that does not know about it?
- Why does the task wait, and what limits this wait?
- What does a service point cost while nobody uses it?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  P["Pre point<br/>replace inputs"] --> O["Original process"]
  O --> Q["Post point<br/>replace outputs"]
  X["Prototype algorithm<br/>on external hardware"] -->|"new values"| P
  X -->|"new values"| Q
  P -->|"measured values"| X
  Q -->|"measured values"| X
  classDef app fill:#cfe8ff,color:#17324d
  classDef drv fill:#fff3b0,color:#4a4010
  classDef os fill:#e0e0e0,color:#222222
  class O app
  class P,Q drv
  class X os
```
*A service point stands before and after a process. It exchanges data with the prototype.*

Calibration changes a constant. The formula stays the same. A **bypass** changes the calculation: a
prototype algorithm supplies a value, and the ECU uses it instead of its own. So an engineer can test
a new idea while the rest of the software runs on.

The RTE specification describes a **service-based** form. A **service point** is a call of a service
function before or after a runnable. The function samples data for the prototype and stores the
answer. The runnable itself does not change.

#### 2. In the Reference Package

| Topic | The standard says | This package does |
|---|---|---|
| Who adds the service points? | the RTE generator, or the component developer by hand | a separate generator writes a wrapper for each selected process |
| Calls | service functions before and after the runnable | one wrapper with pre step, original and post step |
| Id | event id and service point id, 16 bit | one service point id for the whole wrapper |
| Skip the original | possible with a disable flag | possible for each service point |

##### How the wrapper gets in

The generated task code still contains the original call. A generated header does the trick:

```c
/* self-written example */
#define Demo_TrqLim_10ms  WRAP_Demo_TrqLim_10ms

/* task body, unchanged text */
Demo_TrqLim_10ms();   /* the compiler sees the wrapper */
```

`Rte_UserCfg.h` includes this header only if `RTE_CORE` is defined. The generated task files define
it. The file with the original process does not, so the original keeps its real name. Neither the
process nor the schedule needs a change.

The macro works for the name, not for one call. If a process is called in two tasks, both calls go
through the same wrapper with the same id.

##### What a service point does

```mermaid
sequenceDiagram
  participant T as Task
  participant S as Service point
  participant E as External prototype
  participant O as Original process
  T->>S: call the wrapper
  S->>E: inputs, trigger
  E-->>S: stimulation data, counter + 1
  S->>S: copy to the input variables
  S->>O: call, unless switched off
  S->>E: outputs, trigger
  E-->>S: stimulation data, counter + 1
  S->>S: copy to the output variables
  S-->>T: return
```
*Both exchanges are optional. The steps below follow the add-on for the probe in the generic code.*

1. **Look up.** The wrapper asks whether its id has a raster assigned. If not, only the original call is
   left to do. An unused point therefore costs little more than this look-up.
2. **Send.** It copies the measured values into a table and triggers the probe. This is the display
   table from note 03.
3. **Wait.** It watches a counter that the external side changes with each new answer. The task does
   not sleep. It polls in a loop until the counter changes or a time limit is over.
4. **Copy.** It copies the new values into the ECU variables.

The monitoring of the bypass is a protection function and not covered here.

A wrapper can stay in a build when no experiment uses it. Then an experiment can move to another wrapped
process without a new build. A process without a wrapper needs a new configuration first.

##### Price and benefit

The wait happens inside the task. Every microsecond of it delays the rest of this task and all
tasks with lower priority on this core. The benefit: the answer is used in the same cycle. The
control loop does not get an extra dead time.

#### 3. Worked Example

Invented numbers. `Demo_TrqLim_10ms` interpolates the map from note 02. After the calibration in note
04 it calculates 200 Nm. A prototype also looks at the oil temperature and returns 188 Nm. The
experiment uses only the post point.

| Action | Duration | Time since the call |
|---|---:|---:|
| look up the raster, no inputs configured | 1 µs | 1 µs |
| original process writes 200 Nm | 14 µs | 15 µs |
| copy outputs and trigger | 5 µs | 20 µs |
| transfer and external calculation, the task waits | 160 µs | 180 µs |
| copy 188 Nm over 200 Nm | 2 µs | 182 µs |

The next process in the task reads 188 Nm. It cannot tell the difference.

The cost is 182 − 14 = 168 µs. In a 10 ms task this is 168 / 10,000 = 1.7 % of the core. Three such points
already need 5 %. If the time limit is 300 µs and the external side stops, the wait takes 300 µs
instead of 160 µs in each cycle. The time limit is therefore part of the schedule planning.

If the original is switched off, the 14 µs disappear, but then nothing writes 200 Nm. A lost answer
would leave the old value in place. This is why experiments often let the original run.

#### 4. Elsewhere

The RTE can also support a bypass without wrappers. With the **extended buffer access** method it
writes each value to a global buffer and reads it back, so a tool can change it in between. This
costs memory accesses in every call, but no waiting. A different way is the full pass: the prototype
hardware replaces the whole ECU.

**Related**

- [Hooks-based bypass](06_hooks_based_bypass.md): no waiting, but one cycle later.
- [Emulation interface](03_emulation_interface.md): the tables that carry the data.
- [RTE](../../../../../02_Software/19_AUTOSAR/04_RTE/README.md): events and generated task bodies.
- [OS and scheduling](../../../09_OS-and-Scheduling/README.md): what a longer task means for others.

### Summary Section

<!-- Written by me, from memory, after practising. -->

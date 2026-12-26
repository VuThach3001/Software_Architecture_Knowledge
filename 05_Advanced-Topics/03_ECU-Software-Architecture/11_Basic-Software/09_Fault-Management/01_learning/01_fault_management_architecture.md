---
id: ecu-bsw-fault-management-n-01-fault-management-architecture
title: Fault management architecture
kind: concept
packages: [NeoDSMBas, NeoDSMApl, NeoDiaBas, Mem, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.3, 7.7.1.2, 7.7.2, 7.7.3" }
    - { release: R19-11, document: SWS_FunctionInhibitionManager, section: "7.2.2.3" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFC/neodfc_report.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDDRC/neoddrc_switch.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFES/neodfes_scan_order.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFES/neodfes_env.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDINH/neodinh_updt_dfc.c" }
    - { package: NeoDSMApl, path: "NeoDSMApl/NeoDemDcmIf" }
    - { package: NeoDiaBas, path: "NeoDiaBas" }
    - { package: Mem, path: "Mem/neo_EepAdaptDGS/neo_EepAdaptDGS_EnvRam.c" }
    - { package: configuration_output, path: "_neoout/neoddrc_auto_conf.c" }
status: reviewed
---

# Cornell Notes

## Topic: Fault management architecture

### Cue Column
- Which work happens inside the report call, and which work waits for a cyclic task?
- Which task turns a verdict into a finished memory entry?
- How do fault states survive the time without power?
- What is the AUTOSAR layer in this design?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  M["Monitor"] --> D["Debouncing"]
  D --> S["Check state"]
  S --> I["Function permissions"]
  S --> E["Event memory"]
  E --> F["Freeze frame"]
  E --> L["Lamp"]
  E --> T["Tester answers"]
  S --> R["Ratios and readiness"]
```
*One verdict about one fault feeds every other part of fault management.*

A **monitor** is a piece of software that checks one thing, for example a sensor voltage. Fault
management collects the results, filters short disturbances, remembers confirmed faults and stops functions
that can no longer work correctly.

AUTOSAR splits this work between two modules. The Diagnostic Event Manager (Dem) holds the events and the
memory. The Function Inhibition Manager (FiM) holds the permissions. The general topic
[Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md) explains both. This
topic looks at the native fault manager that does the work in the reference package.

#### 2. In the Reference Package

The native fault manager lives in `NeoDSMBas`. The AUTOSAR names are a thin layer on top (note 07). Its
central object is the **fault check**: one number for one possible fault.

##### The parts

| Folder in `NeoDSMBas` | Job | Note |
|---|---|---|
| `NeoDFC` | Keeps the state of each fault check, contains the report function | 02 |
| `NeoDDRC`, `NeoDem_Deb` | Debouncing, native and AUTOSAR style | 03 |
| `NeoDFES` | Event memory with freeze frames | 04 |
| `NeoDINH`, `NeoDSQ` | Function permissions, signal qualities as an extra source | 05 |
| `NeoDSCHED_Eval` | Scheduler: decides which monitor may run | 05 |
| `NeoDIUMPR` | Ratio monitoring | 06 |
| `NeoDSM2AUTOSAR` | Dem and FiM functions | 07 |
| `Det` | Default Error Tracer | 08 |
| `NeoDSMAux`, `NeoDSMRdy`, `NeoDTR` | Driving cycle, readiness, test results | 04, 09 |

Two more packages use these parts. `NeoDSMApl` adds the project side, for example the interface between
the event memory and the Diagnostic Communication Manager (Dcm). `NeoDiaBas` answers the services of the
emission-related on-board diagnostics, called OBD (note 09).

##### Two speeds

The most important design decision is the split between immediate and deferred work.

| Work | When | Where |
|---|---|---|
| Debounce, set the check state, place an **order** in the event memory | in the report call | task of the monitor |
| Update the function permissions | in the same call, just after | task of the monitor |
| Capture the freeze frame | cyclic | a fast task |
| Work off the orders, a few entries per call | cyclic | a slower task |
| Update ratios | cyclic | a slow task |
| Compare permissions and memory | when nothing else runs | background task |

An **order** is a set of flags in a memory entry, such as "failed" or "passed". The reporter only sets the
flags. A later task reads them and moves the entry to its next state.

The notes of this topic use one **invented** training project, the same as in the general topic:

| Item | Training project (invented) |
|---|---|
| Fault checks | 100, of which 20 are AUTOSAR events |
| Places in the event memory | 10 |
| Function identifiers (FIDs) | 40 |
| Process that captures freeze frames | every 20 ms |
| Process that works off orders | every 100 ms, 5 entries per call |

With these numbers a complete round through the memory takes 10 / 5 = 2 calls, or 200 ms.

The split has a reason. A monitor can run in a fast task on any core. Its call must stay short, but a
function must also stop quickly when its input is broken. So the permission is updated at once, and
everything that only a tester will see is deferred.

##### Many reporters, no long lock

Reports for the same check can come from several cores. The report function calculates the new state
without a lock. Then it takes a short lock and compares: is the old state still the one it started from?
If yes, it writes all results together. If no, it starts again with the new state. This pattern is called
**optimistic concurrency**: work first, check for a conflict at the end.

##### What survives without power

Check states, memory entries and ratios are in one special RAM area, the **environment RAM**. An adapter in
`Mem` saves this area as one block, normally at shutdown, and restores it at the next start. A few small data
sets have their own storage blocks, for example the list of permanent trouble codes.

At the start, a fixed sequence prepares the parts in this order: qualities, check states,
debouncing, scheduler, event memory, driving cycle, ratios and finally permissions. The permissions come
late because they are calculated from all the others.

#### 3. Worked Example

![Four steps of one fault report: the sample, the verdict, the inhibition and the later tasks](assets/01_fault_management_architecture-one-fault-check.svg)
*Steps 1 to 3 run inside the report calls of the monitor. Only step 4 waits for other tasks.*

The notes 02 to 05 follow one fault check through this chain. The check is **invented**, and so are all its
values. It is called `PumpPress_High` and reports that a pump pressure is too high. We assume that its
monitor runs every 20 ms. The other periods are those of the training project. The first bad sample comes at 0 ms.

| Time | Step | Where | Note |
|---|---|---|---|
| 0 ms | First bad sample, debouncing starts, a first function stops | task of the monitor | 03, 05 |
| 100 ms | Verdict "failed", order in the memory | task of the monitor | 02, 03 |
| 100 ms | Two more functions lose their permission | task of the monitor | 05 |
| by 120 ms | Freeze frame of the failure captured | freeze-frame process | 04 |
| by 300 ms | Entry becomes *pending* | order process | 04 |
| 1,080 ms | Verdict "passed", permissions return, except after a trip limit | task of the monitor | 03, 05 |

The two upper limits assume that the tasks run on time and that not many faults appear together. The entry
stays in the memory after 1,080 ms. It needs several driving cycles to disappear (note 04).

#### 4. Elsewhere

A pure AUTOSAR system has the same parts under other names: Dem, FiM and NvM. The Dem has one main function
for its deferred work, and the integrator chooses its period. The monitor status changes in the call, and
the status byte for the tester can follow later (SWS Dem 7.7.1.2). So the idea of two speeds is also in
the standard.

**Related**
- [02 · Fault checks](02_fault_checks.md)
- [07 · Autosar adapter for DEM and FIM](07_autosar_adapter_for_dem_and_fim.md)
- [Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->

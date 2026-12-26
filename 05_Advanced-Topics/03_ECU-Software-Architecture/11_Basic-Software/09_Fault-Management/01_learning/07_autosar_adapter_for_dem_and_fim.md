---
id: ecu-bsw-fault-management-n-07-autosar-adapter-for-dem-and-fim
title: Autosar adapter for DEM and FIM
kind: concept
packages: [NeoDSMBas, NeoDSMApl, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.7.3.3, 7.7.3.4, 8.3.3.17, 8.3.3.18, 8.3.3.27" }
    - { release: R19-11, document: SWS_FunctionInhibitionManager, section: "8.3.2.1" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSM2AUTOSAR/neodsm2autosar_dem.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSM2AUTOSAR/neodsm2autosar_ar42.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSM2AUTOSAR/neodsm2autosar_fim.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDDRC/neoddrc_switch.c" }
    - { package: NeoDSMApl, path: "NeoDSMApl/NeoDemDcmIf/neodemdcmif.c" }
    - { package: configuration_output, path: "_neoout/neodsm2autosar_dem_intevtid.h" }
    - { package: configuration_output, path: "_neoout/neodsm2autosar_dem_event_map_report.txt" }
    - { package: configuration_output, path: "_neoout/neoddrc_auto_conf.c" }
status: reviewed
---

# Cornell Notes

## Topic: Autosar adapter for DEM and FIM

### Cue Column
- What does the generator do with an AUTOSAR event?
- What does *failed* do that *pre-failed* does not?
- Which Dem functions does the adapter forward?
- Where does the deferred work behind an adapter run?

### Notes Section

#### 1. Essence

```mermaid
flowchart TB
  B["BSW module or SWC"] -->|"Dem_SetEventStatus"| A["Adapter"]
  S["SWC"] -->|"FiM_GetFunctionPermission"| A
  D["Dcm"] -->|"select, filter, read"| I["Dcm interface in NeoDSMApl"]
  N["Native monitor"] --> C["Native fault manager"]
  A --> C
  I --> C
  G["Generators"] -.->|"ids, one check per event"| A
```
*Two groups of users share one fault manager. The adapter translates only the AUTOSAR side.*

An **adapter** gives an existing part a different interface. Basic software modules from any supplier call the
Dem and FiM functions of the standard. The fault manager in the package has its own, older interface. The
adapter connects both.

The topic [Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md) compares the
package with the standard. This note shows how a call is translated.

#### 2. In the Reference Package

##### At build time: one check per event

The AUTOSAR configuration lists the events of the standard modules. Generators written in Perl read it and create one
native fault check for each event. The other checks come from native configurations. The output has these ids. The numbers
belong to the **invented** training project of [note 01](01_fault_management_architecture.md):

| Generated ids | Training project (invented) |
|---|---|
| Event ids, one for every fault check | 100 |
| Alias names for the events of the AUTOSAR configuration | 20 |
| FIDs with FiM names | 40 |

So an AUTOSAR module could also address a native check, because all checks have an event id. A text report in
`_neoout` shows which event became which check. It is the fastest way from a Dem event to the native data.

##### At run time: from the event to the check

An event id already tells the adapter two things: the number of the check and its debounce method. The
generator built it that way. So the adapter does not search in a table, and the translation costs almost no
time.

##### Four kinds of report

The effect of a report depends on the debounce method behind the event:

| Report | Native debouncing | AUTOSAR time or counter | Monitor debounces by itself |
|---|---|---|---|
| *pre-failed*, *pre-passed* | one sample for the native method | one sample for the AUTOSAR method | not allowed by the standard (SWS Dem 7.7.3.3) |
| *failed*, *passed* | verdict at once, the count is skipped | handled by the AUTOSAR method | verdict at once |

The last column is a rule for the monitor: if it filters its samples itself, it must report only finished verdicts.
Check the debounce method of an event before you write the monitor, and check the return value during the test.

Two details follow from the code:

- **A time method needs a time.** The standard call has no parameter for it. The adapter passes the period of
  the task that is running. So the caller must report in every period of its task.
- **A passed event throws away a stored frame.** After *passed*, the adapter deletes the freeze frame that the
  monitor stored in advance.

##### Resetting the debouncing

`Dem_ResetEventDebounceStatus` has two orders in the standard: *freeze* the count or *reset* it (SWS Dem
7.7.3.4). The adapter forwards the call to the debounce method behind the event, if there is one.

##### Who does the work

| Group | Functions | Behaviour |
|---|---|---|
| Forwarded | `Dem_SetEventStatus`, `Dem_PrestoreFreezeFrame`, `Dem_GetFaultDetectionCounter`, `Dem_SetDTR` | The native part does the work |
| Forwarded with a condition | `Dem_ResetEventStatus` | Only while the event is not tested in this cycle, as in the standard |
| Done by native processes | Start sequence, freeze frames, orders, healing, aging | They have their own places in the task list (note 01) |

The last row is important for an integrator. In a standard Dem, the deferred work runs in its main function. Behind an adapter it
runs in other processes. So look for these processes when you calculate the load of a task or follow a late reaction.

##### The way to the tester

Dcm does not use the adapter files for its reading services. It needs functions to select a trouble code, to
filter by status and to read freeze frames. They have the names of the standard, but their code is in
`NeoDSMApl/NeoDemDcmIf`. Two clients are generated, one for OBD and one for UDS. So the Dem interface has two
parts in two packages: reporting in `NeoDSMBas`, reading in `NeoDSMApl`.

#### 3. Worked Example

An invented event `Event_Demo` has the check number 70. The number is a training value. Its debounce method is
"event, up/down" with a large counter.

**At build time**, the generator puts the number and the method into the id and writes the id into a header under the
name `Event_Demo`. The module uses only the name.

**At run time**, the module calls `Dem_SetEventStatus` with this name. The adapter takes the number and the method from
the id and calls the native function for *up/down*.

The parameters are those of note 03: limit to defect 4, limit to OK 5, ratio 2. The check has passed before.

| Call | Native action | Count | Verdict |
|---|---|---|---|
| `PREFAILED` | sample | 2 of 8 | open |
| `PREFAILED` | sample | 4 of 8 | open |
| `FAILED` | verdict at once | not used | **failed** |
| `PREPASSED` | sample | 1 of 5 | still failed |
| `PASSED` | verdict at once | not used | **passed** |

With *pre* reports only, the way to "failed" needs 4 bad samples and the way back 5 good samples. A module that
debounces by itself should use `FAILED` and `PASSED`. A module without its own filter should use only the
*pre* reports.

#### 4. Elsewhere

The alternative is a complete Dem and FiM from an AUTOSAR supplier. Then each native monitor needs an adapter
in the opposite direction, from the old report function to `Dem_SetEventStatus`. The question is which side
has more monitors. In the training project only 20 of 100 checks come from the
AUTOSAR configuration. There, an adapter for the AUTOSAR side is less work.

**Related**
- [03 · Debouncing](03_debouncing.md)
- [08 · Default error tracer](08_default_error_tracer.md)
- [Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->

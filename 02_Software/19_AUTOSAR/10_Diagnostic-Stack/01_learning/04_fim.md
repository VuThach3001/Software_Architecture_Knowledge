---
id: ar-diagnostic-stack-n-04-fim
title: FIM
kind: concept
packages: [NeoDSMBas, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_FunctionInhibitionManager, section: "7.1, 7.2.1.4, 7.2.1.5, 7.2.1.6, 7.2.2.1, 7.2.2.2, 7.2.2.3, 7.2.2.4, 8.3.2.1, 8.3.3.1, 8.3.5.1, 10.2.5" }
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.7.6, 7.11.4" }
  code:
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDSM2AUTOSAR/neodsm2autosar_fim.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDINH/neodinh_getpermission.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDINH/neodinh_updt_dfc.c" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDINH/neodinh_prot.h" }
    - { package: NeoDSMBas, path: "NeoDSMBas/NeoDFC/neodfc_report.c" }
    - { package: configuration_output, path: "_neoout/FiM_EcucValuesPro.arxml" }
    - { package: configuration_output, path: "_neoout/neodsm2autosar_fim_cfg.h" }
    - { package: configuration_output, path: "_neoout/neodinh_auto_pub.h" }
status: draft
---

# Cornell Notes

## Topic: FIM

### Cue Column
- What does a function ask before it runs?
- Which four inhibition masks does the standard define?
- Why does a counter work better than a single "inhibited" flag?
- What must a caller do when the permission query returns `E_NOT_OK`?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  E1["Event A · failed"] -->|"mask: last failed"| K["Inhibition counter of FID 7"]
  E2["Event B · not tested"] -->|"mask: not tested"| K
  K -->|"counter = 0"| P["Permission TRUE"]
  K -->|"counter > 0"| N["Permission FALSE"]
  P --> F["Function runs"]
  N --> S["Function uses a substitute"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  class E1,E2,K,P,N svc
  class F,S app
```
*Each active fault adds one reason to stop. The function runs again only after the last reason is gone.*

A controller must not use a sensor that is known to be broken. Each function could read the status of
all relevant faults by itself. That would spread fault knowledge over the whole software. The
**Function Inhibition Manager** (FiM) keeps this knowledge in one table.

- A **FID** (function identifier) stands for one piece of functionality with its own conditions.
- An **inhibition configuration** links one event to one FID and adds a mask.
- The **permission** is the result: TRUE means that the function may run (7.2.1.6).

##### Masks

The mask says which state of the event counts as a reason to stop (10.2.5):

| Mask | The FID is inhibited when | Typical use |
|---|---|---|
| `FIM_LAST_FAILED` | the last result is failed | Avoid follow-up faults |
| `FIM_NOT_TESTED` | the event has no result in this cycle | Order the monitors |
| `FIM_TESTED` | the event already has a result in this cycle | Run a test once per cycle |
| `FIM_TESTED_AND_FAILED` | the event has a result in this cycle and it is failed | React to fresh faults only |

A **summarized event** groups several events, such as all electrical faults of one sensor. One link can
then replace three (7.2.1.4).

##### Update and query

FiM can calculate a permission in two ways (7.2.2.3):

- **Triggered**: Dem reports each status change with `FiM_DemTriggerOnMonitorStatus`. FiM adds 1 to the
  inhibition counter of each affected FID, or subtracts 1. The permission is TRUE only at zero.
- **Polled**: FiM reads the event states in its main function or during the query.

The query `FiM_GetFunctionPermission` always answers at once (7.2.2.4). The permission covers faults
only. Physical conditions, such as engine speed, stay in the function itself (7.2.1.6).

The start order is fixed: `Dem_PreInit`, restored NvM data, `FiM_Init`, then `Dem_Init`, which calls
`FiM_DemInit` (7.2.2.1). Only then are the permissions valid.

#### 2. In the Reference Package

The adapter file `neodsm2autosar_fim.c` contains the FiM names, but its init functions and its main
function are empty. A 10 ms task still calls the empty main function. The real work is in
`NeoDSMBas/NeoDINH`, the inhibition part of the native fault manager. The query is the only bridge
between them.

| Fact | Number | Source |
|---|---|---|
| FIDs in total | 1,901 | `_neoout/neodsm2autosar_fim_cfg.h` |
| FIDs from the AUTOSAR configuration | 11 | `_neoout/FiM_EcucValuesPro.arxml` |
| Inhibition configurations from AUTOSAR | 2, with 3 event references together | same file |
| Places for links in the native table | 44,376 | `_neoout/neodinh_auto_pub.h` |

##### Standard and package compared

| Topic | R19-11 | Reference package |
|---|---|---|
| Trigger | Dem calls a FiM function | The native fault report calls the inhibition update directly |
| Conditions for a link | 4 masks | 18 limits, for example "half failed", "not tested", "until the next trip", "warning lamp on" |
| Sources | Events and components | Fault checks and also the quality of signals |
| Counter | Counts up, 0 means permitted | Counts down from `1000` hex |
| Wrong FID | Development error, answer FALSE (8.3.2.1) | 0 or above 1,901: no error report. Returns `E_NOT_OK` and leaves the output unchanged. |

The update in `neodinh_updt_dfc.c` is economical. It compares the old and the new state of one fault
check and stops if no condition has changed. Otherwise it walks only through the links of this fault
check. Some checks are marked as irreversible. For them, a later pass does not give the permission back.

##### Permission is one bit test

Each FID has one 16-bit status word. Bits 0 to 12 hold the counter and bit 13 holds the permission for
the current trip. A **trip** is roughly one driving cycle. The counter starts at `1000` hex, which means
"no reason to stop". Each active reason subtracts 1. So bit 12 is 1 only while no reason is active, and
the query tests bits 12 and 13 together. No comparison with zero is needed. The first 15 FIDs also need
a release from the diagnostic scheduler, which decides which monitor may run.

> [!IMPORTANT]
> Because a wrong FID leaves the output variable unchanged, a caller should set its variable to FALSE
> before the query. Otherwise an old TRUE can survive. The native query, which most package code uses
> directly, does not check the FID range at all.

#### 3. Worked Example

Two faults, A and B, both inhibit the function "closed-loop pressure control". The trip bit stays 1.

| Time | Change | Standard counter | Native counter | Bit 12 | Function may run |
|---|---|---|---|---|---|
| 0 s | none | 0 | `1000` | 1 | yes |
| 2 s | A fails | 1 | `0FFF` | 0 | no |
| 3 s | B fails | 2 | `0FFE` | 0 | no |
| 5 s | A passes | 1 | `0FFF` | 0 | no |
| 8 s | B passes | 0 | `1000` | 1 | yes |

The function is blocked from 2 s to 8 s, so for 6 s. With a single flag, the pass of A at 5 s would
have released the function while B was still present.

A caller can use the permission like this:

```c
void PressureControl_10ms(void)
{
    boolean allowed = FALSE;
    (void)FiM_GetFunctionPermission(FID_PRESSURE_LOOP, &allowed);
    if (allowed) {
        Valve_Set(PressureLoop_Calc());
    } else {
        Valve_Set(VALVE_SAFE_POSITION);
    }
}
```

#### 4. Elsewhere

Enable conditions of Dem look similar but work in the other direction. FiM uses faults to stop
functions. Enable conditions use system states, such as low voltage, to stop fault reports (SWS Dem
7.7.6). In software without AUTOSAR, a bit mask of active faults per function often does the same job.
It is simple, but each function then needs one bit for each fault that it depends on.

**Related**
- [01 · Diagnostic stack overview](01_diagnostic_stack_overview.md)
- [03 · DEM](03_dem.md)
- [Mode management](../../07_Mode-Management/README.md)
- [Reference package · Fault management](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/09_Fault-Management/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->

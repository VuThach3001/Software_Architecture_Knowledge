---
id: ecu-bsw-fault-management-n-09-obd-base-services
title: OBD base services
kind: concept
packages: [NeoDiaBas, NeoComPtc, NeoComDia, NeoDSMBas, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticEventManager, section: "7.9.2, 7.9.3, 7.9.4, 7.9.5.5, 7.9.5.8" }
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.5.3, 7.5.2.6.2" }
  code:
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoI15031_srv1/neoi15031_srv1.c" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoI15031_srv37/neoi15031_srv37.c" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoI15031_srv4/neoi15031_srv4.c" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoI15031_srv6/neoi15031_srv6.c" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoI15031_srv9/neoi15031_srv9.c" }
    - { package: NeoComPtc, path: "NeoComPtc/neo_DiagAdapt" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd_Appl" }
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_Dsd.c" }
    - { package: configuration_output, path: "_neoout/neo_DiagAdapt_Auto_NeoConf.c" }
status: draft
---

# Cornell Notes

## Topic: OBD base services

### Cue Column
- Which service reads which part of the fault management?
- Why can three services share one handler?
- When does the ECU stay silent instead of sending a negative answer?
- What happens between the clear request and its positive answer?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  T["OBD tester"] --> D["Dcm"]
  D --> R{"Mode rule"}
  R -- "not allowed" --> Q["No answer"]
  R -- allowed --> A["Adapter"]
  A --> S["Service handler"]
  S --> M["Event memory"]
  S --> V["Live signals"]
  S --> U["Ratios and test results"]
```
*The Dcm receives the request. The base services collect the data from the fault manager and from signals.*

**On-board diagnostics** (OBD) lets anyone with a simple tester read emission-related faults. The law fixes the
services, so every car answers in the same way. The classic services have the numbers `01` to `0A` hex. They
are older than UDS and simpler: a service number, sometimes one parameter, and data.

The general way of a request through the communication modules is in the topic
[Diagnostic Stack](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md).

#### 2. In the Reference Package

`NeoDiaBas` contains the base services, one folder per service. The Dcm has nine OBD services in its table:

| Service | Question of the tester | Data source |
|---|---|---|
| `01` | What are the current values? | signals, readiness, lamp state |
| `02` | What were the values at the fault? | freeze frame (note 04) |
| `03` | Which faults are confirmed? | event memory |
| `04` | Clear everything | event memory and check states |
| `06` | What did the monitors measure? | test results of the monitors |
| `07` | Which faults are pending? | event memory |
| `08` | Start a test | routine interface |
| `09` | Who are you? | identification, checksums, ratios (note 06) |
| `0A` | Which faults are permanent? | event memory |

##### Handlers outside the Dcm

The standard Dcm has its own code for these services. The source folder of the Dcm in `NeoComDia` contains it.
But the service table marks all nine services as external. They go to a generated adapter in `_neoout`, which
belongs to `NeoComPtc`. It changes the format of the request and calls the handler from a table with nine rows.

The table has nine rows but only seven different handlers. Services `03`, `07` and `0A` use the same one,
because they give the same answer format: a count and then two bytes per trouble code. Only the filter on the
entry state is different.

##### When the ECU stays silent

All nine services have the same rule, checked before the handler runs. The ignition must be on, the ECU must be
configured for OBD, and the classic protocol must be the active one. If not, the rule returns the code "service
not supported". A tester normally sends an OBD request to all ECUs at once, which is called functional addressing.
For such a request the Dcm does not send this negative answer. The ECU stays silent.

There is a reason for silence. If every ECU without OBD sent a negative
answer, the tester would have to sort them out.

##### Rules inside the handlers

| Service | Rule |
|---|---|
| `01` | 1 to 6 parameters per request. Parameters that ask "what is supported?" cannot be mixed with data parameters. |
| `03`, `07`, `0A` | No parameter allowed |
| `04` | No parameter allowed, works in two phases |
| `06` | One monitor per data request, or several "what is supported?" questions |

A parameter of service `01` is called a PID. The configuration has 70 of them: 24 exist only in service `01`,
and 46 can also be read from a freeze frame with service `02`. These are exactly the 46 data items of the
normal freeze frame (note 04).

If a tester asks for several PIDs and only some are supported, the answer contains only the supported ones. If
none is supported, the handler returns a negative code. The Dcm drops this code too after a functional request.

##### Clearing takes time

Clearing touches 1,834 check states, 20 entries and the permissions. One call cannot do this. So service `04`
works with a small state machine:

1. The first call checks the length and requests the clear. If the fault manager refuses, the answer is
   "conditions not correct".
2. The handler reports "pending". The Dcm keeps the tester waiting.
3. In later calls the handler asks the event memory if the clear is finished.
4. When it is finished, the positive answer goes out. It has no data.

A clear also resets the readiness. After it, the monitors must run again. The ratios of note 06 stay.

##### The same data through UDS

A newer rule moves OBD to UDS. The same information then has data identifiers of two bytes. The first byte
stands for the group of data, and the second byte is the old number. The package supports this way too. The UDS read service calls functions in the same
folders of `NeoDiaBas`. So the content of a value exists once, and only the wrapping differs. The active
protocol decides which way is open. The mode rule closes the classic one while OBD on UDS is active.

#### 3. Worked Example

The invented check `PumpPress_High` is in driving cycle 2 of note 04: confirmed, lamp on. Two other invented
faults are in the memory: one pending, one confirmed with the lamp off. No permanent code exists. We assume that
all three belong to OBD.

| Request | Count | Length of the data |
|---|---|---|
| `03`, confirmed faults | 2 | 1 + 2 × 2 = 5 bytes |
| `07`, pending faults | at least 1 | 1 + 2 × 1 = 3 bytes or more |
| `0A`, permanent faults | 0 | 1 byte |

A confirmed fault can appear in `07` too, if it failed again. That is why the second row gives only a lower
limit. The answer to `0A` is positive with a count of 0. "No fault" is a normal answer.

Then the tester sends `04`:

| Step | Handler | Tester sees |
|---|---|---|
| 1 | Length is right, clear requested | nothing yet |
| 2 | "Pending" | "response pending", if it takes longer |
| 3 | Clear finished | positive answer |
| 4 | Next `03` | count 0, 1 byte |

If the pressure is still too high after the clear, the check starts from "not tested". It needs its debouncing
again and then creates a new entry. The entry starts as *pending*, so service `07` shows the fault first.

#### 4. Elsewhere

In a standard configuration, the Dcm answers the OBD services itself. It gets signal values through the RTE and
asks the Dem for faults, readiness, ratios and test results (SWS Dem 7.9). The code of the services then comes
from the supplier of the Dcm. The package uses its own handlers, so one team maintains the content for the
classic protocol and for UDS.

**Related**
- [04 · Event memory and freeze frames](04_event_memory_and_freeze_frames.md)
- [06 · Ratio monitoring](06_ratio_monitoring.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->

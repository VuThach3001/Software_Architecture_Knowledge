---
id: ecu-bsw-diagnostic-communication-n-04-obd-modes
title: OBD modes
kind: concept
packages: [NeoDiaBas, NeoDiaSrv, NeoComPtc, NeoComDia, configuration_output, generated_intermediates]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.4.4.6.3, 7.5.2.6.2, 7.5.3.2, 7.5.3.3" }
  code:
    - { package: NeoComPtc, path: "NeoComPtc/neo_DiagAdapt/neo_DiagAdapt_Internal.c" }
    - { package: configuration_output, path: "_neoout/neo_DiagAdapt_Auto_NeoConf.c" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoI15031_srv1/neoi15031_srv1.c" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoI15031_srv1/neoi15031_srv1_lib.c" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoI15031_srv1/neoi15031_srv1proc.c" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoI15031_srv1/neoi15031_srv1_did.c" }
    - { package: NeoDiaSrv, path: "NeoDiaSrv/NeoI15031Extd_srv1/neoi15031extd_srv1_lib.c" }
    - { package: configuration_output, path: "_neoout/neoi15031_report.txt" }
    - { package: generated_intermediates, path: "_neogen/neobuild/filegroup/src_files/rtegen/NeoTask_C0_Q1_100ms.c" }
status: draft
---

# Cornell Notes

## Topic: OBD modes

### Cue Column
- What does the adapter translate between Dcm and the OBD code?
- Why does the ECU calculate the list of supported PIDs before anybody asks?
- How does one PID end up as one bit in a four-byte answer?
- How can a UDS request reach the same code?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  O["OBD request<br/>service 01"] --> D["DSD<br/>service table"]
  D --> A["Adapter<br/>neo_DiagAdapt"]
  A --> S["OBD function<br/>in NeoDiaBas"]
  U["UDS request<br/>service 22, OBD range"] --> R["DID range<br/>callbacks"]
  R --> S
  S --> L["Signal list"]
  S --> M["Mask of<br/>supported PIDs"]
  classDef svc fill:#e6d9ff,color:#302448
  classDef cdd fill:#fff3b0,color:#4a3c00
  classDef app fill:#cfe8ff,color:#152f43
  class D,R svc
  class A,S,M cdd
  class L app
```
*Two protocols, one implementation. OBD requests come through the adapter, UDS requests through a DID range.*

On-board diagnostics (OBD) is the part of diagnosis that emission law prescribes. Its services have one-byte numbers
from `01` to `0A`, often called *modes*. Service `01` reads current values. Each value has a one-byte *parameter identifier*
(PID).

A tester does not know in advance which PIDs an ECU has. It asks with the *availability PIDs* `00`, `20`, `40` and so
on. The answer is a mask of 32 bits for the next 32 PIDs.

#### 2. In the Reference Package

Dcm contains its own OBD folders, but all their switches are off. The service tables point to generated handlers that
lead to the adapter `neo_DiagAdapt` and from there to `NeoDiaBas`. The
[general topic](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md) explains this detour. This note
continues at the adapter.

##### What the adapter does

The OBD functions are older than the Dcm interface. They work with their own message structure. The adapter has a
table with nine rows, one for each service, and does three steps:

1. Copy pointers and lengths from the Dcm message context into the older structure.
2. Call the function from the table.
3. Translate the result back: positive, negative with its code, no response, or "call me again".

The older function expects request and response at the same address, but in Dcm the response area starts two bytes
later. The adapter therefore copies a short request, up to 150 bytes, into the response area before the call. Every normal
OBD request is short. After a longer request it copies the response instead. Both copies run from the end to the start,
because the areas overlap. The [transport topic](../../05_Transport-and-Measurement-Protocols/README.md) shows this in detail.

##### Service 01 step by step

One request may contain 1 to 6 PIDs. The function first looks at the kind of PIDs:

| Request contains | Result |
|---|---|
| Only availability PIDs | One mask of 4 bytes for each PID |
| Only data PIDs | The values |
| Both kinds | Negative result with NRC `12` |
| Some unsupported PIDs | They are left out |
| Only unsupported PIDs | Negative result with NRC `12` |

For the mixed request, the texts differ. R19-11 says that Dcm ignores such a request. This code returns a
negative result. What the tester sees depends on the addressing. OBD testers normally send *functional* requests, to
all ECUs at once. For these, DSD suppresses NRC `12`, as the standard demands, so the tester gets no answer. Only
after a *physical* request, to one ECU, does the tester receive `7F 01 12`.

##### The mask is ready before the request

The mask depends on calibration. A PID counts as supported only if it has a signal and is set to visible for this
service. Checking all lists during a
request would take time. The package therefore keeps an array with one 32-bit word for each group of PIDs.

- An init function on core 1 builds the array at startup.
- A 100 ms process on core 0 checks a refresh trigger in the calibration. It builds the array again only when the
  trigger changes from 0 to 1.
- The request only copies the finished word.

##### How many PIDs

The generator writes a text report. It counts **70 PIDs**: 24 for service `01` only and 46 for services `01` and `02`.
Service `02` returns values that were stored with a fault. The configuration offers only some of the current values
for it.

##### The same data through UDS

The generated DID table has three ranges for OBD data. For the range that mirrors service `01`, three callbacks
answer the questions of Dcm: is this number available, how long is it, and what is its value. They take the low
byte of the DID as the PID and call the same library functions as service `01`.

| | Standard, with the mirror option | Reference package |
|---|---|---|
| DIDs `F400` to `F4FF` | Dcm takes the value from its own OBD service `01` | A DID range calls the OBD code in `NeoDiaBas` |
| Configuration of the PIDs | In Dcm | In the generator of the OBD code |

So the PIDs exist only once, in one tool, although two protocols can read them.

#### 3. Worked Example

An invented ECU supports the PIDs `21` and `2F` and some PIDs above `40`. The tester asks `01 20`.

**Which word?** The array index is the PID divided by `20`: `20` / `20` = **1**. This word describes the PIDs `21` to `40`.

**Which bit?** For a data PID, the code takes the remainder of the division by 32 and shifts a one by
32 − remainder.

| PID | Remainder | Shift | Bit value |
|---|---|---|---|
| `21` | 1 | 31 | `80 00 00 00` |
| `2F` | 15 | 17 | `00 02 00 00` |
| `40` | 0 | – | `00 00 00 01` |

PID `40` is an availability PID, so the formula does not fit. Its bit is the last one of the word. It says "ask
again with `40`, there is more". The code sets it when it finds a supported PID in a later group.

**The answer:** `41 20 80 02 00 01`

The tester decodes the mask, reads the PIDs `21` and `2F`, and sends `01 40` for the next group. If the last
bit were zero, it would stop here.

#### 4. Elsewhere

The alternative is the OBD part of Dcm itself. Then PIDs are configured as Dcm containers, and
Dcm builds the availability mask from them. This saves the adapter and the second tool. The solution
here has another advantage: the OBD code does not depend on Dcm. It can serve several versions of Dcm,
or a diagnostic module that is not AUTOSAR at all.

**Related**
- [02 · Session and service dispatch](02_session_and_service_dispatch.md)
- [05 · Diagnostic application layer](05_diagnostic_application_layer.md)
- [UDS and OBD](../../../../../03_Interfaces-and-Protocols/05_Automotive/07_UDS-and-OBD/README.md)
- [Fault management](../../09_Fault-Management/README.md)
- [Diagnostic stack, general topic](../../../../../02_Software/19_AUTOSAR/10_Diagnostic-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->

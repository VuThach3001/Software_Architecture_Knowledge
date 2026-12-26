---
id: ar-diagnostic-stack-n-02-dcm
title: DCM
kind: flow
packages: [NeoComDia, NeoDSMApl, NeoDiaBas, NeoComPtc, configuration_output]
sources:
  spec:
    - { release: R19-11, document: SWS_DiagnosticCommunicationManager, section: "7.2.1, 7.3.4.6, 7.3.4.12, 7.3.4.14, 7.3.4.15, 7.3.4.16.1, 7.4.4.1, 7.4.4.3, 7.4.4.3.2, 7.4.4.3.3, 7.4.4.3.4, 7.4.4.4, 7.5.1.8, 7.5.2.1" }
  code:
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_Dsd.c" }
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_Dsl.c" }
    - { package: configuration_output, path: "_neoout/Dcm_Lcfg_DspUds.c" }
    - { package: configuration_output, path: "_neoout/Dcm_Cfg_DslDsd.h" }
    - { package: configuration_output, path: "_neoout/neo_DiagAdapt_Auto_NeoConf.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_Dsd_Verification.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_Dsl_Session.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_Dsl_StateMachine.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmCore_DslDsd/Dcm_Dsl_Confirmation.c" }
    - { package: NeoComDia, path: "NeoComDia/DcmDspUDS_RDTC" }
    - { package: NeoDSMApl, path: "NeoDSMApl/NeoDemDcmIf/neodemdcmif.c" }
    - { package: NeoComPtc, path: "NeoComPtc/neo_DiagAdapt/neo_DiagAdapt_Internal.c" }
    - { package: NeoDiaBas, path: "NeoDiaBas/NeoI15031_srv37" }
status: reviewed
---

# Cornell Notes

## Topic: DCM

### Cue Column
- Which part of Dcm watches time, which one checks, and which one does the work?
- Which negative response tells the tester that the session is wrong?
- What must an ECU send when it needs more time?
- Who answers the OBD services in the reference package?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  P["PduR · transport"] -->|"request bytes"| L["DSL · buffer, session, time"]
  L -->|"new message"| D["DSD · find and verify the service"]
  D -->|"accepted"| S["DSP · carry out the service"]
  S -->|"faults"| E["Dem"]
  S -->|"values, routines"| A["Application"]
  S -->|"result"| D
  D -->|"response"| L
  L -->|"response bytes"| P
  classDef svc fill:#e6d9ff,color:#302448
  classDef app fill:#cfe8ff,color:#152f43
  class P,L,D,S,E svc
  class A app
```
*A request goes down the three parts of Dcm, and the response comes back the same way.*

The **Diagnostic Communication Manager** (Dcm) is the ECU side of a conversation with a tester. The
language is usually UDS (Unified Diagnostic Services, ISO 14229) or OBD (on-board diagnostics for
emissions, ISO 15031). The specification describes three submodules (7.2.1):

- **DSL**, the session layer, stores the request, keeps the active session and watches the time.
- **DSD**, the dispatcher, looks up the service and decides whether it may run.
- **DSP**, the processing part, carries out the service.

##### Sessions

A **session** is a mode of the ECU that decides which services are allowed. After start the ECU is in
the default session, value `01` (7.3.4.12). A tester opens another one with service `10`. If no request
arrives for the time **S3**, which the standard sets to 5 s, Dcm falls back to the default session
(7.3.4.14, 7.3.4.15). A tester keeps the session alive with `3E`, TesterPresent.

##### Checks before the work

DSD accepts a request only after a fixed series of checks (7.4.4.3). A failed check becomes a
**negative response**: `7F`, the requested service, and a negative response code (NRC).

| Check | NRC when it fails | Section |
|---|---|---|
| The service is in the active table | `11` service not supported | 7.4.4.1 |
| The session allows the service | `7F` not supported in active session | 7.4.4.3.2 |
| The security level allows it | `33` security access denied | 7.4.4.3.3 |
| The sub-function exists | `12` sub-function not supported | 7.4.4.4 |
| The session allows the sub-function | `7E` sub-function not supported in active session | 7.4.4.3.2 |
| The vehicle condition fits (mode rule) | The code given by the rule | 7.4.4.3.4 |

The table groups the checks. The full order in 7.4.4.3 also has steps for the manufacturer, the
supplier and the authentication state.

##### Time

The tester expects a first answer within **P2**. If the work takes longer, DSL sends NRC `78`,
"response pending". This starts a new and longer window, **P2\***. DSL can repeat this, and a
configured limit prevents an endless series (7.3.4.6).

#### 2. In the Reference Package

Here Dcm is a real module. `NeoComDia/DcmCore_DslDsd` contains DSL and DSD. The folders named
`DcmDspUDS_*` contain the UDS services and some helpers that they share. The generated configuration
holds the main choices of a project. The right column shows the **invented** training project of
[note 01](01_diagnostic_stack_overview.md):

| Item | File in `_neoout` | Training project (invented) |
|---|---|---|
| Period of the main function | `Dcm_Cfg_DslDsd.h` | 10 ms |
| Protocol rows | `Dcm_Lcfg_Dsl.c` | 2: UDS and OBD |
| Service tables | `Dcm_Lcfg_Dsd.c` | One for each protocol row |
| Sessions | `Dcm_Lcfg_DspUds.c` | 3: default, programming, extended |
| P2 and P2\* in the default session | `Dcm_Lcfg_DspUds.c` | 50 ms and 5 s |
| Limit for NRC `78` | `Dcm_Cfg_DslDsd.h` | 10 |

A service table lists the services of one protocol. The table entry of a service carries a bit mask of allowed
sessions. `Dcm_Dsl_Session.c` compares it with one bit for the active session. In the training project bit 0
is default, bit 1 programming and bit 2 extended.

##### OBD goes to another package

In the standard picture, DSP also carries out the OBD services. Here another package has this task. The
service tables name generated handler functions for OBD. They pass the request to an adapter in `NeoComPtc`,
and the adapter calls the OBD code in `NeoDiaBas`. Services `03`, `07` and `0A` all list fault codes, so they share
one function, `NeoI15031_srv37`.

| | Standard picture | Reference package |
|---|---|---|
| UDS services | DSP | DSP |
| OBD services | DSP | Adapter, then `NeoDiaBas` |
| Faults for service `19` | Dem | `NeoDSMApl/NeoDemDcmIf`, which offers the Dem functions |

##### The mask changes the search

For `19 02`, Dcm calls `Dem_SetDTCFilter` with the status mask of the tester. The mask decides where the answer can
be found:

- *Pending* and *confirmed* are states of an entry in the event memory of this fault manager. For these two bits a
  search in the memory is enough.
- Other bits, such as *testFailed*, can also be set for a fault without an entry. Then all fault checks must be compared.

The memory is short and the list of checks is long. A long search is cut into slices, so that no single run takes too
much time. Until the last slice is done, Dcm receives "pending" and asks again. With invented slices the training
project gives:

| Mask contains | Places to search | Slice | Runs |
|---|---|---|---|
| Only *pending* or *confirmed* | 10 memory entries | 5 | 2 |
| Another bit | 100 fault checks | 20 | 5 |

#### 3. Worked Example

The values are those of the training project. A routine needs **12 s**. The session is the default one, with
P2 = 50 ms and P2\* = 5 s. The protocol row also holds an adjustment of 20 ms (invented) for each time, so that the message
leaves early (7.3.4.6).

1. The first `78` is due at 50 − 20 = **30 ms**.
2. When its transmission is confirmed, the timer restarts with 5,000 − 20 = 4,980 ms.
3. The next ones follow at 5.01 s and 9.99 s. The fourth would come at 14.97 s, but the routine is
   ready before that.

The tester sees **three** pending responses and then the final answer at about 12 s. This ignores bus
time and the 10 ms grid of the main function.

What if the routine never ends? After 10 pending responses the next timeout ends the request with a
general reject, NRC `10` (7.5.1.8). The time is 0.03 + 10 · 4.98 = **49.83 s**. The tester is not left waiting
forever.

Now a check instead of a calculation. A tester in the default session sends `2E`,
WriteDataByIdentifier. We assume an entry with session mask `6`, binary `110`. The active session gives `001`.
The AND is zero, and the ECU answers `7F 2E 7F`. The first `7F` marks a negative response. The last one
is the NRC.

#### 4. Elsewhere

A bootloader usually contains its own small UDS server, because the application's Dcm is not running
while the flash is rewritten. On Linux, the kernel offers ISO-TP sockets for the transport, and the UDS
server is a normal program. Such a server needs the same parts: a session timer, a table of services
and a way to say "please wait".

**Related**
- [01 · Diagnostic stack overview](01_diagnostic_stack_overview.md)
- [03 · DEM](03_dem.md)
- [CAN transport layer](../../08_Communication-Stack/01_learning/08_can_transport_layer.md)
- [UDS and OBD](../../../../03_Interfaces-and-Protocols/05_Automotive/07_UDS-and-OBD/README.md)
- [Reference package · Diagnostic communication](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/08_Diagnostic-Communication/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
